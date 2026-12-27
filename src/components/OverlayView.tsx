import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Lock, Move } from "lucide-react";
import {
  AppSettings,
  EMPTY_INPUT_STATE,
  InputOverlayState,
  OverlayPositionId,
} from "../types";
import { InputOverlayCanvas, OVERLAY_STYLES } from "./InputOverlayCanvas";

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

  // Activate 60 Hz Rust input stream only while user is viewing this preview tab
  useEffect(() => {
    if (!isTauriRuntime()) {
      // Static sample highlight for browser-only visual preview (W + LMB + slight right flick)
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

  // Keep preview cleanly fitted inside the card regardless of configured on-screen scale
  const previewVisualScale = Math.min(0.86, Math.max(0.52, settings.overlayScale * 0.74));

  return (
    <div className="mx-auto flex w-full max-w-[1160px] flex-1 flex-col gap-4 px-7 py-5">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl text-ink">Input Overlay</h1>
          <p className="mt-0.5 text-sm text-ink-2">
            Display live keyboard presses, mouse clicks, and mouse movement direction on screen and inside clips.
          </p>
        </div>

        <label className="c-panel flex cursor-pointer items-center gap-3 px-4 py-2.5">
          <span className="text-sm font-medium text-ink">
            {settings.overlayEnabled ? "Overlay on" : "Overlay off"}
          </span>
          <input
            type="checkbox"
            checked={settings.overlayEnabled}
            onChange={(e) =>
              void onUpdateSettings({ ...settings, overlayEnabled: e.target.checked })
            }
            className="c-switch"
            aria-label="Enable on-screen input overlay"
          />
        </label>
      </div>

      {/* Main 12-Col Studio Split */}
      <div className="grid grid-cols-12 gap-5">
        {/* Left 7 cols: Live Preview Stage + 5 Style Cards */}
        <div className="col-span-12 flex flex-col gap-4 lg:col-span-7">
          {/* Interactive Live Preview Card */}
          <section aria-label="Live input overlay preview" className="c-panel flex flex-col p-4">
            <div className="mb-2.5 flex items-center justify-between gap-3 text-xs">
              <span className="font-medium text-ink">Live preview</span>
              <span className="c-num text-muted">
                {Math.round(settings.overlayScale * 100)}% scale,{" "}
                {Math.round(settings.overlayOpacity * 100)}% opacity
              </span>
            </div>

            <div className="c-panel-inset flex h-48 w-full items-center justify-center overflow-hidden p-3">
              <div
                style={{
                  transform: `scale(${previewVisualScale})`,
                  transformOrigin: "center center",
                }}
                className="flex items-center justify-center"
              >
                <InputOverlayCanvas
                  styleId={settings.overlayStyle}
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

            <p className="mt-3 text-xs text-muted">
              Press any key or move your mouse to test live. Works in fullscreen games via native Raw Input with zero game injection.
            </p>
          </section>

          {/* 5 Overlay Styles Picker */}
          <section aria-label="Overlay visual styles" className="c-panel p-4">
            <div className="mb-2.5 flex items-baseline justify-between">
              <h2 className="text-sm font-semibold text-ink">Overlay style</h2>
              <span className="text-xs text-muted">5 styles</span>
            </div>

            <div className="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
              {OVERLAY_STYLES.map((st) => {
                const active = settings.overlayStyle === st.id;
                return (
                  <button
                    key={st.id}
                    type="button"
                    aria-pressed={active}
                    onClick={() =>
                      void onUpdateSettings({ ...settings, overlayStyle: st.id })
                    }
                    className={`flex cursor-pointer flex-col items-start gap-0.5 rounded-md border px-3 py-2.5 text-left transition-colors duration-100 ${
                      active
                        ? "border-accent-edge bg-accent-wash"
                        : "border-rule bg-paper hover:border-rule-2 hover:bg-paper-3"
                    }`}
                  >
                    <span
                      className={`text-sm font-semibold ${
                        active ? "text-accent" : "text-ink"
                      }`}
                    >
                      {st.name}
                    </span>
                    <span className="text-xs leading-snug text-muted">{st.summary}</span>
                  </button>
                );
              })}
            </div>
          </section>
        </div>

        {/* Right 5 cols: Size, Opacity, Position, and Component Toggles */}
        <section
          aria-label="Overlay size and layout controls"
          className="c-panel col-span-12 flex flex-col divide-y divide-rule p-5 lg:col-span-5"
        >
          {/* Size Slider + Quick Presets */}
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

          {/* Opacity Slider */}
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

          {/* Screen Position & Click-Through Lock */}
          <div className="py-4">
            <div className="mb-2 flex items-center justify-between gap-2">
              <span className="text-xs font-semibold text-ink">Screen position</span>
              <button
                type="button"
                aria-pressed={!settings.overlayLocked}
                onClick={() =>
                  void onUpdateSettings({
                    ...settings,
                    overlayLocked: !settings.overlayLocked,
                  })
                }
                className="c-chip"
                title="Unlock to drag the overlay window anywhere on screen"
              >
                {settings.overlayLocked ? (
                  <>
                    <Lock className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                    <span>Locked</span>
                  </>
                ) : (
                  <>
                    <Move className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                    <span>Drag unlocked</span>
                  </>
                )}
              </button>
            </div>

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

          {/* Component Toggles */}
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
