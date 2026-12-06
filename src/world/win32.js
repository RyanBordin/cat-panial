// Lista as janelas abertas no Windows, de cima para baixo, usando a API do
// Windows (user32/dwmapi) via koffi. Se o koffi não carregar, o gato só
// anda no chão.

import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);

const GW_HWNDNEXT = 2;
const GWL_EXSTYLE = -20;
const WS_EX_TOOLWINDOW = 0x80;
const WS_EX_NOACTIVATE = 0x08000000;
const DWMWA_EXTENDED_FRAME_BOUNDS = 9;
const DWMWA_CLOAKED = 14;

const IGNORED_CLASSES = new Set([
  'Progman',
  'WorkerW',
  'Shell_TrayWnd',
  'Shell_SecondaryTrayWnd',
  'NotifyIconOverflowWindow',
  'Windows.UI.Core.CoreWindow',
]);

export function createWin32Lister() {
  let koffi;
  try {
    koffi = require('koffi');
  } catch (err) {
    console.warn('koffi indisponível, o gato não vai subir nas janelas:', err.message);
    return null;
  }

  const user32 = koffi.load('user32.dll');
  const dwmapi = koffi.load('dwmapi.dll');
  const RECT = koffi.struct('RECT', { left: 'int32_t', top: 'int32_t', right: 'int32_t', bottom: 'int32_t' });

  const GetTopWindow = user32.func('void * __stdcall GetTopWindow(void *hWnd)');
  const GetWindow = user32.func('void * __stdcall GetWindow(void *hWnd, uint32_t uCmd)');
  const IsWindowVisible = user32.func('bool __stdcall IsWindowVisible(void *hWnd)');
  const IsIconic = user32.func('bool __stdcall IsIconic(void *hWnd)');
  const GetWindowRect = user32.func('bool __stdcall GetWindowRect(void *hWnd, _Out_ RECT *lpRect)');
  const GetWindowLongPtrW = user32.func('intptr_t __stdcall GetWindowLongPtrW(void *hWnd, int nIndex)');
  const GetWindowTextLengthW = user32.func('int __stdcall GetWindowTextLengthW(void *hWnd)');
  const GetClassNameW = user32.func('int __stdcall GetClassNameW(void *hWnd, void *buf, int nMaxCount)');
  const GetWindowThreadProcessId = user32.func(
    'uint32_t __stdcall GetWindowThreadProcessId(void *hWnd, _Out_ uint32_t *lpdwProcessId)',
  );
  const GetForegroundWindow = user32.func('void * __stdcall GetForegroundWindow()');
  const DwmGetRect = dwmapi.func(
    'int32_t __stdcall DwmGetWindowAttribute(void *hwnd, uint32_t dwAttribute, _Out_ RECT *pvAttribute, uint32_t cbAttribute)',
  );
  const DwmGetInt = dwmapi.func(
    'int32_t __stdcall DwmGetWindowAttribute(void *hwnd, uint32_t dwAttribute, _Out_ int32_t *pvAttribute, uint32_t cbAttribute)',
  );

  const classBuf = Buffer.alloc(512);
  const className = (h) => {
    const n = GetClassNameW(h, classBuf, 256);
    return n > 0 ? classBuf.toString('utf16le', 0, n * 2) : '';
  };

  const rectOf = (h) => {
    const r = {};
    if (DwmGetRect(h, DWMWA_EXTENDED_FRAME_BOUNDS, r, koffi.sizeof(RECT)) !== 0) {
      if (!GetWindowRect(h, r)) return null;
    }
    return { x: r.left, y: r.top, width: r.right - r.left, height: r.bottom - r.top };
  };

  const isCloaked = (h) => {
    const v = [0];
    return DwmGetInt(h, DWMWA_CLOAKED, v, 4) === 0 && v[0] !== 0;
  };

  /**
   * Devolve { windows: [{ key, x, y, width, height }] (pixels físicos, de
   * cima para baixo), foreground: { key, rect, cls } | null }.
   */
  return function listWindows(ownPid) {
    const windows = [];
    let h = GetTopWindow(null);
    let guard = 0;
    while (h && guard < 2000) {
      guard += 1;
      const next = GetWindow(h, GW_HWNDNEXT);
      try {
        if (IsWindowVisible(h) && !IsIconic(h) && !isCloaked(h)) {
          const ex = Number(GetWindowLongPtrW(h, GWL_EXSTYLE));
          const pid = [0];
          GetWindowThreadProcessId(h, pid);
          const cls = className(h);
          if (
            pid[0] !== ownPid &&
            !(ex & WS_EX_TOOLWINDOW) &&
            !(ex & WS_EX_NOACTIVATE) &&
            !IGNORED_CLASSES.has(cls) &&
            GetWindowTextLengthW(h) > 0
          ) {
            const r = rectOf(h);
            if (r && r.width >= 120 && r.height >= 60) {
              windows.push({ key: String(koffi.address(h)), ...r });
            }
          }
        }
      } catch {
        // Janela fechou no meio da leitura: ignora.
      }
      h = next;
    }

    let foreground = null;
    const fg = GetForegroundWindow();
    if (fg) {
      const cls = className(fg);
      const r = rectOf(fg);
      if (r && !IGNORED_CLASSES.has(cls)) foreground = { key: String(koffi.address(fg)), rect: r };
    }
    return { windows, foreground };
  };
}
