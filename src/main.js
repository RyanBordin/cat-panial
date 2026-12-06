import { app, BrowserWindow, Tray, Menu, ipcMain, screen, nativeImage } from 'electron';
import path from 'node:path';
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { createCat, step, pose, grab, release, poke, command, TUNING, ENERGY } from './cat/brain.js';
import { BALL, createBall, stepBall, grabBall, releaseBall } from './cat/ball.js';
import { CW, CH, anchor, pixels } from './cat/layout.js';
import { buildWorld } from './world/surfaces.js';
import { createWin32Lister } from './world/win32.js';
import { createX11Lister } from './world/x11.js';

// Sem aceleração de vídeo: o gato é um desenho de 24x20 pixels, e desenhar
// isso sem a placa de vídeo é de graça. Assim o processo da GPU não carrega o
// driver de vídeo, o que economiza memória. PRISMO_GPU=1 liga de volta.
if (!process.env.PRISMO_GPU) app.disableHardwareAcceleration();

const __dirname = path.dirname(fileURLToPath(import.meta.url));
// Dentro de src/ para ir junto no executável; tray@2x.png é usado sozinho em
// telas com zoom de 200%.
const trayIconPath = path.join(__dirname, 'icons', 'tray.png');
const configPath = path.join(app.getPath('userData'), 'prismo-config.json');
// Onde a configuração ficava antes do projeto virar Prismo (nome antigo):
// lida só quando ainda não existe a nova, para ninguém perder os ajustes.
const oldConfigPath = path.join(app.getPath('appData'), 'Cat Panial', 'cat-panial-config.json'); // nome antigo

// Ritmo do loop: 60 quadros por segundo quando ele se mexe; parado (sentado,
// deitado, dormindo) e sem o mouse por perto, 8 bastam e a CPU descansa.
const TICK_MS = 1000 / 60;
const CALM_TICK_MS = 125;
const CALM_AFTER_MS = 400; // parado há esse tempo: entra no ritmo calmo
const STEP_MAX = 0.05; // maior passo da simulação, em segundos
// Leitura das janelas abertas: mais espaçada com o gato parado.
const POLL_MS = process.platform === 'win32' ? 250 : 800;
const CALM_POLL_MS = process.platform === 'win32' ? 500 : 1500;
const COLORS = [
  { id: 'laranja', label: 'Laranja', color: '#e8893f' },
  { id: 'preto', label: 'Preto', color: '#2a2c4e' },
  { id: 'cinza', label: 'Cinza', color: '#8c95a3' },
  { id: 'branco', label: 'Branco', color: '#fbf7ee' },
  { id: 'creme', label: 'Creme', color: '#e7c48e' },
];
const SIZES = [
  { scale: 3, label: 'Pequeno' },
  { scale: 4, label: 'Médio' },
  { scale: 5, label: 'Grande' },
  { scale: 6, label: 'Enorme' },
];
const DEFAULTS = { color: 'laranja', scale: 4, climb: true, hideFullscreen: true, energy: 5, lockDisplay: null };

let win = null;
let tray = null;
let cat = null;
let config = { ...DEFAULTS };
let displays = [];
let windowRects = []; // em DIP, de cima para baixo
let foregroundFullscreen = false;
let lister = null;
let pressed = null; // clique em andamento, antes de virar arraste
let lastPose = '';
let lastPos = '';
let mouseIgnored = null;
let ball = null; // a bolinha, quando ele está brincando
let ballWin = null;
let ballIgnored = null;
let ballPressed = false;
let menuOpen = false;

const canIgnoreMouse = process.platform !== 'linux'; // Linux não repassa o mouse

// --- Configuração --------------------------------------------------------

function loadConfig() {
  try {
    const file = fs.existsSync(configPath) ? configPath : oldConfigPath;
    return { ...DEFAULTS, ...JSON.parse(fs.readFileSync(file, 'utf-8')) };
  } catch {
    return { ...DEFAULTS };
  }
}

function saveConfig() {
  try {
    fs.writeFileSync(configPath, JSON.stringify(config, null, 2));
  } catch (err) {
    console.error('Não foi possível salvar a configuração:', err);
  }
}

const colorOf = () => (COLORS.find((c) => c.id === config.color) || COLORS[0]).color;

// --- Mundo: monitores e janelas --------------------------------------------

function refreshDisplays() {
  displays = screen.getAllDisplays().map((d) => ({ id: d.id, bounds: d.bounds, workArea: d.workArea, scale: d.scaleFactor }));
}

function toDip(r) {
  if (process.platform === 'win32') return screen.screenToDipRect(null, r);
  const s = screen.getPrimaryDisplay().scaleFactor || 1;
  return { x: r.x / s, y: r.y / s, width: r.width / s, height: r.height / s };
}

async function pollWindows() {
  if (!lister || !config.climb) {
    windowRects = [];
    foregroundFullscreen = false;
    return;
  }
  try {
    const { windows, foreground } = await lister(process.pid);
    windowRects = windows.map((w) => ({ key: w.key, ...toDip(w) }));
    foregroundFullscreen = false;
    if (foreground) {
      const r = toDip(foreground.rect);
      foregroundFullscreen = displays.some(
        (d) =>
          Math.abs(r.x - d.bounds.x) <= 2 &&
          Math.abs(r.y - d.bounds.y) <= 2 &&
          Math.abs(r.width - d.bounds.width) <= 2 &&
          Math.abs(r.height - d.bounds.height) <= 2,
      );
    }
  } catch (err) {
    console.error('Falha ao ler as janelas:', err);
    windowRects = [];
  }
}

function displayAt(x, y) {
  return (
    displays.find((d) => x >= d.bounds.x && x < d.bounds.x + d.bounds.width && y >= d.bounds.y - 2000 && y < d.bounds.y + d.bounds.height + 2000) ||
    displays[0]
  );
}

// O mundo só muda quando mudam as janelas, os monitores, a trava, o tamanho
// ou o monitor onde está o mouse. Fora isso, reaproveita o da vez anterior
// em vez de remontar tudo 60 vezes por segundo.
const worldCache = new WeakMap(); // gato ou bolinha -> { inputs, world }

function cursorDisplayId(cursor) {
  if (displays.length < 2) return null;
  const d = displays.find(
    (o) => cursor.x >= o.bounds.x && cursor.x < o.bounds.x + o.bounds.width && cursor.y >= o.bounds.y && cursor.y < o.bounds.y + o.bounds.height,
  );
  return d ? d.id : null;
}

function worldFor(c, cursor) {
  const S = c.scale;
  const lockId = displays.some((d) => d.id === config.lockDisplay) ? config.lockDisplay : null;
  const rects = config.climb ? windowRects : [];
  const home = lockId == null ? cursorDisplayId(cursor) : null;
  const inputs = [displays, rects, lockId, S, home];
  const hit = worldCache.get(c);
  if (hit && hit.inputs.every((v, i) => v === inputs[i])) {
    hit.world.cursor = cursor;
    return hit.world;
  }
  const world = buildWorld(displays, rects, {
    lockId,
    cursor,
    minWidth: 2 * TUNING.edgeMargin * S + 4 * S,
    headroom: TUNING.headroom * S,
  });
  worldCache.set(c, { inputs, world });
  return world;
}

// --- Janela do gato ----------------------------------------------------------

function sizeWindow() {
  const S = config.scale;
  win.setBounds({ width: CW * S, height: CH * S });
}

let ignoreSetAt = 0;
function setIgnoreMouse(ignore) {
  if (!canIgnoreMouse || !win || win.isDestroyed()) return;
  // Reaplica de tempos em tempos: o Windows às vezes "esquece" o estado
  // quando a janela troca de monitor.
  const now = Date.now();
  if (mouseIgnored === ignore && now - ignoreSetAt < 500) return;
  mouseIgnored = ignore;
  ignoreSetAt = now;
  win.setIgnoreMouseEvents(ignore, { forward: true });
}

function sendLook() {
  if (win && !win.isDestroyed()) win.webContents.send('look', { color: colorOf() });
}

const windowOptions = (w, h) => ({
  width: w,
  height: h,
  frame: false,
  transparent: true,
  hasShadow: false,
  resizable: false,
  movable: false,
  minimizable: false,
  maximizable: false,
  fullscreenable: false,
  focusable: false,
  skipTaskbar: true,
  alwaysOnTop: true,
  show: false,
  webPreferences: {
    preload: path.join(__dirname, 'preload.cjs'),
    contextIsolation: true,
    nodeIntegration: false,
    sandbox: true,
    backgroundThrottling: false,
    spellcheck: false,
  },
});

function createWindow() {
  const S = config.scale;
  const d = screen.getPrimaryDisplay();
  win = new BrowserWindow({
    ...windowOptions(CW * S, CH * S),
    x: d.workArea.x + Math.round(d.workArea.width / 2),
    y: d.workArea.y,
  });
  win.setAlwaysOnTop(true, 'screen-saver');
  win.setVisibleOnAllWorkspaces(true, { visibleOnFullScreen: true });
  setIgnoreMouse(true);
  win.loadFile(path.join(__dirname, 'index.html'));
  win.once('ready-to-show', () => {
    win.showInactive();
    sendLook();
    lastPose = '';
  });
  win.on('closed', () => {
    win = null;
  });
}

// O mouse está em cima de um pixel do gato (com 1 pixel de folga)? Feito
// aqui, a cada quadro, porque o gato se mexe embaixo de um mouse parado e aí
// a página não recebe evento nenhum para saber.
function cursorOverCat(cursor) {
  if (!win || !winVisible) return false;
  const b = winBounds;
  // Longe da janela: nem precisa olhar os pixels.
  if (cursor.x < b.x - b.width || cursor.x > b.x + 2 * b.width || cursor.y < b.y - b.height || cursor.y > b.y + 2 * b.height) return false;
  const lx = Math.floor(((cursor.x - b.x) / b.width) * CW);
  const ly = Math.floor(((cursor.y - b.y) / b.height) * CH);
  if (lx < -1 || ly < -1 || lx > CW || ly > CH) return false;
  return pixels(pose(cat)).some(([x, y]) => Math.abs(x - lx) <= 1 && Math.abs(y - ly) <= 1);
}

// O Windows deixa outra janela "sempre no topo" (barra de tarefas, menu
// Iniciar, alguns apps) passar na frente. De tempos em tempos o gato volta
// para cima de tudo, sem roubar o foco.
function keepOnTop() {
  if (menuOpen) return;
  for (const w of [ballWin, win]) {
    if (!w || w.isDestroyed() || !w.isVisible()) continue;
    w.setAlwaysOnTop(true, 'screen-saver');
    w.moveTop();
  }
}

// --- Bolinha -------------------------------------------------------------------

const BW = BALL + 2; // janela da bolinha, com 1 pixel de folga em volta

function startBall() {
  if (ball) return;
  const S = config.scale;
  // Cai do alto, um pouco à frente do gato.
  ball = createBall({ x: cat.x + cat.face * 40 * S, y: cat.y - 60 * S, scale: S });
  ball.vx = cat.face * 60;
  ballWin = new BrowserWindow({ ...windowOptions(BW * S, BW * S), x: Math.round(ball.x), y: Math.round(ball.y) });
  ballWin.setAlwaysOnTop(true, 'screen-saver');
  ballWin.setVisibleOnAllWorkspaces(true, { visibleOnFullScreen: true });
  ballIgnored = null;
  setBallIgnore(true);
  ballWin.loadFile(path.join(__dirname, 'ball.html'));
  ballWin.once('ready-to-show', () => ballWin && ballWin.showInactive());
  ballWin.on('closed', () => {
    ballWin = null;
  });
  command(cat, 'ball');
  refreshTray();
}

function stopBall() {
  if (ballWin && !ballWin.isDestroyed()) ballWin.close();
  ballWin = null;
  ball = null;
  ballPressed = false;
  refreshTray();
}

function setBallIgnore(ignore) {
  if (!canIgnoreMouse || !ballWin || ballWin.isDestroyed()) return;
  if (ballIgnored === ignore) return;
  ballIgnored = ignore;
  ballWin.setIgnoreMouseEvents(ignore, { forward: true });
}

function placeBall(cursor) {
  if (!ball || !ballWin || ballWin.isDestroyed()) return;
  const S = config.scale;
  const x = Math.round(ball.x - (BW / 2) * S);
  const y = Math.round(ball.y - (BW - 1) * S);
  const b = ballWin.getBounds();
  if (b.x !== x || b.y !== y || b.width !== BW * S) ballWin.setBounds({ x, y, width: BW * S, height: BW * S });
  if (!ballPressed) {
    const cx = ball.x;
    const cy = ball.y - (BALL / 2) * S;
    setBallIgnore(Math.hypot(cursor.x - cx, cursor.y - cy) > (BALL / 2 + 1) * S);
  }
}

// --- Menu do botão direito ----------------------------------------------------

function colorMenu() {
  return COLORS.map((c) => ({
    label: c.label,
    type: 'radio',
    checked: config.color === c.id,
    click: () => {
      config.color = c.id;
      saveConfig();
      sendLook();
      refreshTray();
    },
  }));
}

function energyMenu() {
  return [1, 2, 3, 4, 5].map((n) => ({
    label: `${n} · ${ENERGY[n].label}`,
    type: 'radio',
    checked: config.energy === n,
    click: () => {
      config.energy = n;
      cat.energy = n;
      saveConfig();
      refreshTray();
    },
  }));
}

function lockMenuItem() {
  return {
    label: 'Travar neste monitor',
    type: 'checkbox',
    checked: config.lockDisplay != null,
    visible: displays.length > 1,
    click: (item) => {
      config.lockDisplay = item.checked ? displayAt(cat.x, cat.y - 4).id : null;
      saveConfig();
      refreshTray();
    },
  };
}

// Travado e solto em outro monitor pela mão do dono: a trava vai junto.
function followLock() {
  if (config.lockDisplay == null) return;
  const id = displayAt(cat.x, cat.y - 4).id;
  if (id !== config.lockDisplay) {
    config.lockDisplay = id;
    saveConfig();
  }
}

function ballMenuItem() {
  return ball
    ? { label: 'Guardar a bolinha', click: stopBall }
    : { label: 'Brincar com a bolinha', click: startBall };
}

function popupMenu(owner) {
  const menu = Menu.buildFromTemplate([
    ballMenuItem(),
    { label: 'Energia', submenu: energyMenu() },
    lockMenuItem(),
    { label: 'Cor', submenu: colorMenu() },
    { label: 'Dormir', click: () => command(cat, 'sleep') },
  ]);
  // No Windows o menu só fecha direito (clicando fora) se a janela dona dele
  // puder receber foco. Libera o foco só enquanto o menu está aberto.
  menuOpen = true;
  owner.setFocusable(true);
  owner.focus();
  menu.popup({
    window: owner,
    callback: () => {
      menuOpen = false;
      if (!owner.isDestroyed()) {
        owner.setFocusable(false);
        owner.blur();
      }
    },
  });
}

// Onde a janela do gato está e se está à vista, guardados aqui para não
// perguntar ao sistema a cada quadro.
let winBounds = { x: 0, y: 0, width: 1, height: 1 };
let winVisible = false;
let boundsCheckedAt = 0;

function placeWindow(now) {
  if (!win || win.isDestroyed()) return;
  const S = config.scale;
  const p = pose(cat);
  const a = anchor(p);
  const x = Math.round(cat.x - a.x * S);
  const y = Math.round(cat.y - a.y * S);
  const key = `${x},${y}`;
  if (key !== lastPos) {
    lastPos = key;
    lastMoveAt = now;
    // setBounds em vez de setPosition: com monitores de escalas diferentes,
    // setPosition deixa o Windows mudar o tamanho da janela.
    win.setBounds({ x, y, width: CW * S, height: CH * S });
    winBounds = win.getBounds();
    boundsCheckedAt = now;
  } else if (now - boundsCheckedAt > 1000) {
    // Entre monitores com escalas diferentes (100%, 125%...) o Windows pode
    // mudar o tamanho da janela sozinho: confere de vez em quando.
    winBounds = win.getBounds();
    boundsCheckedAt = now;
  }
  const pk = `${p.frame}|${p.face}|${p.mode}|${p.shear}`;
  if (pk !== lastPose) {
    lastPose = pk;
    win.webContents.send('pose', p);
  }
  const hide = config.hideFullscreen && foregroundFullscreen && cat.st !== 'held';
  if (hide && winVisible) win.hide();
  else if (!hide && !winVisible) win.showInactive();
  winVisible = win.isVisible();
}

// --- Loop --------------------------------------------------------------------

let lastTick = Date.now();
let lastMoveAt = Date.now();
let calm = false;

const BUSY_STATES = new Set(['air', 'held', 'climb', 'ceiling']);

function tick() {
  const now = Date.now();
  // No ritmo calmo passa mais tempo entre um quadro e outro; a simulação
  // anda em passos pequenos do mesmo jeito, para nada mudar no comportamento.
  let elapsed = Math.min(calm ? 0.5 : STEP_MAX, (now - lastTick) / 1000);
  lastTick = now;

  const cursor = screen.getCursorScreenPoint();
  if (pressed && !cat.hold) {
    // Vira arraste se o mouse andou um pouco ou se segurou por um tempinho.
    const moved = Math.hypot(cursor.x - pressed.x, cursor.y - pressed.y);
    if (moved > 4 || now - pressed.t > 180) grab(cat, pressed.by);
  }
  if (cat.hold) {
    cat.hold.x = cursor.x;
    cat.hold.y = cursor.y;
  }
  const world = worldFor(cat, cursor);
  world.ball = ball;
  if (ball) {
    if (ball.hold) {
      ball.hold.x = cursor.x;
      ball.hold.y = cursor.y + (BALL / 2) * config.scale;
    }
    stepBall(ball, elapsed, worldFor(ball, cursor));
  }
  // Com o menu aberto o gato espera, para o menu ficar do lado dele.
  if (!menuOpen) {
    do {
      const dt = Math.min(STEP_MAX, elapsed);
      step(cat, dt, world);
      elapsed -= dt;
    } while (elapsed > 1e-4);
  }
  placeWindow(now);
  placeBall(cursor);
  const over = cursorOverCat(cursor);
  if (!pressed && !cat.hold && !menuOpen) setIgnoreMouse(!over);

  // Pode ir para o ritmo calmo? Só parado, sem bolinha, sem ninguém
  // segurando e sem o mouse perto (para pegar o gato responder na hora).
  const b = winBounds;
  const mouseNear = cursor.x > b.x - b.width && cursor.x < b.x + 2 * b.width && cursor.y > b.y - b.height && cursor.y < b.y + 2 * b.height;
  calm = !ball && !pressed && !cat.hold && !mouseNear && !BUSY_STATES.has(cat.st) && now - lastMoveAt > CALM_AFTER_MS;

  if (process.env.PRISMO_DEBUG && now - (tick.lastLog || 0) > 1000) {
    tick.lastLog = now;
    console.log('DEBUG', cat.st, calm ? 'calmo' : '', cat.surfKey, Math.round(cat.x), Math.round(cat.y), world.surfaces.length, ball ? `ball ${ball.key} ${Math.round(ball.x)},${Math.round(ball.y)}` : '');
  }
}

// setTimeout em vez de setInterval, para o intervalo mudar com o ritmo.
function loop() {
  const t0 = Date.now();
  try {
    tick();
  } catch (err) {
    console.error('Erro no quadro do gato:', err);
  }
  const wait = (calm ? CALM_TICK_MS : TICK_MS) - (Date.now() - t0);
  setTimeout(loop, Math.max(1, wait));
}

// --- IPC ---------------------------------------------------------------------

const fromBall = (e) => ballWin && !ballWin.isDestroyed() && e.sender === ballWin.webContents;

ipcMain.on('menu', (e) => {
  if (process.env.PRISMO_DEBUG) console.log('MENU', fromBall(e) ? 'ball' : 'cat');
  if (fromBall(e)) popupMenu(ballWin);
  else if (win) popupMenu(win);
});

ipcMain.on('grab', (e, { lx }) => {
  if (fromBall(e)) {
    if (ball) grabBall(ball);
    ballPressed = true;
    setBallIgnore(false);
    return;
  }
  const cursor = screen.getCursorScreenPoint();
  // Pegou na frente do corpo: pendura pelo cangote. Atrás: pelo rabo.
  const a = anchor(pose(cat));
  const front = (lx + 0.5 - a.x) * cat.face > -1;
  pressed = { x: cursor.x, y: cursor.y, t: Date.now(), by: front ? 'scruff' : 'tail' };
  setIgnoreMouse(false);
});

ipcMain.on('release', (e) => {
  if (fromBall(e)) {
    if (ball) releaseBall(ball);
    ballPressed = false;
    return;
  }
  if (cat.hold) {
    release(cat);
    followLock();
  } else if (pressed) poke(cat);
  pressed = null;
});

// --- Bandeja -----------------------------------------------------------------

function callCat() {
  const c = screen.getCursorScreenPoint();
  const d = displayAt(c.x, c.y);
  pressed = null;
  if (cat.hold) release(cat);
  Object.assign(cat, { x: c.x, y: d.workArea.y + 10, vx: 0, vy: 0, st: 'air', surfKey: null, target: null, wall: null, ceil: null });
  followLock();
}

function buildTrayMenu() {
  return Menu.buildFromTemplate([
    { label: 'Prismo', enabled: false },
    { type: 'separator' },
    ballMenuItem(),
    { label: 'Brincar sozinho', click: () => command(cat, 'play') },
    { label: 'Dormir', click: () => command(cat, 'sleep') },
    { label: 'Chamar o gato até o mouse', click: callCat },
    { type: 'separator' },
    { label: 'Energia', submenu: energyMenu() },
    lockMenuItem(),
    {
      label: 'Cor',
      submenu: colorMenu(),
    },
    {
      label: 'Tamanho',
      submenu: SIZES.map((s) => ({
        label: s.label,
        type: 'radio',
        checked: config.scale === s.scale,
        click: () => {
          config.scale = s.scale;
          cat.scale = s.scale;
          if (ball) ball.scale = s.scale;
          saveConfig();
          sizeWindow();
          lastPos = '';
        },
      })),
    },
    {
      label: 'Subir nas janelas',
      type: 'checkbox',
      checked: config.climb,
      enabled: Boolean(lister),
      click: (item) => {
        config.climb = item.checked;
        cat.climb = item.checked;
        saveConfig();
        pollWindows();
      },
    },
    {
      label: 'Esconder com app em tela cheia',
      type: 'checkbox',
      checked: config.hideFullscreen,
      visible: process.platform === 'win32',
      click: (item) => {
        config.hideFullscreen = item.checked;
        saveConfig();
      },
    },
    {
      label: 'Abrir junto com o computador',
      type: 'checkbox',
      checked: app.getLoginItemSettings().openAtLogin,
      visible: process.platform !== 'linux',
      click: (item) => app.setLoginItemSettings({ openAtLogin: item.checked }),
    },
    { type: 'separator' },
    { label: 'Sair', click: () => app.quit() },
  ]);
}

function refreshTray() {
  if (tray) tray.setContextMenu(buildTrayMenu());
}

function createTray() {
  const icon = nativeImage.createFromPath(trayIconPath);
  tray = new Tray(icon.isEmpty() ? nativeImage.createEmpty() : icon);
  tray.setToolTip('Prismo');
  tray.setContextMenu(buildTrayMenu());
  tray.on('click', () => tray.popUpContextMenu());
}

// --- Ciclo de vida -----------------------------------------------------------

if (!app.requestSingleInstanceLock()) {
  app.quit();
} else {
  app.on('second-instance', callCat);

  app.whenReady().then(async () => {
    config = loadConfig();
    refreshDisplays();
    for (const ev of ['display-added', 'display-removed', 'display-metrics-changed']) screen.on(ev, refreshDisplays);

    if (process.platform === 'win32') lister = createWin32Lister();
    else if (process.platform === 'linux') lister = await createX11Lister();

    const d = screen.getPrimaryDisplay();
    cat = createCat({ x: d.workArea.x + d.workArea.width / 2, y: d.workArea.y + 10, scale: config.scale });
    cat.climb = config.climb;
    cat.energy = config.energy;

    createWindow();
    createTray();
    await pollWindows();
    const poll = async () => {
      await pollWindows();
      setTimeout(poll, calm ? CALM_POLL_MS : POLL_MS);
    };
    setTimeout(poll, POLL_MS);
    loop();
    setInterval(keepOnTop, 1000);

    if (process.env.PRISMO_BALL) setTimeout(startBall, 1500);
    // Usado para medir o consumo com ele dormindo: manda dormir sempre que acordar.
    if (process.env.PRISMO_SLEEP) setInterval(() => cat.st !== 'sleep' && cat.st !== 'loaf' && command(cat, 'sleep'), 1000);
    if (process.env.PRISMO_SMOKE) {
      // Usado em teste automatizado: roda alguns segundos e sai.
      setTimeout(() => {
        console.log('SMOKE', JSON.stringify({ st: cat.st, x: Math.round(cat.x), y: Math.round(cat.y), lister: Boolean(lister), ball: ball && { key: ball.key, x: Math.round(ball.x), y: Math.round(ball.y) } }));
        app.quit();
      }, Number(process.env.PRISMO_SMOKE));
    }
  });

  app.on('window-all-closed', () => app.quit());
}
