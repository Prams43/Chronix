import React from "react";
import { Film, ShieldCheck, Check } from "lucide-react";
import { AppSettings, RecorderStatus, formatDuration } from "../types";

interface Props {
  settings: AppSettings;
  status: RecorderStatus;
  busySave: boolean;
  onUpdateSettings: (updated: AppSettings) => Promise<void>;
  onFinalizeReel: () => void;
}

const MIN_KILL_OPTIONS = [
  { kills: 1, label: "Every Kill (1K+)", desc: "Best for Deathmatch" },
  { kills: 2, label: "Double Kill (2K+)", desc: "At least 2 kills" },
  { kills: 3, label: "Triple Kill (3K+)", desc: "Clutches & multikills" },
  { kills: 4, label: "Quadra / Ace (4K+)", desc: "Rare highlights only" },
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
    <div className="mx-auto flex w-full max-w-[1280px] flex-1 flex-col">
      {/* Flush Header Strip */}
      <div className="flex flex-wrap items-center justify-between gap-4 border-b border-hair-strong px-7 py-5">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-ink">
            VALORANT Auto-Clip
          </h1>
          <p className="mt-1 text-sm text-slate">
            Automatically capture kill highlights without pressing any hotkey. Changes apply immediately.
          </p>
        </div>

        <div className="flex items-center gap-4">
          <span className="inline-flex items-center gap-1.5 text-xs text-slate">
            <ShieldCheck
              className="h-4 w-4 shrink-0 text-signal-hi"
              strokeWidth={1.75}
              aria-hidden="true"
            />
            <span>Vanguard-Safe (pixel-only detection)</span>
          </span>

          <label className="inline-flex cursor-pointer items-center gap-3 border-l border-hair pl-4 text-sm font-medium text-ink">
            <span>{enabled ? "On" : "Off"}</span>
            <input
              type="checkbox"
              checked={enabled}
              onChange={() =>
                onUpdateSettings({
                  ...settings,
                  autoClipValorantKills: !enabled,
                })
              }
              className="deck-switch"
              aria-label="Enable VALORANT Auto-Clip"
            />
          </label>
        </div>
      </div>

      {/* Main 12-Col Full-Bleed Architectural Split */}
      <div className="grid flex-1 grid-cols-12">
        {/* Left 5 cols: Live Match Reel Monitor + Output Mode */}
        <div className="deck-well col-span-12 flex flex-col border-b border-hair-strong lg:col-span-5 lg:border-b-0 lg:border-r lg:border-hair">
          {/* Live Match Reel Counter */}
          <section aria-label="Current match status" className="border-b border-hair p-7">
            <h2 className="text-sm font-semibold text-ink">Current Match Monitor</h2>

            {settings.autoClipCombineReel ? (
              <div className="mt-4">
                <div className="flex items-baseline gap-3">
                  <span className="font-display text-4xl font-bold tabular-nums text-ink">
                    {status.reelKills}
                  </span>
                  <span className="text-sm text-slate">kills collected</span>
                  <span className="ml-auto font-mono text-sm tabular-nums text-signal-hi">
                    {formatDuration(status.reelDurationSec)}
                  </span>
                </div>
                <p className="mt-2 text-xs text-slate">
                  All kills are automatically stitched into one highlight reel as soon as the match ends.
                </p>

                {status.reelSegments > 0 && (
                  <button
                    type="button"
                    disabled={busySave}
                    onClick={onFinalizeReel}
                    className="deck-btn-primary mt-4 w-full whitespace-nowrap"
                  >
                    <Film className="h-4 w-4 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                    <span>Save Reel ({status.reelKills}K)</span>
                  </button>
                )}
              </div>
            ) : (
              <div className="mt-4 grid grid-cols-2 divide-x divide-hair border border-hair bg-paper">
                <div className="p-4">
                  <p className="text-xs text-slate">Kills detected</p>
                  <p className="mt-1 font-display text-2xl font-bold tabular-nums text-ink">
                    {status.sessionKillsDetected}
                  </p>
                </div>
                <div className="p-4">
                  <p className="text-xs text-slate">Clips saved</p>
                  <p className="mt-1 font-display text-2xl font-bold tabular-nums text-signal-hi">
                    {status.sessionAutoClipsSaved}
                  </p>
                </div>
              </div>
            )}
          </section>

          {/* Output Format Choice */}
          <section aria-label="Highlight output format" className="flex flex-col">
            <div className="border-b border-hair px-7 py-4">
              <h2 className="text-sm font-semibold text-ink">Output Format</h2>
              <p className="mt-0.5 text-xs text-slate">
                Combine an entire match into one video or save each kill separately.
              </p>
            </div>

            <div
              role="radiogroup"
              aria-label="Auto-Clip output format"
              className="flex flex-col gap-3 p-6"
            >
              <label className="deck-radio-cell">
                <input
                  type="radio"
                  name="autoclip-mode"
                  disabled={!enabled}
                  checked={settings.autoClipCombineReel}
                  onChange={() =>
                    onUpdateSettings({ ...settings, autoClipCombineReel: true })
                  }
                  className="sr-only"
                />
                <div className="flex items-center justify-between gap-2">
                  <span className="font-display text-sm font-semibold text-ink">
                    1 Combined Reel per Match
                  </span>
                  {settings.autoClipCombineReel && (
                    <Check
                      className="h-4 w-4 shrink-0 text-signal-hi"
                      strokeWidth={2.2}
                      aria-hidden="true"
                    />
                  )}
                </div>
                <span className="text-xs text-slate">
                  Every kill in a match is stitched into a single highlight MP4 when the game ends. Ideal for Deathmatch and Competitive.
                </span>
              </label>

              <label className="deck-radio-cell">
                <input
                  type="radio"
                  name="autoclip-mode"
                  disabled={!enabled}
                  checked={!settings.autoClipCombineReel}
                  onChange={() =>
                    onUpdateSettings({ ...settings, autoClipCombineReel: false })
                  }
                  className="sr-only"
                />
                <div className="flex items-center justify-between gap-2">
                  <span className="font-display text-sm font-semibold text-ink">
                    Separate File per Kill
                  </span>
                  {!settings.autoClipCombineReel && (
                    <Check
                      className="h-4 w-4 shrink-0 text-signal-hi"
                      strokeWidth={2.2}
                      aria-hidden="true"
                    />
                  )}
                </div>
                <span className="text-xs text-slate">
                  Each kill or multikill engagement is saved immediately as its own MP4 clip.
                </span>
              </label>
            </div>
          </section>
        </div>

        {/* Right 7 cols: Natural top-down stack (zero dead vertical gap!) */}
        <div className="col-span-12 flex flex-col lg:col-span-7">
          {/* Threshold Keys */}
          <section aria-label="Minimum kill threshold" className="border-b border-hair">
            <div className="border-b border-hair px-7 py-4">
              <h2 className="text-sm font-semibold text-ink">Minimum Kill Threshold</h2>
              <p className="mt-0.5 text-xs text-slate">
                Choose how many kills in one engagement trigger an auto-clip.
              </p>
            </div>

            <div className="grid grid-cols-2 gap-2.5 p-6 sm:grid-cols-4">
              {MIN_KILL_OPTIONS.map((opt) => {
                const active = settings.autoClipMinKills === opt.kills;
                return (
                  <button
                    key={opt.kills}
                    type="button"
                    disabled={!enabled}
                    aria-pressed={active}
                    onClick={() =>
                      onUpdateSettings({ ...settings, autoClipMinKills: opt.kills })
                    }
                    className="deck-key px-3.5 py-3.5"
                  >
                    <div className="flex w-full items-center justify-between gap-1.5">
                      <span className="font-display text-sm font-semibold">{opt.label}</span>
                      {active && (
                        <Check
                          className="h-3.5 w-3.5 shrink-0 text-signal-hi"
                          strokeWidth={2.2}
                          aria-hidden="true"
                        />
                      )}
                    </div>
                    <span className="mt-0.5 text-xs text-slate">{opt.desc}</span>
                  </button>
                );
              })}
            </div>
          </section>

          {/* Timing Faders */}
          <section aria-label="Clip timing window" className="border-b border-hair p-7">
            <h2 className="text-sm font-semibold text-ink">Clip Timing Window</h2>

            <div className="mt-5 grid grid-cols-1 gap-6 sm:grid-cols-2">
              <div>
                <div className="mb-2 flex items-baseline justify-between text-xs">
                  <label htmlFor="ac-pre" className="font-medium text-ink">
                    Before kill
                  </label>
                  <span className="font-medium tabular-nums text-signal-hi">
                    {settings.autoClipPreSeconds} sec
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
                  className="deck-fader"
                />
                <p className="mt-1.5 text-xs text-slate">
                  Seconds of gameplay kept before the kill shot lands.
                </p>
              </div>

              <div>
                <div className="mb-2 flex items-baseline justify-between text-xs">
                  <label htmlFor="ac-post" className="font-medium text-ink">
                    After kill (multikill window)
                  </label>
                  <span className="font-medium tabular-nums text-signal-hi">
                    {settings.autoClipPostSeconds} sec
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
                  className="deck-fader"
                />
                <p className="mt-1.5 text-xs text-slate">
                  Trailing seconds kept so double or triple kills stay in one clip.
                </p>
              </div>
            </div>
          </section>

          {/* Quiet & Test Switches — stacked cleanly directly below Timing */}
          <section aria-label="Additional Auto-Clip options" className="divide-y divide-hair border-b border-hair">
            <label className="flex cursor-pointer items-center justify-between gap-4 px-7 py-4">
              <div>
                <p className="text-sm font-medium text-ink">Silent mode</p>
                <p className="text-xs text-slate">Disable notification chime when a kill is clipped.</p>
              </div>
              <input
                type="checkbox"
                disabled={!enabled}
                checked={settings.autoClipSilent}
                onChange={(e) =>
                  onUpdateSettings({ ...settings, autoClipSilent: e.target.checked })
                }
                className="deck-switch"
              />
            </label>

            <label className="flex cursor-pointer items-center justify-between gap-4 px-7 py-4">
              <div>
                <p className="text-sm font-medium text-ink">YouTube / VOD test mode</p>
                <p className="text-xs text-slate">
                  Run killfeed detection outside VALORANT to test on recorded gameplay or YouTube.
                </p>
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
                className="deck-switch"
              />
            </label>
          </section>
        </div>
      </div>
    </div>
  );
};
