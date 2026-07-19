import { SpriteEngine } from './spriteEngine.js';

const canvas = document.getElementById('cat');
const ctx = canvas.getContext('2d');
ctx.imageSmoothingEnabled = false;

const engine = new SpriteEngine();
engine.loadDefault();

let current = { state: 'idle', direction: 's' };
let frameIndex = 0;
let frameElapsed = 0;
let lastTimestamp = null;

// Tamanho fixo em tela do gato (em CSS px), igual em qualquer sprite pack —
// deve bater com SPRITE_SIZE em src/main.js, que reserva esse espaço na
// janela. Assim um pack customizado pode usar qualquer frameSize (16, 32,
// 64...) sem estourar a janela nem precisar redimensioná-la.
const TARGET_DISPLAY_SIZE = 80;

function resizeCanvasToFrame() {
  const size = engine.frameSize;
  canvas.width = size;
  canvas.height = size;
  canvas.style.width = `${TARGET_DISPLAY_SIZE}px`;
  canvas.style.height = `${TARGET_DISPLAY_SIZE}px`;
}

function animationForState() {
  if (current.state === 'walk') {
    const dirInfo = engine.getDirectionInfo(current.direction);
    return dirInfo || { anim: 'idle', flip: false };
  }
  if (current.state === 'sleep') return { anim: 'sleep', flip: false };
  if (current.state === 'wake') return { anim: 'wake', flip: false };
  if (current.state === 'drag') return { anim: 'drag', flip: false };
  return { anim: 'idle', flip: false };
}

function draw() {
  const { anim, flip } = animationForState();
  const animation = engine.getAnimation(anim);
  const key = animation.frames[frameIndex % animation.frames.length];
  const frameCanvas = engine.getFrameCanvas(key);

  ctx.clearRect(0, 0, canvas.width, canvas.height);
  if (!frameCanvas) return;

  ctx.save();
  if (flip) {
    ctx.translate(canvas.width, 0);
    ctx.scale(-1, 1);
  }
  ctx.drawImage(frameCanvas, 0, 0);
  ctx.restore();
}

function loop(timestamp) {
  if (lastTimestamp === null) lastTimestamp = timestamp;
  const dt = timestamp - lastTimestamp;
  lastTimestamp = timestamp;

  const { anim } = animationForState();
  const animation = engine.getAnimation(anim);
  const frameDurationMs = 1000 / animation.fps;

  frameElapsed += dt;
  if (frameElapsed >= frameDurationMs) {
    frameElapsed = 0;
    frameIndex = (frameIndex + 1) % animation.frames.length;
  }

  draw();
  requestAnimationFrame(loop);
}

function onStateChanged(data) {
  const animChanged =
    data.state !== current.state ||
    (data.state === 'walk' && data.direction !== current.direction);
  current = data;
  if (animChanged) {
    frameIndex = 0;
    frameElapsed = 0;
  }
}

async function loadSpritePack(payload) {
  if (payload.name === 'default') {
    engine.loadDefault();
  } else {
    await engine.loadCustomPack(payload.manifest, payload.imageDataUrl);
  }
  resizeCanvasToFrame();
  frameIndex = 0;
  frameElapsed = 0;
}

window.catAPI.onState(onStateChanged);
window.catAPI.onSpritePack(loadSpritePack);

resizeCanvasToFrame();
requestAnimationFrame(loop);

// --- Clique vs. arraste --------------------------------------------------
// A janela inteira é arrastável nativamente via CSS (-webkit-app-region:
// drag), então aqui só precisamos distinguir "foi um clique" de "foi um
// arraste de verdade" olhando a distância percorrida entre mousedown e
// mouseup. Clique com o gato dormindo o acorda; clique com o gato acordado
// fecha o programa; um arraste real nunca fecha nada.
const CLICK_DISTANCE_THRESHOLD = 6;
const CLICK_TIME_THRESHOLD = 600;

let pointerStart = null;

document.addEventListener('mousedown', (event) => {
  if (event.button !== 0) return;
  pointerStart = { x: event.screenX, y: event.screenY, t: Date.now() };
  window.catAPI.pointerDown();
});

document.addEventListener('mouseup', (event) => {
  if (event.button !== 0 || !pointerStart) return;
  const dx = event.screenX - pointerStart.x;
  const dy = event.screenY - pointerStart.y;
  const distance = Math.hypot(dx, dy);
  const elapsed = Date.now() - pointerStart.t;
  const isClick = distance < CLICK_DISTANCE_THRESHOLD && elapsed < CLICK_TIME_THRESHOLD;
  pointerStart = null;
  window.catAPI.pointerUp(isClick);
});
