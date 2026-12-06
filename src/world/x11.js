// Lista as janelas abertas no Linux com X11, usando `wmctrl`, `xprop` e
// `xwininfo` (se estiverem instalados). No Wayland não dá para ver as janelas
// dos outros programas, então o gato fica só no chão.

import { execFile } from 'node:child_process';

function run(cmd, args) {
  return new Promise((resolve) => {
    execFile(cmd, args, { timeout: 1500 }, (err, stdout) => resolve(err ? null : stdout));
  });
}

export async function createX11Lister() {
  if (process.env.XDG_SESSION_TYPE === 'wayland' || !process.env.DISPLAY) return null;
  if (!(await run('wmctrl', ['-m']))) {
    console.warn('wmctrl não encontrado: instale com "sudo apt install wmctrl" para o gato subir nas janelas.');
    return null;
  }

  return async function listWindows(ownPid) {
    const [list, stacking, desks] = await Promise.all([
      run('wmctrl', ['-lpG']),
      run('xprop', ['-root', '_NET_CLIENT_LIST_STACKING']),
      run('wmctrl', ['-d']),
    ]);
    if (!list) return { windows: [], foreground: null };
    const current = (desks || '').split('\n').find((l) => /\s\*\s/.test(l));
    const curDesk = current ? current.trim().split(/\s+/)[0] : null;

    const byId = new Map();
    for (const line of list.split('\n')) {
      // id desktop pid x y w h host título
      const p = line.trim().split(/\s+/);
      if (p.length < 8) continue;
      const [id, desk, pid, x, y, w, h] = p;
      if (desk === '-1') continue; // painéis e docks
      if (curDesk !== null && desk !== curDesk) continue;
      if (Number(pid) === ownPid) continue;
      const rect = { x: Number(x), y: Number(y), width: Number(w), height: Number(h) };
      if (rect.width < 120 || rect.height < 60) continue;
      byId.set(parseInt(id, 16), { key: id, ...rect });
    }

    // _NET_CLIENT_LIST_STACKING vem de baixo para cima.
    const order = (stacking || '').match(/0x[0-9a-f]+/gi) || [];
    const windows = [];
    for (let i = order.length - 1; i >= 0; i -= 1) {
      const w = byId.get(parseInt(order[i], 16));
      if (w) windows.push(w);
    }
    // O `wmctrl -G` erra a posição em vários gerenciadores de janela, então
    // a geometria certa vem do xwininfo (área do cliente) mais as bordas.
    const details = await Promise.all(
      windows.map((w) =>
        Promise.all([run('xwininfo', ['-id', w.key]), run('xprop', ['-id', w.key, '_NET_WM_STATE', '_NET_FRAME_EXTENTS'])]),
      ),
    );
    const out = [];
    windows.forEach((w, i) => {
      const [info, props] = details[i];
      if (/_NET_WM_STATE_HIDDEN/.test(props || '')) return; // minimizada
      const num = (re) => {
        const m = (info || '').match(re);
        return m ? Number(m[1]) : null;
      };
      const x = num(/Absolute upper-left X:\s+(-?\d+)/);
      const y = num(/Absolute upper-left Y:\s+(-?\d+)/);
      const width = num(/Width:\s+(\d+)/);
      const height = num(/Height:\s+(\d+)/);
      if ([x, y, width, height].some((v) => v === null)) return;
      const ext = (props || '').match(/_NET_FRAME_EXTENTS\(CARDINAL\) = (\d+), (\d+), (\d+), (\d+)/);
      const [l, r, t, b] = ext ? ext.slice(1).map(Number) : [0, 0, 0, 0];
      out.push({ key: w.key, x: x - l, y: y - t, width: width + l + r, height: height + t + b });
    });
    return { windows: out, foreground: null };
  };
}
