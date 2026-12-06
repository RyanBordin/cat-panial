// Só desenha: o processo principal manda o quadro atual e a cor.
import { CW, CH, pixels } from './cat/layout.js';

const canvas = document.getElementById('cat');
const ctx = canvas.getContext('2d');
canvas.width = CW;
canvas.height = CH;

let pose = { frame: 'sit_a', face: 1, mode: 'stand', shear: 0 };
let color = '#e8893f';
let filled = new Set();
let holding = false;
let over = false;

function draw() {
  ctx.clearRect(0, 0, CW, CH);
  ctx.fillStyle = color;
  filled = new Set();
  for (const [x, y] of pixels(pose)) {
    ctx.fillRect(x, y, 1, 1);
    filled.add(y * CW + x);
  }
}

window.catAPI.onPose((p) => {
  pose = p;
  draw();
});
window.catAPI.onLook((l) => {
  color = l.color;
  draw();
});

// O mouse está em cima de um pixel do gato (com 1 pixel de folga)?
function hit(e) {
  const r = canvas.getBoundingClientRect();
  const x = Math.floor(((e.clientX - r.left) / r.width) * CW);
  const y = Math.floor(((e.clientY - r.top) / r.height) * CH);
  for (let dy = -1; dy <= 1; dy += 1)
    for (let dx = -1; dx <= 1; dx += 1) if (filled.has((y + dy) * CW + (x + dx))) return { x, y };
  return null;
}

function setOver(v) {
  if (v === over) return;
  over = v;
  document.body.classList.toggle('over', v);
}

document.addEventListener('mousemove', (e) => {
  if (!holding) setOver(Boolean(hit(e)));
});
document.addEventListener('mouseleave', () => {
  if (!holding) setOver(false);
});
document.addEventListener('pointerdown', (e) => {
  if (e.button !== 0) return;
  const h = hit(e);
  if (!h) return;
  holding = true;
  document.body.classList.add('holding');
  try {
    canvas.setPointerCapture(e.pointerId);
  } catch {
    // sem captura, tudo bem
  }
  window.catAPI.grab(h.x, h.y);
});
function up() {
  if (!holding) return;
  holding = false;
  document.body.classList.remove('holding');
  window.catAPI.release();
}
document.addEventListener('pointerup', up);
// Botão direito em cima do gato: menu dele.
document.addEventListener('contextmenu', (e) => {
  e.preventDefault();
  if (hit(e)) window.catAPI.menu();
});
document.addEventListener('pointercancel', up);
window.addEventListener('blur', up);

draw();
