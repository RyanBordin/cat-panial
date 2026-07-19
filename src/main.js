import { app, BrowserWindow, Tray, Menu, ipcMain, screen, nativeImage } from 'electron';
import path from 'node:path';
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

// --- Constantes de aparência / comportamento -------------------------------
const FRAME_SIZE = 16; // grade do sprite padrão (pixels lógicos)
const RENDER_SCALE = 5; // fator de ampliação do sprite na tela
const SPRITE_SIZE = FRAME_SIZE * RENDER_SCALE; // 80px
const WINDOW_SIZE = SPRITE_SIZE + 20; // um pouco de folga para arrastar

const TICK_MS = 50; // frequência do "cérebro" do gato (20x por segundo)
const WALK_SPEED = 70; // pixels por segundo

const IDLE_MIN_MS = 800;
const IDLE_MAX_MS = 2500;
const WALK_MIN_MS = 1200;
const WALK_MAX_MS = 4000;
const SLEEP_MIN_MS = 7000;
const SLEEP_MAX_MS = 16000;
const WAKE_MS = 500;
const SLEEP_CHANCE = 0.2; // chance de dormir ao sair do estado "idle"

const DIRECTIONS = {
  n: [0, -1],
  ne: [Math.SQRT1_2, -Math.SQRT1_2],
  e: [1, 0],
  se: [Math.SQRT1_2, Math.SQRT1_2],
  s: [0, 1],
  sw: [-Math.SQRT1_2, Math.SQRT1_2],
  w: [-1, 0],
  nw: [-Math.SQRT1_2, -Math.SQRT1_2],
};
const DIRECTION_KEYS = Object.keys(DIRECTIONS);

const spritesDir = path.join(__dirname, '..', 'assets', 'sprites');
const iconPath = path.join(__dirname, '..', 'build', 'icon.png');
const configPath = path.join(app.getPath('userData'), 'cat-panial-config.json');

let win = null;
let tray = null;
let tickInterval = null;

const pet = {
  state: 'idle', // idle | walk | sleep | wake | drag
  direction: 's',
  timer: IDLE_MIN_MS,
  paused: false,
};

let stateBeforeGesture = 'idle';

function randRange(min, max) {
  return min + Math.random() * (max - min);
}

function pickDirection() {
  return DIRECTION_KEYS[Math.floor(Math.random() * DIRECTION_KEYS.length)];
}

function sendToRenderer(channel, payload) {
  if (win && !win.isDestroyed()) {
    win.webContents.send(channel, payload);
  }
}

function sendState() {
  sendToRenderer('pet-state', { state: pet.state, direction: pet.direction });
}

function enterState(state, direction) {
  pet.state = state;
  if (direction) pet.direction = direction;

  switch (state) {
    case 'idle':
      pet.timer = randRange(IDLE_MIN_MS, IDLE_MAX_MS);
      break;
    case 'walk':
      pet.direction = direction || pickDirection();
      pet.timer = randRange(WALK_MIN_MS, WALK_MAX_MS);
      break;
    case 'sleep':
      pet.timer = randRange(SLEEP_MIN_MS, SLEEP_MAX_MS);
      break;
    case 'wake':
      pet.timer = WAKE_MS;
      break;
    case 'drag':
      pet.timer = Number.POSITIVE_INFINITY;
      break;
    default:
      break;
  }
  sendState();
}

function advanceState() {
  switch (pet.state) {
    case 'idle':
      enterState(Math.random() < SLEEP_CHANCE ? 'sleep' : 'walk');
      break;
    case 'walk':
      enterState('idle');
      break;
    case 'sleep':
      enterState('wake');
      break;
    case 'wake':
      enterState('idle');
      break;
    default:
      enterState('idle');
  }
}

function moveWindow() {
  if (!win || win.isDestroyed()) return;

  const bounds = win.getBounds();
  const display = screen.getDisplayMatching(bounds);
  const area = display.workArea;
  const [dx, dy] = DIRECTIONS[pet.direction];
  const distance = (WALK_SPEED * TICK_MS) / 1000;

  let newX = bounds.x + dx * distance;
  let newY = bounds.y + dy * distance;

  const minX = area.x;
  const maxX = area.x + area.width - bounds.width;
  const minY = area.y;
  const maxY = area.y + area.height - bounds.height;

  let hitEdge = false;
  if (newX < minX) {
    newX = minX;
    hitEdge = true;
  } else if (newX > maxX) {
    newX = maxX;
    hitEdge = true;
  }
  if (newY < minY) {
    newY = minY;
    hitEdge = true;
  } else if (newY > maxY) {
    newY = maxY;
    hitEdge = true;
  }

  win.setPosition(Math.round(newX), Math.round(newY));

  if (hitEdge) {
    // Bateu na borda da tela: escolhe uma nova direção livremente (entre as
    // 8 possíveis) em vez de ficar "preso" olhando pra parede.
    enterState('walk');
  }
}

function tick() {
  if (pet.paused) return;

  pet.timer -= TICK_MS;
  if (pet.state === 'walk') {
    moveWindow();
  }
  if (pet.timer <= 0) {
    advanceState();
  }
}

// --- Sprite packs customizados ---------------------------------------------

function listCustomPacks() {
  if (!fs.existsSync(spritesDir)) return [];
  return fs
    .readdirSync(spritesDir, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .filter((name) => fs.existsSync(path.join(spritesDir, name, 'manifest.json')));
}

function loadCustomPack(name) {
  const dir = path.join(spritesDir, name);
  const manifest = JSON.parse(fs.readFileSync(path.join(dir, 'manifest.json'), 'utf-8'));
  const sheetPath = path.join(dir, manifest.sheet || 'spritesheet.png');
  const imageBuffer = fs.readFileSync(sheetPath);
  const imageDataUrl = `data:image/png;base64,${imageBuffer.toString('base64')}`;
  return { manifest, imageDataUrl };
}

function loadConfig() {
  try {
    return JSON.parse(fs.readFileSync(configPath, 'utf-8'));
  } catch {
    return { activeSpritePack: 'default' };
  }
}

function saveConfig(config) {
  try {
    fs.writeFileSync(configPath, JSON.stringify(config, null, 2));
  } catch (err) {
    console.error('Não foi possível salvar a configuração:', err);
  }
}

function applySpritePack(name) {
  if (name === 'default') {
    sendToRenderer('sprite-pack', { name: 'default' });
    return;
  }
  try {
    const { manifest, imageDataUrl } = loadCustomPack(name);
    sendToRenderer('sprite-pack', { name, manifest, imageDataUrl });
  } catch (err) {
    console.error(`Falha ao carregar o sprite pack "${name}", usando o padrão:`, err);
    sendToRenderer('sprite-pack', { name: 'default' });
  }
}

function buildTrayMenu() {
  const config = loadConfig();
  const activePack = config.activeSpritePack || 'default';
  const packs = ['default', ...listCustomPacks()];

  const skinItems = packs.map((name) => ({
    label: name === 'default' ? 'Padrão (embutido)' : name,
    type: 'radio',
    checked: activePack === name,
    click: () => {
      config.activeSpritePack = name;
      saveConfig(config);
      applySpritePack(name);
    },
  }));

  return Menu.buildFromTemplate([
    { label: 'Cat Panial', enabled: false },
    { type: 'separator' },
    { label: 'Skin', submenu: skinItems },
    { type: 'separator' },
    { label: 'Sair', click: () => app.quit() },
  ]);
}

function createTray() {
  const icon = nativeImage.createFromPath(iconPath).resize({ width: 16, height: 16 });
  tray = new Tray(icon.isEmpty() ? nativeImage.createEmpty() : icon);
  tray.setToolTip('Cat Panial');
  tray.setContextMenu(buildTrayMenu());
}

function createWindow() {
  const display = screen.getPrimaryDisplay();
  const { workArea } = display;
  const startX = Math.round(workArea.x + workArea.width / 2 - WINDOW_SIZE / 2);
  const startY = Math.round(workArea.y + workArea.height - WINDOW_SIZE - 40);

  win = new BrowserWindow({
    width: WINDOW_SIZE,
    height: WINDOW_SIZE,
    x: startX,
    y: startY,
    frame: false,
    transparent: true,
    hasShadow: false,
    resizable: false,
    movable: true,
    skipTaskbar: true,
    alwaysOnTop: true,
    show: false,
    webPreferences: {
      preload: path.join(__dirname, 'preload.cjs'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
    },
  });

  win.setAlwaysOnTop(true, 'screen-saver');
  win.setVisibleOnAllWorkspaces(true, { visibleOnFullScreen: true });
  win.loadFile(path.join(__dirname, 'index.html'));

  win.once('ready-to-show', () => {
    win.show();
    const config = loadConfig();
    applySpritePack(config.activeSpritePack || 'default');
    enterState('idle');
  });

  win.on('closed', () => {
    win = null;
  });
}

// --- IPC ---------------------------------------------------------------

ipcMain.on('pointer-down', () => {
  stateBeforeGesture = pet.state;
  pet.paused = true;
  enterState('drag');
});

ipcMain.on('pointer-up', (_event, { isClick } = {}) => {
  pet.paused = false;

  if (isClick) {
    if (stateBeforeGesture === 'sleep') {
      enterState('wake');
    } else {
      app.quit();
    }
    return;
  }

  enterState(stateBeforeGesture === 'sleep' ? 'wake' : 'idle');
});

// --- Ciclo de vida do app ------------------------------------------------

app.whenReady().then(() => {
  createWindow();
  createTray();
  tickInterval = setInterval(tick, TICK_MS);
});

app.on('window-all-closed', () => {
  if (tickInterval) clearInterval(tickInterval);
  app.quit();
});

app.on('activate', () => {
  if (BrowserWindow.getAllWindows().length === 0) createWindow();
});
