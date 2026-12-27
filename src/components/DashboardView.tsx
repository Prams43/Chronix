import React from "react";
import {
  Play,
  Square,
  Bookmark,
  Download,
  AlertTriangle,
  Loader2,
  Gamepad2,
} from "lucide-react";
import {
  AppSettings,
  RecorderStatus,
  estimateRamMb,
  formatBytes,
  formatDuration,
} from "../types";
import type { AppSection } from "../App";

interface Props {
  settings: AppSettings;
  status: RecorderStatus;
  busySave: boolean;
  busyFfmpeg: boolean;
  onToggleRecording: () => void;
  onSaveReplay: (customSeconds?: number) => void;
  onQuickLookback: (seconds: number) => void;
  onInstallFfmpeg: () => void;
  onNavigate: (section: AppSection) => void;
}

const LOOKBACK_PRESETS = [
  { label: "30 s", seconds: 30 },
  { label: "1 min", seconds: 60 },
  { label: "2 min", seconds: 120 },
  { label: "3 min", seconds: 180 },
  { label: "5 min", seconds: 300 },
];

export const DashboardView: React.FC<Props> = ({
  settings,
  status,
  busySave,
  busyFfmpeg,
  onToggleRecording,
  onSaveReplay,
  onQuickLookback,
  onInstallFfmpeg,
  onNavigate,
}) => {
  const fillFraction =
    status.buffer.targetSeconds > 0
      ? Math.min(1, status.buffer.bufferedSeconds / status.buffer.targetSeconds)
      : 0;
  const estRam = estimateRamMb(settings.bitrateMbps, settings.lookbackSeconds);

  return (
    <div className="mx-auto flex w-full max-w-[1160px] flex-1 flex-col gap-5 px-7 py-6">
      {/* Optional Alerts */}
      {!status.ffmpegReady && (
        <div className="c-panel flex flex-wrap items-center justify-between gap-4 px-5 py-3">
          <div className="flex items-center gap-3 text-sm text-ink-2">
            <AlertTriangle
              className="h-4 w-4 shrink-0 text-accent"
              strokeWidth={1.75}
              aria-hidden="true"
            />
            <span>
              Optional FFmpeg is not installed yet (needed for Discord compression and 9:16 exports).
            </span>
          </div>
          <button
            type="button"
            onClick={onInstallFfmpeg}
            disabled={busyFfmpeg}
            className="c-btn-sec c-btn-sm"
          >
            {busyFfmpeg ? (
              <Loader2
                className="h-3.5 w-3.5 shrink-0 motion-safe:animate-spin"
                strokeWidth={1.75}
                aria-hidden="true"
              />
            ) : (
              <Download className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
            )}
            <span>{busyFfmpeg ? "Downloading..." : "Install FFmpeg"}</span>
          </button>
        </div>
      )}

      {status.lastError && (
        <div
          role="alert"
          className="rounded-md border border-danger-edge bg-danger-wash px-5 py-3 text-sm text-ink"
        >
          <span className="font-semibold text-danger">Recorder error:</span>{" "}
          <span>{status.lastError}</span>
        </div>
      )}

      {/* Primary Clean Recorder Card */}
      <section aria-label="Instant replay recorder" className="c-panel p-6">
        <div className="flex flex-wrap items-start justify-between gap-6">
          <div>
            <div className="flex flex-wrap items-center gap-2.5">
              <h1 className="text-2xl text-ink">Instant Replay</h1>
              <span
                className={`rounded-full px-2.5 py-0.5 text-xs font-semibold ${
                  status.isRecording
                    ? "bg-live-wash text-live"
                    : "bg-paper-3 text-muted"
                }`}
              >
                {status.isRecording ? "Recording" : "Standby"}
              </span>
              {status.activeGame && (
                <span className="inline-flex items-center gap-1.5 rounded-full bg-accent-wash px-2.5 py-0.5 text-xs font-medium text-accent">
                  <Gamepad2 className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                  <span>{status.activeGame}</span>
                </span>
              )}
            </div>
            <p className="mt-1.5 text-sm text-ink-2">
              Records continuously in RAM with zero SSD writes. Press{" "}
              <kbd className="c-key">{settings.saveHotkey}</kbd> anytime in-game to save a clip.
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2.5">
            {status.isRecording ? (
              <button
                type="button"
                onClick={onToggleRecording}
                disabled={!status.ffmpegReady}
                className="c-btn-danger"
              >
                <Square className="h-3.5 w-3.5 shrink-0 fill-current" aria-hidden="true" />
                <span>Stop recording</span>
              </button>
            ) : (
              <button
                type="button"
                onClick={onToggleRecording}
                disabled={!status.ffmpegReady}
                className="c-btn"
              >
                <Play className="h-3.5 w-3.5 shrink-0 fill-current" aria-hidden="true" />
                <span>Start recording</span>
              </button>
            )}

            <button
              type="button"
              onClick={() => onSaveReplay()}
              disabled={!status.isRecording || busySave || status.buffer.bufferedSeconds < 2}
              className="c-btn-sec"
            >
              {busySave ? (
                <Loader2
                  className="h-4 w-4 shrink-0 motion-safe:animate-spin"
                  strokeWidth={1.75}
                  aria-hidden="true"
                />
              ) : (
                <Bookmark className="h-4 w-4 shrink-0 text-accent" strokeWidth={1.75} aria-hidden="true" />
              )}
              <span>Save last {formatDuration(settings.lookbackSeconds)}</span>
            </button>
          </div>
        </div>

        {/* Clean Replay Buffer Meter */}
        <div className="c-panel-inset mt-6 p-4">
          <div className="mb-2.5 flex flex-wrap items-baseline justify-between gap-4">
            <div className="flex items-baseline gap-2">
              <span className="c-num text-3xl font-bold text-ink">
                {formatDuration(status.buffer.bufferedSeconds)}
              </span>
              <span className="c-num text-sm text-muted">
                / {formatDuration(status.buffer.targetSeconds)}
              </span>
            </div>

            <div className="flex flex-wrap items-center gap-4 text-xs text-muted">
              <span>
                RAM{" "}
                <strong className="c-num font-semibold text-ink">
                  {status.isRecording ? formatBytes(status.buffer.ramBytes) : `~${estRam} MB max`}
                </strong>
              </span>
              <span className="c-num">
                {settings.scaleHeight === 0 ? "Native" : `${settings.scaleHeight}p`},{" "}
                {settings.fps} fps, {settings.bitrateMbps} Mbps
              </span>
            </div>
          </div>

          <div
            className="c-meter-track"
            role="progressbar"
            aria-label="Replay buffer fill in RAM"
            aria-valuenow={Math.round(fillFraction * 100)}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <div
              className="c-meter-fill"
              style={{ transform: `scaleX(${fillFraction})` }}
            />
          </div>

          {status.isRecording && status.buffer.bufferedSeconds >= 5 && (
            <div className="mt-3 flex flex-wrap items-center gap-2 border-t border-rule pt-3">
              <span className="text-xs text-muted">Quick save:</span>
              {[30, 60, 120].map((sec) =>
                sec < settings.lookbackSeconds ? (
                  <button
                    key={sec}
                    type="button"
                    disabled={busySave}
                    onClick={() => onSaveReplay(sec)}
                    className="c-chip c-num"
                  >
                    {sec < 60 ? `Last ${sec} s` : `Last ${sec / 60} min`}
                  </button>
                ) : null
              )}
            </div>
          )}
        </div>

        {/* Inline Lookback Selector */}
        <div className="mt-5 flex flex-wrap items-center justify-between gap-4 border-t border-rule pt-5">
          <div>
            <p className="text-sm font-medium text-ink">Lookback duration</p>
            <p className="text-xs text-muted">
              How far back Chronix saves when you press {settings.saveHotkey}.
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2" role="group" aria-label="Lookback presets">
            {LOOKBACK_PRESETS.map((preset) => (
              <button
                key={preset.seconds}
                type="button"
                aria-pressed={settings.lookbackSeconds === preset.seconds}
                onClick={() => onQuickLookback(preset.seconds)}
                className="c-chip c-num"
              >
                {preset.label}
              </button>
            ))}
          </div>
        </div>
      </section>

      {/* Bottom Clean 4-Column Quick Access Grid */}
      <section
        aria-label="Chronix features"
        className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4"
      >
        <div className="c-panel flex flex-col justify-between gap-4 p-4">
          <div>
            <p className="text-sm font-semibold text-ink">VALORANT Auto-Clip</p>
            <p className="mt-1 text-xs text-muted">
              {settings.autoClipValorantKills
                ? settings.autoClipCombineReel
                  ? `Active: 1 match reel (${status.reelKills} kills)`
                  : `Active: clip per ${settings.autoClipMinKills}K+`
                : "Currently off"}
            </p>
          </div>
          <button
            type="button"
            onClick={() => onNavigate("autoclip")}
            className="c-btn-sec c-btn-sm w-full"
          >
            Configure
          </button>
        </div>

        <div className="c-panel flex flex-col justify-between gap-4 p-4">
          <div>
            <p className="text-sm font-semibold text-ink">Input Overlay</p>
            <p className="mt-1 text-xs text-muted">
              {settings.overlayEnabled
                ? `In clips only (${Math.round(settings.overlayScale * 100)}% scale)`
                : "Baked into clips, hidden in-game"}
            </p>
          </div>
          <button
            type="button"
            onClick={() => onNavigate("overlay")}
            className="c-btn-sec c-btn-sm w-full"
          >
            Customize
          </button>
        </div>

        <div className="c-panel flex flex-col justify-between gap-4 p-4">
          <div>
            <p className="text-sm font-semibold text-ink">Video &amp; Audio</p>
            <p className="c-num mt-1 text-xs text-muted">
              {settings.scaleHeight === 0 ? "Native" : `${settings.scaleHeight}p`},{" "}
              {settings.fps} fps, {settings.bitrateMbps} Mbps
            </p>
          </div>
          <button
            type="button"
            onClick={() => onNavigate("media")}
            className="c-btn-sec c-btn-sm w-full"
          >
            Adjust quality
          </button>
        </div>

        <div className="c-panel flex flex-col justify-between gap-4 p-4">
          <div>
            <p className="text-sm font-semibold text-ink">Save Hotkey &amp; Games</p>
            <p className="mt-1 text-xs text-muted">
              Keybind <span className="font-semibold text-accent">{settings.saveHotkey}</span>,{" "}
              {settings.watchedGames.filter((g) => g.enabled).length} games watched
            </p>
          </div>
          <button
            type="button"
            onClick={() => onNavigate("games")}
            className="c-btn-sec c-btn-sm w-full"
          >
            Edit keybind
          </button>
        </div>
      </section>
    </div>
  );
};
