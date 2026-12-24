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
import { ClipsView } from "./components/ClipsView";
import { VideoAudioView } from "./components/VideoAudioView";
import { GameShortcutView } from "./components/GameShortcutView";

export type AppSection = "home" | "autoclip" | "clips" | "media" | "games";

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
    const unlistenSaved = listen<SavedClipResult>("clip-saved", (ev) => {
      const c = ev.payload;
      pushToast(
        "success",
        `Saved: ${c.filename} (${formatBytes(c.sizeBytes)} in ${c.saveMs} ms)`
      );
      refreshClips();
    });
    const unlistenErr = listen<string>("clip-save-error", (ev) => {
      pushToast("error", ev.payload);
    });

    return () => {
      unlistenStatus.then((f) => f());
      unlistenSaved.then((f) => f());
      unlistenErr.then((f) => f());
    };
  }, [pushToast, refreshClips]);

  const handleToggleRecording = async () => {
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
      if (!silent) pushToast("success", "Settings saved.");
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handleQuickLookback = async (seconds: number) => {
    if (!settings) return;
    await handleSaveSettings({ ...settings, lookbackSeconds: seconds }, true);
  };

  const handleInstallFfmpeg = async () => {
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
    try {
      await invoke("delete_clip", { path });
      pushToast("success", "Clip deleted.");
      await refreshClips();
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handleTrimClip = async (path: string, startSec: number, endSec: number) => {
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
    <div className="deck-stage flex h-dvh w-full flex-col overflow-hidden text-ink">
      {/* Locked Full-Bleed Top Command Bar (outside scroll container: 0px shift ever) */}
      <header className="deck-topbar flex h-14 shrink-0 items-stretch justify-between">
        {/* Brand Cell: Chronix Red C + Star Logo */}
        <div className="flex items-stretch">
          <button
            type="button"
            onClick={() => setSection("home")}
            className="flex shrink-0 cursor-pointer items-center gap-3 border-r border-hair px-5 whitespace-nowrap transition-colors duration-100 hover:bg-surface"
            aria-label="Chronix home"
          >
            <svg
              width="22"
              height="22"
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
                fill="var(--color-signal)"
              />
              <path
                d="M 332 162 A 122 122 0 1 0 332 350"
                stroke="var(--color-signal-ink)"
                strokeWidth="62"
                strokeLinecap="round"
              />
              <path
                d="M 362 206 Q 362 256 412 256 Q 362 256 362 306 Q 362 256 312 256 Q 362 256 362 206 Z"
                fill="var(--color-signal-ink)"
              />
            </svg>
            <span className="deck-wordmark">Chronix</span>
          </button>

          {/* 5 Rock-Solid Section Tabs */}
          <nav aria-label="Main navigation" className="flex items-stretch">
            <button
              type="button"
              onClick={() => setSection("home")}
              aria-current={section === "home" ? "page" : undefined}
              className="deck-tab"
            >
              <span>Home</span>
            </button>

            <button
              type="button"
              onClick={() => setSection("autoclip")}
              aria-current={section === "autoclip" ? "page" : undefined}
              className="deck-tab"
            >
              <span>Auto-Clip</span>
              {status.reelKills > 0 && (
                <span className="rounded-sm border border-signal-edge bg-signal-wash px-1.5 py-0.5 text-xs tabular-nums text-signal-hi">
                  {status.reelKills}K
                </span>
              )}
            </button>

            <button
              type="button"
              onClick={() => {
                setSection("clips");
                refreshClips();
              }}
              aria-current={section === "clips" ? "page" : undefined}
              className="deck-tab"
            >
              <span>Clips</span>
              <span className="rounded-sm bg-surface px-1.5 py-0.5 text-xs tabular-nums text-slate">
                {clips.length}
              </span>
            </button>

            <button
              type="button"
              onClick={() => setSection("media")}
              aria-current={section === "media" ? "page" : undefined}
              className="deck-tab"
            >
              <span>Video &amp; Audio</span>
            </button>

            <button
              type="button"
              onClick={() => setSection("games")}
              aria-current={section === "games" ? "page" : undefined}
              className="deck-tab"
            >
              <span>Games &amp; Hotkeys</span>
            </button>
          </nav>
        </div>

        {/* Right Telemetry + Gaming Mode */}
        <div className="flex shrink-0 items-center gap-4 border-l border-hair px-5">
          <div
            role="status"
            aria-live="polite"
            className="hidden items-baseline gap-2.5 text-xs lg:flex"
          >
            <span className={status.isRecording ? "font-medium text-live" : "text-slate"}>
              {status.isRecording ? "Recording" : "Standby"}
            </span>
            <span className="tabular-nums text-muted">
              {formatBytes(status.buffer.ramBytes)}
            </span>
          </div>

          <button
            type="button"
            onClick={handleHideToTray}
            className="deck-action deck-action-sm"
            title="Minimize window to System Tray (0 MB UI RAM) while the native Rust recorder stays active"
          >
            <Minimize2
              className="h-3.5 w-3.5 shrink-0 text-signal-hi"
              strokeWidth={1.75}
              aria-hidden="true"
            />
            <span>Gaming Mode</span>
          </button>
        </div>
      </header>

      {/* Main Workspace Area */}
      <main
        className={
          isClipsFixedViewport
            ? "flex min-h-0 flex-1 flex-col overflow-hidden"
            : "deck-scroll flex min-h-0 flex-1 flex-col overflow-y-auto"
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

        {section === "clips" && (
          <ClipsView
            clips={clips}
            onRefresh={refreshClips}
            onOpenFolder={() => invoke("open_clips_folder")}
            onDelete={handleDeleteClip}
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
          />
        )}

        {settings && section === "games" && (
          <GameShortcutView
            settings={settings}
            onSave={(updated) => handleSaveSettings(updated, false)}
            onHideToTray={handleHideToTray}
          />
        )}
      </main>

      {/* Toast Stack */}
      <div
        aria-live="polite"
        className="pointer-events-none fixed bottom-4 right-4 z-50 flex flex-col gap-2"
      >
        {toasts.map((t) => (
          <div
            key={t.id}
            role="status"
            className={`pointer-events-auto rounded-sm border px-4 py-2.5 text-xs font-medium ${
              t.kind === "success"
                ? "border-signal-edge bg-well text-ink"
                : "border-danger-edge bg-well text-danger"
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
