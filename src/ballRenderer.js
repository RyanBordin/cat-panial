// Desenha a bolinha e avisa o processo principal quando ela é pega.
const canvas = document.getElementById('cat');
const ctx = canvas.getContext('2d');

const ROWS = ['.###.', '#####', '#####', '#####', '.###.'];
ctx.fillStyle = '#e8475f';
ROWS.forEach((r, y) => [...r].forEach((c, x) => c === '#' && ctx.fillRect(x + 1, y + 1, 1, 1)));
ctx.fillStyle = '#ffd6dc';
ctx.fillRect(2, 2, 1, 1); // brilho

let holding = false;
document.body.classList.add('over');
document.addEventListener('pointerdown', (e) => {
  if (e.button !== 0) return;
  holding = true;
  document.body.classList.add('holding');
  try {
    canvas.setPointerCapture(e.pointerId);
  } catch {
    // sem captura, tudo bem
  }
  window.catAPI.grab(0, 0);
});
function up() {
  if (!holding) return;
  holding = false;
  document.body.classList.remove('holding');
  window.catAPI.release();
}
document.addEventListener('pointerup', up);
document.addEventListener('pointercancel', up);
window.addEventListener('blur', up);
document.addEventListener('contextmenu', (e) => {
  e.preventDefault();
  window.catAPI.menu();
});
