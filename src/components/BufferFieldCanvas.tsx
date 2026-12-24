import React, { useEffect, useRef } from "react";

interface Props {
  fillFraction: number;
  isRecording: boolean;
}

interface CloudPoint {
  xNorm: number;
  zNorm: number;
  yBase: number;
  phase: number;
}

/**
 * Vantage point-cloud field representing the circular RAM replay buffer.
 * Points only (no connecting lines, no glow). A sweep plane passes across
 * and lifts touched points toward white; buffered points carry the lime signal
 * when active. Stops immediately under prefers-reduced-motion or hidden tabs.
 */
export const BufferFieldCanvas: React.FC<Props> = ({ fillFraction, isRecording }) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const stateRef = useRef({ fillFraction, isRecording });
  stateRef.current = { fillFraction, isRecording };

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const styles = getComputedStyle(document.documentElement);
    const ptLo = styles.getPropertyValue("--point-lo").trim() || "oklch(42% 0.04 245)";
    const ptMid = styles.getPropertyValue("--point-mid").trim() || "oklch(70% 0.04 232)";
    const ptHi = styles.getPropertyValue("--point-hi").trim() || "oklch(96% 0.02 215)";
    const ptAccent = styles.getPropertyValue("--color-accent").trim() || "oklch(89% 0.19 126)";

    // Deterministic terrain ridge cloud (no random flicker)
    const cols = 48;
    const rows = 14;
    const points: CloudPoint[] = [];
    for (let r = 0; r < rows; r++) {
      const zNorm = r / (rows - 1);
      for (let c = 0; c < cols; c++) {
        const xNorm = c / (cols - 1);
        const ridge =
          Math.sin(xNorm * Math.PI * 3.1 + zNorm * 1.9) * 0.34 +
          Math.cos(xNorm * Math.PI * 6.2 - zNorm * 2.8) * 0.18 +
          Math.sin((xNorm + zNorm) * Math.PI * 2.2) * 0.14;
        points.push({
          xNorm,
          zNorm,
          yBase: ridge,
          phase: xNorm * 4.5 + zNorm * 2.1,
        });
      }
    }

    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    let rafId = 0;
    let width = 0;
    let height = 0;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);

    const resize = () => {
      const rect = canvas.getBoundingClientRect();
      width = Math.max(1, Math.floor(rect.width));
      height = Math.max(1, Math.floor(rect.height));
      canvas.width = Math.floor(width * dpr);
      canvas.height = Math.floor(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };

    const drawFrame = (timeMs: number) => {
      ctx.clearRect(0, 0, width, height);

      const { fillFraction: fill, isRecording: live } = stateRef.current;
      // Sweep plane travels left-to-right every 6.8 seconds
      const sweepNorm = reducedMotion ? 0.42 : (timeMs % 6800) / 6800;
      const drift = reducedMotion ? 0 : timeMs * 0.00055;

      const padX = 18;
      const usableW = Math.max(1, width - padX * 2);
      const centerY = height * 0.56;
      const ampY = height * 0.25;

      for (let i = 0; i < points.length; i++) {
        const p = points[i];
        // Slight perspective convergence from back row (z=0) to front row (z=1)
        const depth = 0.68 + p.zNorm * 0.32;
        const x = padX + ((p.xNorm - 0.5) * depth + 0.5) * usableW;
        const wave = Math.sin(p.phase + drift) * (live ? 0.14 : 0.05);
        const elev = p.yBase + wave;
        const y = centerY + (p.zNorm - 0.5) * height * 0.36 - elev * ampY;

        // Soft edge fade into paper
        const edgeFade = Math.min(p.xNorm * 6, (1 - p.xNorm) * 6, 1);
        const depthFade = 0.28 + p.zNorm * 0.72;
        const alpha = edgeFade * depthFade;
        if (alpha <= 0.04) continue;

        const sweepDist = Math.abs(p.xNorm - sweepNorm);
        const inSweep = sweepDist < 0.045;
        const inFilledBuffer = live && p.xNorm <= Math.max(fill, 0.02);

        let color = ptLo;
        if (inSweep) {
          color = ptHi;
        } else if (inFilledBuffer && elev > 0.08) {
          color = ptAccent;
        } else if (elev > 0.22) {
          color = ptHi;
        } else if (elev > -0.04) {
          color = ptMid;
        }

        const radius = (0.95 + p.zNorm * 0.85) * (inSweep ? 1.35 : 1);
        ctx.globalAlpha = inSweep ? Math.min(1, alpha + 0.35) : alpha;
        ctx.fillStyle = color;
        ctx.beginPath();
        ctx.arc(x, y, radius, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.globalAlpha = 1;
    };

    resize();
    const ro = new ResizeObserver(resize);
    ro.observe(canvas);

    if (reducedMotion) {
      drawFrame(0);
      return () => ro.disconnect();
    }

    let running = !document.hidden;
    const loop = (now: number) => {
      if (!running) return;
      drawFrame(now);
      rafId = window.requestAnimationFrame(loop);
    };

    const onVisibility = () => {
      running = !document.hidden;
      if (running) {
        rafId = window.requestAnimationFrame(loop);
      } else {
        window.cancelAnimationFrame(rafId);
      }
    };

    document.addEventListener("visibilitychange", onVisibility);
    if (running) {
      rafId = window.requestAnimationFrame(loop);
    }

    return () => {
      running = false;
      window.cancelAnimationFrame(rafId);
      document.removeEventListener("visibilitychange", onVisibility);
      ro.disconnect();
    };
  }, []);

  return (
    <canvas
      ref={canvasRef}
      aria-hidden="true"
      className="block h-full w-full"
    />
  );
};
