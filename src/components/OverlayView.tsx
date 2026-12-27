import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { EyeOff, Keyboard, Mouse } from "lucide-react";
import {
  AppSettings,
  EMPTY_INPUT_STATE,
  InputOverlayState,
  OverlayPositionId,
} from "../types";
import {
  InputOverlayCanvas,
  KEYBOARD_STYLES,
  MOUSE_STYLES,
} from "./InputOverlayCanvas";

interface Props {
  settings: AppSettings;
  onUpdateSettings: (updated: AppSettings) => Promise<void>;
}

const POSITION_OPTIONS: { id: OverlayPositionId; label: string }[] = [
  { id: "bottom-left", label: "Bottom left" },
  { id: "bottom-center", label: "Bottom center" },
  { id: "bottom-right", label: "Bottom right" },
  { id: "top-left", label: "Top left" },
  { id: "top-right", label: "Top right" },
];

const SIZE_PRESETS = [
  { label: "Small", scale: 0.75 },
  { label: "Medium", scale: 1.0 },
  { label: "Large", scale: 1.25 },
];

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const OverlayView: React.FC<Props> = ({ settings, onUpdateSettings }) => {
  const [liveInput, setLiveInput] = useState<InputOverlayState>(EMPTY_INPUT_STATE);
  const [styleTab, setStyleTab] = useState<"keyboard" | "mouse">("keyboard");

  // Activate 60 Hz Rust input stream only while user is viewing this preview tab
  useEffect(() => {
    if (!isTauriRuntime()) {
      setLiveInput({
        keysMask: (1 << 8) | (1 << 15),
        mouseMask: 1,
        mouseX: 0.55,
        mouseY: -0.25,
        scroll: 0,
      });
      return;
    }

    void invoke("set_overlay_preview_active", { active: true });
    const unlisten = listen<InputOverlayState>("input-overlay-state", (ev) => {
      setLiveInput(ev.payload);
    });

    return () => {
      void invoke("set_overlay_preview_active", { active: false });
      unlisten.then((f) => f());
    };
  }, []);

  const previewVisualScale = Math.min(0.78, Math.max(0.5, settings.overlayScale * 0.66));
  const activeKbName =
    KEYBOARD_STYLES.find((k) => k.id === settings.overlayKeyboardStyle)?.name ?? "Slant Wire";
  const activeMouseName =
    MOUSE_STYLES.find((m) => m.id === settings.overlayMouseStyle)?.name ?? "Tapered Wire";

  return (
    <div className="mx-auto flex w-full max-w-[1160px] flex-1 flex-col gap-3.5 px-7 py-4">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl text-ink">Input Overlay</h1>
          <p className="mt-0.5 text-sm text-ink-2">
            Mix any of 10 keyboard styles with any of 10 mouse styles. Hidden on your screen, baked into recorded MP4 clips.
          </p>
        </div>

        <div className="flex items-center gap-3">
          <span className="hidden items-center gap-1.5 text-xs text-muted md:inline-flex">
            <EyeOff className="h-3.5 w-3.5 shrink-0 text-accent" strokeWidth={1.75} aria-hidden="true" />
            <span>Hidden in-game</span>
          </span>

          <label className="c-panel flex cursor-pointer items-center gap-3 px-4 py-2">
            <span className="text-sm font-medium text-ink">
              {settings.overlayEnabled ? "Record in clips" : "Off"}
            </span>
            <input
              type="checkbox"
              checked={settings.overlayEnabled}
              onChange={(e) =>
                void onUpdateSettings({ ...settings, overlayEnabled: e.target.checked })
              }
              className="c-switch"
              aria-label="Include keyboard and mouse overlay in recorded clips"
            />
          </label>
        </div>
      </div>

      {/* Main 12-Col Studio Split */}
      <div className="grid grid-cols-12 gap-5">
        {/* Left 7 cols: Live Preview Stage + Mix-and-Match 10 Keyboard / 10 Mouse Picker */}
        <div className="col-span-12 flex flex-col gap-3.5 lg:col-span-7">
          <section aria-label="Live input overlay preview" className="c-panel flex flex-col p-3.5">
            <div className="mb-2 flex flex-wrap items-center justify-between gap-2 text-xs">
              <span className="font-medium text-ink">
                {activeKbName} + {activeMouseName}
              </span>
              <span className="c-num text-muted">
                {Math.round(settings.overlayScale * 100)}% scale,{" "}
                {Math.round(settings.overlayOpacity * 100)}% opacity
              </span>
            </div>

            <div className="c-panel-inset flex h-40 w-full items-center justify-center overflow-hidden p-2">
              <div
                style={{
                  transform: `scale(${previewVisualScale})`,
                  transformOrigin: "center center",
                }}
                className="flex items-center justify-center"
              >
                <InputOverlayCanvas
                  keyboardStyle={settings.overlayKeyboardStyle}
                  mouseStyle={settings.overlayMouseStyle}
                  input={liveInput}
                  showKeyboard={settings.overlayShowKeyboard}
                  showMouse={settings.overlayShowMouse}
                  showMouseRadar={settings.overlayShowMouseRadar}
                  compactKeys={settings.overlayCompactKeys}
                  opacity={settings.overlayOpacity}
                  scale={1}
                />
              </div>
            </div>
          </section>

          <section aria-label="Mix and match overlay styles" className="c-panel p-3.5">
            <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-1.5" role="tablist" aria-label="Style category">
                <button
                  type="button"
                  role="tab"
                  aria-selected={styleTab === "keyboard"}
                  aria-pressed={styleTab === "keyboard"}
                  onClick={() => setStyleTab("keyboard")}
                  className="c-chip"
                >
                  <Keyboard className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                  <span>Keyboard style (10)</span>
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={styleTab === "mouse"}
                  aria-pressed={styleTab === "mouse"}
                  onClick={() => setStyleTab("mouse")}
                  className="c-chip"
                >
                  <Mouse className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                  <span>Mouse style (10)</span>
                </button>
              </div>
              <span className="text-xs text-muted">Custom mix &amp; match</span>
            </div>

            {styleTab === "keyboard" ? (
              <div className="grid grid-cols-2 gap-2">
                {KEYBOARD_STYLES.map((st) => {
                  const active = settings.overlayKeyboardStyle === st.id;
                  return (
                    <button
                      key={st.id}
                      type="button"
                      aria-pressed={active}
                      onClick={() =>
                        void onUpdateSettings({
                          ...settings,
                          overlayKeyboardStyle: st.id,
                          overlayStyle: st.id,
                        })
                      }
                      className={`flex cursor-pointer flex-col items-start gap-0.5 rounded-md border px-2.5 py-1.5 text-left transition-colors duration-100 ${
                        active
                          ? "border-accent-edge bg-accent-wash"
                          : "border-rule bg-paper hover:border-rule-2 hover:bg-paper-3"
                      }`}
                    >
                      <span
                        className={`text-xs font-semibold ${
                          active ? "text-accent" : "text-ink"
                        }`}
                      >
                        {st.name}
                      </span>
                      <span className="truncate text-xs text-muted">{st.summary}</span>
                    </button>
                  );
                })}
              </div>
            ) : (
              <div className="grid grid-cols-2 gap-2">
                {MOUSE_STYLES.map((st) => {
                  const active = settings.overlayMouseStyle === st.id;
                  return (
                    <button
                      key={st.id}
                      type="button"
                      aria-pressed={active}
                      onClick={() =>
                        void onUpdateSettings({
                          ...settings,
                          overlayMouseStyle: st.id,
                        })
                      }
                      className={`flex cursor-pointer flex-col items-start gap-0.5 rounded-md border px-2.5 py-1.5 text-left transition-colors duration-100 ${
                        active
                          ? "border-accent-edge bg-accent-wash"
                          : "border-rule bg-paper hover:border-rule-2 hover:bg-paper-3"
                      }`}
                    >
                      <span
                        className={`text-xs font-semibold ${
                          active ? "text-accent" : "text-ink"
                        }`}
                      >
                        {st.name}
                      </span>
                      <span className="truncate text-xs text-muted">{st.summary}</span>
                    </button>
                  );
                })}
              </div>
            )}
          </section>
        </div>

        {/* Right 5 cols: Size, Opacity, Video Position, and Component Toggles */}
        <section
          aria-label="Overlay size and layout controls"
          className="c-panel col-span-12 flex flex-col divide-y divide-rule p-5 lg:col-span-5"
        >
          <div className="pb-4">
            <div className="mb-2 flex items-baseline justify-between text-xs">
              <label htmlFor="ov-scale" className="font-semibold text-ink">
                Overlay size
              </label>
              <span className="c-num font-semibold text-accent">
                {Math.round(settings.overlayScale * 100)}%
              </span>
            </div>
            <input
              id="ov-scale"
              type="range"
              min={0.5}
              max={1.6}
              step={0.05}
              value={settings.overlayScale}
              onChange={(e) =>
                void onUpdateSettings({
                  ...settings,
                  overlayScale: parseFloat(e.target.value),
                })
              }
              className="c-slider"
            />
            <div className="mt-2.5 flex flex-wrap gap-1.5">
              {SIZE_PRESETS.map((p) => (
                <button
                  key={p.label}
                  type="button"
                  aria-pressed={Math.abs(settings.overlayScale - p.scale) < 0.03}
                  onClick={() =>
                    void onUpdateSettings({ ...settings, overlayScale: p.scale })
                  }
                  className="c-chip"
                >
                  {p.label}
                </button>
              ))}
            </div>
          </div>

          <div className="py-4">
            <div className="mb-2 flex items-baseline justify-between text-xs">
              <label htmlFor="ov-opacity" className="font-semibold text-ink">
                Opacity
              </label>
              <span className="c-num font-semibold text-accent">
                {Math.round(settings.overlayOpacity * 100)}%
              </span>
            </div>
            <input
              id="ov-opacity"
              type="range"
              min={0.35}
              max={1.0}
              step={0.05}
              value={settings.overlayOpacity}
              onChange={(e) =>
                void onUpdateSettings({
                  ...settings,
                  overlayOpacity: parseFloat(e.target.value),
                })
              }
              className="c-slider"
            />
          </div>

          <div className="py-4">
            <span className="mb-2 block text-xs font-semibold text-ink">
              Position in recorded video
            </span>
            <div className="flex flex-wrap gap-1.5">
              {POSITION_OPTIONS.map((pos) => (
                <button
                  key={pos.id}
                  type="button"
                  aria-pressed={settings.overlayPosition === pos.id}
                  onClick={() =>
                    void onUpdateSettings({ ...settings, overlayPosition: pos.id })
                  }
                  className="c-chip"
                >
                  {pos.label}
                </button>
              ))}
            </div>
          </div>

          <div className="flex flex-col gap-3 pt-4">
            <label className="flex cursor-pointer items-center justify-between gap-4 text-sm text-ink">
              <span>Show keyboard</span>
              <input
                type="checkbox"
                checked={settings.overlayShowKeyboard}
                onChange={(e) => {
                  const nextKb = e.target.checked;
                  void onUpdateSettings({
                    ...settings,
                    overlayShowKeyboard: nextKb,
                    overlayShowMouse: nextKb ? settings.overlayShowMouse : true,
                  });
                }}
                className="c-switch"
              />
            </label>

            <label className="flex cursor-pointer items-center justify-between gap-4 text-sm text-ink">
              <span>Show mouse</span>
              <input
                type="checkbox"
                checked={settings.overlayShowMouse}
                onChange={(e) => {
                  const nextMouse = e.target.checked;
                  void onUpdateSettings({
                    ...settings,
                    overlayShowMouse: nextMouse,
                    overlayShowKeyboard: nextMouse ? settings.overlayShowKeyboard : true,
                  });
                }}
                className="c-switch"
              />
            </label>

            <label className="flex cursor-pointer items-center justify-between gap-4 text-sm text-ink">
              <span>Mouse movement radar</span>
              <input
                type="checkbox"
                disabled={!settings.overlayShowMouse}
                checked={settings.overlayShowMouseRadar}
                onChange={(e) =>
                  void onUpdateSettings({
                    ...settings,
                    overlayShowMouseRadar: e.target.checked,
                  })
                }
                className="c-switch"
              />
            </label>

            <label className="flex cursor-pointer items-center justify-between gap-4 text-sm text-ink">
              <span>Compact WASD keys</span>
              <input
                type="checkbox"
                disabled={!settings.overlayShowKeyboard}
                checked={settings.overlayCompactKeys}
                onChange={(e) =>
                  void onUpdateSettings({
                    ...settings,
                    overlayCompactKeys: e.target.checked,
                  })
                }
                className="c-switch"
              />
            </label>
          </div>
        </section>
      </div>
    </div>
  );
};
