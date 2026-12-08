# Prévia do Seixo: uma linha por região, uma coluna por animação, com a
# água (ou areia) da região embaixo da linha. Uso:
#   python3 previa_seixo.py grade.gif
import os, sys
from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'npcs'))
from npcs import font  # noqa: E402
from rig import Canvas, FRAMES, P  # noqa: E402
import seixo  # noqa: E402

ANIMS = ['parado', 'anda', 'prepara', 'ataque', 'dano', 'morre']
# chão, água/terra, espuma/torrão
FUNDO = {'Floresta': ('#7f9a5c', '#4f86a0', '#a8d0dc'), 'Praia': ('#e3cf98', '#58a8c0', '#d8f0f0'),
         'Pântano': ('#7b8a62', '#5a6a4a', '#8a9a6a'), 'Deserto': ('#dfb676', '#cf9f5f', '#b8854a'),
         'Caverna': ('#3a3640', '#2c3a52', '#5a7a9a'), 'Rivera': ('#a8a29a', '#5a8ab8', '#b8d4ec'),
         'Jardim': ('#86a85c', '#4a8aa0', '#c0e4ec')}


def main():
    out = sys.argv[1]
    S = 7
    CW, RH = 22 * S, 20 * S
    W = 120 + CW * len(ANIMS)
    H = 40 + RH * len(seixo.VARIANTES)
    imgs = []
    for f in range(48):
        img = Image.new('RGB', (W, H), (52, 50, 66))
        d = ImageDraw.Draw(img)
        for j, a in enumerate(ANIMS):
            d.text((120 + j * CW + 10, 10), a, font=font(18), fill=(236, 230, 214))
        for r, (nome, reg, cores, onde) in enumerate(seixo.VARIANTES):
            top = 40 + r * RH
            chao, agua, esp = (P(c) for c in FUNDO[reg])
            feet = top + RH - 6 * S
            d.rectangle([0, top, W, top + RH - 1], fill=chao)
            d.text((8, top + 10), reg, font=font(16), fill=(30, 28, 40))
            d.text((8, top + 32), onde, font=font(14), fill=(30, 28, 40))
            fn = seixo.MONSTROS[r][1]
            for j, a in enumerate(ANIMS):
                n = FRAMES[a]
                k = f % n if a in ('parado', 'anda') else min(n - 1, f % (n + 6))
                cv = Canvas()
                fn(cv, a, k / n)
                ox = 120 + j * CW + CW // 2
                # Poça (ou buraco na areia) onde ele mora.
                d.ellipse([ox - 8 * S, feet - 2 * S, ox + 8 * S, feet + 3 * S], fill=agua)
                for (x, y), c in cv.px.items():
                    d.rectangle([ox + x * S, feet + y * S, ox + x * S + S - 1, feet + y * S + S - 1], fill=c)
                # Marola na linha.
                if cv.px:
                    xs = [x for (x, y) in cv.px if y >= -1]
                    if xs:
                        for x in (min(xs) - 1, max(xs) + 1):
                            d.rectangle([ox + x * S, feet, ox + x * S + S - 1, feet + S - 1], fill=esp)
        imgs.append(img)
    imgs[0].save(out, save_all=True, append_images=imgs[1:], duration=90, loop=0)


if __name__ == '__main__':
    main()
