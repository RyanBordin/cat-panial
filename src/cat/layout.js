// Como um quadro vira pixels dentro da janelinha do gato. Usado pelo
// renderer (para desenhar e saber onde o mouse está em cima do gato) e pelo
// processo principal (para posicionar a janela no lugar certo da tela).

import { FRAMES, HANG_SCRUFF_ROW } from './frames.js';

// Tamanho da janela do gato, em pixels do desenho.
export const CW = 24;
export const CH = 20;
const CENTER = 12;

const parsed = {};
for (const [name, rows] of Object.entries(FRAMES)) {
  const w = Math.max(...rows.map((r) => r.length));
  const px = [];
  rows.forEach((r, y) => [...r].forEach((c, x) => c === '#' && px.push([x, y])));
  parsed[name] = { w, h: rows.length, px };
}

// Escalando: o quadro de andar deitado de lado, com as patas na parede
// (à direita do gato quando face = 1) e a cabeça para cima.
for (let k = 1; k <= 4; k += 1) {
  const f = parsed[`walk${k}`];
  parsed[`climb${k}`] = { w: f.h, h: f.w, px: f.px.map(([x, y]) => [y, f.w - 1 - x]) };
}

const tailTip = (() => {
  const f = parsed.hang;
  const last = f.px.filter(([, y]) => y === f.h - 1);
  return last.length ? last[0][0] : Math.floor(f.w / 2);
})();

function col(f, x, face) {
  const off = x - Math.floor(f.w / 2);
  return CENTER + off * face - (face < 0 && f.w % 2 === 0 ? 1 : 0);
}

/**
 * Ponto da janela (em pixels do desenho, pode ser fracionado) que corresponde
 * à posição do gato no mundo: os pés quando está em pé, a mão quando está
 * pendurado.
 */
export function anchor(p) {
  if (p.mode === 'scruff') return { x: CENTER + 0.5, y: 5.5 };
  if (p.mode === 'ceiling') return { x: CENTER, y: 1 };
  if (p.mode === 'tail') return { x: col(parsed.hang, tailTip, p.face) + 0.5, y: 1.5 };
  return { x: CENTER, y: CH - 1 };
}

/** Lista de pixels [x, y] da janela que o quadro ocupa. */
export function pixels(p) {
  const f = parsed[p.frame] || parsed.sit_a;
  const out = [];
  if (p.mode === 'ceiling') {
    // De ponta-cabeça: o quadro virado de cima para baixo, patas no teto.
    for (const [x, y] of f.px) out.push([col(f, x, p.face), 1 + (f.h - 1 - y)]);
    return out;
  }
  if (p.mode === 'climb') {
    // A parede fica na coluna CENTER (lado direito quando face = 1).
    const base = CH - 1 - f.h;
    for (const [x, y] of f.px) out.push([p.face > 0 ? CENTER - f.w + x : CENTER + (f.w - 1 - x), base + y]);
    return out;
  }
  if (p.mode === 'scruff' || p.mode === 'tail') {
    const top = p.mode === 'scruff' ? 5 - HANG_SCRUFF_ROW : 1;
    for (const [x, y] of f.px) {
      // De cabeça para baixo quando pendurado pelo rabo.
      const row = p.mode === 'scruff' ? y : f.h - 1 - y;
      const dist = p.mode === 'scruff' ? Math.max(0, y - HANG_SCRUFF_ROW) : row;
      const shift = Math.round((p.shear * dist) / 10);
      out.push([col(f, x, p.face) + shift, top + row]);
    }
    return out;
  }
  const base = CH - 1 - f.h; // última linha do quadro em CH-2
  for (const [x, y] of f.px) out.push([col(f, x, p.face), base + y]);
  return out;
}
