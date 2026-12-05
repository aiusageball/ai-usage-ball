/**
 * Continuous top-to-bottom snow-globe particle engine with a flat bottom snowbank.
 * Snow accumulates slowly from landing flakes while melting simultaneously so it
 * naturally stays below the bottom 1/3 of the orb, and melts away to 0% CPU on off.
 */
export function createSnowGlobe(canvas, options = {}) {
  const size = options.size ?? 320;
  const maxFlakes = options.maxFlakes ?? 75;
  const spawnRate = options.spawnRate ?? 8;
  const initialCount = options.initialCount ?? 14;
  const scale = options.scale ?? 1;

  const ctx = canvas?.getContext?.('2d');
  if (!ctx) {
    return { setActive() {}, toggle() { return false; }, isActive() { return false; }, destroy() {} };
  }

  const cx = size / 2;
  const cy = size / 2;
  const R = size * 0.465;
  const maxH = R * 0.62; // <= 31% of orb diameter (strictly below bottom 1/3)
  const depositPerFlake = 0.00026 * (8 / Math.max(1, spawnRate));

  const flakes = [];
  let active = false;
  let shimmer = 0;
  let pile = 0;
  let elapsed = 0;
  let spawnCarry = 0;
  let rafId = null;
  let lastTs = 0;
  let destroyed = false;

  const GLINTS = [
    { nx: -0.34, phase: 0.4, spd: 3.1 },
    { nx: -0.08, phase: 1.9, spd: 2.6 },
    { nx: 0.19, phase: 3.7, spd: 3.5 },
    { nx: 0.41, phase: 5.1, spd: 2.9 },
  ];

  const rand = (min, max) => min + Math.random() * (max - min);

  function snowSurfaceY(x, p = pile) {
    const t = Math.max(-1, Math.min(1, (x - cx) / R));
    const baseY = cy + R - p * maxH;
    const wave = (Math.sin(t * 2.5 + 0.6) * 0.014 + Math.cos(t * 4.8 - 0.3) * 0.006) * R * p;
    return baseY - wave;
  }

  function backSurfaceY(x, p = pile) {
    const t = Math.max(-1, Math.min(1, (x - cx) / R));
    const baseY = cy + R - p * (maxH * 1.08);
    const wave = Math.sin(t * 2.1 - 1.0) * 0.016 * R * p;
    return baseY - wave;
  }

  function drawSnowLayer(surfaceFn, steps, fillStyle, strokeStyle, lineW) {
    const xStart = cx - R - 2;
    const xEnd = cx + R + 2;
    ctx.beginPath();
    ctx.moveTo(xStart, cy + R + 4);
    for (let s = 0; s <= steps; s++) {
      const x = xStart + ((xEnd - xStart) * s) / steps;
      ctx.lineTo(x, surfaceFn(x));
    }
    ctx.lineTo(xEnd, cy + R + 4);
    ctx.closePath();
    ctx.fillStyle = fillStyle;
    ctx.fill();

    if (strokeStyle) {
      ctx.beginPath();
      for (let s = 0; s <= steps; s++) {
        const x = xStart + ((xEnd - xStart) * s) / steps;
        const y = surfaceFn(x);
        if (s === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.strokeStyle = strokeStyle;
      ctx.lineWidth = lineW;
      ctx.lineCap = 'round';
      ctx.stroke();
    }
  }

  function spawnFlake(inUpperDome = false) {
    const roll = Math.random();
    const kind = roll < 0.18 ? 'crystal' : (roll < 0.56 ? 'bokeh' : 'dot');
    const r =
      kind === 'dot'
        ? rand(1.4, 2.6) * scale
        : kind === 'bokeh'
          ? rand(3.0, 5.0) * scale
          : rand(3.2, 4.6) * scale;

    const maxX = Math.max(4, R * 0.9);
    const x = cx + rand(-maxX, maxX);
    const dx = x - cx;
    const topY = cy - Math.sqrt(Math.max(0, R * R - dx * dx));
    const y = inUpperDome
      ? rand(topY + r, Math.min(cy - R * 0.2, cy - r))
      : topY + rand(0, 6) * scale;

    return {
      kind,
      x,
      y,
      r,
      vx: rand(-5, 5) * scale,
      vy: rand(24, 52) * scale,
      swayAmp: rand(6, 18) * scale,
      swayFreq: rand(1.3, 2.8),
      phase: rand(0, Math.PI * 2),
      rot: rand(0, Math.PI * 2),
      rotSpd: rand(-1.6, 1.6),
      alpha: rand(0.65, 0.98),
      life: 0,
      settled: false,
      settledAge: 0,
      maxSettledAge: 0.75,
    };
  }

  function step(ts) {
    if (destroyed) return;
    if (!lastTs) lastTs = ts;
    const dt = Math.min(0.05, Math.max(0.001, (ts - lastTs) / 1000));
    lastTs = ts;
    elapsed += dt;

    shimmer = Math.max(0, shimmer - dt / 0.5);

    if (active) {
      spawnCarry += spawnRate * dt;
      while (spawnCarry >= 1) {
        spawnCarry -= 1;
        if (flakes.length < maxFlakes) {
          flakes.push(spawnFlake(false));
        }
      }
      if (pile > 0) {
        pile = Math.max(0, pile * Math.exp(-0.0026 * dt));
      }
    } else if (pile > 0) {
      pile = Math.max(0, pile - dt * 0.08);
    }

    ctx.clearRect(0, 0, size, size);
    ctx.save();
    ctx.beginPath();
    ctx.arc(cx, cy, R, 0, Math.PI * 2);
    ctx.clip();

    if (shimmer > 0.005) {
      const rimGrad = ctx.createRadialGradient(cx, cy, R * 0.62, cx, cy, R);
      rimGrad.addColorStop(0, 'rgba(224, 244, 255, 0)');
      rimGrad.addColorStop(0.85, `rgba(210, 238, 255, ${(shimmer * 0.16).toFixed(3)})`);
      rimGrad.addColorStop(1, `rgba(255, 255, 255, ${(shimmer * 0.34).toFixed(3)})`);
      ctx.fillStyle = rimGrad;
      ctx.fillRect(0, 0, size, size);
    }

    // Back snowdrift layer behind falling flakes for 3D depth
    if (pile > 0.001) {
      const bankAlpha = Math.min(1, pile / 0.05);
      drawSnowLayer(
        backSurfaceY,
        40,
        `rgba(190, 224, 252, ${(0.40 * bankAlpha).toFixed(3)})`,
        null,
        0
      );
    }

    for (let i = flakes.length - 1; i >= 0; i--) {
      const f = flakes[i];
      f.life += dt;

      if (!f.settled) {
        const flutter = Math.sin(f.life * f.swayFreq + f.phase) * f.swayAmp;
        f.x += (f.vx + flutter) * dt;
        f.y += f.vy * dt;
        f.rot += f.rotSpd * dt;

        const surfY = pile > 0.02 ? snowSurfaceY(f.x) : (cy + R + 10);
        if ((pile > 0.02 || f.y > cy) && f.y + f.r >= surfY) {
          f.y = surfY - f.r * 0.35;
          f.settled = true;
          f.settledAge = 0;
          if (active) pile = Math.min(1, pile + depositPerFlake);
        } else {
          const dx = f.x - cx;
          const dy = f.y - cy;
          const dist = Math.hypot(dx, dy);
          const limit = R - f.r;
          if (dist >= limit && dist > 0.001) {
            const nx = dx / dist;
            const ny = dy / dist;
            f.x = cx + nx * limit;
            f.y = cy + ny * limit;
            if (ny > 0.2) {
              f.settled = true;
              f.settledAge = 0;
              if (active) pile = Math.min(1, pile + depositPerFlake);
            } else {
              // Gently nudge inward from upper/side curve and keep falling
              f.x -= nx * 1.5 * scale;
              f.vx = -nx * Math.abs(f.vx);
            }
          }
        }
      } else {
        f.settledAge += dt;
        if (f.settledAge >= f.maxSettledAge) {
          flakes.splice(i, 1);
          continue;
        }
      }

      const fadeIn = Math.min(1, f.life / 0.35);
      const fadeOut = f.settled ? Math.max(0, 1 - f.settledAge / f.maxSettledAge) : 1;
      const a = f.alpha * fadeIn * fadeOut;
      if (a <= 0.01) continue;

      if (f.kind === 'dot') {
        ctx.fillStyle = `rgba(255, 255, 255, ${a.toFixed(3)})`;
        ctx.beginPath();
        ctx.arc(f.x, f.y, f.r, 0, Math.PI * 2);
        ctx.fill();
      } else if (f.kind === 'bokeh') {
        const g = ctx.createRadialGradient(f.x, f.y, 0, f.x, f.y, f.r);
        g.addColorStop(0, `rgba(255, 255, 255, ${a.toFixed(3)})`);
        g.addColorStop(0.45, `rgba(220, 242, 255, ${(a * 0.65).toFixed(3)})`);
        g.addColorStop(1, 'rgba(200, 232, 255, 0)');
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.arc(f.x, f.y, f.r, 0, Math.PI * 2);
        ctx.fill();
      } else {
        const twinkle = 0.78 + 0.22 * Math.sin(f.life * 4.5 + f.phase);
        const ca = a * twinkle;
        ctx.save();
        ctx.translate(f.x, f.y);
        ctx.rotate(f.rot);
        ctx.strokeStyle = `rgba(245, 252, 255, ${ca.toFixed(3)})`;
        ctx.lineWidth = Math.max(0.8, 1.05 * scale);
        ctx.lineCap = 'round';
        for (let arm = 0; arm < 3; arm++) {
          const theta = (arm * Math.PI) / 3;
          const ax = Math.cos(theta) * f.r;
          const ay = Math.sin(theta) * f.r;
          ctx.beginPath();
          ctx.moveTo(-ax, -ay);
          ctx.lineTo(ax, ay);
          ctx.stroke();
        }
        ctx.restore();
      }
    }

    // Front flat snowbank with luminous crest + twinkling frost glints
    if (pile > 0.001) {
      const bankAlpha = Math.min(1, pile / 0.05);
      const topY = cy + R - pile * maxH;
      const grad = ctx.createLinearGradient(cx, topY, cx, cy + R);
      grad.addColorStop(0, `rgba(255, 255, 255, ${(0.90 * bankAlpha).toFixed(3)})`);
      grad.addColorStop(0.45, `rgba(226, 242, 255, ${(0.82 * bankAlpha).toFixed(3)})`);
      grad.addColorStop(1, `rgba(196, 226, 250, ${(0.72 * bankAlpha).toFixed(3)})`);

      drawSnowLayer(
        snowSurfaceY,
        44,
        grad,
        `rgba(255, 255, 255, ${(0.78 * bankAlpha).toFixed(3)})`,
        Math.max(1, 1.6 * scale)
      );

      if (pile > 0.12) {
        const glintFade = Math.min(1, (pile - 0.12) / 0.18);
        for (let i = 0; i < GLINTS.length; i++) {
          const gl = GLINTS[i];
          const gx = cx + gl.nx * R;
          const gy = snowSurfaceY(gx) + (3.5 + (i % 2) * 3.5) * scale;
          const pulse = Math.max(0, Math.sin(elapsed * gl.spd + gl.phase));
          const ga = pulse * pulse * 0.85 * glintFade;
          if (ga > 0.04) {
            ctx.fillStyle = `rgba(255, 255, 255, ${ga.toFixed(3)})`;
            ctx.beginPath();
            ctx.arc(gx, gy, 1.35 * scale, 0, Math.PI * 2);
            ctx.fill();
          }
        }
      }
    }

    ctx.restore();

    if (active || flakes.length > 0 || shimmer > 0.005 || pile > 0.001) {
      rafId = requestAnimationFrame(step);
    } else {
      pile = 0;
      ctx.clearRect(0, 0, size, size);
      rafId = null;
      lastTs = 0;
    }
  }

  function setActive(nextActive) {
    if (destroyed) return;
    const wasActive = active;
    active = !!nextActive;
    if (active && !wasActive) {
      shimmer = 1;
      spawnCarry = 0;
      for (let i = 0; i < initialCount; i++) {
        if (flakes.length >= maxFlakes) break;
        flakes.push(spawnFlake(true));
      }
      if (rafId === null) {
        lastTs = 0;
        rafId = requestAnimationFrame(step);
      }
    }
  }

  function toggle() {
    setActive(!active);
    return active;
  }

  function destroy() {
    destroyed = true;
    active = false;
    pile = 0;
    if (rafId !== null) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
    flakes.length = 0;
    ctx.clearRect(0, 0, size, size);
  }

  return { setActive, toggle, isActive: () => active, destroy };
}
