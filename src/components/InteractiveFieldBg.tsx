import React, { useEffect, useRef } from "react";

interface Particle {
  /** Base normalized position (0..1) */
  bx: number;
  by: number;
  /** Current spring offset from base in CSS px */
  ox: number;
  oy: number;
  /** Velocity in CSS px / frame */
  vx: number;
  vy: number;
  /** Depth layer 0 (far) .. 1 (near) */
  depth: number;
  /** Organic drift phase */
  phase: number;
  /** Individual drift cadence */
  speed: number;
}

interface Pulse {
  x: number;
  y: number;
  birthMs: number;
}

/**
 * Global interactive spatial micro-particle field mounted behind all sections.
 * Anti-AI-slop discipline:
 * - Points only: zero spiderweb connecting lines, zero blurry neon blobs, zero grid floors.
 * - Subtle depth parallax + smooth magnetic spring displacement + click wavefront in Leica crimson.
 * - Pauses automatically on hidden tabs and freezes into a composed frame under prefers-reduced-motion.
 */
export const InteractiveFieldBg: React.FC = () => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const styles = getComputedStyle(document.documentElement);
    const ptLo = styles.getPropertyValue("--point-lo").trim() || "oklch(44% 0.048 22)";
    const ptMid = styles.getPropertyValue("--point-mid").trim() || "oklch(60% 0.115 24)";
    const ptHi = styles.getPropertyValue("--point-hi").trim() || "oklch(91% 0.035 30)";
    const ptSignal = styles.getPropertyValue("--point-signal").trim() || "oklch(66% 0.22 25)";

    // Deterministic stratified micro-particles across the full viewport
    const cols = 20;
    const rows = 13;
    const particles: Particle[] = [];
    let seed = 4219;
    const rand = () => {
      seed = (seed * 1664525 + 1013904223) >>> 0;
      return seed / 4294967296;
    };

    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        const bx = (c + 0.12 + rand() * 0.76) / cols;
        const by = (r + 0.12 + rand() * 0.76) / rows;
        const depth = 0.22 + rand() * 0.78;
        particles.push({
          bx,
          by,
          ox: 0,
          oy: 0,
          vx: 0,
          vy: 0,
          depth,
          phase: rand() * Math.PI * 2,
          speed: 0.38 + rand() * 0.48,
        });
      }
    }

    const pointer = { x: -9999, y: -9999, nx: 0, ny: 0, active: false };
    const smoothParallax = { x: 0, y: 0 };
    const pulses: Pulse[] = [];
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

    let width = window.innerWidth;
    let height = window.innerHeight;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);

    const resize = () => {
      width = Math.max(1, window.innerWidth);
      height = Math.max(1, window.innerHeight);
      canvas.width = Math.floor(width * dpr);
      canvas.height = Math.floor(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };

    const onPointerMove = (e: MouseEvent) => {
      pointer.x = e.clientX;
      pointer.y = e.clientY;
      pointer.nx = e.clientX / Math.max(1, width) - 0.5;
      pointer.ny = e.clientY / Math.max(1, height) - 0.5;
      pointer.active = true;
    };

    const onPointerLeave = () => {
      pointer.active = false;
      pointer.nx = 0;
      pointer.ny = 0;
    };

    const onPointerDown = (e: MouseEvent) => {
      if (reducedMotion) return;
      pulses.push({ x: e.clientX, y: e.clientY, birthMs: performance.now() });
      if (pulses.length > 3) pulses.shift();
    };

    const draw = (timeMs: number) => {
      ctx.clearRect(0, 0, width, height);

      // Smooth subtle chamber parallax toward pointer
      if (!reducedMotion) {
        smoothParallax.x += (pointer.nx * 14 - smoothParallax.x) * 0.06;
        smoothParallax.y += (pointer.ny * 10 - smoothParallax.y) * 0.06;
      }

      // Calm oblique crimson sweep every 10 seconds
      const sweepPos = reducedMotion ? 0.44 : ((timeMs % 10000) / 10000) * 1.45 - 0.22;
      const influenceRadius = 195;
      const influenceSq = influenceRadius * influenceRadius;

      // Expire completed click wavefronts
      for (let i = pulses.length - 1; i >= 0; i--) {
        if (timeMs - pulses[i].birthMs > 1250) {
          pulses.splice(i, 1);
        }
      }

      for (let i = 0; i < particles.length; i++) {
        const p = particles[i];
        const driftX = reducedMotion
          ? 0
          : Math.sin(timeMs * 0.0003 * p.speed + p.phase) * (9 + p.depth * 11);
        const driftY = reducedMotion
          ? 0
          : Math.cos(timeMs * 0.00024 * p.speed + p.phase * 1.25) * (7 + p.depth * 9);

        const px = -smoothParallax.x * p.depth;
        const py = -smoothParallax.y * p.depth;

        const homeX = p.bx * width + driftX + px;
        const homeY = p.by * height + driftY + py;
        const curX = homeX + p.ox;
        const curY = homeY + p.oy;

        let proximity = 0;

        if (!reducedMotion && pointer.active) {
          const dx = curX - pointer.x;
          const dy = curY - pointer.y;
          const distSq = dx * dx + dy * dy;
          if (distSq < influenceSq && distSq > 0.001) {
            const dist = Math.sqrt(distSq);
            const falloff = 1 - dist / influenceRadius;
            proximity = falloff * falloff;
            const nx = dx / dist;
            const ny = dy / dist;
            const force = proximity * (1.45 + p.depth * 1.35);
            p.vx += nx * force - ny * force * 0.18;
            p.vy += ny * force + nx * force * 0.18;
          }
        }

        // Click wavefront crimson impulse
        let waveEnergy = 0;
        for (let k = 0; k < pulses.length; k++) {
          const pulse = pulses[k];
          const age = (timeMs - pulse.birthMs) / 1000;
          const waveR = age * 380;
          const dx = curX - pulse.x;
          const dy = curY - pulse.y;
          const dist = Math.sqrt(dx * dx + dy * dy);
          const band = Math.abs(dist - waveR);
          if (band < 52 && dist > 1) {
            const strength = (1 - band / 52) * Math.max(0, 1 - age / 1.25);
            waveEnergy = Math.max(waveEnergy, strength);
            p.vx += (dx / dist) * strength * 0.65;
            p.vy += (dy / dist) * strength * 0.65;
          }
        }

        // Spring back smoothly to home coordinates
        if (!reducedMotion) {
          p.vx += -p.ox * 0.044;
          p.vy += -p.oy * 0.044;
          p.vx *= 0.85;
          p.vy *= 0.85;
          p.ox += p.vx;
          p.oy += p.vy;
        }

        const drawX = homeX + p.ox;
        const drawY = homeY + p.oy;

        // Ambient diagonal crimson sweep band
        const diag = p.bx * 0.68 + p.by * 0.32;
        const sweepDist = Math.abs(diag - sweepPos);
        const sweepBoost = sweepDist < 0.11 ? (1 - sweepDist / 0.11) * 0.85 : 0;

        const energy = Math.min(1, Math.max(proximity, waveEnergy, sweepBoost * 0.72));

        let color = ptLo;
        if (proximity > 0.65 || waveEnergy > 0.65) {
          color = ptHi;
        } else if (proximity > 0.24 || waveEnergy > 0.28 || (sweepBoost > 0.45 && p.depth > 0.42)) {
          color = ptSignal;
        } else if (sweepBoost > 0.16 || proximity > 0.1 || p.depth > 0.72) {
          color = ptMid;
        }

        const baseAlpha = 0.18 + p.depth * 0.24;
        const alpha = Math.min(0.92, baseAlpha + energy * 0.56);
        const radius = 0.9 + p.depth * 1.05 + energy * 1.15;

        ctx.globalAlpha = alpha;
        ctx.fillStyle = color;
        ctx.beginPath();
        ctx.arc(drawX, drawY, radius, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.globalAlpha = 1;
    };

    resize();
    window.addEventListener("resize", resize);
    window.addEventListener("mousemove", onPointerMove, { passive: true });
    window.addEventListener("mouseleave", onPointerLeave);
    window.addEventListener("mousedown", onPointerDown, { passive: true });

    if (reducedMotion) {
      draw(0);
      return () => {
        window.removeEventListener("resize", resize);
        window.removeEventListener("mousemove", onPointerMove);
        window.removeEventListener("mouseleave", onPointerLeave);
        window.removeEventListener("mousedown", onPointerDown);
      };
    }

    let rafId = 0;
    let running = !document.hidden;

    const loop = (now: number) => {
      if (!running) return;
      draw(now);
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
      window.removeEventListener("resize", resize);
      window.removeEventListener("mousemove", onPointerMove);
      window.removeEventListener("mouseleave", onPointerLeave);
      window.removeEventListener("mousedown", onPointerDown);
    };
  }, []);

  return (
    <canvas
      ref={canvasRef}
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-0 h-full w-full"
    />
  );
};
