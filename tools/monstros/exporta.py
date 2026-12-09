# Gera native/src/bestiario.rs com todos os quadros de todos os monstros
# (pixels relativos aos pés, olhando pra direita). Rodar de novo sempre que
# mexer num desenho: python3 exporta.py
import os, sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from rig import Canvas, FRAMES  # noqa: E402
import floresta, praia, pantano, deserto, caverna, seixo, esgoto  # noqa: E402

ANIMS = ['parado', 'anda', 'prepara', 'ataque', 'dano', 'morre']
REGIOES = [('Floresta', floresta), ('Praia', praia), ('Pântano', pantano),
           ('Deserto', deserto), ('Caverna', caverna)]


def main():
    pal, idx = [], {}
    px = []
    mobs = []
    todos = [(reg, nome, fn) for reg, mod in REGIOES for nome, fn in mod.MONSTROS]
    # O Seixo (um em cada região com água), depois dos 20.
    todos += [(reg, nome, fn) for (nome, reg, _, _), (_, fn) in zip(seixo.VARIANTES, seixo.MONSTROS)]
    # Os do esgoto de Rivera, depois dos Seixos.
    todos += [('Esgoto', nome, fn) for nome, fn in esgoto.MONSTROS]
    for reg, nome, fn in todos:
        if True:
            frames = []
            box = None
            for a in ANIMS:
                for i in range(FRAMES[a]):
                    cv = Canvas()
                    fn(cv, a, i / FRAMES[a])
                    start = len(px)
                    for (x, y), c in sorted(cv.px.items(), key=lambda p: (p[0][1], p[0][0])):
                        if c not in idx:
                            idx[c] = len(pal)
                            pal.append(c)
                        assert -128 <= x < 128 and -128 <= y < 128, (nome, a, x, y)
                        px.append((x, y, idx[c]))
                    frames.append((start, len(px) - start))
                    if a == 'anda' and i == 0:
                        x0, y0, x1, y1 = cv.bounds()
                        box = (max(-x0, x1 + 1), -y0 + 1)
            mobs.append((reg, nome, frames, box))
    assert len(pal) < 256
    out = []
    w = out.append
    w('// Gerado por tools/monstros/exporta.py: não editar à mão.')
    w('// Os quadros dos monstros desenhados por partes (pixels relativos aos')
    w('// pés, olhando pra direita; 1 px da arte = 2 px do mapa).')
    w('')
    w('/// Ordem das animações e quantos quadros cada uma tem.')
    w('pub const ANIMS: [(&str, usize); %d] = [%s];' % (
        len(ANIMS), ', '.join('("%s", %d)' % (a, FRAMES[a]) for a in ANIMS)))
    w('pub const QUADROS_POR_MONSTRO: usize = %d;' % sum(FRAMES[a] for a in ANIMS))
    w('')
    w('pub static PAL: [u32; %d] = [' % len(pal))
    for i in range(0, len(pal), 8):
        w('    ' + ' '.join('0x%02x%02x%02x,' % c for c in pal[i:i + 8]))
    w('];')
    w('')
    w('/// (x + 128, y + 128, cor) de cada pixel, quadro atrás de quadro.')
    w('pub static PX: &[u8] = include_bytes!("bestiario.bin");')
    w('')
    w('/// Um monstro: nome, região, quadros (início e tamanho em PX) e meia')
    w('/// largura e altura do primeiro quadro andando (em pixels da arte).')
    w('pub struct Arte {')
    w('    pub nome: &\'static str,')
    w('    pub regiao: &\'static str,')
    w('    pub quadros: [(u32, u16); %d],' % sum(FRAMES[a] for a in ANIMS))
    w('    pub meia_largura: i32,')
    w('    pub altura: i32,')
    w('}')
    w('')
    w('pub static ARTES: [Arte; %d] = [' % len(mobs))
    for reg, nome, frames, box in mobs:
        w('    Arte {')
        w('        nome: "%s",' % nome)
        w('        regiao: "%s",' % reg)
        q = ', '.join('(%d, %d)' % f for f in frames)
        w('        quadros: [%s],' % q)
        w('        meia_largura: %d,' % box[0])
        w('        altura: %d,' % box[1])
        w('    },')
    w('];')
    dst = os.path.join(AQUI, '..', '..', 'native', 'src', 'bestiario.rs')
    open(dst, 'w').write('\n'.join(out) + '\n')
    open(dst[:-3] + '.bin', 'wb').write(bytes(v for x, y, c in px for v in (x + 128, y + 128, c)))
    print(dst, len(mobs), 'monstros', len(px), 'pixels', len(pal), 'cores')


if __name__ == '__main__':
    main()
