import React from "react";
import {
  InputOverlayState,
  OverlayKeyboardStyleId,
  OverlayMouseStyleId,
} from "../types";

export interface KeyboardStyleMeta {
  id: OverlayKeyboardStyleId;
  name: string;
  summary: string;
}

export interface MouseStyleMeta {
  id: OverlayMouseStyleId;
  name: string;
  summary: string;
}

export const KEYBOARD_STYLES: KeyboardStyleMeta[] = [
  { id: "slant-wire", name: "Slant Wire", summary: "Subtle 9° wireframe, bold caps" },
  { id: "tactile-3d", name: "Tactile 3D", summary: "Sculpted dark 3D keycaps" },
  { id: "chronix-crimson", name: "Chronix Crimson", summary: "Smoked glass + crimson edge" },
  { id: "minimal-ghost", name: "Minimal Ghost", summary: "Translucent low-distraction HUD" },
  { id: "arcade-contrast", name: "Arcade Contrast", summary: "High-vis esports key blocks" },
  { id: "arctic-white", name: "Arctic White", summary: "Frosted white 3D keycaps" },
  { id: "carbon-mech", name: "Carbon Mech", summary: "Chamfered carbon + red LED bar" },
  { id: "stealth-outline", name: "Stealth Outline", summary: "Zero-fill crisp white frame" },
  { id: "obsidian-gold", name: "Obsidian Gold", summary: "Matte black + championship gold" },
  { id: "cyber-ice", name: "Cyber Ice", summary: "Deep slate + crisp ice cyan" },
];

export const MOUSE_STYLES: MouseStyleMeta[] = [
  { id: "tapered-wire", name: "Tapered Wire", summary: "Geometric wireframe + crosshair" },
  { id: "ergo-3d", name: "Ergo 3D", summary: "Sculpted 3D + bold aim ring" },
  { id: "chronix-taper", name: "Chronix Taper", summary: "Smoked glass + crimson radar" },
  { id: "ghost-ergo", name: "Ghost Ergo", summary: "Translucent ergonomic outline" },
  { id: "arcade-lr", name: "Arcade L/R", summary: "High-vis tapered with L/R tags" },
  { id: "arctic-pro", name: "Arctic Pro", summary: "Matte white ergonomic 3D shell" },
  { id: "sym-pro", name: "Symmetrical Pro", summary: "Ambidextrous G Pro silhouette" },
  { id: "stealth-wire", name: "Stealth Wire", summary: "Zero-fill pure white outline" },
  { id: "gold-taper", name: "Gold Edition", summary: "Matte black tapered + gold rim" },
  { id: "ice-ergo", name: "Ice Ergo", summary: "Dark slate ergo + ice cyan ring" },
];

interface KeyDef {
  label: string;
  bit: number;
  width?: number;
  offset?: number;
}

// Staggered FPS wireframe layout (ALL CAPS)
const SLANT_ROWS: KeyDef[][] = [
  [
    { label: "~", bit: 0 },
    { label: "1", bit: 1 },
    { label: "2", bit: 2 },
    { label: "3", bit: 3 },
    { label: "4", bit: 4 },
    { label: "5", bit: 5 },
  ],
  [
    { label: "TAB", bit: 6 },
    { label: "Q", bit: 7 },
    { label: "W", bit: 8 },
    { label: "E", bit: 9 },
    { label: "R", bit: 10 },
    { label: "T", bit: 11 },
  ],
  [
    { label: "A", bit: 13, offset: 1.1 },
    { label: "S", bit: 14 },
    { label: "D", bit: 15 },
    { label: "F", bit: 16 },
    { label: "G", bit: 17 },
  ],
  [
    { label: "SHIFT", bit: 18 },
    { label: "Z", bit: 19 },
    { label: "X", bit: 20 },
    { label: "C", bit: 21 },
    { label: "V", bit: 22 },
    { label: "B", bit: 23 },
  ],
  [
    { label: "CTRL", bit: 24 },
    { label: "ALT", bit: 25, offset: 1.1 },
    { label: "SPACE", bit: 26, width: 3.1 },
  ],
];

// Full FPS staggered layout (ALL CAPS across every style)
const FULL_ROWS: KeyDef[][] = [
  [
    { label: "1", bit: 1, offset: 0.9 },
    { label: "2", bit: 2 },
    { label: "3", bit: 3 },
    { label: "4", bit: 4 },
    { label: "5", bit: 5 },
  ],
  [
    { label: "TAB", bit: 6, width: 1.45 },
    { label: "Q", bit: 7 },
    { label: "W", bit: 8 },
    { label: "E", bit: 9 },
    { label: "R", bit: 10 },
    { label: "T", bit: 11 },
  ],
  [
    { label: "CAPS", bit: 12, width: 1.72 },
    { label: "A", bit: 13 },
    { label: "S", bit: 14 },
    { label: "D", bit: 15 },
    { label: "F", bit: 16 },
    { label: "G", bit: 17 },
  ],
  [
    { label: "SHIFT", bit: 18, width: 2.15 },
    { label: "Z", bit: 19 },
    { label: "X", bit: 20 },
    { label: "C", bit: 21 },
    { label: "V", bit: 22 },
  ],
  [
    { label: "CTRL", bit: 24, width: 1.45 },
    { label: "ALT", bit: 25, width: 1.35, offset: 0.9 },
    { label: "SPACE", bit: 26, width: 2.85 },
  ],
];

const COMPACT_ROWS: KeyDef[][] = [
  [
    { label: "Q", bit: 7 },
    { label: "W", bit: 8 },
    { label: "E", bit: 9 },
    { label: "R", bit: 10 },
  ],
  [
    { label: "A", bit: 13 },
    { label: "S", bit: 14 },
    { label: "D", bit: 15 },
    { label: "F", bit: 16 },
  ],
  [
    { label: "SHIFT", bit: 18, width: 1.55 },
    { label: "C", bit: 21 },
    { label: "V", bit: 22 },
  ],
  [
    { label: "CTRL", bit: 24, width: 1.35 },
    { label: "SPACE", bit: 26, width: 2.75 },
  ],
];

interface Props {
  keyboardStyle: OverlayKeyboardStyleId;
  mouseStyle: OverlayMouseStyleId;
  input: InputOverlayState;
  showKeyboard: boolean;
  showMouse: boolean;
  showMouseRadar: boolean;
  compactKeys: boolean;
  opacity?: number;
  scale?: number;
}

function isKeyDown(mask: number, bit: number): boolean {
  return (mask & (1 << bit)) !== 0;
}

function isMouseDown(mask: number, bit: number): boolean {
  return (mask & (1 << bit)) !== 0;
}

interface MouseVisualSpec {
  silhouette: "tapered" | "ergo" | "sym";
  fillIdle: string;
  strokeIdle: string;
  activeFill: string;
  activeStroke: string;
  accent: string;
  radarRing: string;
  dotIdle: string;
  wheelIdle: string;
  strokeW: number;
  boldRing: boolean;
  crosshair: boolean;
  lrLabels: boolean;
  transparentBody: boolean;
  lightShell: boolean;
  gradId?: string;
}

function getMouseVisual(mouseStyle: OverlayMouseStyleId): MouseVisualSpec {
  switch (mouseStyle) {
    case "tapered-wire":
      return {
        silhouette: "tapered",
        fillIdle: "var(--ov-wire-bg)",
        strokeIdle: "var(--ov-wire-stroke)",
        activeFill: "var(--color-crimson)",
        activeStroke: "var(--color-accent-hi)",
        accent: "var(--color-crimson-hi)",
        radarRing: "var(--ov-wire-stroke)",
        dotIdle: "var(--color-ink)",
        wheelIdle: "var(--ov-wire-bg)",
        strokeW: 2.3,
        boldRing: false,
        crosshair: true,
        lrLabels: false,
        transparentBody: false,
        lightShell: false,
      };
    case "chronix-taper":
      return {
        silhouette: "tapered",
        fillIdle: "var(--ov-glass-bg)",
        strokeIdle: "var(--ov-glass-border)",
        activeFill: "var(--color-crimson)",
        activeStroke: "var(--color-accent-hi)",
        accent: "var(--color-crimson-hi)",
        radarRing: "var(--color-accent-edge)",
        dotIdle: "var(--color-ink)",
        wheelIdle: "var(--ov-glass-bg)",
        strokeW: 1.6,
        boldRing: false,
        crosshair: false,
        lrLabels: false,
        transparentBody: false,
        lightShell: false,
      };
    case "arcade-lr":
      return {
        silhouette: "tapered",
        fillIdle: "var(--ov-arcade-bg)",
        strokeIdle: "var(--ov-arcade-border)",
        activeFill: "var(--color-crimson)",
        activeStroke: "var(--color-ink)",
        accent: "var(--color-crimson-hi)",
        radarRing: "var(--ov-arcade-border)",
        dotIdle: "var(--color-ink)",
        wheelIdle: "var(--ov-3d-top)",
        strokeW: 2.2,
        boldRing: false,
        crosshair: true,
        lrLabels: true,
        transparentBody: false,
        lightShell: false,
      };
    case "gold-taper":
      return {
        silhouette: "tapered",
        fillIdle: "var(--ov-gold-bg)",
        strokeIdle: "var(--ov-gold-border)",
        activeFill: "var(--ov-gold-active)",
        activeStroke: "var(--ov-gold-ink)",
        accent: "var(--ov-gold-active)",
        radarRing: "var(--ov-gold-border)",
        dotIdle: "var(--ov-gold-ink)",
        wheelIdle: "var(--ov-gold-bg)",
        strokeW: 1.9,
        boldRing: false,
        crosshair: false,
        lrLabels: false,
        transparentBody: false,
        lightShell: false,
      };
    case "ghost-ergo":
      return {
        silhouette: "ergo",
        fillIdle: "var(--ov-ghost-bg)",
        strokeIdle: "var(--ov-ghost-border)",
        activeFill: "var(--color-crimson)",
        activeStroke: "var(--color-accent-hi)",
        accent: "var(--color-crimson-hi)",
        radarRing: "var(--ov-ghost-border)",
        dotIdle: "var(--color-ink)",
        wheelIdle: "var(--ov-3d-top)",
        strokeW: 1.4,
        boldRing: false,
        crosshair: false,
        lrLabels: false,
        transparentBody: false,
        lightShell: false,
      };
    case "stealth-wire":
      return {
        silhouette: "ergo",
        fillIdle: "transparent",
        strokeIdle: "var(--ov-wire-stroke)",
        activeFill: "var(--color-crimson)",
        activeStroke: "var(--color-accent-hi)",
        accent: "var(--color-crimson-hi)",
        radarRing: "var(--ov-wire-stroke)",
        dotIdle: "var(--color-ink)",
        wheelIdle: "transparent",
        strokeW: 1.8,
        boldRing: false,
        crosshair: false,
        lrLabels: false,
        transparentBody: true,
        lightShell: false,
      };
    case "arctic-pro":
      return {
        silhouette: "ergo",
        fillIdle: "url(#chronixArcticGrad)",
        strokeIdle: "var(--ov-arctic-housing)",
        activeFill: "var(--color-crimson)",
        activeStroke: "var(--color-accent-hi)",
        accent: "var(--color-crimson)",
        radarRing: "var(--ov-arctic-ink)",
        dotIdle: "var(--ov-arctic-ink)",
        wheelIdle: "var(--ov-3d-top)",
        strokeW: 1.5,
        boldRing: true,
        crosshair: false,
        lrLabels: false,
        transparentBody: false,
        lightShell: true,
      };
    case "ice-ergo":
      return {
        silhouette: "ergo",
        fillIdle: "url(#chronixIceGrad)",
        strokeIdle: "var(--ov-ice-border)",
        activeFill: "var(--ov-ice-active)",
        activeStroke: "var(--ov-ice-ink)",
        accent: "var(--ov-ice-border)",
        radarRing: "var(--ov-ice-border)",
        dotIdle: "var(--ov-ice-ink)",
        wheelIdle: "var(--ov-ice-top)",
        strokeW: 1.6,
        boldRing: true,
        crosshair: false,
        lrLabels: false,
        transparentBody: false,
        lightShell: false,
      };
    case "sym-pro":
      return {
        silhouette: "sym",
        fillIdle: "url(#chronixSymGrad)",
        strokeIdle: "var(--ov-ghost-border)",
        activeFill: "var(--color-crimson)",
        activeStroke: "var(--color-accent-hi)",
        accent: "var(--color-crimson-hi)",
        radarRing: "var(--color-ink)",
        dotIdle: "var(--color-ink)",
        wheelIdle: "var(--ov-3d-top)",
        strokeW: 1.5,
        boldRing: false,
        crosshair: true,
        lrLabels: false,
        transparentBody: false,
        lightShell: false,
      };
    default:
      // ergo-3d
      return {
        silhouette: "ergo",
        fillIdle: "url(#chronixErgoGrad)",
        strokeIdle: "var(--ov-3d-border)",
        activeFill: "var(--color-crimson)",
        activeStroke: "var(--color-accent-hi)",
        accent: "var(--color-crimson-hi)",
        radarRing: "var(--color-ink)",
        dotIdle: "var(--color-ink)",
        wheelIdle: "var(--ov-3d-top)",
        strokeW: 1.4,
        boldRing: true,
        crosshair: false,
        lrLabels: false,
        transparentBody: false,
        lightShell: false,
      };
  }
}

/**
 * High-precision 10x10 Mix-and-Match Keyboard & Mouse Input Overlay preview widget.
 * Matches the GPU Direct2D + DirectWrite recorded output 1-to-1 with ALL CAPS legends.
 */
export const InputOverlayCanvas: React.FC<Props> = ({
  keyboardStyle,
  mouseStyle,
  input,
  showKeyboard,
  showMouse,
  showMouseRadar,
  compactKeys,
  opacity = 1,
  scale = 1,
}) => {
  const isSlant = keyboardStyle === "slant-wire";
  const rows = compactKeys ? COMPACT_ROWS : isSlant ? SLANT_ROWS : FULL_ROWS;
  const unitPx = isSlant ? 44 : 42;
  const gapPx = isSlant ? 4.5 : 5;
  const keyH = isSlant ? 40 : 39;

  const lmb = isMouseDown(input.mouseMask, 0);
  const rmb = isMouseDown(input.mouseMask, 1);
  const mmb = isMouseDown(input.mouseMask, 2);
  const m4 = isMouseDown(input.mouseMask, 3);
  const m5 = isMouseDown(input.mouseMask, 4);

  const renderKey = (k: KeyDef) => {
    const active = isKeyDown(input.keysMask, k.bit);
    const w = Math.round((k.width ?? 1) * unitPx + ((k.width ?? 1) - 1) * gapPx);
    const ml = k.offset ? Math.round(k.offset * unitPx) : 0;
    const label = k.label.toUpperCase();
    const fs = label.length > 2 ? "10.5px" : "14px";

    switch (keyboardStyle) {
      case "slant-wire":
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              transform: "skewX(-8.5deg)",
              backgroundColor: active ? "var(--color-crimson)" : "var(--ov-wire-bg)",
              border: `2px solid ${active ? "var(--color-accent-hi)" : "var(--ov-wire-stroke)"}`,
              borderRadius: "4.5px",
              color: "var(--color-ink)",
            }}
            className="flex shrink-0 items-center justify-center font-bold tracking-tight select-none"
          >
            <span style={{ fontSize: label.length > 2 ? "10.5px" : "15px" }}>{label}</span>
          </div>
        );

      case "tactile-3d":
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              borderRadius: "6px",
              backgroundColor: "var(--ov-3d-base)",
              padding: active ? "4px 3px 2px 3px" : "2.5px 3px 5px 3px",
            }}
            className="flex shrink-0 select-none"
          >
            <div
              style={{ borderRadius: "4.5px", color: "var(--color-ink)" }}
              className={`flex h-full w-full items-center justify-center font-bold ${
                active ? "ov-3d-key-active" : "ov-3d-key"
              }`}
            >
              <span style={{ fontSize: fs }}>{label}</span>
            </div>
          </div>
        );

      case "arctic-white":
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              borderRadius: "6px",
              backgroundColor: "var(--ov-arctic-housing)",
              padding: active ? "4px 2.5px 2px 2.5px" : "2px 2.5px 5px 2.5px",
            }}
            className="flex shrink-0 select-none"
          >
            <div
              style={{
                borderRadius: "4.5px",
                background: active
                  ? "var(--color-crimson)"
                  : "linear-gradient(180deg, var(--ov-arctic-top), var(--ov-arctic-bot))",
                color: active ? "var(--color-accent-ink)" : "var(--ov-arctic-ink)",
              }}
              className="flex h-full w-full items-center justify-center font-bold"
            >
              <span style={{ fontSize: fs }}>{label}</span>
            </div>
          </div>
        );

      case "carbon-mech":
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              clipPath:
                "polygon(5px 0, calc(100% - 5px) 0, 100% 5px, 100% calc(100% - 5px), calc(100% - 5px) 100%, 5px 100%, 0 calc(100% - 5px), 0 5px)",
              backgroundColor: active ? "var(--color-crimson)" : "var(--ov-carbon-bg)",
              border: `1.5px solid ${active ? "var(--color-accent-hi)" : "var(--ov-carbon-border)"}`,
              color: "var(--color-ink)",
            }}
            className="relative flex shrink-0 items-center justify-center pt-1 font-bold select-none"
          >
            <span
              style={{
                backgroundColor: active ? "var(--color-accent-ink)" : "var(--color-crimson)",
              }}
              className="absolute top-1 left-2 right-2 h-[2.5px]"
            />
            <span style={{ fontSize: fs }}>{label}</span>
          </div>
        );

      case "stealth-outline":
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              backgroundColor: active ? "var(--color-crimson)" : "transparent",
              border: `1.6px solid ${active ? "var(--color-accent-hi)" : "var(--ov-wire-stroke)"}`,
              borderRadius: "5.5px",
              color: "var(--color-ink)",
            }}
            className="flex shrink-0 items-center justify-center font-semibold select-none"
          >
            <span style={{ fontSize: fs }}>{label}</span>
          </div>
        );

      case "obsidian-gold":
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              backgroundColor: active ? "var(--ov-gold-active)" : "var(--ov-gold-bg)",
              border: `1.6px solid ${active ? "var(--ov-gold-ink)" : "var(--ov-gold-border)"}`,
              borderRadius: "6px",
              color: active ? "var(--ov-gold-dark)" : "var(--ov-gold-ink)",
            }}
            className="flex shrink-0 items-center justify-center font-bold select-none"
          >
            <span style={{ fontSize: fs }}>{label}</span>
          </div>
        );

      case "cyber-ice":
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              backgroundColor: active ? "var(--ov-ice-active)" : "var(--ov-ice-bg)",
              border: `1.5px solid ${active ? "var(--ov-ice-ink)" : "var(--ov-ice-border)"}`,
              borderRadius: "6px",
              color: active ? "var(--ov-ice-dark)" : "var(--ov-ice-ink)",
            }}
            className="flex shrink-0 items-center justify-center font-bold select-none"
          >
            <span style={{ fontSize: fs }}>{label}</span>
          </div>
        );

      case "chronix-crimson":
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              backgroundColor: active ? "var(--color-crimson)" : "var(--ov-glass-bg)",
              border: `1.3px solid ${active ? "var(--color-accent-hi)" : "var(--ov-glass-border)"}`,
              borderRadius: "7.5px",
              color: "var(--color-ink)",
            }}
            className="flex shrink-0 items-center justify-center font-bold select-none"
          >
            <span style={{ fontSize: fs }}>{label}</span>
          </div>
        );

      case "minimal-ghost":
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              backgroundColor: active ? "var(--color-crimson)" : "var(--ov-ghost-bg)",
              border: `1.2px solid ${active ? "var(--color-crimson-hi)" : "var(--ov-ghost-border)"}`,
              borderRadius: "9px",
              color: active ? "var(--color-accent-ink)" : "var(--color-ink-2)",
            }}
            className="flex shrink-0 items-center justify-center font-semibold select-none"
          >
            <span style={{ fontSize: label.length > 2 ? "10px" : "13px" }}>{label}</span>
          </div>
        );

      default:
        // arcade-contrast
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              backgroundColor: active ? "var(--color-crimson)" : "var(--ov-arcade-bg)",
              border: `2px solid ${active ? "var(--color-ink)" : "var(--ov-arcade-border)"}`,
              borderRadius: "4.5px",
              color: "var(--color-ink)",
            }}
            className="flex shrink-0 items-center justify-center font-bold tracking-wide select-none"
          >
            <span style={{ fontSize: fs }}>{label}</span>
          </div>
        );
    }
  };

  const mouseMoving = Math.hypot(input.mouseX, input.mouseY) > 0.08;
  const wheelActive = mmb || input.scroll !== 0;
  const mv = getMouseVisual(mouseStyle);

  const renderRadar = (rcx: number, rcy: number, rr: number) => {
    if (!showMouseRadar) return null;
    const travel = rr - (mv.boldRing ? 8 : 6);
    const dotX = rcx + input.mouseX * travel;
    const dotY = rcy + input.mouseY * travel;
    return (
      <g>
        <circle
          cx={rcx}
          cy={rcy}
          r={rr}
          fill="none"
          stroke={mv.radarRing}
          strokeWidth={mv.boldRing ? 3.4 : 1.9}
        />
        {mv.crosshair && (
          <>
            <line
              x1={rcx - rr + 4}
              y1={rcy}
              x2={rcx + rr - 4}
              y2={rcy}
              stroke={mv.radarRing}
              strokeWidth="1"
              opacity="0.32"
            />
            <line
              x1={rcx}
              y1={rcy - rr + 4}
              x2={rcx}
              y2={rcy + rr - 4}
              stroke={mv.radarRing}
              strokeWidth="1"
              opacity="0.32"
            />
          </>
        )}
        {mouseMoving && (
          <line
            x1={rcx}
            y1={rcy}
            x2={dotX}
            y2={dotY}
            stroke={mv.accent}
            strokeWidth="2.4"
            strokeLinecap="round"
          />
        )}
        <circle
          cx={dotX}
          cy={dotY}
          r={mv.boldRing ? 6.2 : mouseMoving ? 5.4 : 4.5}
          fill={mouseMoving ? mv.accent : mv.dotIdle}
          stroke={mouseMoving ? mv.activeStroke : "none"}
          strokeWidth="1.2"
        />
      </g>
    );
  };

  const renderMouse = () => {
    if (mv.silhouette === "tapered") {
      return (
        <svg
          width="138"
          height="200"
          viewBox="0 0 138 200"
          fill="none"
          aria-label="Live tapered mouse indicator"
          className="shrink-0 select-none"
        >
          <path
            d="M 24 14 C 26 9 32 6 42 6 L 64 6 L 64 32 C 56 32 53 37 53 44 L 53 66 C 53 74 50 78 44 78 L 16 78 C 11 78 10 74 11.5 67 Z"
            fill={lmb ? mv.activeFill : mv.fillIdle}
            stroke={lmb ? mv.activeStroke : mv.strokeIdle}
            strokeWidth={mv.strokeW}
            strokeLinejoin="round"
          />
          <path
            d="M 112 14 C 110 9 104 6 94 6 L 72 6 L 72 32 C 80 32 83 37 83 44 L 83 66 C 83 74 86 78 92 78 L 120 78 C 125 78 126 74 124.5 67 Z"
            fill={rmb ? mv.activeFill : mv.fillIdle}
            stroke={rmb ? mv.activeStroke : mv.strokeIdle}
            strokeWidth={mv.strokeW}
            strokeLinejoin="round"
          />
          <rect
            x="60"
            y="38"
            width="16"
            height="38"
            rx="7.5"
            fill={wheelActive ? mv.activeFill : mv.wheelIdle}
            stroke={wheelActive ? mv.activeStroke : mv.strokeIdle}
            strokeWidth={mv.strokeW}
          />
          <path
            d="M 16 84 L 120 84 C 125 84 125.5 89 124 96 L 110 180 C 108.5 187.5 103 191 95 191 L 41 191 C 33 191 28 187.5 26.5 180 L 22.5 152 L 30.5 152 C 33.5 152 34.5 149.5 34 146 L 27 100 C 26 95 22.5 93 18 93 L 13 93 C 11 89 12.5 84 16 84 Z"
            fill={mv.fillIdle}
            stroke={mouseStyle === "chronix-taper" && mouseMoving ? mv.accent : mv.strokeIdle}
            strokeWidth={mv.strokeW}
            strokeLinejoin="round"
          />
          <polygon
            points="11.5,99 21,99 23.6,121 14.1,121"
            fill={m5 ? mv.activeFill : mv.fillIdle}
            stroke={m5 ? mv.activeStroke : mv.strokeIdle}
            strokeWidth={mv.strokeW * 0.85}
            strokeLinejoin="round"
          />
          <polygon
            points="14.5,126 24,126 26.6,148 17.1,148"
            fill={m4 ? mv.activeFill : mv.fillIdle}
            stroke={m4 ? mv.activeStroke : mv.strokeIdle}
            strokeWidth={mv.strokeW * 0.85}
            strokeLinejoin="round"
          />
          {mv.lrLabels && (
            <>
              <text x="34" y="45" textAnchor="middle" fill="var(--color-ink)" fontSize="12" fontWeight="700">
                L
              </text>
              <text x="102" y="45" textAnchor="middle" fill="var(--color-ink)" fontSize="12" fontWeight="700">
                R
              </text>
            </>
          )}
          {renderRadar(70, 140, 25)}
        </svg>
      );
    }

    if (mv.silhouette === "sym") {
      return (
        <svg
          width="138"
          height="200"
          viewBox="0 0 138 200"
          fill="none"
          aria-label="Live symmetrical mouse indicator"
          className="shrink-0 select-none"
        >
          <defs>
            <linearGradient id="chronixSymGrad" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="var(--ov-3d-mouse-a)" />
              <stop offset="50%" stopColor="var(--ov-3d-top)" />
              <stop offset="100%" stopColor="var(--ov-3d-mouse-b)" />
            </linearGradient>
          </defs>
          <rect
            x="13"
            y="68"
            width="7"
            height="23"
            rx="3"
            fill={m5 ? mv.activeFill : mv.wheelIdle}
            stroke={m5 ? mv.activeStroke : mv.strokeIdle}
            strokeWidth="1.2"
          />
          <rect
            x="13"
            y="96"
            width="7"
            height="23"
            rx="3"
            fill={m4 ? mv.activeFill : mv.wheelIdle}
            stroke={m4 ? mv.activeStroke : mv.strokeIdle}
            strokeWidth="1.2"
          />
          <path
            d="M 68 8 C 100 8 118 32 118 96 C 118 158 100 192 68 192 C 36 192 18 158 18 96 C 18 32 36 8 68 8 Z"
            fill={mv.fillIdle}
            stroke={mv.strokeIdle}
            strokeWidth="1.6"
          />
          {lmb && (
            <path d="M 65 10 L 65 74 L 20 74 C 21 32 37 10 65 10 Z" fill={mv.activeFill} />
          )}
          {rmb && (
            <path d="M 71 10 C 99 10 115 32 116 74 L 71 74 Z" fill={mv.activeFill} />
          )}
          <line x1="68" y1="9" x2="68" y2="74" stroke="var(--ov-ghost-border)" strokeWidth="1.5" />
          <line x1="20" y1="74" x2="116" y2="74" stroke="var(--ov-ghost-border)" strokeWidth="1.3" />
          <circle cx="68" cy="84" r="2.5" fill={mv.accent} />
          <rect
            x="62.5"
            y="24"
            width="11"
            height="32"
            rx="5.5"
            fill={wheelActive ? mv.activeFill : mv.wheelIdle}
            stroke={wheelActive ? mv.activeStroke : "var(--ov-ghost-border)"}
            strokeWidth="1.2"
          />
          {renderRadar(68, 140, 27)}
        </svg>
      );
    }

    // Ergonomic silhouette (Ergo 3D, Ghost Ergo, Arctic Pro, Stealth Wire, Ice Ergo)
    return (
      <svg
        width="138"
        height="200"
        viewBox="0 0 138 200"
        fill="none"
        aria-label="Live ergonomic mouse indicator"
        className="shrink-0 select-none"
      >
        <defs>
          <linearGradient id="chronixErgoGrad" x1="0" y1="0" x2="1" y2="0.15">
            <stop offset="0%" stopColor="var(--ov-3d-base)" />
            <stop offset="30%" stopColor="var(--ov-3d-mouse-a)" />
            <stop offset="62%" stopColor="var(--ov-3d-top)" />
            <stop offset="100%" stopColor="var(--ov-3d-mouse-b)" />
          </linearGradient>
          <linearGradient id="chronixArcticGrad" x1="0" y1="0" x2="1" y2="0.15">
            <stop offset="0%" stopColor="var(--ov-arctic-bot)" />
            <stop offset="35%" stopColor="var(--ov-arctic-top)" />
            <stop offset="100%" stopColor="var(--ov-arctic-housing)" />
          </linearGradient>
          <linearGradient id="chronixIceGrad" x1="0" y1="0" x2="1" y2="0.15">
            <stop offset="0%" stopColor="var(--ov-ice-dark)" />
            <stop offset="35%" stopColor="var(--ov-ice-top)" />
            <stop offset="100%" stopColor="var(--ov-ice-bg)" />
          </linearGradient>
        </defs>
        <rect
          x="10.5"
          y="66"
          width="7"
          height="25"
          rx="3"
          fill={
            m5
              ? mv.activeFill
              : mv.transparentBody
                ? "transparent"
                : mv.lightShell
                  ? "var(--ov-arctic-housing)"
                  : mv.wheelIdle
          }
          stroke={m5 ? mv.activeStroke : mv.strokeIdle}
          strokeWidth="1.2"
        />
        <rect
          x="10.5"
          y="95"
          width="7"
          height="25"
          rx="3"
          fill={
            m4
              ? mv.activeFill
              : mv.transparentBody
                ? "transparent"
                : mv.lightShell
                  ? "var(--ov-arctic-housing)"
                  : mv.wheelIdle
          }
          stroke={m4 ? mv.activeStroke : mv.strokeIdle}
          strokeWidth="1.2"
        />
        <path
          d="M 68 6 C 94 6 116 14 122 32 C 126 54 118 86 120 126 C 122 166 104 194 68 194 C 32 194 14 166 16 126 C 18 86 10 54 14 32 C 20 14 42 6 68 6 Z"
          fill={mv.fillIdle}
          stroke={mv.strokeIdle}
          strokeWidth={mv.strokeW}
        />
        {lmb && (
          <path
            d="M 64 8 L 64 74 L 16 74 C 13 56 13 42 15.5 32 C 21 15 42 8 64 8 Z"
            fill={mv.activeFill}
          />
        )}
        {rmb && (
          <path
            d="M 72 8 C 94 8 115 15 120.5 32 C 123 42 123 56 120 74 L 72 74 Z"
            fill={mv.activeFill}
          />
        )}
        <line
          x1="68"
          y1="7"
          x2="68"
          y2="74"
          stroke={mv.transparentBody || mv.lightShell ? mv.strokeIdle : "var(--ov-3d-base)"}
          strokeWidth="1.8"
        />
        {(mv.transparentBody || mv.lightShell || mouseStyle === "ghost-ergo") && (
          <line x1="16" y1="74" x2="120" y2="74" stroke={mv.strokeIdle} strokeWidth="1.2" />
        )}
        {!mv.transparentBody && (
          <rect x="59" y="21" width="18" height="37" rx="7.5" fill="var(--ov-3d-base)" />
        )}
        <rect
          x="61.5"
          y="23.5"
          width="13"
          height="32"
          rx="5.5"
          fill={wheelActive ? mv.activeFill : mv.wheelIdle}
          stroke={wheelActive ? mv.activeStroke : mv.transparentBody ? mv.strokeIdle : mv.accent}
          strokeWidth="1.2"
        />
        {renderRadar(68, 142, 30)}
      </svg>
    );
  };

  return (
    <div
      style={{
        opacity,
        transform: scale !== 1 ? `scale(${scale})` : undefined,
        transformOrigin: "top left",
      }}
      className="inline-flex items-center gap-5 select-none"
    >
      {showKeyboard && (
        <div
          className="flex flex-col"
          style={{
            gap: `${gapPx}px`,
            paddingLeft: isSlant ? "8px" : "0px",
          }}
        >
          {rows.map((row, rowIdx) => (
            <div key={rowIdx} className="flex items-center" style={{ gap: `${gapPx}px` }}>
              {row.map((k) => renderKey(k))}
            </div>
          ))}
        </div>
      )}

      {showMouse && renderMouse()}
    </div>
  );
};
