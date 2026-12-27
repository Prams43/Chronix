import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { AppSettings, EMPTY_INPUT_STATE, InputOverlayState } from "../types";
import { InputOverlayCanvas } from "./InputOverlayCanvas";

/**
 * Standalone transparent always-on-top window (`?window=overlay`).
 * Receives 60 Hz native keyboard + raw mouse input snapshots from Rust.
 * Click-through when locked; freely draggable when unlocked with position persistence.
 */
export const OverlayWindowApp: React.FC = () => {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [input, setInput] = useState<InputOverlayState>(EMPTY_INPUT_STATE);

  useEffect(() => {
    document.documentElement.classList.add("overlay-mode");
    document.body.classList.add("overlay-mode");

    (async () => {
      try {
        const loaded = await invoke<AppSettings>("get_settings");
        setSettings(loaded);
      } catch (err) {
        console.error("overlay get_settings failed:", err);
      }
    })();

    const unlistenInput = listen<InputOverlayState>("input-overlay-state", (ev) => {
      setInput(ev.payload);
    });
    const unlistenSettings = listen<AppSettings>("overlay-settings", (ev) => {
      setSettings(ev.payload);
    });

    return () => {
      unlistenInput.then((f) => f());
      unlistenSettings.then((f) => f());
    };
  }, []);

  const handleDragStart = async () => {
    if (!settings || settings.overlayLocked) return;
    try {
      const win = getCurrentWindow();
      await win.startDragging();
      const pos = await win.outerPosition();
      const scaleFactor = window.devicePixelRatio || 1;
      await invoke("save_overlay_position", {
        x: Math.round(pos.x / scaleFactor),
        y: Math.round(pos.y / scaleFactor),
      });
    } catch (err) {
      console.error("overlay drag error:", err);
    }
  };

  if (!settings) return null;

  return (
    <div
      onMouseDown={() => void handleDragStart()}
      className={`flex h-screen w-screen items-start justify-start p-3 ${
        settings.overlayLocked ? "" : "c-overlay-unlocked"
      }`}
    >
      <InputOverlayCanvas
        styleId={settings.overlayStyle}
        input={input}
        showKeyboard={settings.overlayShowKeyboard}
        showMouse={settings.overlayShowMouse}
        showMouseRadar={settings.overlayShowMouseRadar}
        compactKeys={settings.overlayCompactKeys}
        opacity={settings.overlayOpacity}
        scale={settings.overlayScale}
      />
    </div>
  );
};
