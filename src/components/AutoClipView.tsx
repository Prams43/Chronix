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
    <div className="mx-auto flex w-full max-w-[1160px] flex-1 flex-col gap-5 px-7 py-6">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl text-ink">VALORANT Auto-Clip</h1>
          <p className="mt-0.5 text-sm text-ink-2">
            Detects kill banners directly from screen pixels with zero memory hooks. Changes apply immediately.
          </p>
        </div>

        <div className="flex items-center gap-4">
          <span className="inline-flex items-center gap-1.5 text-xs text-muted">
            <ShieldCheck className="h-4 w-4 shrink-0 text-accent" strokeWidth={1.75} aria-hidden="true" />
            <span>Vanguard-safe pixel scan</span>
          </span>

          <label className="c-panel flex cursor-pointer items-center gap-3 px-4 py-2">
            <span className="text-sm font-medium text-ink">
              {enabled ? "Active" : "Off"}
            </span>
            <input
              type="checkbox"
              checked={enabled}
              onChange={() =>
                onUpdateSettings({
                  ...settings,
                  autoClipValorantKills: !enabled,
                })
              }
              className="c-switch"
              aria-label="Enable VALORANT Auto-Clip"
            />
          </label>
        </div>
      </div>

      {/* Main 12-Col Split */}
      <div className="grid grid-cols-12 gap-5">
        {/* Left 5 cols: Match Reel Status + Output Mode */}
        <div className="col-span-12 flex flex-col gap-5 lg:col-span-5">
          <section aria-label="Current match status" className="c-panel p-5">
            <span className="text-xs font-medium text-muted">Current match reel</span>

            {settings.autoClipCombineReel ? (
              <div className="mt-3">
                <div className="flex items-baseline justify-between gap-4">
                  <div className="flex items-baseline gap-2">
                    <span className="c-num text-4xl font-bold text-ink">{status.reelKills}</span>
                    <span className="text-sm text-muted">kills collected</span>
                  </div>
                  <span className="c-num text-base font-semibold text-accent">
                    {formatDuration(status.reelDurationSec)}
                  </span>
                </div>

                <p className="mt-3 text-xs text-muted">
                  All kills are stitched into one highlight MP4 automatically when the match ends.
                </p>

                {status.reelSegments > 0 && (
                  <button
                    type="button"
                    disabled={busySave}
                    onClick={onFinalizeReel}
                    className="c-btn mt-4 w-full"
                  >
                    <Film className="h-4 w-4 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                    <span>Save reel now ({status.reelKills}K)</span>
                  </button>
                )}
              </div>
            ) : (
              <dl className="mt-4 grid grid-cols-2 gap-4 border-t border-rule pt-4">
                <div>
                  <dt className="text-xs text-muted">Kills detected</dt>
                  <dd className="c-num mt-1 text-3xl font-bold text-ink">
                    {status.sessionKillsDetected}
                  </dd>
                </div>
                <div>
                  <dt className="text-xs text-muted">Clips saved</dt>
                  <dd className="c-num mt-1 text-3xl font-bold text-accent">
                    {status.sessionAutoClipsSaved}
                  </dd>
                </div>
              </dl>
            )}
          </section>

          <section aria-label="Output mode" className="c-panel p-5">
            <h2 className="text-sm font-semibold text-ink">Output mode</h2>
            <div
              role="radiogroup"
              aria-label="Auto-Clip output mode"
              className="mt-3 flex flex-col gap-2.5"
            >
              <label className="c-panel-inset flex cursor-pointer items-start justify-between gap-3 p-3.5">
                <div>
                  <span className="block text-sm font-medium text-ink">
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
                  className="mt-1 h-4 w-4 accent-[var(--color-crimson)]"
                />
              </label>

              <label className="c-panel-inset flex cursor-pointer items-start justify-between gap-3 p-3.5">
                <div>
                  <span className="block text-sm font-medium text-ink">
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
                  className="mt-1 h-4 w-4 accent-[var(--color-crimson)]"
                />
              </label>
            </div>
          </section>
        </div>

        {/* Right 7 cols: Rules & Timing */}
        <section
          aria-label="Detection rules and timing"
          className="c-panel col-span-12 flex flex-col divide-y divide-rule p-5 lg:col-span-7"
        >
          <div className="pb-5">
            <h2 className="text-sm font-semibold text-ink">Minimum kill threshold</h2>
            <p className="mt-0.5 text-xs text-muted">
              Choose how many kills in one engagement trigger a clip.
            </p>
            <div className="mt-3 flex flex-wrap gap-2">
              {MIN_KILL_OPTIONS.map((opt) => (
                <button
                  key={opt.kills}
                  type="button"
                  disabled={!enabled}
                  aria-pressed={settings.autoClipMinKills === opt.kills}
                  onClick={() =>
                    onUpdateSettings({ ...settings, autoClipMinKills: opt.kills })
                  }
                  className="c-chip"
                >
                  {opt.label}
                </button>
              ))}
            </div>
          </div>

          <div className="py-5">
            <div className="mb-2.5 flex items-baseline justify-between gap-4">
              <div>
                <label htmlFor="ac-pre" className="text-sm font-medium text-ink">
                  Before kill
                </label>
                <p className="text-xs text-muted">
                  Lead-in seconds kept before the kill lands.
                </p>
              </div>
              <span className="c-num text-sm font-semibold text-accent">
                {settings.autoClipPreSeconds} s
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
              className="c-slider"
            />
          </div>

          <div className="py-5">
            <div className="mb-2.5 flex items-baseline justify-between gap-4">
              <div>
                <label htmlFor="ac-post" className="text-sm font-medium text-ink">
                  After kill (multikill tail)
                </label>
                <p className="text-xs text-muted">
                  Trailing seconds kept so double and triple kills stay together.
                </p>
              </div>
              <span className="c-num text-sm font-semibold text-accent">
                {settings.autoClipPostSeconds} s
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
              className="c-slider"
            />
          </div>

          <label className="flex cursor-pointer items-center justify-between gap-6 py-4">
            <div>
              <span className="block text-sm font-medium text-ink">Silent mode</span>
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
              className="c-switch"
            />
          </label>

          <label className="flex cursor-pointer items-center justify-between gap-6 pt-4">
            <div>
              <span className="block text-sm font-medium text-ink">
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
              className="c-switch"
            />
          </label>
        </section>
      </div>
    </div>
  );
};
