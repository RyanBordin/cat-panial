// Carrega um "sprite pack" (o padrão embutido em pixels, ou um pack
// customizado feito de manifest.json + spritesheet.png) e expõe uma
// interface única de onde o renderer só precisa pedir "me dá o canvas do
// frame X" sem se importar se a arte veio de código ou de um PNG.

import { FRAMES, PALETTE, FRAME_SIZE, DEFAULT_MANIFEST } from './spriteData.js';

function buildFrameCanvasFromGrid(rows, palette, size) {
  const canvas = document.createElement('canvas');
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext('2d');
  for (let y = 0; y < rows.length; y += 1) {
    const row = rows[y];
    for (let x = 0; x < row.length; x += 1) {
      const ch = row[x];
      if (ch === '.') continue;
      const color = palette[ch];
      if (!color) continue;
      ctx.fillStyle = color;
      ctx.fillRect(x, y, 1, 1);
    }
  }
  return canvas;
}

function buildFrameCanvasFromSheet(image, frameSize, col, row) {
  const canvas = document.createElement('canvas');
  canvas.width = frameSize;
  canvas.height = frameSize;
  const ctx = canvas.getContext('2d');
  ctx.imageSmoothingEnabled = false;
  ctx.drawImage(
    image,
    col * frameSize,
    row * frameSize,
    frameSize,
    frameSize,
    0,
    0,
    frameSize,
    frameSize,
  );
  return canvas;
}

export class SpriteEngine {
  constructor() {
    this.manifest = null;
    this.frameSize = FRAME_SIZE;
    this.frameCanvases = new Map();
  }

  loadDefault() {
    this.manifest = DEFAULT_MANIFEST;
    this.frameSize = FRAME_SIZE;
    this.frameCanvases = new Map();
    for (const [key, rows] of Object.entries(FRAMES)) {
      this.frameCanvases.set(key, buildFrameCanvasFromGrid(rows, PALETTE, this.frameSize));
    }
  }

  async loadCustomPack(manifest, imageDataUrl) {
    const image = new Image();
    image.src = imageDataUrl;
    await image.decode();

    this.manifest = manifest;
    this.frameSize = manifest.frameSize;
    this.frameCanvases = new Map();
    for (const [key, pos] of Object.entries(manifest.frames)) {
      this.frameCanvases.set(
        key,
        buildFrameCanvasFromSheet(image, this.frameSize, pos.x, pos.y),
      );
    }
  }

  getAnimation(name) {
    const anim = this.manifest.animations[name];
    if (!anim) {
      throw new Error(`Sprite pack "${this.manifest.name}" não define a animação "${name}"`);
    }
    return anim;
  }

  getDirectionInfo(direction) {
    return this.manifest.directions[direction];
  }

  getFrameCanvas(frameKey) {
    return this.frameCanvases.get(frameKey);
  }
}
