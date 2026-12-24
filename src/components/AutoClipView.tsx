import React from "react";
import { Film, ShieldCheck } from "lucide-react";
import { AppSettings, RecorderStatus, formatDuration } from "../types";

interface Props {
  settings: AppSettings;
  status: RecorderStatus;
  busySave: boolean;
  onUpdateSettings: (updated: AppSettings) => Promise<void>;
  onFinalizeReel: () => void;
}

const MIN_KILL_OPTIONS = [
  { kills: 1, label: "1K+ Every kill" },
  { kills: 2, label: "2K+ Double" },
  { kills: 3, label: "3K+ Triple" },
  { kills: 4, label: "4K+ Quadra" },
];

export const AutoClipView: React.FC<Props> = ({
  settings,
  status,
  busySave,
  onUpdateSettings,
  onFinalizeReel,
}) => {
  const enabled = settings.autoClipValorantKills;

  return (
    <div className="mx-auto flex w-full max-w-[1200px] flex-1 flex-col gap-7 px-8 py-6">
      {/* Header Band */}
      <div className="flex flex-wrap items-end justify-between gap-6 border-b border-rule pb-5">
        <div>
          <h1 className="text-3xl text-ink">VALORANT Auto-Clip</h1>
          <p className="mt-2 max-w-[54ch] text-sm text-ink-2">
            Detects kill banners directly from screen pixels with zero memory hooks. Changes apply immediately.
          </p>
        </div>

        <div className="flex items-center gap-5">
          <span className="inline-flex items-center gap-1.5 text-xs text-muted">
            <ShieldCheck className="h-4 w-4 shrink-0 text-accent" strokeWidth={1.6} aria-hidden="true" />
            <span>Vanguard-safe pixel scan</span>
          </span>

          <label className="inline-flex cursor-pointer items-center gap-3 text-sm text-ink">
            <span>{enabled ? "Active" : "Off"}</span>
            <input
              type="checkbox"
              checked={enabled}
              onChange={() =>
                onUpdateSettings({
                  ...settings,
                  autoClipValorantKills: !enabled,
                })
              }
              className="v-switch"
              aria-label="Enable VALORANT Auto-Clip"
            />
          </label>
        </div>
      </div>

      {/* Main Split: Measured Match Telemetry on Left, Ruled Switch Ledger on Right */}
      <div className="grid grid-cols-12 gap-10">
        {/* Left 5 cols: Corner-Tick Live Reel Telemetry */}
        <section
          aria-label="Current match telemetry"
          className="col-span-12 flex flex-col gap-6 lg:col-span-5"
        >
          <div className={`v-ticks p-6 ${status.reelKills > 0 ? "v-ticks-active" : ""}`}>
            <span className="text-xs text-muted">Current match reel</span>

            {settings.autoClipCombineReel ? (
              <div className="mt-4">
                <div className="flex items-baseline justify-between gap-4">
                  <div className="flex items-baseline">
                    <span className="v-stat text-5xl text-ink">{status.reelKills}</span>
                    <span className="v-unit ml-2 text-sm">kills</span>
                  </div>
                  <span className="v-num text-base text-accent">
                    {formatDuration(status.reelDurationSec)}
                  </span>
                </div>

                <p className="mt-4 text-sm text-muted">
                  All kills are stitched into one highlight MP4 automatically when the match finishes.
                </p>

                {status.reelSegments > 0 && (
                  <button
                    type="button"
                    disabled={busySave}
                    onClick={onFinalizeReel}
                    className="v-btn mt-5 w-full"
                  >
                    <Film className="h-4 w-4 shrink-0" strokeWidth={1.6} aria-hidden="true" />
                    <span>Save reel now ({status.reelKills}K)</span>
                  </button>
                )}
              </div>
            ) : (
              <dl className="mt-5 grid grid-cols-2 gap-6 border-t border-rule pt-4">
                <div>
                  <dt className="text-xs text-muted">Kills detected</dt>
                  <dd className="v-stat mt-1 text-4xl text-ink">
                    {status.sessionKillsDetected}
                  </dd>
                </div>
                <div>
                  <dt className="text-xs text-muted">Clips saved</dt>
                  <dd className="v-stat mt-1 text-4xl text-accent">
                    {status.sessionAutoClipsSaved}
                  </dd>
                </div>
              </dl>
            )}
          </div>

          {/* Output Mode Ruled Radio Rows */}
          <div>
            <h2 className="text-base text-ink">Output mode</h2>
            <div
              role="radiogroup"
              aria-label="Auto-Clip output mode"
              className="mt-3 divide-y divide-rule border-y border-rule"
            >
              <label className="flex cursor-pointer items-start justify-between gap-4 py-4">
                <div>
                  <span className="block text-sm font-normal text-ink">
                    Single combined match reel
                  </span>
                  <span className="mt-0.5 block text-xs text-muted">
                    Stitches every kill in a match into one continuous highlight video.
                  </span>
                </div>
                <input
                  type="radio"
                  name="autoclip-mode"
                  disabled={!enabled}
                  checked={settings.autoClipCombineReel}
                  onChange={() =>
                    onUpdateSettings({ ...settings, autoClipCombineReel: true })
                  }
                  className="mt-1 h-4 w-4 accent-[var(--color-accent)]"
                />
              </label>

              <label className="flex cursor-pointer items-start justify-between gap-4 py-4">
                <div>
                  <span className="block text-sm font-normal text-ink">
                    Separate file per engagement
                  </span>
                  <span className="mt-0.5 block text-xs text-muted">
                    Exports each kill or multikill immediately as its own MP4 clip.
                  </span>
                </div>
                <input
                  type="radio"
                  name="autoclip-mode"
                  disabled={!enabled}
                  checked={!settings.autoClipCombineReel}
                  onChange={() =>
                    onUpdateSettings({ ...settings, autoClipCombineReel: false })
                  }
                  className="mt-1 h-4 w-4 accent-[var(--color-accent)]"
                />
              </label>
            </div>
          </div>
        </section>

        {/* Right 7 cols: Vantage Ruled Layer & Timing Controls */}
        <section
          aria-label="Detection rules and timing"
          className="col-span-12 flex flex-col divide-y divide-rule border-t border-rule lg:col-span-7"
        >
          {/* Minimum Kill Threshold Pills */}
          <div className="py-4">
            <h2 className="text-base text-ink">Minimum kill threshold</h2>
            <p className="mt-1 text-xs text-muted">
              Choose how many kills in one engagement trigger a clip.
            </p>
            <div className="mt-4 flex flex-wrap gap-2">
              {MIN_KILL_OPTIONS.map((opt) => (
                <button
                  key={opt.kills}
                  type="button"
                  disabled={!enabled}
                  aria-pressed={settings.autoClipMinKills === opt.kills}
                  onClick={() =>
                    onUpdateSettings({ ...settings, autoClipMinKills: opt.kills })
                  }
                  className="v-pill"
                >
                  {opt.label}
                </button>
              ))}
            </div>
          </div>

          {/* Pre-Kill Window */}
          <div className="py-4">
            <div className="mb-3 flex items-baseline justify-between gap-4">
              <div>
                <label htmlFor="ac-pre" className="text-sm font-normal text-ink">
                  Before kill
                </label>
                <p className="text-xs text-muted">
                  Lead-in seconds kept before the kill lands.
                </p>
              </div>
              <span className="v-num text-base text-accent">
                {settings.autoClipPreSeconds}
                <span className="v-unit">s</span>
              </span>
            </div>
            <input
              id="ac-pre"
              type="range"
              disabled={!enabled}
              min={2}
              max={20}
              step={1}
              value={settings.autoClipPreSeconds}
              onChange={(e) =>
                onUpdateSettings({
                  ...settings,
                  autoClipPreSeconds: Number(e.target.value),
                })
              }
              className="v-slider"
            />
          </div>

          {/* Post-Kill Window */}
          <div className="py-4">
            <div className="mb-3 flex items-baseline justify-between gap-4">
              <div>
                <label htmlFor="ac-post" className="text-sm font-normal text-ink">
                  After kill (multikill tail)
                </label>
                <p className="text-xs text-muted">
                  Trailing seconds kept so double and triple kills stay together.
                </p>
              </div>
              <span className="v-num text-base text-accent">
                {settings.autoClipPostSeconds}
                <span className="v-unit">s</span>
              </span>
            </div>
            <input
              id="ac-post"
              type="range"
              disabled={!enabled}
              min={2}
              max={10}
              step={1}
              value={settings.autoClipPostSeconds}
              onChange={(e) =>
                onUpdateSettings({
                  ...settings,
                  autoClipPostSeconds: Number(e.target.value),
                })
              }
              className="v-slider"
            />
          </div>

          {/* Ruled Switches */}
          <label className="flex cursor-pointer items-center justify-between gap-6 py-3.5">
            <div>
              <span className="block text-sm font-normal text-ink">Silent mode</span>
              <span className="text-xs text-muted">
                Disable notification chime when a kill is captured.
              </span>
            </div>
            <input
              type="checkbox"
              disabled={!enabled}
              checked={settings.autoClipSilent}
              onChange={(e) =>
                onUpdateSettings({ ...settings, autoClipSilent: e.target.checked })
              }
              className="v-switch"
            />
          </label>

          <label className="flex cursor-pointer items-center justify-between gap-6 py-3.5">
            <div>
              <span className="block text-sm font-normal text-ink">
                YouTube / VOD test mode
              </span>
              <span className="text-xs text-muted">
                Run killfeed detection outside VALORANT to test on recorded clips.
              </span>
            </div>
            <input
              type="checkbox"
              disabled={!enabled}
              checked={settings.autoClipAlwaysDetect}
              onChange={(e) =>
                onUpdateSettings({
                  ...settings,
                  autoClipAlwaysDetect: e.target.checked,
                })
              }
              className="v-switch"
            />
          </label>
        </section>
      </div>
    </div>
  );
};
