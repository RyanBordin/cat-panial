# Exporta as peças de cenário:
#   <pasta dos mapas>/cenario-pecas.png   o quadro parado de cada peça (o gerador
#                                          dos mapas e o Tiled usam)
#   native/src/cenario.rs + cenario.bin   os quadros de todas as animações (o
#                                          jogo usa; vão dentro do exe)
# Uso: python3 exporta.py [pasta dos mapas]   (o gen.py chama sozinho)
import os, sys, zlib
import numpy as np
from PIL import Image
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import catalogo as C  # noqa

NATIVE = os.path.join(HERE, '..', '..', 'native', 'src')
_cache = None


def itens():
    global _cache
    if _cache is None:
        _cache = C.todas()
    return _cache


def folha():
    """(imagem da folha, {nome: (x, y, w, h, kind)}): todas as peças numa
    fileira, na ordem do catálogo (as novas entram no fim, então quem já
    estava não muda de lugar e os mapas antigos continuam valendo)."""
    its = itens()
    W = sum(i.img.shape[1] + 1 for i in its)
    H = max(i.img.shape[0] for i in its)
    sheet = np.zeros((H, W, 4), np.uint8)
    pos = {}
    x = 0
    for it in its:
        h, w = it.img.shape[:2]
        sheet[0:h, x:x + w] = it.img
        pos[it.nome] = (x, 0, w, h, it.kind)
        x += w + 1
    return Image.fromarray(sheet, 'RGBA'), pos


def de_rivera():
    """Nomes das peças de Rivera (o gerador do mundo não usa: lá os mesmos
    nomes são outras peças compradas)."""
    return {i.nome for i in itens() if getattr(i, 'rivera', False)}


def rust():
    its = [i for i in itens() if i.animada]
    pal = {(0, 0, 0): 0}
    frames = []          # bytes de cada quadro único
    seen = {}
    artes = []
    for it in its:
        h, w = it.img.shape[:2]

        def fid(f):
            k = f.tobytes()
            if k not in seen:
                idx = np.zeros((h, w), '<u2')
                m = f[:, :, 3] > 0
                for y, x in zip(*np.nonzero(m)):
                    c = tuple(int(v) for v in f[y, x, :3])
                    if c not in pal:
                        pal[c] = len(pal)
                    idx[y, x] = pal[c]
                seen[k] = len(frames)
                frames.append(idx.tobytes())
            return seen[k]
        v = [fid(f) for f in it.vento]
        d = [fid(f) for f in it.sacode_d]
        e = [fid(f) for f in it.sacode_e]
        artes.append((it.nome, w, h, v, d, e, it.periodo or C.VENTO_T))
    assert len(pal) <= 65536, f'cores demais: {len(pal)}'
    offs = []
    raw = b''
    for f in frames:
        offs.append(len(raw) // 2)
        raw += f
    blob = zlib.compress(raw, 9)
    open(os.path.join(NATIVE, 'cenario.bin'), 'wb').write(blob)
    pl = sorted(pal.items(), key=lambda kv: kv[1])
    L = ['// Gerado por tools/cenario/exporta.py: não editar à mão.',
         '// Quadros das peças de cenário que mexem (vento e sacudida quando o gato',
         '// encosta). Cada quadro: w*h índices u16 (little-endian) na paleta (0 = vazio), linha',
         '// por linha; todos juntos e comprimidos (zlib) em cenario.bin.',
         '',
         f'pub const VENTO_T: f64 = {C.VENTO_T};',
         f'pub const SACODE_T: f64 = {C.SACODE_T};',
         f'pub const BYTES: usize = {len(raw)};',
         '',
         f'pub static PAL: [u32; {len(pl)}] = [']
    for i in range(0, len(pl), 8):
        L.append('    ' + ' '.join('0x%02x%02x%02x,' % c for c, _ in pl[i:i + 8]))
    L += ['];', '', 'pub static ZIP: &[u8] = include_bytes!("cenario.bin");', '',
          '/// Início de cada quadro (em índices u16, depois de descomprimir).',
          f'pub static QUADROS: [u32; {len(offs)}] = [']
    for i in range(0, len(offs), 12):
        L.append('    ' + ' '.join(f'{o},' for o in offs[i:i + 12]))
    L += ['];', '', 'pub struct Arte {', '    pub nome: &\'static str,', '    pub w: i32,', '    pub h: i32,',
          '    pub vento: &\'static [u16],', '    pub sacode_d: &\'static [u16],', '    pub sacode_e: &\'static [u16],',
          '    /// Uma volta do vento (ou do fogo, da água), em segundos.', '    pub periodo: f64,', '}', '',
          f'pub static ARTES: [Arte; {len(artes)}] = [']
    for n, w, h, v, d, e, p in artes:
        L.append(f'    Arte {{ nome: "{n}", w: {w}, h: {h}, vento: &{v}, sacode_d: &{d}, sacode_e: &{e}, periodo: {p!r} }},')
    L.append('];')
    open(os.path.join(NATIVE, 'cenario_dados.rs'), 'w', encoding='utf-8').write('\n'.join(L) + '\n')
    return len(artes), len(frames), len(raw), len(blob), len(pal)


if __name__ == '__main__':
    out = sys.argv[1] if len(sys.argv) > 1 else None
    if out:
        folha()[0].save(os.path.join(out, 'cenario-pecas.png'))
    print('peças animadas %d, quadros %d, %d bytes -> %d comprimidos, %d cores' % rust())
