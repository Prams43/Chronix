import React, { useEffect, useState } from "react";
import { Save, Plus, Trash2, Minimize2 } from "lucide-react";
import { AppSettings } from "../types";

interface Props {
  settings: AppSettings;
  onSave: (updated: AppSettings) => Promise<void>;
  onHideToTray: () => void;
}

const HOTKEY_PRESETS = ["Alt+F8", "F8", "F9", "Alt+F10", "Ctrl+Shift+S"];

export const GameShortcutView: React.FC<Props> = ({
  settings,
  onSave,
  onHideToTray,
}) => {
  const [draft, setDraft] = useState<AppSettings>(settings);
  const [saving, setSaving] = useState(false);
  const [newGameName, setNewGameName] = useState("");
  const [newGameProc, setNewGameProc] = useState("");

  useEffect(() => {
    setDraft(settings);
  }, [settings]);

  const isDirty =
    draft.saveHotkey !== settings.saveHotkey ||
    draft.minimizeToTrayOnClose !== settings.minimizeToTrayOnClose ||
    draft.autoRecordGames !== settings.autoRecordGames ||
    JSON.stringify(draft.watchedGames) !== JSON.stringify(settings.watchedGames);

  const handleSubmit = async () => {
    setSaving(true);
    try {
      await onSave(draft);
    } finally {
      setSaving(false);
    }
  };

  const addWatchedGame = () => {
    const name = newGameName.trim();
    const proc = newGameProc.trim();
    if (!name || !proc) return;
    setDraft((prev) => ({
      ...prev,
      watchedGames: [
        ...prev.watchedGames,
        {
          name,
          processName: proc.endsWith(".exe") ? proc : `${proc}.exe`,
          enabled: true,
        },
      ],
    }));
    setNewGameName("");
    setNewGameProc("");
  };

  return (
    <div className="mx-auto flex w-full max-w-[1280px] flex-1 flex-col">
      {/* Flush Header Strip */}
      <div className="flex flex-wrap items-center justify-between gap-4 border-b border-hair-strong px-7 py-5">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-ink">Games &amp; Hotkeys</h1>
          <p className="mt-1 text-sm text-slate">
            Configure your save replay shortcut, zero-RAM tray mode, and automatic game detection.
          </p>
        </div>

        <div className="flex items-center gap-3">
          <span
            className={`text-xs font-medium ${
              isDirty ? "text-signal-hi" : "text-slate"
            }`}
          >
            {isDirty ? "Unsaved changes" : "All changes saved"}
          </span>
          <button
            type="button"
            onClick={handleSubmit}
            disabled={saving}
            className="deck-btn-primary"
          >
            <Save className="h-4 w-4 shrink-0" strokeWidth={1.75} aria-hidden="true" />
            <span>{saving ? "Saving…" : "Save Changes"}</span>
          </button>
        </div>
      </div>

      {/* Main 12-Col Full-Bleed Split */}
      <div className="grid flex-1 grid-cols-12">
        {/* Left 5 cols: Recessed Shortcut & Gaming Tray */}
        <div className="deck-well col-span-12 flex flex-col divide-y divide-hair border-b border-hair-strong lg:col-span-5 lg:border-b-0 lg:border-r lg:border-hair">
          <section aria-label="Save replay shortcut" className="flex flex-col gap-4 p-7">
            <div>
              <h2 className="text-sm font-semibold text-ink">Save Clip Hotkey</h2>
              <p className="mt-0.5 text-xs text-slate">
                Press anytime while in-game to save your replay buffer instantly.
              </p>
            </div>

            <div>
              <label htmlFor="gs-hotkey" className="mb-1.5 block text-xs font-medium text-slate">
                Global keyboard shortcut
              </label>
              <input
                id="gs-hotkey"
                type="text"
                value={draft.saveHotkey}
                onChange={(e) => setDraft({ ...draft, saveHotkey: e.target.value })}
                placeholder="Alt+F8"
                className="deck-field font-mono text-signal-hi"
              />
            </div>

            <div>
              <p className="mb-2 text-xs text-slate">Quick presets:</p>
              <div className="flex flex-wrap gap-2">
                {HOTKEY_PRESETS.map((hk) => (
                  <button
                    key={hk}
                    type="button"
                    aria-pressed={draft.saveHotkey === hk}
                    onClick={() => setDraft({ ...draft, saveHotkey: hk })}
                    className="deck-chip"
                  >
                    {hk}
                  </button>
                ))}
              </div>
            </div>
          </section>

          <section aria-label="Gaming Mode in System Tray" className="flex flex-col gap-5 p-7">
            <div className="flex flex-col gap-4">
              <div>
                <h2 className="text-sm font-semibold text-ink">Gaming Mode (System Tray)</h2>
                <p className="mt-1 text-xs text-slate">
                  Closing the window shuts down the WebView UI completely (0 MB UI RAM) while the native Rust recorder stays active in the background.
                </p>
              </div>

              <label className="flex cursor-pointer items-center justify-between gap-4 border-t border-hair pt-4">
                <div>
                  <p className="text-sm font-medium text-ink">
                    Minimize to System Tray on close
                  </p>
                  <p className="text-xs text-slate">
                    Keeps Chronix running quietly in the Windows taskbar tray.
                  </p>
                </div>
                <input
                  type="checkbox"
                  checked={draft.minimizeToTrayOnClose}
                  onChange={(e) =>
                    setDraft({ ...draft, minimizeToTrayOnClose: e.target.checked })
                  }
                  className="deck-switch"
                />
              </label>
            </div>

            <div>
              <button
                type="button"
                onClick={onHideToTray}
                className="deck-action deck-action-sm whitespace-nowrap"
              >
                <Minimize2
                  className="h-3.5 w-3.5 shrink-0 text-signal-hi"
                  strokeWidth={1.75}
                  aria-hidden="true"
                />
                <span>Enter Gaming Mode</span>
              </button>
            </div>
          </section>
        </div>

        {/* Right 7 cols: Natural top-down stack (zero awkward dead gap!) */}
        <section
          aria-label="Auto-start watched games"
          className="col-span-12 flex flex-col lg:col-span-7"
        >
          <div className="flex flex-wrap items-center justify-between gap-4 border-b border-hair px-7 py-5">
            <div>
              <h2 className="text-sm font-semibold text-ink">
                Auto-Start Recording on Game Launch
              </h2>
              <p className="mt-0.5 text-xs text-slate">
                Passively monitors Windows process names without injecting into games (Vanguard-safe).
              </p>
            </div>

            <label className="inline-flex cursor-pointer items-center gap-3 text-sm font-medium text-ink">
              <span>{draft.autoRecordGames ? "On" : "Off"}</span>
              <input
                type="checkbox"
                checked={draft.autoRecordGames}
                onChange={(e) =>
                  setDraft({ ...draft, autoRecordGames: e.target.checked })
                }
                className="deck-switch"
                aria-label="Enable auto-start recording when games launch"
              />
            </label>
          </div>

          <div className="divide-y divide-hair border-b border-hair">
            {draft.watchedGames.map((game, idx) => (
              <div
                key={`${game.processName}-${idx}`}
                className="flex items-center justify-between gap-4 px-7 py-3.5"
              >
                <label className="flex min-w-0 cursor-pointer items-center gap-3.5">
                  <input
                    type="checkbox"
                    checked={game.enabled}
                    onChange={(e) => {
                      const next = [...draft.watchedGames];
                      next[idx] = { ...game, enabled: e.target.checked };
                      setDraft({ ...draft, watchedGames: next });
                    }}
                    className="deck-switch"
                    aria-label={`Watch ${game.name}`}
                  />
                  <span className="text-sm font-medium text-ink">{game.name}</span>
                  <span className="truncate font-mono text-xs text-slate">
                    {game.processName}
                  </span>
                </label>

                <button
                  type="button"
                  aria-label={`Remove ${game.name}`}
                  onClick={() =>
                    setDraft({
                      ...draft,
                      watchedGames: draft.watchedGames.filter((_, i) => i !== idx),
                    })
                  }
                  className="deck-action deck-action-danger deck-action-sm px-2"
                >
                  <Trash2 className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                </button>
              </div>
            ))}
          </div>

          {/* Add Game Strip stacked cleanly directly below the list */}
          <div className="deck-well border-b border-hair p-7">
            <p className="mb-3 text-xs font-medium text-ink">Add another game</p>
            <div className="grid grid-cols-1 items-end gap-3 sm:grid-cols-12">
              <div className="sm:col-span-5">
                <label htmlFor="gs-new-name" className="mb-1.5 block text-xs text-slate">
                  Game name
                </label>
                <input
                  id="gs-new-name"
                  type="text"
                  value={newGameName}
                  onChange={(e) => setNewGameName(e.target.value)}
                  placeholder="Dota 2"
                  className="deck-field"
                />
              </div>
              <div className="sm:col-span-5">
                <label htmlFor="gs-new-proc" className="mb-1.5 block text-xs text-slate">
                  Process name (.exe)
                </label>
                <input
                  id="gs-new-proc"
                  type="text"
                  value={newGameProc}
                  onChange={(e) => setNewGameProc(e.target.value)}
                  placeholder="dota2.exe"
                  className="deck-field font-mono text-xs"
                />
              </div>
              <div className="sm:col-span-2">
                <button
                  type="button"
                  onClick={addWatchedGame}
                  className="deck-action h-9 w-full px-3 text-xs"
                >
                  <Plus className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                  <span>Add</span>
                </button>
              </div>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
};
