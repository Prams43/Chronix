import React, { useState } from "react";
import {
  Play,
  Square,
  Bookmark,
  Download,
  AlertTriangle,
  Loader2,
  X,
} from "lucide-react";
import {
  AppSettings,
  RecorderStatus,
  estimateRamMb,
  formatBytes,
  formatDuration,
} from "../types";
import type { AppSection } from "../App";
import { BufferFieldCanvas } from "./BufferFieldCanvas";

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

const GUIDE_STORAGE_KEY = "chronix_hide_quick_guide_v2";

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
    <div className="mx-auto flex w-full max-w-[1200px] flex-1 flex-col gap-6 px-8 py-6">
      {/* Optional Alerts */}
      {!status.ffmpegReady && (
        <div className="flex flex-wrap items-center justify-between gap-4 border-y border-rule py-3">
          <div className="flex items-center gap-3 text-sm text-ink-2">
            <AlertTriangle
              className="h-4 w-4 shrink-0 text-accent"
              strokeWidth={1.6}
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
            className="v-btn-line v-btn-sm"
          >
            {busyFfmpeg ? (
              <Loader2
                className="h-3.5 w-3.5 shrink-0 motion-safe:animate-spin"
                strokeWidth={1.6}
                aria-hidden="true"
              />
            ) : (
              <Download className="h-3.5 w-3.5 shrink-0" strokeWidth={1.6} aria-hidden="true" />
            )}
            <span>{busyFfmpeg ? "Downloading..." : "Install FFmpeg"}</span>
          </button>
        </div>
      )}

      {status.lastError && (
        <div
          role="alert"
          className="border-y border-danger-edge bg-danger-wash px-4 py-3 text-sm text-ink"
        >
          <span className="font-normal text-danger">Recorder error:</span>{" "}
          <span>{status.lastError}</span>
        </div>
      )}

      {/* Stage Hero: Headline + Primary Actions on Left, Live Point-Cloud Buffer Stage on Right */}
      <section
        aria-label="Instant replay stage"
        className="grid grid-cols-12 items-stretch gap-8"
      >
        <div className="col-span-12 flex flex-col justify-between gap-8 lg:col-span-6">
          <div>
            <h1 className="text-4xl text-ink">
              {status.isRecording
                ? "Buffer live in memory."
                : "Instant replay in RAM."}
            </h1>
            <p className="mt-4 max-w-[42ch] text-base text-ink-2">
              Zero disk wear until you press{" "}
              <kbd className="v-key">{settings.saveHotkey}</kbd> in any game.
              {status.activeGame ? ` Watching ${status.activeGame}.` : ""}
            </p>

            {/* Primary & Secondary Pill Controls */}
            <div className="mt-7 flex flex-wrap items-center gap-3">
              {status.isRecording ? (
                <button
                  type="button"
                  onClick={onToggleRecording}
                  disabled={!status.ffmpegReady}
                  className="v-btn-danger"
                >
                  <Square className="h-3.5 w-3.5 shrink-0 fill-current" aria-hidden="true" />
                  <span>Stop recording</span>
                </button>
              ) : (
                <button
                  type="button"
                  onClick={onToggleRecording}
                  disabled={!status.ffmpegReady}
                  className="v-btn"
                >
                  <Play className="h-3.5 w-3.5 shrink-0 fill-current" aria-hidden="true" />
                  <span>Start recording</span>
                </button>
              )}

              <button
                type="button"
                onClick={() => onSaveReplay()}
                disabled={!status.isRecording || busySave || status.buffer.bufferedSeconds < 2}
                className="v-btn-line"
              >
                {busySave ? (
                  <Loader2
                    className="h-4 w-4 shrink-0 motion-safe:animate-spin"
                    strokeWidth={1.6}
                    aria-hidden="true"
                  />
                ) : (
                  <Bookmark className="h-4 w-4 shrink-0" strokeWidth={1.6} aria-hidden="true" />
                )}
                <span>Save last {formatDuration(settings.lookbackSeconds)}</span>
              </button>
            </div>
          </div>

          {/* 4-Column Hairline Telemetry Row */}
          <dl className="grid grid-cols-2 gap-6 border-t border-rule pt-6 sm:grid-cols-4">
            <div>
              <dt className="text-xs text-muted">Buffered</dt>
              <dd className="v-num mt-1 text-lg text-ink">
                {formatDuration(status.buffer.bufferedSeconds)}
              </dd>
            </div>
            <div>
              <dt className="text-xs text-muted">Window</dt>
              <dd className="v-num mt-1 text-lg text-ink">
                {formatDuration(status.buffer.targetSeconds)}
              </dd>
            </div>
            <div>
              <dt className="text-xs text-muted">Memory</dt>
              <dd className="v-num mt-1 text-lg text-ink">
                {status.isRecording ? formatBytes(status.buffer.ramBytes) : `~${estRam}`}
                {!status.isRecording && <span className="v-unit">MB</span>}
              </dd>
            </div>
            <div>
              <dt className="text-xs text-muted">Save key</dt>
              <dd className="mt-1">
                <button
                  type="button"
                  onClick={() => onNavigate("games")}
                  className="v-num cursor-pointer text-lg text-accent transition-colors duration-100 hover:text-accent-hi"
                  title="Change save hotkey"
                >
                  {settings.saveHotkey}
                </button>
              </dd>
            </div>
          </dl>
        </div>

        {/* Right 6 cols: Vantage Corner-Tick Live Buffer Stage */}
        <div
          className={`v-ticks col-span-12 flex flex-col justify-between p-6 lg:col-span-6 ${
            status.isRecording ? "v-ticks-active" : ""
          }`}
        >
          <div className="flex items-baseline justify-between gap-4">
            <span className="text-xs text-muted">Circular memory field</span>
            <span className={`v-num text-xs ${status.isRecording ? "text-accent" : "text-muted"}`}>
              {status.isRecording
                ? `${Math.round(fillFraction * 100)}% filled`
                : "Standby"}
            </span>
          </div>

          {/* Live Point-Cloud Terrain Canvas */}
          <div className="my-2 h-36 w-full">
            <BufferFieldCanvas
              fillFraction={fillFraction}
              isRecording={status.isRecording}
            />
          </div>

          {/* Measured Timecode + Hairline Buffer Bar */}
          <div>
            <div className="mb-2.5 flex items-baseline justify-between gap-4">
              <div className="flex items-baseline gap-2">
                <span className="v-stat text-4xl text-ink">
                  {formatDuration(status.buffer.bufferedSeconds)}
                </span>
                <span className="v-num text-sm text-muted">
                  / {formatDuration(status.buffer.targetSeconds)}
                </span>
              </div>
              <span className="v-num text-xs text-muted">
                {settings.scaleHeight === 0 ? "Native" : `${settings.scaleHeight}p`}{" "}
                {settings.fps} fps, {settings.bitrateMbps} Mbps
              </span>
            </div>

            <div
              className="v-meter-track"
              role="progressbar"
              aria-label="Replay buffer fill in RAM"
              aria-valuenow={Math.round(fillFraction * 100)}
              aria-valuemin={0}
              aria-valuemax={100}
            >
              <div
                className="v-meter-fill"
                style={{ transform: `scaleX(${fillFraction})` }}
              />
            </div>

            {status.isRecording && status.buffer.bufferedSeconds >= 5 && (
              <div className="mt-4 flex flex-wrap items-center gap-2">
                <span className="text-xs text-muted">Quick save</span>
                {[30, 60, 120].map((sec) =>
                  sec < settings.lookbackSeconds ? (
                    <button
                      key={sec}
                      type="button"
                      disabled={busySave}
                      onClick={() => onSaveReplay(sec)}
                      className="v-pill"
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

      {/* Band 2: Inline Ruled Lookback Selector (no tile grid!) */}
      <section
        aria-label="Replay lookback duration"
        className="flex flex-wrap items-center justify-between gap-4 border-y border-rule py-4"
      >
        <div>
          <h2 className="text-lg text-ink">Lookback window</h2>
          <p className="mt-1 text-sm text-muted">
            Estimated peak RAM: <span className="v-num text-ink-2">~{estRam} MB</span>
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2" role="group" aria-label="Lookback presets">
          {LOOKBACK_PRESETS.map((preset) => {
            const active = settings.lookbackSeconds === preset.seconds;
            return (
              <button
                key={preset.seconds}
                type="button"
                aria-pressed={active}
                onClick={() => onQuickLookback(preset.seconds)}
                className="v-pill v-num"
              >
                {preset.label}
              </button>
            );
          })}
        </div>
      </section>

      {/* Band 3: Ruled Feature Ledger + Compact Quick Start */}
      <section
        aria-label="Workspace shortcuts and guide"
        className="grid grid-cols-12 gap-10"
      >
        <div className="col-span-12 lg:col-span-6">
          <h2 className="text-lg text-ink">Active systems</h2>
          <div className="mt-3 divide-y divide-rule border-t border-rule">
            <div className="flex items-center justify-between gap-4 py-2.5">
              <div>
                <p className="text-sm font-normal text-ink">VALORANT Auto-Clip</p>
                <p className="text-xs text-muted">
                  {settings.autoClipValorantKills
                    ? settings.autoClipCombineReel
                      ? `Combined match reel (${status.reelKills} kills)`
                      : `Separate clip per ${settings.autoClipMinKills}K+`
                    : "Paused"}
                </p>
              </div>
              <button
                type="button"
                onClick={() => onNavigate("autoclip")}
                className="v-btn-line v-btn-sm"
              >
                Configure
              </button>
            </div>

            <div className="flex items-center justify-between gap-4 py-2.5">
              <div>
                <p className="text-sm font-normal text-ink">Video &amp; Audio</p>
                <p className="v-num text-xs text-muted">
                  {settings.scaleHeight === 0 ? "Native" : `${settings.scaleHeight}p`},{" "}
                  {settings.fps} fps, {settings.bitrateMbps} Mbps
                </p>
              </div>
              <button
                type="button"
                onClick={() => onNavigate("media")}
                className="v-btn-line v-btn-sm"
              >
                Adjust
              </button>
            </div>

            <div className="flex items-center justify-between gap-4 py-2.5">
              <div>
                <p className="text-sm font-normal text-ink">Custom Keybind &amp; Games</p>
                <p className="text-xs text-muted">
                  Save hotkey {settings.saveHotkey}, works in Administrator games
                </p>
              </div>
              <button
                type="button"
                onClick={() => onNavigate("games")}
                className="v-btn-line v-btn-sm"
              >
                Edit keybind
              </button>
            </div>
          </div>
        </div>

        <div className="col-span-12 lg:col-span-6">
          {showGuide ? (
            <div>
              <div className="flex items-center justify-between gap-4">
                <h2 className="text-lg text-ink">Quick start</h2>
                <button
                  type="button"
                  onClick={dismissGuide}
                  aria-label="Dismiss quick start"
                  className="inline-flex cursor-pointer items-center gap-1 text-xs text-muted transition-colors duration-100 hover:text-ink"
                >
                  <span>Dismiss</span>
                  <X className="h-3.5 w-3.5 shrink-0" strokeWidth={1.6} aria-hidden="true" />
                </button>
              </div>

              <ol className="mt-3 divide-y divide-rule border-t border-rule text-sm">
                <li className="flex items-baseline gap-5 py-2.5">
                  <span className="v-num w-5 shrink-0 text-xs text-accent">01</span>
                  <span className="text-ink-2">
                    Click Start recording, or launch a watched game to activate automatically.
                  </span>
                </li>
                <li className="flex items-baseline gap-5 py-2.5">
                  <span className="v-num w-5 shrink-0 text-xs text-accent">02</span>
                  <span className="text-ink-2">
                    Switch to Gaming Mode in the top bar for 0 MB UI memory while playing.
                  </span>
                </li>
                <li className="flex items-baseline gap-5 py-2.5">
                  <span className="v-num w-5 shrink-0 text-xs text-accent">03</span>
                  <span className="text-ink-2">
                    Press {settings.saveHotkey} anytime to save the last{" "}
                    {formatDuration(settings.lookbackSeconds)} straight to Clips.
                  </span>
                </li>
              </ol>
            </div>
          ) : (
            <div className="flex items-center justify-between border-t border-rule pt-4">
              <span className="text-sm text-muted">Quick start hidden</span>
              <button
                type="button"
                onClick={() => setShowGuide(true)}
                className="v-btn-line v-btn-sm"
              >
                Show guide
              </button>
            </div>
          )}
        </div>
      </section>
    </div>
  );
};
