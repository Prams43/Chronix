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
  width?: number;
  offset?: number;
}

// Reference Image 1 (NohBoard Slant Wire) exact staggered FPS layout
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
    { label: "", bit: 26, width: 3.1 },
  ],
];

// Reference Image 2 (Tactile 3D) & standard FPS staggered layout
const FULL_ROWS: KeyDef[][] = [
  [
    { label: "1", bit: 1, offset: 0.9 },
    { label: "2", bit: 2 },
    { label: "3", bit: 3 },
    { label: "4", bit: 4 },
    { label: "5", bit: 5 },
  ],
  [
    { label: "tab", bit: 6, width: 1.45 },
    { label: "q", bit: 7 },
    { label: "w", bit: 8 },
    { label: "e", bit: 9 },
    { label: "r", bit: 10 },
    { label: "t", bit: 11 },
  ],
  [
    { label: "caps", bit: 12, width: 1.72 },
    { label: "a", bit: 13 },
    { label: "s", bit: 14 },
    { label: "d", bit: 15 },
    { label: "f", bit: 16 },
    { label: "g", bit: 17 },
  ],
  [
    { label: "shift", bit: 18, width: 2.15 },
    { label: "z", bit: 19 },
    { label: "x", bit: 20 },
    { label: "c", bit: 21 },
    { label: "v", bit: 22 },
  ],
  [
    { label: "ctrl", bit: 24, width: 1.45 },
    { label: "alt", bit: 25, width: 1.35, offset: 0.9 },
    { label: "space", bit: 26, width: 2.85 },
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
 * High-precision 5-style Keyboard & Mouse Input Overlay preview widget.
 * Matches the GPU Direct2D + DirectWrite recorded output 1-to-1.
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
  const isSlant = styleId === "slant-wire";
  const isTactile = styleId === "tactile-3d";
  const isCrimson = styleId === "chronix-crimson";
  const isGhost = styleId === "minimal-ghost";
  const isArcade = styleId === "arcade-contrast";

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

    if (isSlant) {
      return (
        <div
          key={k.bit}
          style={{
            width: `${w}px`,
            height: `${keyH}px`,
            marginLeft: ml ? `${ml}px` : undefined,
            transform: "skewX(-13deg)",
            backgroundColor: active ? "var(--color-crimson)" : "var(--ov-wire-bg)",
            border: `2px solid ${active ? "var(--color-accent-hi)" : "var(--ov-wire-stroke)"}`,
            borderRadius: "4.5px",
            color: "var(--color-ink)",
          }}
          className="flex shrink-0 items-center justify-center font-bold italic tracking-tight select-none"
        >
          <span style={{ fontSize: k.label.length > 2 ? "11.5px" : "16px" }}>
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
            borderRadius: "6px",
            backgroundColor: "var(--ov-3d-base)",
            padding: active ? "4px 3px 2px 3px" : "2.5px 3px 5px 3px",
          }}
          className="flex shrink-0 select-none"
        >
          <div
            style={{
              borderRadius: "4.5px",
              color: "var(--color-ink)",
            }}
            className={`flex h-full w-full items-center justify-center font-semibold ${
              active ? "ov-3d-key-active" : "ov-3d-key"
            }`}
          >
            <span style={{ fontSize: k.label.length > 2 ? "11px" : "14px" }}>
              {k.label}
            </span>
          </div>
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
            border: `1.3px solid ${active ? "var(--color-accent-hi)" : "var(--ov-glass-border)"}`,
            borderRadius: "7.5px",
            color: "var(--color-ink)",
          }}
          className="flex shrink-0 items-center justify-center font-semibold select-none"
        >
          <span style={{ fontSize: k.label.length > 2 ? "10.5px" : "13.5px" }}>
            {k.label.toUpperCase()}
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
            border: `1.2px solid ${active ? "var(--color-crimson-hi)" : "var(--ov-ghost-border)"}`,
            borderRadius: "9px",
            color: active ? "var(--color-accent-ink)" : "var(--color-ink-2)",
          }}
          className="flex shrink-0 items-center justify-center font-medium select-none"
        >
          <span style={{ fontSize: k.label.length > 2 ? "10px" : "12.5px" }}>
            {k.label.toUpperCase()}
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
          borderRadius: "4.5px",
          color: "var(--color-ink)",
        }}
        className="flex shrink-0 items-center justify-center font-bold tracking-wide select-none"
      >
        <span style={{ fontSize: k.label.length > 2 ? "10.5px" : "14px" }}>
          {k.label.toUpperCase()}
        </span>
      </div>
    );
  };

  const mouseMoving = Math.hypot(input.mouseX, input.mouseY) > 0.08;
  const wheelActive = mmb || input.scroll !== 0;

  const renderTaperedMouse = () => {
    const bodyFill = isSlant
      ? "var(--ov-wire-bg)"
      : isCrimson
        ? "var(--ov-glass-bg)"
        : "var(--ov-arcade-bg)";
    const strokeCol = isSlant
      ? "var(--ov-wire-stroke)"
      : isCrimson
        ? "var(--ov-glass-border)"
        : "var(--ov-arcade-border)";
    const strokeW = isSlant || isArcade ? 2.4 : 1.6;
    const activeFill = "var(--color-crimson)";
    const activeStroke = "var(--color-accent-hi)";
    const rcx = 70;
    const rcy = 140;
    const rr = 25;
    const dotX = rcx + input.mouseX * (rr - 6);
    const dotY = rcy + input.mouseY * (rr - 6);

    return (
      <svg
        width="138"
        height="200"
        viewBox="0 0 138 200"
        fill="none"
        aria-label="Live tapered mouse indicator"
        className="shrink-0 select-none"
      >
        {/* Left Mouse Button wrapping around central scroll notch */}
        <path
          d="M 24 14 C 26 9 32 6 42 6 L 64 6 L 64 32 C 56 32 53 37 53 44 L 53 66 C 53 74 50 78 44 78 L 16 78 C 11 78 10 74 11.5 67 Z"
          fill={lmb ? activeFill : bodyFill}
          stroke={lmb ? activeStroke : strokeCol}
          strokeWidth={strokeW}
          strokeLinejoin="round"
        />
        {/* Right Mouse Button */}
        <path
          d="M 112 14 C 110 9 104 6 94 6 L 72 6 L 72 32 C 80 32 83 37 83 44 L 83 66 C 83 74 86 78 92 78 L 120 78 C 125 78 126 74 124.5 67 Z"
          fill={rmb ? activeFill : bodyFill}
          stroke={rmb ? activeStroke : strokeCol}
          strokeWidth={strokeW}
          strokeLinejoin="round"
        />
        {/* Scroll Wheel */}
        <rect
          x="60"
          y="38"
          width="16"
          height="38"
          rx="7.5"
          fill={wheelActive ? activeFill : bodyFill}
          stroke={wheelActive ? activeStroke : strokeCol}
          strokeWidth={strokeW}
        />
        {/* Lower Tapered Palm Body with Recessed Left Thumb Pocket */}
        <path
          d="M 16 84 L 120 84 C 125 84 125.5 89 124 96 L 110 180 C 108.5 187.5 103 191 95 191 L 41 191 C 33 191 28 187.5 26.5 180 L 22.5 152 L 30.5 152 C 33.5 152 34.5 149.5 34 146 L 27 100 C 26 95 22.5 93 18 93 L 13 93 C 11 89 12.5 84 16 84 Z"
          fill={bodyFill}
          stroke={isCrimson && mouseMoving ? "var(--color-accent-edge)" : strokeCol}
          strokeWidth={strokeW}
          strokeLinejoin="round"
        />
        {/* Flush Angled Side Thumb Buttons M5 & M4 */}
        <polygon
          points="11.5,99 21,99 23.6,121 14.1,121"
          fill={m5 ? activeFill : bodyFill}
          stroke={m5 ? activeStroke : strokeCol}
          strokeWidth={strokeW * 0.85}
          strokeLinejoin="round"
        />
        <polygon
          points="14.5,126 24,126 26.6,148 17.1,148"
          fill={m4 ? activeFill : bodyFill}
          stroke={m4 ? activeStroke : strokeCol}
          strokeWidth={strokeW * 0.85}
          strokeLinejoin="round"
        />
        {isArcade && (
          <>
            <text x="34" y="45" textAnchor="middle" fill="var(--color-ink)" fontSize="12" fontWeight="700">
              L
            </text>
            <text x="102" y="45" textAnchor="middle" fill="var(--color-ink)" fontSize="12" fontWeight="700">
              R
            </text>
          </>
        )}
        {showMouseRadar && (
          <g>
            <circle
              cx={rcx}
              cy={rcy}
              r={rr}
              fill="none"
              stroke={isCrimson ? "var(--color-accent-edge)" : strokeCol}
              strokeWidth={isSlant || isArcade ? 2 : 1.5}
            />
            {(isSlant || isArcade) && (
              <>
                <line x1={rcx - rr + 4} y1={rcy} x2={rcx + rr - 4} y2={rcy} stroke={strokeCol} strokeWidth="1" opacity="0.3" />
                <line x1={rcx} y1={rcy - rr + 4} x2={rcx} y2={rcy + rr - 4} stroke={strokeCol} strokeWidth="1" opacity="0.3" />
              </>
            )}
            {mouseMoving && (
              <line x1={rcx} y1={rcy} x2={dotX} y2={dotY} stroke="var(--color-crimson-hi)" strokeWidth="2.4" strokeLinecap="round" />
            )}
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
      </svg>
    );
  };

  const renderErgonomicMouse = () => {
    const rcx = 68;
    const rcy = 142;
    const rr = 31;
    const dotX = rcx + input.mouseX * (rr - 8);
    const dotY = rcy + input.mouseY * (rr - 8);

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
        </defs>
        {/* Flush Side Buttons */}
        <rect
          x="10.5"
          y="66"
          width="7"
          height="25"
          rx="3"
          fill={m5 ? "var(--color-crimson)" : "var(--ov-3d-top)"}
          stroke={m5 ? "var(--color-accent-hi)" : "var(--ov-3d-border)"}
          strokeWidth="1.1"
        />
        <rect
          x="10.5"
          y="95"
          width="7"
          height="25"
          rx="3"
          fill={m4 ? "var(--color-crimson)" : "var(--ov-3d-top)"}
          stroke={m4 ? "var(--color-accent-hi)" : "var(--ov-3d-border)"}
          strokeWidth="1.1"
        />
        {/* Full Ergonomic DeathAdder / Superlight Contour */}
        <path
          d="M 68 6 C 94 6 116 14 122 32 C 126 54 118 86 120 126 C 122 166 104 194 68 194 C 32 194 14 166 16 126 C 18 86 10 54 14 32 C 20 14 42 6 68 6 Z"
          fill={isGhost ? "var(--ov-ghost-bg)" : "url(#chronixErgoGrad)"}
          stroke={isGhost ? "var(--ov-ghost-border)" : "var(--ov-3d-border)"}
          strokeWidth="1.4"
        />
        {/* LMB / RMB Active Crimson Halves */}
        {lmb && (
          <path
            d="M 64 8 L 64 74 L 16 74 C 13 56 13 42 15.5 32 C 21 15 42 8 64 8 Z"
            fill="var(--color-crimson)"
          />
        )}
        {rmb && (
          <path
            d="M 72 8 C 94 8 115 15 120.5 32 C 123 42 123 56 120 74 L 72 74 Z"
            fill="var(--color-crimson)"
          />
        )}
        {/* Center Button Split Seam */}
        <line
          x1="68"
          y1="7"
          x2="68"
          y2="74"
          stroke={isGhost ? "var(--ov-ghost-border)" : "var(--ov-3d-base)"}
          strokeWidth="1.8"
        />
        {/* Ribbed Scroll Wheel */}
        <rect x="59" y="21" width="18" height="37" rx="7.5" fill="var(--ov-3d-base)" />
        <rect
          x="61.5"
          y="23.5"
          width="13"
          height="32"
          rx="5.5"
          fill={wheelActive ? "var(--color-crimson-hi)" : "var(--ov-3d-top)"}
          stroke={wheelActive ? "var(--color-accent-hi)" : "var(--color-accent-edge)"}
          strokeWidth="1.1"
        />
        {/* Iconic Bold White Circular Aim Radar Ring on Lower Palm */}
        {showMouseRadar && (
          <g>
            <circle
              cx={rcx}
              cy={rcy}
              r={rr}
              fill="none"
              stroke={isGhost ? "var(--ov-ghost-border)" : "var(--color-ink)"}
              strokeWidth={isGhost ? 1.5 : 3.6}
            />
            {mouseMoving && (
              <line x1={rcx} y1={rcy} x2={dotX} y2={dotY} stroke="var(--color-crimson-hi)" strokeWidth="2.4" strokeLinecap="round" />
            )}
            <circle
              cx={dotX}
              cy={dotY}
              r={isGhost ? 4.5 : 6.5}
              fill={mouseMoving ? "var(--color-crimson-hi)" : "var(--color-ink)"}
              stroke={mouseMoving ? "var(--color-ink)" : "none"}
              strokeWidth="1.2"
            />
          </g>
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
      className="inline-flex items-center gap-5 select-none"
    >
      {showKeyboard && (
        <div
          className="flex flex-col"
          style={{
            gap: `${gapPx}px`,
            paddingLeft: isSlant ? "10px" : "0px",
          }}
        >
          {rows.map((row, rowIdx) => (
            <div key={rowIdx} className="flex items-center" style={{ gap: `${gapPx}px` }}>
              {row.map((k) => renderKey(k))}
            </div>
          ))}
        </div>
      )}

      {showMouse && (isTactile || isGhost ? renderErgonomicMouse() : renderTaperedMouse())}
    </div>
  );
};
