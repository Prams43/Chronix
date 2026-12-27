import React from "react";
import { InputOverlayState, OverlayStyleId } from "../types";

export interface OverlayStyleMeta {
  id: OverlayStyleId;
  name: string;
  summary: string;
}

export const OVERLAY_STYLES: OverlayStyleMeta[] = [
  {
    id: "slant-wire",
    name: "Slant Wire",
    summary: "Skewed italic white wireframe",
  },
  {
    id: "tactile-3d",
    name: "Tactile 3D",
    summary: "3D dark keycaps + radar ring",
  },
  {
    id: "chronix-crimson",
    name: "Chronix Crimson",
    summary: "Smoked glass + crimson rim",
  },
  {
    id: "minimal-ghost",
    name: "Minimal Ghost",
    summary: "Low-distraction flat HUD",
  },
  {
    id: "arcade-contrast",
    name: "Arcade Contrast",
    summary: "High-vis blocks for Shorts",
  },
];

interface KeyDef {
  label: string;
  bit: number;
  width?: number; // multiplier of 1u (default 1)
  offset?: number; // left spacer in units
}

// Full FPS cluster matching pro NohBoard / VALORANT / CS2 layouts
const FULL_ROWS: KeyDef[][] = [
  [
    { label: "~", bit: 0 },
    { label: "1", bit: 1 },
    { label: "2", bit: 2 },
    { label: "3", bit: 3 },
    { label: "4", bit: 4 },
    { label: "5", bit: 5 },
  ],
  [
    { label: "TAB", bit: 6, width: 1.32 },
    { label: "Q", bit: 7 },
    { label: "W", bit: 8 },
    { label: "E", bit: 9 },
    { label: "R", bit: 10 },
    { label: "T", bit: 11 },
  ],
  [
    { label: "CAPS", bit: 12, width: 1.52 },
    { label: "A", bit: 13 },
    { label: "S", bit: 14 },
    { label: "D", bit: 15 },
    { label: "F", bit: 16 },
    { label: "G", bit: 17 },
  ],
  [
    { label: "SHIFT", bit: 18, width: 1.85 },
    { label: "Z", bit: 19 },
    { label: "X", bit: 20 },
    { label: "C", bit: 21 },
    { label: "V", bit: 22 },
    { label: "B", bit: 23 },
  ],
  [
    { label: "CTRL", bit: 24, width: 1.45 },
    { label: "ALT", bit: 25, width: 1.25, offset: 0.35 },
    { label: "SPACE", bit: 26, width: 3.35 },
  ],
];

// Compact WASD + combat keys layout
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
  styleId: OverlayStyleId;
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

/**
 * High-precision 5-style Keyboard & Mouse Input Overlay widget.
 * Used identically in both the transparent on-screen overlay window and the live preview stage.
 */
export const InputOverlayCanvas: React.FC<Props> = ({
  styleId,
  input,
  showKeyboard,
  showMouse,
  showMouseRadar,
  compactKeys,
  opacity = 1,
  scale = 1,
}) => {
  const rows = compactKeys ? COMPACT_ROWS : FULL_ROWS;
  const unitPx = 42;
  const gapPx = 5;
  const keyH = 38;

  const lmb = isMouseDown(input.mouseMask, 0);
  const rmb = isMouseDown(input.mouseMask, 1);
  const mmb = isMouseDown(input.mouseMask, 2);
  const m4 = isMouseDown(input.mouseMask, 3);
  const m5 = isMouseDown(input.mouseMask, 4);

  const isSlant = styleId === "slant-wire";
  const isTactile = styleId === "tactile-3d";
  const isCrimson = styleId === "chronix-crimson";
  const isGhost = styleId === "minimal-ghost";
  const isArcade = styleId === "arcade-contrast";

  const renderKey = (k: KeyDef) => {
    const active = isKeyDown(input.keysMask, k.bit);
    const w = Math.round((k.width ?? 1) * unitPx + ((k.width ?? 1) - 1) * gapPx);
    const ml = k.offset ? Math.round(k.offset * unitPx) : 0;

    if (isSlant) {
      return (
        <div
          key={k.bit}
          style={{
            width: `${w}px`,
            height: `${keyH}px`,
            marginLeft: ml ? `${ml}px` : undefined,
            transform: "skewX(-12deg)",
            backgroundColor: active ? "var(--color-crimson)" : "var(--ov-wire-bg)",
            border: `2px solid ${active ? "var(--color-accent-hi)" : "var(--ov-wire-stroke)"}`,
            borderRadius: "4px",
            color: "var(--color-ink)",
          }}
          className="flex shrink-0 items-center justify-center font-bold italic tracking-tight select-none"
        >
          <span style={{ fontSize: k.label.length > 2 ? "11px" : "14px" }}>
            {k.label}
          </span>
        </div>
      );
    }

    if (isTactile) {
      return (
        <div
          key={k.bit}
          style={{
            width: `${w}px`,
            height: `${keyH}px`,
            marginLeft: ml ? `${ml}px` : undefined,
            borderRadius: "7px",
            color: "var(--color-ink)",
          }}
          className={`flex shrink-0 items-center justify-center font-semibold select-none ${
            active ? "ov-3d-key-active" : "ov-3d-key"
          }`}
        >
          <span style={{ fontSize: k.label.length > 2 ? "10px" : "13px" }}>
            {k.label.toLowerCase()}
          </span>
        </div>
      );
    }

    if (isCrimson) {
      return (
        <div
          key={k.bit}
          style={{
            width: `${w}px`,
            height: `${keyH}px`,
            marginLeft: ml ? `${ml}px` : undefined,
            backgroundColor: active ? "var(--color-crimson)" : "var(--ov-glass-bg)",
            border: `1px solid ${active ? "var(--color-accent-hi)" : "var(--ov-glass-border)"}`,
            boxShadow: active
              ? "inset 0 1px 0 rgba(255,255,255,0.28)"
              : "inset 0 1px 0 rgba(255,255,255,0.06)",
            borderRadius: "8px",
            color: "var(--color-ink)",
          }}
          className="flex shrink-0 items-center justify-center font-semibold select-none"
        >
          <span style={{ fontSize: k.label.length > 2 ? "10px" : "13px" }}>
            {k.label}
          </span>
        </div>
      );
    }

    if (isGhost) {
      return (
        <div
          key={k.bit}
          style={{
            width: `${w}px`,
            height: `${keyH}px`,
            marginLeft: ml ? `${ml}px` : undefined,
            backgroundColor: active ? "var(--color-crimson)" : "var(--ov-ghost-bg)",
            border: `1px solid ${active ? "var(--color-crimson-hi)" : "var(--ov-ghost-border)"}`,
            borderRadius: "999px",
            color: active ? "var(--color-accent-ink)" : "var(--color-ink-2)",
          }}
          className="flex shrink-0 items-center justify-center font-medium select-none"
        >
          <span style={{ fontSize: k.label.length > 2 ? "10px" : "12px" }}>
            {k.label}
          </span>
        </div>
      );
    }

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
          borderRadius: "4px",
          color: "var(--color-ink)",
        }}
        className="flex shrink-0 items-center justify-center font-bold tracking-wide select-none"
      >
        <span style={{ fontSize: k.label.length > 2 ? "10px" : "14px" }}>
          {k.label}
        </span>
      </div>
    );
  };

  // Mouse radar dot coordinates (in SVG units around palm center cx=64, cy=136, radius=24)
  const radarCx = 64;
  const radarCy = 136;
  const radarR = isTactile ? 26 : 22;
  const dotX = radarCx + input.mouseX * (radarR - 5);
  const dotY = radarCy + input.mouseY * (radarR - 5);
  const mouseMoving = Math.hypot(input.mouseX, input.mouseY) > 0.08;

  const renderMouse = () => {
    const bodyFill = isSlant
      ? "var(--ov-wire-bg)"
      : isTactile
        ? "url(#chronixMouse3dGrad)"
        : isCrimson
          ? "var(--ov-glass-bg)"
          : isGhost
            ? "var(--ov-ghost-bg)"
            : "var(--ov-arcade-bg)";

    const strokeCol = isSlant
      ? "var(--ov-wire-stroke)"
      : isTactile
        ? "var(--ov-3d-border)"
        : isCrimson
          ? "var(--ov-glass-border)"
          : isGhost
            ? "var(--ov-ghost-border)"
            : "var(--ov-arcade-border)";

    const strokeW = isSlant || isArcade ? 2.4 : 1.5;
    const activeFill = "var(--color-crimson)";
    const activeStroke = "var(--color-accent-hi)";
    const wheelActive = mmb || input.scroll !== 0;

    return (
      <svg
        width="126"
        height="198"
        viewBox="0 0 128 200"
        fill="none"
        aria-label="Live mouse input indicator"
        className="shrink-0 select-none"
      >
        <defs>
          <linearGradient id="chronixMouse3dGrad" x1="0" y1="0" x2="1" y2="1">
            <stop offset="0%" stopColor="var(--ov-3d-mouse-a)" />
            <stop offset="100%" stopColor="var(--ov-3d-mouse-b)" />
          </linearGradient>
        </defs>

        {/* Left Mouse Button (LMB) */}
        <path
          d="M 22 76 L 22 46 C 22 22 38 10 61 10 L 61 50 C 54 50 51 54 51 60 L 51 76 Z"
          fill={lmb ? activeFill : bodyFill}
          stroke={lmb ? activeStroke : strokeCol}
          strokeWidth={strokeW}
          strokeLinejoin="round"
        />

        {/* Right Mouse Button (RMB) */}
        <path
          d="M 106 76 L 106 46 C 106 22 90 10 67 10 L 67 50 C 74 50 77 54 77 60 L 77 76 Z"
          fill={rmb ? activeFill : bodyFill}
          stroke={rmb ? activeStroke : strokeCol}
          strokeWidth={strokeW}
          strokeLinejoin="round"
        />

        {/* Scroll Wheel + Middle Click */}
        <rect
          x="57"
          y="24"
          width="14"
          height="38"
          rx="7"
          fill={wheelActive ? activeFill : bodyFill}
          stroke={wheelActive ? activeStroke : strokeCol}
          strokeWidth={strokeW}
        />
        {input.scroll > 0 && (
          <path d="M 64 16 L 59 22 L 69 22 Z" fill="var(--color-accent)" />
        )}
        {input.scroll < 0 && (
          <path d="M 64 70 L 59 64 L 69 64 Z" fill="var(--color-accent)" />
        )}

        {/* Mouse Palm / Lower Body */}
        <path
          d="M 22 83 L 106 83 L 106 138 C 106 170 89 190 64 190 C 39 190 22 170 22 138 Z"
          fill={bodyFill}
          stroke={isCrimson && mouseMoving ? "var(--color-accent-edge)" : strokeCol}
          strokeWidth={strokeW}
          strokeLinejoin="round"
        />

        {/* Side Thumb Button: Mouse5 (Forward / Upper) */}
        <path
          d="M 12 88 L 19 88 L 19 112 L 12 112 C 9.5 112 8 110 8 107.5 L 8 92.5 C 8 90 9.5 88 12 88 Z"
          fill={m5 ? activeFill : bodyFill}
          stroke={m5 ? activeStroke : strokeCol}
          strokeWidth={isSlant || isArcade ? 2 : 1.4}
        />

        {/* Side Thumb Button: Mouse4 (Back / Lower) */}
        <path
          d="M 12 118 L 19 118 L 19 142 L 12 142 C 9.5 142 8 140 8 137.5 L 8 122.5 C 8 120 9.5 118 12 118 Z"
          fill={m4 ? activeFill : bodyFill}
          stroke={m4 ? activeStroke : strokeCol}
          strokeWidth={isSlant || isArcade ? 2 : 1.4}
        />

        {/* Live Mouse Movement Direction Radar */}
        {showMouseRadar && (
          <g>
            {/* Outer Ring (prominent white ring on Tactile 3D, sleek crimson ring on Chronix) */}
            <circle
              cx={radarCx}
              cy={radarCy}
              r={radarR}
              fill="none"
              stroke={
                isTactile
                  ? "var(--color-ink)"
                  : isCrimson
                    ? "var(--color-accent-edge)"
                    : strokeCol
              }
              strokeWidth={isTactile ? 3 : isSlant || isArcade ? 2 : 1.3}
              opacity={isGhost ? 0.65 : 0.9}
            />

            {/* Subtle Crosshair Axis for Slant Wire & Arcade */}
            {(isSlant || isArcade) && (
              <>
                <line
                  x1={radarCx - radarR + 5}
                  y1={radarCy}
                  x2={radarCx + radarR - 5}
                  y2={radarCy}
                  stroke={strokeCol}
                  strokeWidth="1"
                  opacity="0.35"
                />
                <line
                  x1={radarCx}
                  y1={radarCy - radarR + 5}
                  x2={radarCx}
                  y2={radarCy + radarR - 5}
                  stroke={strokeCol}
                  strokeWidth="1"
                  opacity="0.35"
                />
              </>
            )}

            {/* Directional Vector Line when mouse moves */}
            {mouseMoving && (
              <line
                x1={radarCx}
                y1={radarCy}
                x2={dotX}
                y2={dotY}
                stroke="var(--color-crimson-hi)"
                strokeWidth={isArcade || isSlant ? 2.6 : 2}
                strokeLinecap="round"
              />
            )}

            {/* Live Moving Aim Dot */}
            <circle
              cx={dotX}
              cy={dotY}
              r={mouseMoving ? 5.5 : 4.5}
              fill={mouseMoving ? "var(--color-crimson-hi)" : "var(--color-ink)"}
              stroke={mouseMoving ? "var(--color-ink)" : "none"}
              strokeWidth="1.2"
            />
          </g>
        )}

        {/* Crisp L / R labels for Arcade Contrast */}
        {isArcade && (
          <>
            <text
              x="38"
              y="48"
              textAnchor="middle"
              fill="var(--color-ink)"
              fontSize="11"
              fontWeight="700"
            >
              L
            </text>
            <text
              x="90"
              y="48"
              textAnchor="middle"
              fill="var(--color-ink)"
              fontSize="11"
              fontWeight="700"
            >
              R
            </text>
          </>
        )}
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
      className="inline-flex items-center gap-4 select-none"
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
