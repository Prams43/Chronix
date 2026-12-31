import React, { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Minimize2 } from "lucide-react";
import {
  AppSettings,
  ClipItem,
  EncoderProbeResult,
  RecorderStatus,
  SavedClipResult,
  formatBytes,
} from "./types";
import { DashboardView } from "./components/DashboardView";
import { AutoClipView } from "./components/AutoClipView";
import { OverlayView } from "./components/OverlayView";
import { ClipsView } from "./components/ClipsView";
import { VideoAudioView } from "./components/VideoAudioView";
import { GameShortcutView } from "./components/GameShortcutView";

export type AppSection = "home" | "autoclip" | "overlay" | "clips" | "media" | "games";

interface Toast {
  id: number;
  kind: "success" | "error";
  message: string;
}

const DEFAULT_SETTINGS: AppSettings = {
  lookbackSeconds: 180,
  fps: 60,
  bitrateMbps: 12,
  encoder: "auto",
  codec: "h264",
  scaleHeight: 1080,
  stretchTo169: true,
  captureMethod: "dxgi",
  captureDisplay: "auto",
  autoClipValorantKills: true,
  autoClipMinKills: 1,
  autoClipPreSeconds: 6,
  autoClipPostSeconds: 3,
  autoClipSilent: true,
  autoClipAlwaysDetect: false,
  autoClipCombineReel: true,
  saveHotkey: "Alt+F8",
  outputDir: "Videos\\Chronix",
  captureSystemAudio: true,
  captureMic: false,
  systemVolume: 1.0,
  micVolume: 1.0,
  autoRecordGames: true,
  minimizeToTrayOnClose: true,
  watchedGames: [
    { name: "VALORANT", processName: "VALORANT-Win64-Shipping.exe", enabled: true },
  ],
  overlayEnabled: false,
  overlayStyle: "slant-wire",
  overlayKeyboardStyle: "slant-wire",
  overlayMouseStyle: "tapered-wire",
  permanentDeleteClips: false,
  overlayScale: 1.0,
  overlayOpacity: 0.92,
  overlayShowKeyboard: true,
  overlayShowMouse: true,
  overlayShowMouseRadar: true,
  overlayCompactKeys: false,
  overlayPosition: "bottom-left",
  overlayX: 28,
  overlayY: 520,
  overlayLocked: true,
};

const DEFAULT_STATUS: RecorderStatus = {
  isRecording: false,
  activeEncoder: null,
  activeCaptureBackend: null,
  activeGame: null,
  ffmpegReady: true,
  lastError: null,
  sessionKillsDetected: 0,
  sessionAutoClipsSaved: 0,
  reelKills: 0,
  reelSegments: 0,
  reelDurationSec: 0,
  buffer: {
    bufferedSeconds: 0,
    targetSeconds: 180,
    ramBytes: 0,
    chunkCount: 0,
  },
};

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function App() {
  const [section, setSection] = useState<AppSection>("home");
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [status, setStatus] = useState<RecorderStatus>(DEFAULT_STATUS);
  const [probe, setProbe] = useState<EncoderProbeResult | null>(null);
  const [clips, setClips] = useState<ClipItem[]>([]);
  const [busySave, setBusySave] = useState(false);
  const [busyFfmpeg, setBusyFfmpeg] = useState(false);
  const [toasts, setToasts] = useState<Toast[]>([]);

  const pushToast = useCallback((kind: "success" | "error", message: string) => {
    const id = Date.now() + Math.random();
    setToasts((prev) => [...prev, { id, kind, message }]);
    setTimeout(() => {
      setToasts((prev) => prev.filter((t) => t.id !== id));
    }, 4500);
  }, []);

  const refreshClips = useCallback(async () => {
    if (!isTauriRuntime()) return;
    try {
      const list = await invoke<ClipItem[]>("list_clips");
      setClips(list);
    } catch (err) {
      console.error("list_clips failed:", err);
    }
  }, []);

  useEffect(() => {
    if (!isTauriRuntime()) {
      setSettings(DEFAULT_SETTINGS);
      return;
    }

    (async () => {
      try {
        const [loadedSettings, loadedStatus] = await Promise.all([
          invoke<AppSettings>("get_settings"),
          invoke<RecorderStatus>("get_status"),
        ]);
        setSettings(loadedSettings);
        setStatus(loadedStatus);
        await refreshClips();
        const probed = await invoke<EncoderProbeResult>("probe_system_encoders");
        setProbe(probed);
      } catch (err) {
        pushToast("error", `Initialization failed: ${String(err)}`);
      }
    })();

    const unlistenStatus = listen<RecorderStatus>("recorder-status", (ev) => {
      setStatus(ev.payload);
    });
    const unlistenSettings = listen<AppSettings>("settings-updated", (ev) => {
      setSettings(ev.payload);
    });
    const unlistenSaved = listen<SavedClipResult>("clip-saved", (ev) => {
      const c = ev.payload;
      pushToast(
        "success",
        `Saved ${c.filename} (${formatBytes(c.sizeBytes)} in ${c.saveMs} ms)`
      );
      refreshClips();
    });
    const unlistenErr = listen<string>("clip-save-error", (ev) => {
      pushToast("error", ev.payload);
    });

    return () => {
      unlistenStatus.then((f) => f());
      unlistenSettings.then((f) => f());
      unlistenSaved.then((f) => f());
      unlistenErr.then((f) => f());
    };
  }, [pushToast, refreshClips]);

  const handleToggleRecording = async () => {
    if (!isTauriRuntime()) return;
    try {
      if (status.isRecording) {
        const next = await invoke<RecorderStatus>("stop_buffer");
        setStatus(next);
      } else {
        const next = await invoke<RecorderStatus>("start_buffer");
        setStatus(next);
        pushToast("success", "Background replay buffer started in RAM.");
      }
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handleSaveReplay = async (customSeconds?: number) => {
    if (!isTauriRuntime()) return;
    setBusySave(true);
    try {
      await invoke<SavedClipResult>("save_replay_now", {
        customSeconds: customSeconds ?? null,
      });
    } catch (err) {
      pushToast("error", String(err));
    } finally {
      setBusySave(false);
    }
  };

  const handleFinalizeReel = async () => {
    if (!isTauriRuntime()) return;
    setBusySave(true);
    try {
      const saved = await invoke<SavedClipResult | null>("finalize_reel_now");
      if (!saved) {
        pushToast("error", "No kills have been collected in this session yet.");
      }
    } catch (err) {
      pushToast("error", String(err));
    } finally {
      setBusySave(false);
    }
  };

  const handleSaveSettings = async (updated: AppSettings, silent = false) => {
    const prevDir = settings?.outputDir;
    if (!isTauriRuntime()) {
      setSettings(updated);
      if (!silent) pushToast("success", "Settings saved.");
      return;
    }
    try {
      const saved = await invoke<AppSettings>("save_settings", {
        newSettings: updated,
      });
      setSettings(saved);
      if (prevDir !== undefined && saved.outputDir !== prevDir) {
        await refreshClips();
      }
      if (!silent) pushToast("success", "Settings saved.");
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handleChangeClipsFolder = async () => {
    if (!settings) return;
    if (!isTauriRuntime()) {
      pushToast("success", "Folder picker requires the desktop app.");
      return;
    }
    try {
      const picked = await invoke<string | null>("pick_clips_folder", {
        initialDir: settings.outputDir,
      });
      if (!picked || picked === settings.outputDir) return;
      const saved = await invoke<AppSettings>("save_settings", {
        newSettings: { ...settings, outputDir: picked },
      });
      setSettings(saved);
      await refreshClips();
      pushToast("success", `Clips folder set to ${saved.outputDir}`);
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handlePauseHotkeyCapture = useCallback(async (paused: boolean) => {
    if (!isTauriRuntime()) return;
    try {
      await invoke("set_hotkey_capture_paused", { paused });
    } catch (err) {
      console.error("set_hotkey_capture_paused failed:", err);
    }
  }, []);

  const handleQuickLookback = async (seconds: number) => {
    if (!settings) return;
    await handleSaveSettings({ ...settings, lookbackSeconds: seconds }, true);
  };

  const handleInstallFfmpeg = async () => {
    if (!isTauriRuntime()) return;
    setBusyFfmpeg(true);
    try {
      const res = await invoke<EncoderProbeResult>("install_ffmpeg_auto");
      setProbe(res);
      const nextStatus = await invoke<RecorderStatus>("get_status");
      setStatus(nextStatus);
      pushToast("success", `FFmpeg ready. Recommended encoder: ${res.recommendedEncoder}`);
    } catch (err) {
      pushToast("error", String(err));
    } finally {
      setBusyFfmpeg(false);
    }
  };

  const handleHideToTray = async () => {
    if (!isTauriRuntime()) return;
    await invoke("hide_to_tray_zero_ram");
  };

  const handleDeleteClip = async (path: string) => {
    const permanent = settings?.permanentDeleteClips ?? false;
    if (!isTauriRuntime()) {
      setClips((prev) => prev.filter((c) => c.path !== path));
      pushToast(
        "success",
        permanent ? "Clip permanently deleted." : "Clip moved to Recycle Bin."
      );
      return;
    }
    try {
      await invoke("delete_clip", { path, permanent });
      pushToast(
        "success",
        permanent ? "Clip permanently deleted." : "Clip moved to Recycle Bin."
      );
      await refreshClips();
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handleDeleteClips = async (paths: string[]) => {
    if (paths.length === 0) return;
    const permanent = settings?.permanentDeleteClips ?? false;
    if (!isTauriRuntime()) {
      const removeSet = new Set(paths);
      setClips((prev) => prev.filter((c) => !removeSet.has(c.path)));
      pushToast(
        "success",
        permanent
          ? `Permanently deleted ${paths.length} ${paths.length === 1 ? "clip" : "clips"}.`
          : `Moved ${paths.length} ${paths.length === 1 ? "clip" : "clips"} to Recycle Bin.`
      );
      return;
    }
    try {
      const count = await invoke<number>("delete_clips", { paths, permanent });
      pushToast(
        "success",
        permanent
          ? `Permanently deleted ${count} ${count === 1 ? "clip" : "clips"}.`
          : `Moved ${count} ${count === 1 ? "clip" : "clips"} to Recycle Bin.`
      );
      await refreshClips();
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handleTrimClip = async (path: string, startSec: number, endSec: number) => {
    if (!isTauriRuntime()) return;
    try {
      const created = await invoke<ClipItem>("trim_clip", {
        path,
        startSec,
        endSec,
      });
      pushToast("success", `Lossless trim saved: ${created.filename}`);
      await refreshClips();
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handleCompressDiscord = async (
    path: string,
    startSec?: number,
    endSec?: number
  ) => {
    if (!isTauriRuntime()) return;
    try {
      const created = await invoke<ClipItem>("compress_for_discord", {
        path,
        startSec: startSec ?? null,
        endSec: endSec ?? null,
      });
      pushToast(
        "success",
        `Ready for Discord: ${created.filename} (${formatBytes(created.sizeBytes)})`
      );
      await refreshClips();
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handleExportVertical = async (
    path: string,
    startSec?: number,
    endSec?: number
  ) => {
    if (!isTauriRuntime()) return;
    try {
      const created = await invoke<ClipItem>("export_vertical_clip", {
        path,
        startSec: startSec ?? null,
        endSec: endSec ?? null,
      });
      pushToast("success", `9:16 vertical export saved: ${created.filename}`);
      await refreshClips();
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const isClipsFixedViewport = section === "clips";

  return (
    <div className="flex h-dvh w-full flex-col overflow-hidden bg-paper text-ink">
      {/* Locked Chronix Top Bar (clean matte surface, 0px shift across all 6 tabs) */}
      <header className="c-topbar flex h-14 shrink-0 items-stretch justify-between px-5">
        <div className="flex items-stretch gap-2">
          {/* Chronix Red C + Star Mark */}
          <button
            type="button"
            onClick={() => setSection("home")}
            className="flex shrink-0 cursor-pointer items-center gap-2.5 pr-3 whitespace-nowrap"
            aria-label="Chronix home"
          >
            <svg
              width="24"
              height="24"
              viewBox="0 0 512 512"
              fill="none"
              aria-hidden="true"
              className="shrink-0"
            >
              <rect
                x="20"
                y="20"
                width="472"
                height="472"
                rx="116"
                fill="var(--color-brand-red)"
              />
              <path
                d="M 332 162 A 122 122 0 1 0 332 350"
                stroke="var(--color-brand-ink)"
                strokeWidth="62"
                strokeLinecap="round"
              />
              <path
                d="M 362 206 Q 362 256 412 256 Q 362 256 362 306 Q 362 256 312 256 Q 362 256 362 206 Z"
                fill="var(--color-brand-ink)"
              />
            </svg>
            <span className="c-wordmark">Chronix</span>
          </button>

          {/* 6 Simple Section Tabs */}
          <nav aria-label="Main navigation" className="flex items-stretch">
            <button
              type="button"
              onClick={() => setSection("home")}
              aria-current={section === "home" ? "page" : undefined}
              className="c-tab"
            >
              <span>Home</span>
            </button>

            <button
              type="button"
              onClick={() => setSection("autoclip")}
              aria-current={section === "autoclip" ? "page" : undefined}
              className="c-tab"
            >
              <span>Auto-Clip</span>
              {status.reelKills > 0 && (
                <span className="c-num text-xs text-accent">{status.reelKills}K</span>
              )}
            </button>

            <button
              type="button"
              onClick={() => setSection("overlay")}
              aria-current={section === "overlay" ? "page" : undefined}
              className="c-tab"
            >
              <span>Overlay</span>
              {settings?.overlayEnabled && (
                <span className="text-xs font-semibold text-accent">On</span>
              )}
            </button>

            <button
              type="button"
              onClick={() => {
                setSection("clips");
                refreshClips();
              }}
              aria-current={section === "clips" ? "page" : undefined}
              className="c-tab"
            >
              <span>Clips</span>
              <span className="c-num text-xs text-muted">{clips.length}</span>
            </button>

            <button
              type="button"
              onClick={() => setSection("media")}
              aria-current={section === "media" ? "page" : undefined}
              className="c-tab"
            >
              <span>Video &amp; Audio</span>
            </button>

            <button
              type="button"
              onClick={() => setSection("games")}
              aria-current={section === "games" ? "page" : undefined}
              className="c-tab"
            >
              <span>Games &amp; Hotkeys</span>
            </button>
          </nav>
        </div>

        {/* Right Live Status + Gaming Mode */}
        <div className="flex shrink-0 items-center gap-4">
          <div
            role="status"
            aria-live="polite"
            className="hidden items-center gap-2.5 text-xs xl:flex"
          >
            <span
              className={`rounded-full px-2 py-0.5 font-medium ${
                status.isRecording
                  ? "bg-live-wash text-live"
                  : "bg-paper-3 text-muted"
              }`}
            >
              {status.isRecording ? "Recording" : "Standby"}
            </span>
            <span className="c-num text-ink-2">
              {formatBytes(status.buffer.ramBytes)}
            </span>
          </div>

          <button
            type="button"
            onClick={handleHideToTray}
            className="c-btn-sec c-btn-sm"
            title="Minimize to System Tray (0 MB UI RAM) while the native Rust recorder runs"
          >
            <Minimize2 className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
            <span>Gaming Mode</span>
          </button>
        </div>
      </header>

      {/* Main Workspace */}
      <main
        className={
          isClipsFixedViewport
            ? "flex min-h-0 flex-1 flex-col overflow-hidden"
            : "c-scroll flex min-h-0 flex-1 flex-col overflow-y-auto"
        }
      >
        {settings && section === "home" && (
          <DashboardView
            settings={settings}
            status={status}
            busySave={busySave}
            busyFfmpeg={busyFfmpeg}
            onToggleRecording={handleToggleRecording}
            onSaveReplay={handleSaveReplay}
            onQuickLookback={handleQuickLookback}
            onInstallFfmpeg={handleInstallFfmpeg}
            onNavigate={setSection}
          />
        )}

        {settings && section === "autoclip" && (
          <AutoClipView
            settings={settings}
            status={status}
            busySave={busySave}
            onUpdateSettings={(updated) => handleSaveSettings(updated, true)}
            onFinalizeReel={handleFinalizeReel}
          />
        )}

        {settings && section === "overlay" && (
          <OverlayView
            settings={settings}
            onUpdateSettings={(updated) => handleSaveSettings(updated, true)}
          />
        )}

        {section === "clips" && (
          <ClipsView
            clips={clips}
            outputDir={settings?.outputDir ?? ""}
            permanentDelete={settings?.permanentDeleteClips ?? false}
            onTogglePermanentDelete={(permanent) => {
              if (!settings) return;
              void handleSaveSettings({ ...settings, permanentDeleteClips: permanent }, true);
            }}
            onRefresh={refreshClips}
            onOpenFolder={() => isTauriRuntime() && invoke("open_clips_folder")}
            onChangeFolder={handleChangeClipsFolder}
            onDelete={handleDeleteClip}
            onDeleteMany={handleDeleteClips}
            onTrim={handleTrimClip}
            onCompressDiscord={handleCompressDiscord}
            onExportVertical={handleExportVertical}
            onGoHome={() => setSection("home")}
          />
        )}

        {settings && section === "media" && (
          <VideoAudioView
            settings={settings}
            probe={probe}
            onSave={(updated) => handleSaveSettings(updated, false)}
            onOpenFolder={(dir) =>
              isTauriRuntime() && invoke("open_clips_folder", { customDir: dir })
            }
          />
        )}

        {settings && section === "games" && (
          <GameShortcutView
            settings={settings}
            onSave={(updated) => handleSaveSettings(updated, false)}
            onPauseHotkeyCapture={handlePauseHotkeyCapture}
            onHideToTray={handleHideToTray}
          />
        )}
      </main>

      {/* Toast Stack */}
      <div
        aria-live="polite"
        className="pointer-events-none fixed bottom-5 right-5 z-50 flex flex-col gap-2"
      >
        {toasts.map((t) => (
          <div
            key={t.id}
            role="status"
            className={`pointer-events-auto rounded-md border px-4 py-2.5 text-sm font-medium ${
              t.kind === "success"
                ? "border-accent-edge bg-paper-2 text-ink"
                : "border-danger-edge bg-paper-2 text-danger"
            }`}
          >
            {t.message}
          </div>
        ))}
      </div>
    </div>
  );
}

export default App;
