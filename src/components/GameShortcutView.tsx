import React, { useEffect, useState } from "react";
import { Plus, Trash2, Minimize2, Keyboard, X } from "lucide-react";
import { AppSettings } from "../types";

interface Props {
  settings: AppSettings;
  onSave: (updated: AppSettings) => Promise<void>;
  onPauseHotkeyCapture: (paused: boolean) => Promise<void>;
  onHideToTray: () => void;
}

const HOTKEY_PRESETS = ["Alt+F8", "F10", "Alt+X", "Ctrl+Shift+S", "Mouse4", "Mouse5"];

const MODIFIER_CODES = new Set([
  "ControlLeft",
  "ControlRight",
  "AltLeft",
  "AltRight",
  "ShiftLeft",
  "ShiftRight",
  "MetaLeft",
  "MetaRight",
]);

function codeToRustToken(code: string): string | null {
  if (code.startsWith("Key") && code.length === 4) {
    return code.slice(3).toUpperCase();
  }
  if (code.startsWith("Digit") && code.length === 6) {
    return code.slice(5);
  }
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) {
    return code;
  }
  if (/^Numpad[0-9]$/.test(code)) {
    return code;
  }

  const map: Record<string, string> = {
    Insert: "Insert",
    Delete: "Delete",
    Home: "Home",
    End: "End",
    PageUp: "PageUp",
    PageDown: "PageDown",
    Tab: "Tab",
    Space: "Space",
    Backspace: "Backspace",
    Enter: "Enter",
    Pause: "Pause",
    ScrollLock: "ScrollLock",
    PrintScreen: "PrintScreen",
    CapsLock: "CapsLock",
    ArrowUp: "Up",
    ArrowDown: "Down",
    ArrowLeft: "Left",
    ArrowRight: "Right",
    NumpadMultiply: "Numpad*",
    NumpadAdd: "Numpad+",
    NumpadSubtract: "Numpad-",
    NumpadDecimal: "Numpad.",
    NumpadDivide: "Numpad/",
    Minus: "-",
    Equal: "=",
    BracketLeft: "[",
    BracketRight: "]",
    Backslash: "\\",
    Semicolon: ";",
    Quote: "'",
    Comma: ",",
    Period: ".",
    Slash: "/",
    Backquote: "`",
  };
  return map[code] ?? null;
}

function buildModifierPrefix(e: {
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
}): string[] {
  const mods: string[] = [];
  if (e.ctrlKey) mods.push("Ctrl");
  if (e.altKey) mods.push("Alt");
  if (e.shiftKey) mods.push("Shift");
  if (e.metaKey) mods.push("Win");
  return mods;
}

export const GameShortcutView: React.FC<Props> = ({
  settings,
  onSave,
  onPauseHotkeyCapture,
  onHideToTray,
}) => {
  const [recordingKey, setRecordingKey] = useState(false);
  const [livePreview, setLivePreview] = useState<string>("");
  const [keyError, setKeyError] = useState<string | null>(null);
  const [newGameName, setNewGameName] = useState("");
  const [newGameProc, setNewGameProc] = useState("");

  useEffect(() => {
    if (!recordingKey) return;

    onPauseHotkeyCapture(true);
    let committing = false;

    const stopRecording = () => {
      setRecordingKey(false);
      setLivePreview("");
    };

    const commitHotkey = async (combo: string) => {
      if (committing) return;
      committing = true;
      setKeyError(null);
      // Save while the backend poller is STILL paused so holding the new key cannot trigger a save
      await onSave({ ...settings, saveHotkey: combo });
      stopRecording();
    };

    const handleKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();

      if (e.code === "Escape") {
        setKeyError(null);
        stopRecording();
        return;
      }

      const mods = buildModifierPrefix(e);
      if (MODIFIER_CODES.has(e.code)) {
        setLivePreview(mods.length > 0 ? `${mods.join("+")}+...` : "Press a key...");
        return;
      }

      const token = codeToRustToken(e.code);
      if (!token) {
        setKeyError(`Key "${e.key}" is not supported as a global hotkey.`);
        return;
      }

      const combo = [...mods, token].join("+");
      void commitHotkey(combo);
    };

    const handleKeyUp = (e: KeyboardEvent) => {
      if (MODIFIER_CODES.has(e.code)) {
        const mods = buildModifierPrefix(e);
        setLivePreview(mods.length > 0 ? `${mods.join("+")}+...` : "");
      }
    };

    const handleMouseDown = (e: MouseEvent) => {
      // Allow side mouse buttons (Mouse4/Mouse5) and Middle click as custom hotkeys
      let mouseToken: string | null = null;
      if (e.button === 1) mouseToken = "MiddleMouse";
      if (e.button === 3) mouseToken = "Mouse4";
      if (e.button === 4) mouseToken = "Mouse5";
      if (!mouseToken) return;

      e.preventDefault();
      e.stopPropagation();
      const mods = buildModifierPrefix(e);
      const combo = [...mods, mouseToken].join("+");
      void commitHotkey(combo);
    };

    const suppressAux = (e: MouseEvent) => {
      if (e.button === 1 || e.button === 3 || e.button === 4) {
        e.preventDefault();
        e.stopPropagation();
      }
    };

    window.addEventListener("keydown", handleKeyDown, true);
    window.addEventListener("keyup", handleKeyUp, true);
    window.addEventListener("mousedown", handleMouseDown, true);
    window.addEventListener("auxclick", suppressAux, true);

    return () => {
      window.removeEventListener("keydown", handleKeyDown, true);
      window.removeEventListener("keyup", handleKeyUp, true);
      window.removeEventListener("mousedown", handleMouseDown, true);
      window.removeEventListener("auxclick", suppressAux, true);
      onPauseHotkeyCapture(false);
    };
  }, [recordingKey, settings, onSave, onPauseHotkeyCapture]);

  const addWatchedGame = async () => {
    const name = newGameName.trim();
    const proc = newGameProc.trim();
    if (!name || !proc) return;
    const normalizedProc = proc.toLowerCase().endsWith(".exe") ? proc : `${proc}.exe`;
    await onSave({
      ...settings,
      watchedGames: [
        ...settings.watchedGames,
        {
          name,
          processName: normalizedProc,
          enabled: true,
        },
      ],
    });
    setNewGameName("");
    setNewGameProc("");
  };

  return (
    <div className="mx-auto flex w-full max-w-[1200px] flex-1 flex-col gap-7 px-8 py-6">
      {/* Header Band */}
      <div className="flex flex-wrap items-end justify-between gap-6 border-b border-rule pb-5">
        <div>
          <h1 className="text-3xl text-ink">Games &amp; Hotkeys</h1>
          <p className="mt-2 max-w-[58ch] text-sm text-ink-2">
            Bind any keyboard combination or side mouse button to save replays. Every change saves immediately.
          </p>
        </div>
        <span className="text-xs text-muted">Changes apply immediately</span>
      </div>

      {/* Main Split: Custom Keybind Recorder & Tray on Left, Watched Games on Right */}
      <div className="grid grid-cols-12 gap-10">
        {/* Left 5 cols: Interactive Keybind Recorder & Quick Presets */}
        <div className="col-span-12 flex flex-col gap-6 lg:col-span-5">
          {/* Corner-Tick Interactive Keybind Recorder */}
          <section aria-label="Custom save replay keybind">
            <div className={`v-ticks p-6 ${recordingKey ? "v-ticks-active" : ""}`}>
              <div className="flex items-baseline justify-between gap-4">
                <span className="text-xs text-muted">Save clip hotkey</span>
                <span className={`text-xs ${recordingKey ? "text-accent" : "text-muted"}`}>
                  {recordingKey ? "Listening..." : "Active"}
                </span>
              </div>

              <div className="my-4">
                <p className="v-stat text-4xl text-ink">
                  {recordingKey
                    ? livePreview || "Press any key"
                    : settings.saveHotkey}
                </p>
                <p className="mt-2.5 text-xs text-muted">
                  {recordingKey
                    ? "Press a key, modifier combo, or Mouse4 / Mouse5. Press Esc to cancel."
                    : "Works inside Administrator fullscreen games like Point Blank and VALORANT with zero conflicts."}
                </p>
              </div>

              {keyError && (
                <p role="alert" className="mb-4 text-xs text-danger">
                  {keyError}
                </p>
              )}

              <div className="flex flex-wrap items-center gap-2.5">
                {recordingKey ? (
                  <button
                    type="button"
                    onClick={() => {
                      setRecordingKey(false);
                      setLivePreview("");
                      setKeyError(null);
                    }}
                    className="v-btn-line"
                  >
                    <X className="h-4 w-4 shrink-0" strokeWidth={1.6} aria-hidden="true" />
                    <span>Cancel</span>
                  </button>
                ) : (
                  <button
                    type="button"
                    onClick={() => {
                      setKeyError(null);
                      setLivePreview("");
                      setRecordingKey(true);
                    }}
                    className="v-btn"
                  >
                    <Keyboard className="h-4 w-4 shrink-0" strokeWidth={1.6} aria-hidden="true" />
                    <span>Record keybind</span>
                  </button>
                )}
              </div>
            </div>

            {/* Quick One-Click Presets */}
            <div className="mt-4">
              <p className="mb-2.5 text-xs text-muted">Quick presets</p>
              <div className="flex flex-wrap gap-2">
                {HOTKEY_PRESETS.map((hk) => (
                  <button
                    key={hk}
                    type="button"
                    aria-pressed={settings.saveHotkey === hk && !recordingKey}
                    onClick={() => {
                      setRecordingKey(false);
                      setKeyError(null);
                      void onSave({ ...settings, saveHotkey: hk });
                    }}
                    className="v-pill v-num"
                  >
                    {hk}
                  </button>
                ))}
              </div>
            </div>
          </section>

          {/* Compact Gaming Mode (System Tray) */}
          <section
            aria-label="Gaming Mode in System Tray"
            className="flex flex-col gap-3.5 border-t border-rule pt-4"
          >
            <div className="flex items-center justify-between gap-4">
              <div>
                <h2 className="text-base text-ink">Gaming Mode (System Tray)</h2>
                <p className="mt-0.5 text-xs text-muted">
                  Closing the window unloads UI memory (0 MB) while recording stays live.
                </p>
              </div>
              <button
                type="button"
                onClick={onHideToTray}
                className="v-btn-line v-btn-sm shrink-0"
              >
                <Minimize2 className="h-3.5 w-3.5 shrink-0" strokeWidth={1.6} aria-hidden="true" />
                <span>Minimize</span>
              </button>
            </div>

            <label className="flex cursor-pointer items-center justify-between gap-4 border-t border-rule pt-3.5">
              <div>
                <span className="block text-sm font-normal text-ink">
                  Minimize to System Tray on close
                </span>
                <span className="text-xs text-muted">
                  Reopen anytime from the tray icon or by launching Chronix.
                </span>
              </div>
              <input
                type="checkbox"
                checked={settings.minimizeToTrayOnClose}
                onChange={(e) =>
                  void onSave({
                    ...settings,
                    minimizeToTrayOnClose: e.target.checked,
                  })
                }
                className="v-switch"
              />
            </label>
          </section>
        </div>

        {/* Right 7 cols: Watched Games Auto-Start Ledger */}
        <section
          aria-label="Auto-start watched games"
          className="col-span-12 flex flex-col lg:col-span-7"
        >
          <div className="flex flex-wrap items-center justify-between gap-4 border-t border-rule py-5">
            <div>
              <h2 className="text-base text-ink">Auto-start recording on game launch</h2>
              <p className="mt-1 text-xs text-muted">
                Passively watches Windows process names with zero game injection.
              </p>
            </div>

            <label className="inline-flex cursor-pointer items-center gap-3 text-sm text-ink">
              <span>{settings.autoRecordGames ? "Active" : "Off"}</span>
              <input
                type="checkbox"
                checked={settings.autoRecordGames}
                onChange={(e) =>
                  void onSave({ ...settings, autoRecordGames: e.target.checked })
                }
                className="v-switch"
                aria-label="Enable auto-start recording when games launch"
              />
            </label>
          </div>

          <div className="divide-y divide-rule border-y border-rule">
            {settings.watchedGames.length === 0 ? (
              <p className="py-6 text-sm text-muted">
                No games added yet. Add an executable name below to auto-start recording.
              </p>
            ) : (
              settings.watchedGames.map((game, idx) => (
                <div
                  key={`${game.processName}-${idx}`}
                  className="flex items-center justify-between gap-4 py-3.5"
                >
                  <label className="flex min-w-0 cursor-pointer items-center gap-4">
                    <input
                      type="checkbox"
                      checked={game.enabled}
                      onChange={(e) => {
                        const next = [...settings.watchedGames];
                        next[idx] = { ...game, enabled: e.target.checked };
                        void onSave({ ...settings, watchedGames: next });
                      }}
                      className="v-switch"
                      aria-label={`Watch ${game.name}`}
                    />
                    <div className="min-w-0">
                      <span className="block text-sm font-normal text-ink">{game.name}</span>
                      <span className="block truncate text-xs text-muted">
                        {game.processName}
                      </span>
                    </div>
                  </label>

                  <button
                    type="button"
                    aria-label={`Remove ${game.name}`}
                    onClick={() =>
                      void onSave({
                        ...settings,
                        watchedGames: settings.watchedGames.filter((_, i) => i !== idx),
                      })
                    }
                    className="v-btn-danger v-btn-sm px-2.5"
                  >
                    <Trash2 className="h-3.5 w-3.5 shrink-0" strokeWidth={1.6} aria-hidden="true" />
                  </button>
                </div>
              ))
            )}
          </div>

          {/* Add Game Inline Form (auto-saves on Add) */}
          <div className="pt-6">
            <h3 className="text-base text-ink">Add another game</h3>
            <p className="mt-1 text-xs text-muted">
              Enter the game title and its Task Manager process name (such as PointBlank.exe).
            </p>

            <div className="mt-4 grid grid-cols-1 items-end gap-3 sm:grid-cols-12">
              <div className="sm:col-span-5">
                <label htmlFor="gs-new-name" className="mb-1.5 block text-xs text-muted">
                  Game title
                </label>
                <input
                  id="gs-new-name"
                  type="text"
                  value={newGameName}
                  onChange={(e) => setNewGameName(e.target.value)}
                  placeholder="Point Blank"
                  className="v-field"
                />
              </div>

              <div className="sm:col-span-5">
                <label htmlFor="gs-new-proc" className="mb-1.5 block text-xs text-muted">
                  Process name (.exe)
                </label>
                <input
                  id="gs-new-proc"
                  type="text"
                  value={newGameProc}
                  onChange={(e) => setNewGameProc(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      e.preventDefault();
                      void addWatchedGame();
                    }
                  }}
                  placeholder="PointBlank.exe"
                  className="v-field"
                />
              </div>

              <div className="sm:col-span-2">
                <button
                  type="button"
                  onClick={() => void addWatchedGame()}
                  className="v-btn-line h-10 w-full px-3"
                >
                  <Plus className="h-4 w-4 shrink-0" strokeWidth={1.6} aria-hidden="true" />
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
