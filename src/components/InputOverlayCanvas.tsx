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
  { id: "atk-f1", name: "Panda Ceramic", summary: "Pearl white + matte charcoal mods" },
  { id: "scyrox", name: "Solar Chalk", summary: "Matte white + electric yellow WASD" },
  { id: "wlmouse", name: "Obsidian Gold", summary: "Black magnesium + metallic gold" },
  { id: "razer", name: "Venom Matrix", summary: "Stealth black + neon green LED" },
  { id: "superlight", name: "Arctic Cyan", summary: "Matte black pro + cyan backlit" },
];

export const MOUSE_STYLES: MouseStyleMeta[] = [
  { id: "tapered-wire", name: "Tapered Wire", summary: "Geometric wireframe + crosshair" },
  { id: "ergo-3d", name: "Ergo 3D", summary: "Sculpted 3D + bold aim ring" },
  { id: "chronix-taper", name: "Chronix Taper", summary: "Smoked glass + crimson radar" },
  { id: "ghost-ergo", name: "Ghost Ergo", summary: "Translucent ergonomic outline" },
  { id: "arcade-lr", name: "Arcade L/R", summary: "High-vis tapered with L/R tags" },
  { id: "atk-f1", name: "ATK F1", summary: "Blazing Sky white + nose groove" },
  { id: "scyrox", name: "Scyrox V8", summary: "High rear hump + swirl wheel" },
  { id: "wlmouse", name: "WLMouse Beast X", summary: "Magnesium lattice cutout + gold" },
  { id: "razer", name: "Razer DeathAdder", summary: "Asymmetric ergo + neon green" },
  { id: "superlight", name: "G Pro Superlight", summary: "Smooth oval black + cyan DPI LED" },
];

interface KeyDef {
  label: string;
  bit: number;
  width?: number;
  offset?: number;
}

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

function isModifierBit(bit: number): boolean {
  return bit === 6 || bit === 12 || bit === 18 || bit === 24 || bit === 25 || bit === 26;
}

function isWasdBit(bit: number): boolean {
  return bit === 8 || bit === 13 || bit === 14 || bit === 15;
}

/**
 * High-precision 10x10 Mix-and-Match Keyboard & Mouse Input Overlay preview widget.
 * Includes 5 Chronix originals + 5 Pro Brand Editions (ATK F1, Scyrox, WLMouse, Razer, Superlight).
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
  const mouseMoving = Math.hypot(input.mouseX, input.mouseY) > 0.08;
  const wheelActive = mmb || input.scroll !== 0;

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

      case "arcade-contrast":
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

      case "atk-f1": {
        const isMod = isModifierBit(k.bit);
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              borderRadius: "5.5px",
              backgroundColor: isMod ? "var(--ov-3d-base)" : "var(--ov-arctic-housing)",
              padding: active ? "4px 2.5px 2px 2.5px" : "2px 2.5px 4.5px 2.5px",
            }}
            className="flex shrink-0 select-none"
          >
            <div
              style={{
                borderRadius: "4px",
                background: active
                  ? "var(--ov-atk-active)"
                  : isMod
                    ? "linear-gradient(180deg, var(--ov-atk-mod-top), var(--ov-atk-mod-bot))"
                    : "linear-gradient(180deg, var(--ov-arctic-top), var(--ov-arctic-bot))",
                color: active || isMod ? "var(--color-accent-ink)" : "var(--ov-arctic-ink)",
              }}
              className="flex h-full w-full items-center justify-center font-bold"
            >
              <span style={{ fontSize: fs }}>{label}</span>
            </div>
          </div>
        );
      }

      case "scyrox": {
        const isWasd = isWasdBit(k.bit);
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              borderRadius: "6px",
              backgroundColor: "var(--ov-3d-base)",
              padding: active ? "4px 2.5px 2px 2.5px" : "2px 2.5px 4.5px 2.5px",
            }}
            className="flex shrink-0 select-none"
          >
            <div
              style={{
                borderRadius: "4.5px",
                backgroundColor: active
                  ? "var(--ov-scyrox-yellow)"
                  : isWasd
                    ? "var(--ov-scyrox-wasd)"
                    : "var(--ov-scyrox-bg)",
                border: isWasd && !active ? "1.5px solid var(--ov-scyrox-yellow-edge)" : "none",
                color: "var(--ov-arctic-ink)",
              }}
              className="flex h-full w-full items-center justify-center font-bold"
            >
              <span style={{ fontSize: fs }}>{label}</span>
            </div>
          </div>
        );
      }

      case "wlmouse":
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              clipPath:
                "polygon(5.5px 0, calc(100% - 5.5px) 0, 100% 5.5px, 100% calc(100% - 5.5px), calc(100% - 5.5px) 100%, 5.5px 100%, 0 calc(100% - 5.5px), 0 5.5px)",
              backgroundColor: active ? "var(--ov-wl-gold)" : "var(--ov-wl-bg)",
              border: `1.5px solid ${active ? "var(--ov-wl-gold-hi)" : "var(--ov-wl-gold)"}`,
              color: active ? "var(--ov-wl-dark)" : "var(--ov-wl-ink)",
            }}
            className="relative flex shrink-0 items-center justify-center pt-1 font-bold select-none"
          >
            <span
              style={{
                borderLeft: "4px solid transparent",
                borderRight: "4px solid transparent",
                borderTop: `4px solid ${active ? "var(--ov-wl-dark)" : "var(--ov-wl-gold)"}`,
              }}
              className="absolute top-[2px] h-0 w-0"
            />
            <span style={{ fontSize: fs }}>{label}</span>
          </div>
        );

      case "razer":
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              backgroundColor: active ? "var(--ov-razer-green)" : "var(--ov-razer-bg)",
              border: `1.4px solid ${active ? "var(--ov-razer-hi)" : "var(--ov-razer-green)"}`,
              borderRadius: "5px",
              color: active ? "var(--ov-razer-dark)" : "var(--ov-razer-green)",
            }}
            className="relative flex shrink-0 items-center justify-center font-bold select-none"
          >
            <span
              style={{
                backgroundColor: active ? "var(--color-accent-ink)" : "var(--ov-razer-green)",
              }}
              className="absolute right-1.5 bottom-[2px] left-1.5 h-[2px]"
            />
            <span style={{ fontSize: fs }}>{label}</span>
          </div>
        );

      default:
        // superlight / G Pro X
        return (
          <div
            key={k.bit}
            style={{
              width: `${w}px`,
              height: `${keyH}px`,
              marginLeft: ml ? `${ml}px` : undefined,
              borderRadius: "5.5px",
              backgroundColor: "var(--ov-3d-base)",
              padding: active ? "3.5px 2px 2px 2px" : "2px 2px 4.5px 2px",
            }}
            className="flex shrink-0 select-none"
          >
            <div
              style={{
                borderRadius: "4.5px",
                backgroundColor: active ? "var(--ov-gpro-cyan)" : "var(--ov-gpro-top)",
                border: `1.2px solid ${active ? "var(--ov-gpro-hi)" : "var(--ov-gpro-cyan)"}`,
                color: active ? "var(--ov-gpro-dark)" : "var(--ov-gpro-cyan)",
              }}
              className="flex h-full w-full items-center justify-center font-bold"
            >
              <span style={{ fontSize: fs }}>{label}</span>
            </div>
          </div>
        );
    }
  };

  const renderRadar = (
    rcx: number,
    rcy: number,
    rr: number,
    ringCol: string,
    accentCol: string,
    dotIdle: string,
    activeStroke: string,
    boldRing: boolean,
    crosshair: boolean
  ) => {
    if (!showMouseRadar) return null;
    const travel = rr - (boldRing ? 8 : 6);
    const dotX = rcx + input.mouseX * travel;
    const dotY = rcy + input.mouseY * travel;
    return (
      <g>
        <circle cx={rcx} cy={rcy} r={rr} fill="none" stroke={ringCol} strokeWidth={boldRing ? 3.2 : 1.9} />
        {crosshair && (
          <>
            <line x1={rcx - rr + 4} y1={rcy} x2={rcx + rr - 4} y2={rcy} stroke={ringCol} strokeWidth="1" opacity="0.32" />
            <line x1={rcx} y1={rcy - rr + 4} x2={rcx} y2={rcy + rr - 4} stroke={ringCol} strokeWidth="1" opacity="0.32" />
          </>
        )}
        {mouseMoving && (
          <line x1={rcx} y1={rcy} x2={dotX} y2={dotY} stroke={accentCol} strokeWidth="2.4" strokeLinecap="round" />
        )}
        <circle
          cx={dotX}
          cy={dotY}
          r={boldRing ? 6 : mouseMoving ? 5.4 : 4.5}
          fill={mouseMoving ? accentCol : dotIdle}
          stroke={mouseMoving ? activeStroke : "none"}
          strokeWidth="1.2"
        />
      </g>
    );
  };

  const renderMouse = () => {
    // 1, 3, 5: Original Tapered Wire / Chronix Taper / Arcade L/R
    if (
      mouseStyle === "tapered-wire" ||
      mouseStyle === "chronix-taper" ||
      mouseStyle === "arcade-lr"
    ) {
      const isWire = mouseStyle === "tapered-wire";
      const isCrimson = mouseStyle === "chronix-taper";
      const isArcade = mouseStyle === "arcade-lr";
      const fillIdle = isWire
        ? "var(--ov-wire-bg)"
        : isCrimson
          ? "var(--ov-glass-bg)"
          : "var(--ov-arcade-bg)";
      const strokeIdle = isWire
        ? "var(--ov-wire-stroke)"
        : isCrimson
          ? "var(--ov-glass-border)"
          : "var(--ov-arcade-border)";
      const sw = isWire || isArcade ? 2.3 : 1.6;
      return (
        <svg width="138" height="200" viewBox="0 0 138 200" fill="none" aria-label="Live mouse indicator" className="shrink-0 select-none">
          <path d="M 24 14 C 26 9 32 6 42 6 L 64 6 L 64 32 C 56 32 53 37 53 44 L 53 66 C 53 74 50 78 44 78 L 16 78 C 11 78 10 74 11.5 67 Z" fill={lmb ? "var(--color-crimson)" : fillIdle} stroke={lmb ? "var(--color-accent-hi)" : strokeIdle} strokeWidth={sw} strokeLinejoin="round" />
          <path d="M 112 14 C 110 9 104 6 94 6 L 72 6 L 72 32 C 80 32 83 37 83 44 L 83 66 C 83 74 86 78 92 78 L 120 78 C 125 78 126 74 124.5 67 Z" fill={rmb ? "var(--color-crimson)" : fillIdle} stroke={rmb ? "var(--color-accent-hi)" : strokeIdle} strokeWidth={sw} strokeLinejoin="round" />
          <rect x="60" y="38" width="16" height="38" rx="7.5" fill={wheelActive ? "var(--color-crimson)" : fillIdle} stroke={wheelActive ? "var(--color-accent-hi)" : strokeIdle} strokeWidth={sw} />
          <path d="M 16 84 L 120 84 C 125 84 125.5 89 124 96 L 110 180 C 108.5 187.5 103 191 95 191 L 41 191 C 33 191 28 187.5 26.5 180 L 22.5 152 L 30.5 152 C 33.5 152 34.5 149.5 34 146 L 27 100 C 26 95 22.5 93 18 93 L 13 93 C 11 89 12.5 84 16 84 Z" fill={fillIdle} stroke={strokeIdle} strokeWidth={sw} strokeLinejoin="round" />
          <polygon points="11.5,99 21,99 23.6,121 14.1,121" fill={m5 ? "var(--color-crimson)" : fillIdle} stroke={m5 ? "var(--color-accent-hi)" : strokeIdle} strokeWidth={sw * 0.85} strokeLinejoin="round" />
          <polygon points="14.5,126 24,126 26.6,148 17.1,148" fill={m4 ? "var(--color-crimson)" : fillIdle} stroke={m4 ? "var(--color-accent-hi)" : strokeIdle} strokeWidth={sw * 0.85} strokeLinejoin="round" />
          {isArcade && (
            <>
              <text x="34" y="45" textAnchor="middle" fill="var(--color-ink)" fontSize="12" fontWeight="700">L</text>
              <text x="102" y="45" textAnchor="middle" fill="var(--color-ink)" fontSize="12" fontWeight="700">R</text>
            </>
          )}
          {renderRadar(70, 140, 25, isCrimson ? "var(--color-accent-edge)" : "var(--ov-wire-stroke)", "var(--color-crimson-hi)", "var(--color-ink)", "var(--color-accent-hi)", false, isWire || isArcade)}
        </svg>
      );
    }

    // 2 & 4: Original Ergo 3D & Ghost Ergo
    if (mouseStyle === "ergo-3d" || mouseStyle === "ghost-ergo") {
      const isGhost = mouseStyle === "ghost-ergo";
      return (
        <svg width="138" height="200" viewBox="0 0 138 200" fill="none" aria-label="Live ergonomic mouse indicator" className="shrink-0 select-none">
          <defs>
            <linearGradient id="chronixErgoGrad" x1="0" y1="0" x2="1" y2="0.15">
              <stop offset="0%" stopColor="var(--ov-3d-base)" />
              <stop offset="30%" stopColor="var(--ov-3d-mouse-a)" />
              <stop offset="65%" stopColor="var(--ov-3d-top)" />
              <stop offset="100%" stopColor="var(--ov-3d-mouse-b)" />
            </linearGradient>
          </defs>
          <rect x="10.5" y="66" width="7" height="25" rx="3" fill={m5 ? "var(--color-crimson)" : "var(--ov-3d-top)"} />
          <rect x="10.5" y="95" width="7" height="25" rx="3" fill={m4 ? "var(--color-crimson)" : "var(--ov-3d-top)"} />
          <path d="M 68 6 C 94 6 116 14 122 32 C 126 54 118 86 120 126 C 122 166 104 194 68 194 C 32 194 14 166 16 126 C 18 86 10 54 14 32 C 20 14 42 6 68 6 Z" fill={isGhost ? "var(--ov-ghost-bg)" : "url(#chronixErgoGrad)"} stroke={isGhost ? "var(--ov-ghost-border)" : "var(--ov-3d-border)"} strokeWidth="1.4" />
          {lmb && <path d="M 64 8 L 64 74 L 16 74 C 13 56 13 42 15.5 32 C 21 15 42 8 64 8 Z" fill="var(--color-crimson)" />}
          {rmb && <path d="M 72 8 C 94 8 115 15 120.5 32 C 123 42 123 56 120 74 L 72 74 Z" fill="var(--color-crimson)" />}
          <line x1="68" y1="7" x2="68" y2="74" stroke={isGhost ? "var(--ov-ghost-border)" : "var(--ov-3d-base)"} strokeWidth="1.8" />
          <rect x="61.5" y="23.5" width="13" height="32" rx="5.5" fill={wheelActive ? "var(--color-crimson-hi)" : "var(--ov-3d-top)"} stroke="var(--color-accent-edge)" strokeWidth="1.2" />
          {renderRadar(68, 142, 30, isGhost ? "var(--ov-ghost-border)" : "var(--color-ink)", "var(--color-crimson-hi)", "var(--color-ink)", "var(--color-accent-hi)", !isGhost, false)}
        </svg>
      );
    }

    // 6: ATK Blazing Sky F1 White (accurate nose trough + tapered waist + curved black side buttons)
    if (mouseStyle === "atk-f1") {
      return (
        <svg width="138" height="200" viewBox="0 0 138 200" fill="none" aria-label="ATK F1 mouse indicator" className="shrink-0 select-none">
          <defs>
            <linearGradient id="chronixAtkGrad" x1="0" y1="0.2" x2="1" y2="0.8">
              <stop offset="0%" stopColor="var(--ov-arctic-bot)" />
              <stop offset="35%" stopColor="var(--ov-arctic-top)" />
              <stop offset="100%" stopColor="var(--ov-arctic-housing)" />
            </linearGradient>
          </defs>
          <rect x="14" y="61" width="6.5" height="25" rx="2.5" fill={m5 ? "var(--ov-atk-active)" : "var(--ov-3d-base)"} />
          <rect x="14" y="91" width="6.5" height="25" rx="2.5" fill={m4 ? "var(--ov-atk-active)" : "var(--ov-3d-base)"} />
          <path d="M 68 6 C 90 6 111 12 115.5 28 C 118 56 115 92 119.5 134 C 122.5 168 102 194 68 194 C 34 194 13.5 168 16.5 134 C 21 92 18 56 20.5 28 C 25 12 46 6 68 6 Z" fill="url(#chronixAtkGrad)" stroke="var(--ov-arctic-housing)" strokeWidth="1.3" />
          <rect x="61.5" y="6.5" width="13" height="17.5" fill="var(--ov-arctic-bot)" />
          {lmb && <path d="M 61.5 7 L 61.5 56 L 66.5 56 L 66.5 85 L 23 85 L 21 29 C 26 13 44 7 61.5 7 Z" fill="var(--ov-atk-active)" />}
          {rmb && <path d="M 74.5 7 C 92 7 110 13 115 29 L 113 85 L 69.5 85 L 69.5 56 L 74.5 56 Z" fill="var(--ov-atk-active)" />}
          <line x1="61.5" y1="6.5" x2="61.5" y2="22" stroke="var(--ov-arctic-ink)" strokeWidth="1.2" />
          <line x1="74.5" y1="6.5" x2="74.5" y2="22" stroke="var(--ov-arctic-ink)" strokeWidth="1.2" />
          <line x1="68" y1="54" x2="68" y2="85.5" stroke="var(--ov-arctic-ink)" strokeWidth="1.6" />
          <path d="M 21 24 L 20.5 78 C 20.5 83.5 24 85.5 29.5 85.5 L 106.5 85.5 C 112 85.5 115.5 83.5 115.5 78 L 115 24" stroke="var(--ov-arctic-ink)" strokeWidth="1.4" strokeLinecap="round" fill="none" />
          <rect x="60" y="20.5" width="16" height="33" rx="5.5" fill={wheelActive ? "var(--ov-atk-active)" : "var(--ov-3d-base)"} />
          {renderRadar(68, 140, 28, "var(--ov-arctic-ink)", "var(--ov-atk-active)", "var(--ov-arctic-ink)", "var(--color-accent-hi)", true, false)}
        </svg>
      );
    }

    // 7: Scyrox V8 White
    if (mouseStyle === "scyrox") {
      return (
        <svg width="138" height="200" viewBox="0 0 138 200" fill="none" aria-label="Scyrox V8 mouse indicator" className="shrink-0 select-none">
          <defs>
            <linearGradient id="chronixScyroxGrad" x1="0.1" y1="0.1" x2="0.9" y2="0.9">
              <stop offset="0%" stopColor="var(--ov-arctic-top)" />
              <stop offset="60%" stopColor="var(--ov-scyrox-bg)" />
              <stop offset="100%" stopColor="var(--ov-arctic-housing)" />
            </linearGradient>
          </defs>
          <rect x="11.5" y="66" width="6.5" height="25" rx="2.5" fill={m5 ? "var(--ov-scyrox-yellow)" : "var(--ov-3d-base)"} />
          <rect x="11.5" y="98" width="6.5" height="25" rx="2.5" fill={m4 ? "var(--ov-scyrox-yellow)" : "var(--ov-3d-base)"} />
          <path d="M 68 6 C 96 6 112 15 116 34 C 119 66 122 102 123 138 C 124 174 100 195 68 195 C 36 195 12 174 13 138 C 14 102 17 66 20 34 C 24 15 40 6 68 6 Z" fill="url(#chronixScyroxGrad)" stroke="var(--ov-arctic-housing)" strokeWidth="1.3" />
          {lmb && <path d="M 65.5 7 L 65.5 92 L 20 92 L 21 34 C 25 15 42 7 65.5 7 Z" fill="var(--ov-scyrox-yellow)" />}
          {rmb && <path d="M 70.5 7 C 94 7 111 15 115 34 L 116 92 L 70.5 92 Z" fill="var(--ov-scyrox-yellow)" />}
          <line x1="68" y1="6.5" x2="68" y2="93" stroke="var(--ov-arctic-ink)" strokeWidth="1.5" />
          <path d="M 20.5 26 L 19 86 C 19 91.5 22.5 93 29 93 L 107 93 C 113.5 93 117 91.5 117 86 L 115.5 26" stroke="var(--ov-arctic-ink)" strokeWidth="1.3" strokeLinecap="round" fill="none" />
          <rect x="59" y="24" width="18" height="36" rx="6.5" fill={wheelActive ? "var(--ov-scyrox-yellow)" : "var(--ov-3d-base)"} />
          <line x1="61.5" y1="31.5" x2="74.5" y2="27.5" stroke="var(--ov-3d-border)" strokeWidth="1.4" strokeLinecap="round" />
          <line x1="61.5" y1="39" x2="74.5" y2="35" stroke="var(--ov-3d-border)" strokeWidth="1.4" strokeLinecap="round" />
          <line x1="61.5" y1="46.5" x2="74.5" y2="42.5" stroke="var(--ov-3d-border)" strokeWidth="1.4" strokeLinecap="round" />
          <line x1="61.5" y1="54" x2="74.5" y2="50" stroke="var(--ov-3d-border)" strokeWidth="1.4" strokeLinecap="round" />
          {renderRadar(68, 144, 28, "var(--ov-arctic-ink)", "var(--ov-scyrox-yellow-edge)", "var(--ov-arctic-ink)", "var(--ov-arctic-ink)", true, false)}
        </svg>
      );
    }

    // 8: WLMouse Beast X Black & Gold Magnesium Cutout Shell
    if (mouseStyle === "wlmouse") {
      return (
        <svg width="138" height="200" viewBox="0 0 138 200" fill="none" aria-label="WLMouse Beast X indicator" className="shrink-0 select-none">
          <defs>
            <linearGradient id="chronixWlGrad" x1="0" y1="0.2" x2="1" y2="0.8">
              <stop offset="0%" stopColor="var(--ov-wl-bg)" />
              <stop offset="35%" stopColor="var(--ov-wl-top)" />
              <stop offset="100%" stopColor="var(--ov-3d-base)" />
            </linearGradient>
          </defs>
          <rect x="12" y="66" width="6.5" height="23" rx="2" fill={m5 ? "var(--ov-wl-gold-hi)" : "var(--ov-wl-gold)"} />
          <rect x="12" y="94" width="6.5" height="23" rx="2" fill={m4 ? "var(--ov-wl-gold-hi)" : "var(--ov-wl-gold)"} />
          <path d="M 60 6 L 76 6 L 82 10 L 116 26 C 122 48 116 88 120 128 C 124 166 102 194 68 194 C 34 194 12 166 16 128 C 20 88 14 48 20 26 L 54 10 Z" fill="url(#chronixWlGrad)" stroke="var(--ov-wl-gold)" strokeWidth="1.5" strokeLinejoin="round" />
          {lmb && <path d="M 62 8 L 62 92 L 19 84 L 20 26 L 54 10 Z" fill="var(--ov-wl-gold)" />}
          {rmb && <path d="M 74 8 L 82 10 L 116 26 L 117 84 L 74 92 Z" fill="var(--ov-wl-gold)" />}
          {/* Geometric Beast X magnesium exoskeleton lattice cutouts */}
          <polygon points="23,62 50,56 36,82" fill="var(--ov-wl-hole)" />
          <polygon points="43,85 56,59 61,88" fill="var(--ov-wl-hole)" />
          <polygon points="113,62 86,56 100,82" fill="var(--ov-wl-hole)" />
          <polygon points="93,85 80,59 75,88" fill="var(--ov-wl-hole)" />
          <polygon points="22,99 45,105 39,134 21,122" fill="var(--ov-wl-hole)" />
          <polygon points="114,99 91,105 97,134 115,122" fill="var(--ov-wl-hole)" />
          <polygon points="22,144 39,143 44,174 27,166" fill="var(--ov-wl-hole)" />
          <polygon points="114,144 97,143 92,174 109,166" fill="var(--ov-wl-hole)" />
          <polygon points="48,181 88,181 82,189 54,189" fill="var(--ov-wl-hole)" />
          <line x1="68" y1="10" x2="68" y2="98" stroke="var(--ov-wl-hole)" strokeWidth="1.8" />
          <path d="M 19 84 C 42 98 94 98 117 84" stroke="var(--ov-wl-hole)" strokeWidth="1.6" fill="none" />
          <rect x="59" y="22" width="18" height="36" rx="6.5" fill="var(--ov-wl-hole)" />
          <rect x="61.5" y="24.5" width="13" height="31" rx="5" fill={wheelActive ? "var(--ov-wl-gold-hi)" : "var(--ov-wl-bg)"} stroke="var(--ov-wl-gold)" strokeWidth="1.8" />
          <polygon points="61,102 75,102 68,114" fill="var(--ov-wl-gold)" />
          {renderRadar(68, 148, 26, "var(--ov-wl-gold)", "var(--ov-wl-gold-hi)", "var(--ov-wl-ink)", "var(--ov-wl-gold-hi)", false, true)}
        </svg>
      );
    }

    // 9: Razer DeathAdder Black & Neon Green
    if (mouseStyle === "razer") {
      return (
        <svg width="138" height="200" viewBox="0 0 138 200" fill="none" aria-label="Razer DeathAdder mouse indicator" className="shrink-0 select-none">
          <defs>
            <linearGradient id="chronixRazerGrad" x1="0" y1="0.2" x2="1" y2="0.8">
              <stop offset="0%" stopColor="var(--ov-razer-bg)" />
              <stop offset="32%" stopColor="var(--ov-razer-top)" />
              <stop offset="100%" stopColor="var(--ov-3d-base)" />
            </linearGradient>
          </defs>
          <line x1="68" y1="2" x2="68" y2="12" stroke="var(--ov-razer-top)" strokeWidth="4" />
          <rect x="12" y="66" width="7" height="25" rx="2.5" fill={m5 ? "var(--ov-razer-green)" : "var(--ov-razer-bg)"} />
          <rect x="12" y="96" width="7" height="25" rx="2.5" fill={m4 ? "var(--ov-razer-green)" : "var(--ov-razer-bg)"} />
          <path d="M 60 9 L 76 9 C 96 10 118 16 126 29 C 123 56 114 86 118 128 C 121 168 100 194 66 194 C 32 194 16 166 19 124 C 22 82 13 52 10 23 C 20 12 40 9 60 9 Z" fill="url(#chronixRazerGrad)" stroke="var(--ov-razer-green)" strokeWidth="1.3" strokeLinejoin="round" />
          {lmb && <path d="M 64 10 L 64 78 L 17 78 C 14 56 11 40 10.5 26 C 20 14 40 10 64 10 Z" fill="var(--ov-razer-green)" />}
          {rmb && <path d="M 72 10 C 96 10 116 14 125.5 26 C 125 40 122 56 119 78 L 72 78 Z" fill="var(--ov-razer-green)" />}
          <line x1="68" y1="10" x2="68" y2="96" stroke="var(--ov-wl-hole)" strokeWidth="1.8" />
          <rect x="59" y="22" width="18" height="36" rx="6.5" fill="var(--ov-wl-hole)" />
          <rect x="60.5" y="24.5" width="2.5" height="31" fill="var(--ov-razer-green)" />
          <rect x="73" y="24.5" width="2.5" height="31" fill="var(--ov-razer-green)" />
          <rect x="63" y="24.5" width="10" height="31" rx="3.5" fill={wheelActive ? "var(--ov-razer-green)" : "var(--ov-razer-bg)"} />
          {renderRadar(68, 144, 29, "var(--ov-razer-green)", "var(--ov-razer-hi)", "var(--ov-razer-green)", "var(--ov-razer-hi)", true, false)}
        </svg>
      );
    }

    // 10: Logitech G Pro X Superlight 2 Black
    return (
      <svg width="138" height="200" viewBox="0 0 138 200" fill="none" aria-label="Superlight mouse indicator" className="shrink-0 select-none">
        <defs>
          <linearGradient id="chronixGproGrad" x1="0" y1="0.2" x2="1" y2="0.8">
            <stop offset="0%" stopColor="var(--ov-gpro-bg)" />
            <stop offset="32%" stopColor="var(--ov-gpro-top)" />
            <stop offset="100%" stopColor="var(--ov-3d-base)" />
          </linearGradient>
        </defs>
        <rect x="12.5" y="66" width="6.5" height="24" rx="2.5" fill={m5 ? "var(--ov-gpro-cyan)" : "var(--ov-gpro-bg)"} />
        <rect x="12.5" y="95" width="6.5" height="24" rx="2.5" fill={m4 ? "var(--ov-gpro-cyan)" : "var(--ov-gpro-bg)"} />
        <path d="M 68 6 C 98 6 116 22 118 48 C 120 80 116 102 119 134 C 122 168 100 194 68 194 C 36 194 14 168 17 134 C 20 102 16 80 18 48 C 20 22 38 6 68 6 Z" fill="url(#chronixGproGrad)" stroke="var(--ov-ghost-border)" strokeWidth="1.4" />
        {lmb && <path d="M 65.5 7 L 65.5 86 L 22 86 L 20 44 C 22 22 39 7 65.5 7 Z" fill="var(--ov-gpro-cyan)" />}
        {rmb && <path d="M 70.5 7 C 97 7 114 22 116 44 L 114 86 L 70.5 86 Z" fill="var(--ov-gpro-cyan)" />}
        <line x1="68" y1="6.5" x2="68" y2="87" stroke="var(--ov-wl-hole)" strokeWidth="1.6" />
        <path d="M 20.5 32 L 22 82 C 22.5 86 26 87.5 31 87.5 L 105 87.5 C 110 87.5 113.5 86 114 82 L 115.5 32" stroke="var(--ov-wl-hole)" strokeWidth="1.4" strokeLinecap="round" fill="none" />
        <rect x="59.5" y="24" width="17" height="34" rx="6.5" fill="var(--ov-wl-hole)" />
        <rect x="61.5" y="26.5" width="2.3" height="29" fill="var(--ov-gpro-silver)" />
        <rect x="72.2" y="26.5" width="2.3" height="29" fill="var(--ov-gpro-silver)" />
        <rect x="63.5" y="26.5" width="9" height="29" rx="3" fill={wheelActive ? "var(--ov-gpro-cyan)" : "var(--ov-gpro-bg)"} />
        <circle cx="68" cy="99" r="5" fill="var(--ov-gpro-cyan)" opacity="0.35" />
        <circle cx="68" cy="99" r="2.5" fill="var(--ov-gpro-hi)" />
        {showMouseRadar ? (
          renderRadar(68, 146, 28, "var(--ov-gpro-silver)", "var(--ov-gpro-cyan)", "var(--ov-gpro-hi)", "var(--ov-gpro-hi)", true, false)
        ) : (
          <text x="68" y="154" textAnchor="middle" fill="var(--ov-gpro-silver)" fontSize="28" fontWeight="700" opacity="0.72">
            G
          </text>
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
