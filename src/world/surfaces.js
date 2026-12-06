// Monta as superfícies onde o gato pode pisar a partir dos monitores e das
// janelas abertas. Sem Electron aqui, para dar para testar em Node.

/** Remove de [a,b] os trechos cobertos por `cuts` ([[x1,x2], ...]). */
export function subtract(a, b, cuts) {
  let parts = [[a, b]];
  for (const [c1, c2] of cuts) {
    const next = [];
    for (const [p1, p2] of parts) {
      if (c2 <= p1 || c1 >= p2) {
        next.push([p1, p2]);
        continue;
      }
      if (c1 > p1) next.push([p1, c1]);
      if (c2 < p2) next.push([c2, p2]);
    }
    parts = next;
  }
  return parts;
}

/**
 * displays: [{ id, bounds: {x,y,width,height}, workArea: {...} }]
 * windows: [{ key, x, y, width, height }] em ordem de cima para baixo (a
 *   primeira é a que está na frente), já em DIP.
 * Devolve [{ key, kind, ox, x1, x2, y }]; `ox` é a borda esquerda da dona
 * (janela ou monitor), usada para o gato acompanhar quando ela se move.
 * Nas janelas vêm também as laterais, para ele escalar: `wx1`/`wx2` (bordas
 * esquerda e direita), `wy2` (base) e `cornerL`/`cornerR` (o canto de cima
 * daquele lado está à vista, então dá para chegar no topo por ali).
 */
export function buildSurfaces(displays, windows, { minWidth = 40, headroom = 40 } = {}) {
  const out = [];
  for (const d of displays) {
    const wa = d.workArea;
    out.push({ key: `ground:${d.id}`, kind: 'ground', ox: wa.x, x1: wa.x, x2: wa.x + wa.width, y: wa.y + wa.height });
  }
  windows.forEach((w, i) => {
    const y = w.y;
    const disp = displays.find(
      (d) => w.x + w.width / 2 >= d.bounds.x && w.x + w.width / 2 < d.bounds.x + d.bounds.width,
    );
    if (!disp) return;
    const wa = disp.workArea;
    // Janela maximizada ou encostada no topo: não sobra espaço para o gato.
    if (y - headroom < wa.y) return;
    if (y >= wa.y + wa.height - 4) return;
    // Trechos da borda de cima escondidos por janelas que estão na frente.
    const cuts = [];
    for (let j = 0; j < i; j += 1) {
      const o = windows[j];
      if (o.y <= y && o.y + o.height > y) cuts.push([o.x, o.x + o.width]);
    }
    const x1 = Math.max(w.x, wa.x);
    const x2 = Math.min(w.x + w.width, wa.x + wa.width);
    for (const [p1, p2] of subtract(x1, x2, cuts)) {
      if (p2 - p1 < minWidth) continue;
      out.push({
        key: `win:${w.key}`,
        kind: 'window',
        ox: w.x,
        x1: p1,
        x2: p2,
        y,
        wx1: w.x,
        wx2: w.x + w.width,
        wy2: w.y + w.height,
        cornerL: p1 === w.x,
        cornerR: p2 === w.x + w.width,
      });
    }
  });
  return out;
}
