import React, { useState } from "react";
import {
  Play,
  Square,
  Bookmark,
  Gamepad2,
  Download,
  AlertTriangle,
  Loader2,
  X,
  ArrowUpRight,
  Check,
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
  { label: "30 sec", hint: "Lightest", seconds: 30 },
  { label: "1 min", hint: "Light", seconds: 60 },
  { label: "2 min", hint: "Balanced", seconds: 120 },
  { label: "3 min", hint: "Recommended", seconds: 180 },
  { label: "5 min", hint: "Extended", seconds: 300 },
];

const GUIDE_STORAGE_KEY = "chronix_hide_quick_guide_v1";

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
  const [showGuide, setShowGuide] = useState<boolean>(() => {
    try {
      return localStorage.getItem(GUIDE_STORAGE_KEY) !== "1";
    } catch {
      return true;
    }
  });

  const dismissGuide = () => {
    setShowGuide(false);
    try {
      localStorage.setItem(GUIDE_STORAGE_KEY, "1");
    } catch {
      // Ignore storage errors
    }
  };

  const fillFraction =
    status.buffer.targetSeconds > 0
      ? Math.min(1, status.buffer.bufferedSeconds / status.buffer.targetSeconds)
      : 0;
  const estRam = estimateRamMb(settings.bitrateMbps, settings.lookbackSeconds);

  return (
    <div className="mx-auto flex w-full max-w-[1280px] flex-1 flex-col">
      {/* Optional FFmpeg alert */}
      {!status.ffmpegReady && (
        <div className="flex flex-wrap items-center justify-between gap-4 border-b border-signal-edge bg-signal-wash px-8 py-3">
          <div className="flex items-center gap-3 text-xs">
            <AlertTriangle
              className="h-4 w-4 shrink-0 text-signal-hi"
              strokeWidth={1.75}
              aria-hidden="true"
            />
            <span className="text-ink">
              Optional FFmpeg is not installed yet (needed for Discord compression and 9:16 exports).
            </span>
          </div>
          <button
            type="button"
            onClick={onInstallFfmpeg}
            disabled={busyFfmpeg}
            className="deck-action deck-action-sm whitespace-nowrap"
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
            <span>{busyFfmpeg ? "Downloading…" : "Install FFmpeg"}</span>
          </button>
        </div>
      )}

      {status.lastError && (
        <div
          role="alert"
          className="border-b border-danger-edge bg-danger-wash px-8 py-3 text-xs text-ink"
        >
          <span className="font-semibold text-danger">Recorder error:</span>{" "}
          <span>{status.lastError}</span>
        </div>
      )}

      {/* Primary Split Broadcast Deck */}
      <section
        aria-label="Instant replay deck"
        className="grid grid-cols-12 border-b border-hair-strong"
      >
        {/* Left 7 cols: Live Timecode & Tape Buffer Monitor */}
        <div className="col-span-12 flex flex-col justify-between gap-6 p-7 lg:col-span-7 lg:border-r lg:border-hair">
          <div>
            <div className="flex flex-wrap items-center gap-3">
              <h1 className="text-2xl font-bold tracking-tight text-ink">
                Instant Replay
              </h1>
              <span
                role="status"
                className={`rounded-sm border px-2 py-0.5 text-xs font-medium ${
                  status.isRecording
                    ? "border-live-edge bg-live-wash text-live"
                    : "border-hair-strong bg-well text-slate"
                }`}
              >
                {status.isRecording ? "Recording" : "Standby"}
              </span>
              {status.activeGame && (
                <span className="inline-flex items-center gap-1.5 rounded-sm border border-signal-edge bg-signal-wash px-2 py-0.5 text-xs font-medium text-signal-hi">
                  <Gamepad2
                    className="h-3.5 w-3.5 shrink-0"
                    strokeWidth={1.75}
                    aria-hidden="true"
                  />
                  <span>{status.activeGame}</span>
                </span>
              )}
            </div>
            <p className="mt-1.5 text-sm text-slate">
              Records continuously in RAM with zero SSD wear. Press{" "}
              <kbd className="deck-keycap">{settings.saveHotkey}</kbd> anytime to save a clip.
            </p>
          </div>

          {/* Giant Timecode + Milled Tape Buffer Track */}
          <div>
            <div className="mb-3 flex flex-wrap items-baseline justify-between gap-4">
              <div className="flex items-baseline gap-3">
                <span className="font-display text-5xl font-bold leading-none tracking-tight tabular-nums text-ink">
                  {formatDuration(status.buffer.bufferedSeconds)}
                </span>
                <span className="text-base tabular-nums text-slate">
                  / {formatDuration(status.buffer.targetSeconds)}
                </span>
              </div>

              <div className="flex items-baseline gap-4 text-xs text-slate">
                <span>
                  RAM used{" "}
                  <strong className="font-medium tabular-nums text-ink">
                    {formatBytes(status.buffer.ramBytes)}
                  </strong>
                </span>
                <span>
                  Est. max{" "}
                  <strong className="font-medium tabular-nums text-signal-hi">
                    ~{estRam} MB
                  </strong>
                </span>
              </div>
            </div>

            <div
              className="deck-tape-track"
              role="progressbar"
              aria-label="Replay buffer fill in RAM"
              aria-valuenow={Math.round(fillFraction * 100)}
              aria-valuemin={0}
              aria-valuemax={100}
            >
              <div
                className="deck-tape-fill"
                style={{ transform: `scaleX(${fillFraction})` }}
              />
              <div className="deck-tape-cut" aria-hidden="true" />
            </div>

            <div className="mt-1.5 flex justify-between text-xs tabular-nums text-muted">
              <span>0:00</span>
              <span>{formatDuration(Math.round(status.buffer.targetSeconds * 0.25))}</span>
              <span>{formatDuration(Math.round(status.buffer.targetSeconds * 0.5))}</span>
              <span>{formatDuration(Math.round(status.buffer.targetSeconds * 0.75))}</span>
              <span>{formatDuration(status.buffer.targetSeconds)}</span>
            </div>

            {status.isRecording && status.buffer.bufferedSeconds >= 5 && (
              <div className="mt-4 flex flex-wrap items-center gap-2 border-t border-hair pt-3">
                <span className="text-xs text-slate">Quick save:</span>
                {[30, 60, 120].map((sec) =>
                  sec < settings.lookbackSeconds ? (
                    <button
                      key={sec}
                      type="button"
                      disabled={busySave}
                      onClick={() => onSaveReplay(sec)}
                      className="deck-action deck-action-sm"
                    >
                      {sec < 60 ? `Last ${sec} sec` : `Last ${sec / 60} min`}
                    </button>
                  ) : null
                )}
              </div>
            )}
          </div>
        </div>

        {/* Right 5 cols: Recessed Transport Control Bay */}
        <div className="deck-well col-span-12 flex flex-col justify-between gap-5 p-7 lg:col-span-5">
          <div>
            <h2 className="text-sm font-semibold text-ink">Recorder Controls</h2>
            <p className="mt-1 text-xs text-slate">
              {status.isRecording
                ? `Active in RAM. Press ${settings.saveHotkey} in-game or click Save below.`
                : settings.autoRecordGames
                ? "Starts automatically when a watched game opens, or start manually now."
                : "Start recording before launching your game."}
            </p>
          </div>

          <div className="flex flex-col gap-2.5">
            {status.isRecording ? (
              <button
                type="button"
                onClick={onToggleRecording}
                disabled={!status.ffmpegReady}
                className="deck-action deck-action-danger w-full"
              >
                <Square className="h-3.5 w-3.5 shrink-0 fill-current" aria-hidden="true" />
                <span>Stop Recording</span>
              </button>
            ) : (
              <button
                type="button"
                onClick={onToggleRecording}
                disabled={!status.ffmpegReady}
                className="deck-btn-primary w-full"
              >
                <Play className="h-3.5 w-3.5 shrink-0 fill-current" aria-hidden="true" />
                <span>Start Recording</span>
              </button>
            )}

            <button
              type="button"
              onClick={() => onSaveReplay()}
              disabled={!status.isRecording || busySave || status.buffer.bufferedSeconds < 2}
              className="deck-action w-full"
            >
              {busySave ? (
                <Loader2
                  className="h-4 w-4 shrink-0 motion-safe:animate-spin"
                  strokeWidth={1.75}
                  aria-hidden="true"
                />
              ) : (
                <Bookmark
                  className="h-4 w-4 shrink-0 text-signal-hi"
                  strokeWidth={1.75}
                  aria-hidden="true"
                />
              )}
              <span>Save Last {formatDuration(settings.lookbackSeconds)}</span>
            </button>

            {!status.isRecording && (
              <p className="text-xs text-slate">
                Save becomes available once the recorder has been active for at least 2 seconds.
              </p>
            )}
          </div>

          <div className="flex items-center justify-between border-t border-hair pt-3 text-xs text-slate">
            <span>Active hotkey</span>
            <kbd className="deck-keycap">{settings.saveHotkey}</kbd>
          </div>
        </div>
      </section>

      {/* Band 2: Tactile Hardware Lookback Duration Strip */}
      <section aria-label="Replay lookback duration" className="border-b border-hair-strong">
        <div className="flex flex-wrap items-baseline justify-between gap-2 border-b border-hair px-7 py-3.5">
          <div>
            <h2 className="text-sm font-semibold text-ink">
              How far back should Chronix record?
            </h2>
            <p className="text-xs text-slate">
              Longer lookback durations use slightly more system RAM.
            </p>
          </div>
          <span className="text-xs font-medium tabular-nums text-signal-hi">
            Selected: {formatDuration(settings.lookbackSeconds)}
          </span>
        </div>

        <div className="grid grid-cols-5 gap-2.5 px-7 py-4">
          {LOOKBACK_PRESETS.map((preset) => {
            const active = settings.lookbackSeconds === preset.seconds;
            const mb = estimateRamMb(settings.bitrateMbps, preset.seconds);
            return (
              <button
                key={preset.seconds}
                type="button"
                aria-pressed={active}
                onClick={() => onQuickLookback(preset.seconds)}
                className="deck-key px-4 py-3.5"
              >
                <div className="flex w-full items-center justify-between gap-2">
                  <span className="font-display text-base font-semibold tabular-nums">
                    {preset.label}
                  </span>
                  {active && (
                    <Check
                      className="h-4 w-4 shrink-0 text-signal-hi"
                      strokeWidth={2.2}
                      aria-hidden="true"
                    />
                  )}
                </div>
                <span className="mt-0.5 text-xs tabular-nums text-slate">
                  {preset.hint}, ~{mb} MB
                </span>
              </button>
            );
          })}
        </div>
      </section>

      {/* Bottom Architectural Split: Quick Guide + Feature Links */}
      <section
        aria-label="Quick guide and shortcuts"
        className="grid flex-1 grid-cols-12"
      >
        <div className="col-span-12 p-7 lg:col-span-7 lg:border-r lg:border-hair">
          {showGuide ? (
            <div>
              <div className="flex items-center justify-between gap-4">
                <h2 className="text-sm font-semibold text-ink">
                  Get started with Chronix in 3 steps
                </h2>
                <button
                  type="button"
                  onClick={dismissGuide}
                  aria-label="Dismiss quick guide"
                  className="inline-flex cursor-pointer items-center gap-1 whitespace-nowrap text-xs text-slate transition-colors duration-100 hover:text-ink"
                >
                  <span>Dismiss</span>
                  <X className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                </button>
              </div>

              <ol className="mt-4 divide-y divide-hair border-t border-hair text-xs">
                <li className="flex items-baseline gap-4 py-2.5">
                  <span className="w-5 shrink-0 font-mono text-signal-hi">01</span>
                  <span className="text-slate">
                    <strong className="font-medium text-ink">Click Start Recording</strong> or launch VALORANT to activate automatically.
                  </span>
                </li>
                <li className="flex items-baseline gap-4 py-2.5">
                  <span className="w-5 shrink-0 font-mono text-signal-hi">02</span>
                  <span className="text-slate">
                    <strong className="font-medium text-ink">Switch to Gaming Mode</strong> in the top bar for 0 MB UI RAM while playing.
                  </span>
                </li>
                <li className="flex items-baseline gap-4 py-2.5">
                  <span className="w-5 shrink-0 font-mono text-signal-hi">03</span>
                  <span className="text-slate">
                    <strong className="font-medium text-ink">Press {settings.saveHotkey}</strong> anytime to save the last {formatDuration(settings.lookbackSeconds)} straight to Clips.
                  </span>
                </li>
              </ol>
            </div>
          ) : (
            <div className="flex items-center justify-between gap-4">
              <div>
                <h2 className="text-sm font-semibold text-ink">Quick guide hidden</h2>
                <p className="mt-0.5 text-xs text-slate">
                  Need a quick reminder on how instant replay works?
                </p>
              </div>
              <button
                type="button"
                onClick={() => setShowGuide(true)}
                className="deck-action deck-action-sm"
              >
                Show guide
              </button>
            </div>
          )}
        </div>

        {/* Right 5 cols: Hairline Section Jump Ledger */}
        <div className="deck-well col-span-12 flex flex-col divide-y divide-hair lg:col-span-5">
          <div className="flex flex-1 items-center justify-between gap-4 px-7 py-4">
            <div className="min-w-0">
              <p className="font-display text-sm font-semibold text-ink">
                VALORANT Auto-Clip
              </p>
              <p className="mt-0.5 text-xs text-slate">
                {settings.autoClipValorantKills
                  ? settings.autoClipCombineReel
                    ? `On: 1 combined highlight reel per match (${status.reelKills} kills)`
                    : `On: separate clip per ${settings.autoClipMinKills}K+`
                  : "Off, configure automatic kill clipping"}
              </p>
            </div>
            <button
              type="button"
              onClick={() => onNavigate("autoclip")}
              className="deck-action deck-action-sm shrink-0 whitespace-nowrap"
            >
              <span>Configure</span>
              <ArrowUpRight
                className="h-3.5 w-3.5 shrink-0 text-signal-hi"
                strokeWidth={1.75}
                aria-hidden="true"
              />
            </button>
          </div>

          <div className="flex flex-1 items-center justify-between gap-4 px-7 py-4">
            <div className="min-w-0">
              <p className="font-display text-sm font-semibold text-ink">
                Video &amp; Audio
              </p>
              <p className="mt-0.5 text-xs tabular-nums text-slate">
                {settings.scaleHeight === 0 ? "Native" : `${settings.scaleHeight}p`} /{" "}
                {settings.fps} FPS / {settings.bitrateMbps} Mbps, Game Audio{" "}
                {settings.captureSystemAudio ? "On" : "Off"}
              </p>
            </div>
            <button
              type="button"
              onClick={() => onNavigate("media")}
              className="deck-action deck-action-sm shrink-0 whitespace-nowrap"
            >
              <span>Adjust</span>
              <ArrowUpRight
                className="h-3.5 w-3.5 shrink-0 text-signal-hi"
                strokeWidth={1.75}
                aria-hidden="true"
              />
            </button>
          </div>
        </div>
      </section>
    </div>
  );
};
