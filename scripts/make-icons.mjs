// Gera a logo do Cat Panial a partir do próprio quadro do gato sentado
// (src/cat/frames.js), pixel por pixel, sem borrar em nenhum tamanho.
//
//   node scripts/make-icons.mjs
//
// Saída:
//   build/icon.png       512x512, usado no instalador, no Linux e no macOS
//   build/icon.ico       vários tamanhos, usado no .exe do Windows
//   src/icons/tray.png   16x16, ícone da bandeja do sistema
//   src/icons/tray@2x.png 32x32, a mesma bandeja em telas com zoom de 200%
//
// Não depende de nada além do Node.

import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';
import { FRAMES } from '../src/cat/frames.js';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
// Corta as colunas vazias em volta para centralizar o gato de verdade.
const FRAME = (() => {
  const rows = FRAMES.sit_a;
  const cols = rows.flatMap((r) => [...r].map((c, x) => (c === '#' ? x : -1))).filter((x) => x >= 0);
  const x1 = Math.min(...cols);
  const x2 = Math.max(...cols);
  return rows.map((r) => r.padEnd(x2 + 1, '.').slice(x1, x2 + 1));
})();
const COLOR = [0xe8, 0x89, 0x3f]; // laranja, o mesmo da cor padrão do gato

// --- Desenho ---------------------------------------------------------------

const fw = Math.max(...FRAME.map((r) => r.length));
const fh = FRAME.length;

/** RGBA de size x size com o gato sentado centralizado, em escala inteira. */
function render(size, scale) {
  const px = Buffer.alloc(size * size * 4);
  const ox = Math.floor((size - fw * scale) / 2);
  const oy = Math.floor((size - fh * scale) / 2);
  FRAME.forEach((row, y) =>
    [...row].forEach((c, x) => {
      if (c !== '#') return;
      for (let dy = 0; dy < scale; dy += 1)
        for (let dx = 0; dx < scale; dx += 1) {
          const i = ((oy + y * scale + dy) * size + (ox + x * scale + dx)) * 4;
          px[i] = COLOR[0];
          px[i + 1] = COLOR[1];
          px[i + 2] = COLOR[2];
          px[i + 3] = 255;
        }
    }),
  );
  return px;
}

/** Maior escala inteira em que o gato cabe com um respiro em volta. */
function scaleFor(size) {
  const room = size >= 64 ? 0.86 : 0.94; // ícones grandes pedem mais margem
  return Math.max(1, Math.floor((size * room) / Math.max(fw, fh)));
}

// --- PNG --------------------------------------------------------------------

const CRC = new Int32Array(256).map((_, n) => {
  let c = n;
  for (let k = 0; k < 8; k += 1) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c;
});
function crc32(buf) {
  let c = -1;
  for (const b of buf) c = CRC[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ -1) >>> 0;
}
function chunk(type, data) {
  const head = Buffer.alloc(8);
  head.writeUInt32BE(data.length, 0);
  head.write(type, 4, 'ascii');
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([head.subarray(4), data])));
  return Buffer.concat([head, data, crc]);
}
function png(size, rgba) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8; // bits por canal
  ihdr[9] = 6; // RGBA
  const raw = Buffer.alloc(size * (size * 4 + 1));
  for (let y = 0; y < size; y += 1) rgba.copy(raw, y * (size * 4 + 1) + 1, y * size * 4, (y + 1) * size * 4);
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', zlib.deflateSync(raw, { level: 9 })),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

const iconPng = (size, scale = scaleFor(size)) => png(size, render(size, scale));

// --- ICO (cada tamanho é um PNG desenhado à parte, nada é reduzido) ---------

function ico(sizes) {
  const images = sizes.map((s) => iconPng(s));
  const header = Buffer.alloc(6 + 16 * sizes.length);
  header.writeUInt16LE(1, 2); // tipo: ícone
  header.writeUInt16LE(sizes.length, 4);
  let offset = header.length;
  sizes.forEach((s, i) => {
    const e = 6 + 16 * i;
    header[e] = s >= 256 ? 0 : s;
    header[e + 1] = s >= 256 ? 0 : s;
    header.writeUInt16LE(1, e + 4); // planos
    header.writeUInt16LE(32, e + 6); // bits por pixel
    header.writeUInt32LE(images[i].length, e + 8);
    header.writeUInt32LE(offset, e + 12);
    offset += images[i].length;
  });
  return Buffer.concat([header, ...images]);
}

// --- Saída ------------------------------------------------------------------

function write(rel, data) {
  const file = path.join(root, rel);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, data);
  console.log(`${rel} (${data.length} bytes)`);
}

write('build/icon.png', iconPng(512));
write('build/icon.ico', ico([16, 20, 24, 32, 40, 48, 64, 128, 256]));
// Na bandeja o gato fica em tamanho real (1 pixel do desenho = 1 pixel da
// tela), como ele aparece no jogo no menor tamanho.
write('src/icons/tray.png', iconPng(16, 1));
write('src/icons/tray@2x.png', iconPng(32, 2));
