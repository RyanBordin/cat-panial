// A bolinha de brincar: física simples, igual à do gato (gravidade, pousa no
// topo das janelas e no chão, quica, rola e para). Sem Electron, para testar
// em Node.
//
// (x, y) é o ponto de baixo da bolinha, onde ela encosta no chão.

import { TUNING } from './brain.js';

export const BALL = 5; // diâmetro em pixels do desenho

const clamp = (v, a, b) => Math.max(a, Math.min(b, v));

export function createBall({ x, y, scale = 4 }) {
  return { scale, x, y, vx: 0, vy: 0, st: 'air', key: null, ox: 0, hold: null };
}

export function grabBall(b) {
  b.hold = { x: b.x, y: b.y, vx: 0, vy: 0, px: null, py: null };
  b.key = null;
  b.st = 'held';
}

export function releaseBall(b) {
  if (!b.hold) return;
  const lim = TUNING.maxThrow * 1.4;
  b.vx = clamp(b.hold.vx, -lim, lim);
  b.vy = clamp(b.hold.vy, -lim, lim);
  b.hold = null;
  b.st = 'air';
}

/** world = { surfaces, bounds } como no gato. */
export function stepBall(b, dt, world) {
  const S = b.scale;
  const g = TUNING.gravity * S;
  const { bounds } = world;

  if (b.hold) {
    const h = b.hold;
    if (h.px !== null) {
      h.vx = h.vx * 0.5 + ((h.x - h.px) / Math.max(dt, 1e-3)) * 0.5;
      h.vy = h.vy * 0.5 + ((h.y - h.py) / Math.max(dt, 1e-3)) * 0.5;
    }
    h.px = h.x;
    h.py = h.y;
    b.x = h.x;
    b.y = h.y;
    return;
  }

  if (b.st === 'air') {
    const py = b.y;
    b.vy += g * dt;
    b.x += b.vx * dt;
    b.y += b.vy * dt;
    const r = (BALL / 2) * S;
    if (b.x < bounds.x1 + r || b.x > bounds.x2 - r) {
      b.x = clamp(b.x, bounds.x1 + r, bounds.x2 - r);
      b.vx = -b.vx * 0.5;
    }
    if (b.y - BALL * S < bounds.top - 200 * S) b.vy = Math.max(b.vy, 0);
    if (b.vy > 0) {
      let land = null;
      for (const s of world.surfaces) {
        if (b.x < s.x1 || b.x > s.x2) continue;
        if (s.y < py - 0.5 || s.y > b.y) continue;
        if (!land || s.y < land.y) land = s;
      }
      if (!land && b.y >= bounds.bottom) {
        land = { key: 'floor', x1: bounds.x1, x2: bounds.x2, y: bounds.bottom };
      }
      if (land) {
        b.y = land.y;
        if (b.vy > 40 * S) {
          // Quica.
          b.vy = -b.vy * 0.45;
          b.vx *= 0.8;
        } else {
          b.vy = 0;
          b.st = 'roll';
          b.key = land.key;
          b.ox = land.ox ?? land.x1;
        }
      }
    }
    return;
  }

  // Rolando ou parada em cima de alguma superfície.
  let cur = null;
  for (const s of world.surfaces) {
    if (s.key !== b.key) continue;
    const shift = (s.ox ?? s.x1) - b.ox;
    const x = b.x + (Math.abs(shift) < 400 ? shift : 0);
    if (x < s.x1 - 1 || x > s.x2 + 1) continue;
    if (!cur || Math.abs(s.y - b.y) < Math.abs(cur.y - b.y)) cur = s;
  }
  if (!cur && b.key === 'floor') cur = { key: 'floor', x1: bounds.x1, x2: bounds.x2, y: bounds.bottom };
  if (!cur) {
    b.key = null;
    b.st = 'air';
    return;
  }
  const ox = cur.ox ?? cur.x1;
  if (ox !== b.ox) {
    const d = ox - b.ox;
    if (Math.abs(d) < 400) b.x += d;
    b.ox = ox;
  }
  b.y = cur.y;
  b.vx *= Math.exp(-2.5 * dt);
  if (Math.abs(b.vx) < 4) b.vx = 0;
  b.x += b.vx * dt;
  if (b.x < cur.x1 || b.x > cur.x2) {
    // Rolou para fora da beirada: cai.
    b.key = null;
    b.st = 'air';
  }
}
