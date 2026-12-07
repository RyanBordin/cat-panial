# Folha de comparação: a peça comprada (antes) e a nossa (depois), com as
# variações novas. Uso: python3 folha.py <saída.png>
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import base, pecas as PC, troncos as TR, plantas as PL, ponte as PO, pedras as PD  # noqa
from arte import *  # noqa

S = 4
BG = (104, 140, 92)
INK = (30, 36, 34)


def font(sz):
    for p in ['/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf']:
        if os.path.exists(p):
            return ImageFont.truetype(p, sz)
    return ImageFont.load_default()


def row(title, imgs, gap=6):
    W = sum(i.size[0] + gap for i in imgs) + gap
    H = max(i.size[1] for i in imgs) + 4
    c = Image.new('RGBA', (W, H), BG)
    x = gap
    for i in imgs:
        c.alpha_composite(i, (x, H - 2 - i.size[1]))
        x += i.size[0] + gap
    return title, c.resize((W * S, H * S), Image.NEAREST)


def main(out):
    rows = []
    antes = ['arbusto', 'arbusto_flor', 'arvore', 'arvore_outono', 'betula', 'cipreste', 'macieira', 'cerejeira', 'arvore_seca']
    rows.append(row('Compradas (antes)', [Image.fromarray(base.piece(COM)) for COM in [PC.COMPRADAS[n][0] for n in antes]]))
    rows.append(row('Refeitas: sem contorno preto, cores do Prismo, tudo balança', [PC.Comprada(n).frame(0).img() for n in antes]))
    rows.append(row('Variações (viradas e de estação)', [PC.Comprada(n, flip=True).frame(0).img() for n in ['arbusto', 'arbusto_escuro', 'arbusto_outono', 'arbusto_flor', 'arvore_outono', 'macieira']]))
    pedras_a = ['pedra', 'pedra2', 'pedra_musgo', 'pedregulho', 'menir', 'pedra_pequena']
    rows.append(row('Pedras: compradas (antes)', [Image.fromarray(base.piece(n)) for n in pedras_a]))
    rows.append(row('Pedras refeitas + variações novas (tamanhos, viradas, musgo)',
                    [PC.Comprada(n).frame(0).img() for n in pedras_a] +
                    [PD.from_pack('pedra', seed=2, flip=True, scale=0.7).img(),
                     PD.from_pack('pedra_musgo', seed=5, scale=1.3, moss=0.5).img(),
                     PD.from_pack('pedregulho', seed=3, flip=True, scale=0.7, ramp=STONE_WARM).img(),
                     PD.from_pack('pedra', seed=5, angle=35, ramp=STONE_BLUE).img()]))
    rows.append(row('Troncos caídos em 8 ângulos (novos)', [TR.tronco(32, 5, a, seed=a, moss=0.3 if a in (8, 150) else 0).img() for a in (8, 30, 55, 80, 100, 125, 150, 172)]))
    rows.append(row('Tocos, galhos e ponte (novos)', [TR.toco(seed=1).img(), TR.toco(5, 5, seed=4, moss=0.5).img(), TR.toco(8, 9, seed=6, moss=0.1).img()] +
                    [TR.galho(16, a, seed=a, leaves=LEAF).img() for a in (10, 50, 140)] + [PO.ponte(26, 40, seed=3).img()]))
    kinds = ['margarida', 'papoula', 'amarela', 'azul', 'rosa', 'lavanda', 'laranja']
    rows.append(row('Flores do campo, capim, samambaia e cogumelos (novos)',
                    [PL.Moita(k, i, big=k in ('margarida', 'papoula')).render(lambda *a: 0).trim().img() for i, k in enumerate(kinds)] +
                    [PL.Moita('capim', 31, n=9, h=(5, 11), spread=5).render(lambda *a: 0).trim().img(),
                     PL.samambaia(1).trim().img()] + [PL.cogumelos(i, k).img() for i, k in enumerate(['vermelho', 'marrom', 'roxo'])]))
    W = max(r[1].size[0] for r in rows) + 40
    H = sum(r[1].size[1] + 44 for r in rows) + 30
    sheet = Image.new('RGB', (W, H), BG)
    d = ImageDraw.Draw(sheet)
    f = font(20)
    y = 20
    for t, im in rows:
        d.text((20, y), t, fill=INK, font=f)
        sheet.paste(im, (20, y + 28), im)
        y += im.size[1] + 44
    sheet.save(out)


if __name__ == '__main__':
    main(sys.argv[1])
