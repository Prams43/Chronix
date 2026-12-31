import React from "react";
import {
  Play,
  Square,
  Bookmark,
  Download,
  AlertTriangle,
  Loader2,
  Gamepad2,
  ChevronRight,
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
  const canSaveNow = status.isRecording && !busySave && status.buffer.bufferedSeconds >= 2;
  const resLabel =
    settings.scaleHeight === 0
      ? "Native"
      : settings.scaleHeight === 1440
        ? "2K 1440p"
        : `${settings.scaleHeight}p`;

  return (
    <div className="mx-auto flex w-full max-w-[1160px] flex-1 flex-col px-7 py-6">
      {/* Optional Alerts (flat inline strip, zero boxes) */}
      {!status.ffmpegReady && (
        <div className="mb-4 flex flex-wrap items-center justify-between gap-4 border-b border-rule pb-3">
          <div className="flex items-center gap-2.5 text-sm text-ink-2">
            <AlertTriangle className="h-4 w-4 shrink-0 text-accent" strokeWidth={1.75} aria-hidden="true" />
            <span>Optional FFmpeg not installed (only needed for Discord 10 MB compression &amp; 9:16 export).</span>
          </div>
          <button
            type="button"
            onClick={onInstallFfmpeg}
            disabled={busyFfmpeg}
            className="c-btn-sec c-btn-sm"
          >
            {busyFfmpeg ? (
              <Loader2 className="h-3.5 w-3.5 shrink-0 motion-safe:animate-spin" strokeWidth={1.75} aria-hidden="true" />
            ) : (
              <Download className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
            )}
            <span>{busyFfmpeg ? "Downloading..." : "Install FFmpeg"}</span>
          </button>
        </div>
      )}

      {status.lastError && (
        <div role="alert" className="mb-4 border-l-2 border-danger bg-danger-wash px-4 py-2.5 text-sm text-ink">
          <span className="font-semibold text-danger">Recorder error:</span>{" "}
          <span>{status.lastError}</span>
        </div>
      )}

      {/* Flat Open Hero Recorder Header */}
      <section aria-label="Instant replay recorder" className="pb-6">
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
              Buffers continuously in RAM with zero SSD wear. Press{" "}
              <kbd className="c-key">{settings.saveHotkey}</kbd> anytime to save what is buffered so far.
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
              disabled={!canSaveNow}
              className="c-btn-sec"
            >
              {busySave ? (
                <Loader2 className="h-4 w-4 shrink-0 motion-safe:animate-spin" strokeWidth={1.75} aria-hidden="true" />
              ) : (
                <Bookmark className="h-4 w-4 shrink-0 text-accent" strokeWidth={1.75} aria-hidden="true" />
              )}
              <span>
                {canSaveNow && status.buffer.bufferedSeconds < settings.lookbackSeconds
                  ? `Save clip (${formatDuration(status.buffer.bufferedSeconds)})`
                  : `Save last ${formatDuration(settings.lookbackSeconds)}`}
              </span>
            </button>
          </div>
        </div>

        {/* Open Flat Replay Buffer Strip (zero boxes) */}
        <div className="mt-6 border-y border-rule py-5">
          <div className="mb-2.5 flex flex-wrap items-baseline justify-between gap-4">
            <div className="flex items-baseline gap-2.5">
              <span className="c-num text-3xl font-bold text-ink">
                {formatDuration(status.buffer.bufferedSeconds)}
              </span>
              <span className="c-num text-sm text-muted">
                / {formatDuration(status.buffer.targetSeconds)} max window
              </span>
              {canSaveNow && (
                <span className="text-xs font-medium text-live">Ready to save now</span>
              )}
            </div>

            <div className="flex flex-wrap items-center gap-4 text-xs text-muted">
              <span>
                RAM{" "}
                <strong className="c-num font-semibold text-ink">
                  {status.isRecording ? formatBytes(status.buffer.ramBytes) : `~${estRam} MB max`}
                </strong>
              </span>
              <span className="c-num text-ink-2">
                {resLabel}, {settings.fps} fps, {settings.bitrateMbps} Mbps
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
            <div className="c-meter-fill" style={{ transform: `scaleX(${fillFraction})` }} />
          </div>

          {/* Inline Lookback Selector + Quick Save */}
          <div className="mt-4 flex flex-wrap items-center justify-between gap-4">
            <div className="flex flex-wrap items-center gap-2" role="group" aria-label="Lookback presets">
              <span className="mr-1 text-xs text-muted">Max lookback:</span>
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

            {status.isRecording && status.buffer.bufferedSeconds >= 5 && (
              <div className="flex flex-wrap items-center gap-1.5">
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
                      {sec < 60 ? `${sec} s` : `${sec / 60} min`}
                    </button>
                  ) : null
                )}
              </div>
            )}
          </div>
        </div>
      </section>

      {/* Clean Flat Feature Index (hairline rows, zero cards/boxes) */}
      <section aria-label="Quick configuration" className="divide-y divide-rule">
        <button
          type="button"
          onClick={() => onNavigate("autoclip")}
          className="flex w-full cursor-pointer items-center justify-between gap-6 py-4 text-left transition-colors duration-100 hover:bg-paper-2/60"
        >
          <div>
            <h2 className="text-sm font-semibold text-ink">VALORANT Auto-Clip</h2>
            <p className="mt-0.5 text-xs text-muted">
              {settings.autoClipValorantKills
                ? settings.autoClipCombineReel
                  ? `Active: stitches all match kills into 1 highlight reel (${status.reelKills} kills so far)`
                  : `Active: saves each ${settings.autoClipMinKills}K+ engagement automatically`
                : "Off: enable to auto-clip kills via Vanguard-safe pixel scan"}
            </p>
          </div>
          <span className="inline-flex shrink-0 items-center gap-1 text-xs font-medium text-ink-2">
            <span>Configure</span>
            <ChevronRight className="h-4 w-4 text-muted" strokeWidth={1.75} aria-hidden="true" />
          </span>
        </button>

        <button
          type="button"
          onClick={() => onNavigate("overlay")}
          className="flex w-full cursor-pointer items-center justify-between gap-6 py-4 text-left transition-colors duration-100 hover:bg-paper-2/60"
        >
          <div>
            <h2 className="text-sm font-semibold text-ink">Input Overlay</h2>
            <p className="mt-0.5 text-xs text-muted">
              {settings.overlayEnabled
                ? `Active in recorded clips (${Math.round(settings.overlayScale * 100)}% scale, hidden on your screen)`
                : "Off: mix 10 keyboard themes & 10 mouse models baked into recorded MP4 clips"}
            </p>
          </div>
          <span className="inline-flex shrink-0 items-center gap-1 text-xs font-medium text-ink-2">
            <span>Customize</span>
            <ChevronRight className="h-4 w-4 text-muted" strokeWidth={1.75} aria-hidden="true" />
          </span>
        </button>

        <button
          type="button"
          onClick={() => onNavigate("media")}
          className="flex w-full cursor-pointer items-center justify-between gap-6 py-4 text-left transition-colors duration-100 hover:bg-paper-2/60"
        >
          <div>
            <h2 className="text-sm font-semibold text-ink">Video &amp; Audio Quality</h2>
            <p className="c-num mt-0.5 text-xs text-muted">
              {resLabel}, {settings.fps} fps, {settings.bitrateMbps} Mbps, capture engine: {settings.captureMethod}
            </p>
          </div>
          <span className="inline-flex shrink-0 items-center gap-1 text-xs font-medium text-ink-2">
            <span>Adjust</span>
            <ChevronRight className="h-4 w-4 text-muted" strokeWidth={1.75} aria-hidden="true" />
          </span>
        </button>

        <button
          type="button"
          onClick={() => onNavigate("games")}
          className="flex w-full cursor-pointer items-center justify-between gap-6 py-4 text-left transition-colors duration-100 hover:bg-paper-2/60"
        >
          <div>
            <h2 className="text-sm font-semibold text-ink">Save Hotkey &amp; Watched Games</h2>
            <p className="mt-0.5 text-xs text-muted">
              Keybind <span className="font-semibold text-accent">{settings.saveHotkey}</span>, watching{" "}
              {settings.watchedGames.filter((g) => g.enabled).length} games for auto-start
            </p>
          </div>
          <span className="inline-flex shrink-0 items-center gap-1 text-xs font-medium text-ink-2">
            <span>Edit</span>
            <ChevronRight className="h-4 w-4 text-muted" strokeWidth={1.75} aria-hidden="true" />
          </span>
        </button>
      </section>
    </div>
  );
};
