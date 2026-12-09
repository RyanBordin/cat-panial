# Gif das animações de uma região: uma linha por monstro, uma coluna por
# animação, o gato do jogo andando à esquerda pra dar a escala.
# Uso: python3 anima.py <modulo> <saida.gif> [escala]
import importlib, os, sys
from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'npcs'))
from npcs import cat_frames, font, PAL  # noqa: E402
from rig import Canvas, FRAMES  # noqa: E402

ANIMS = ['parado', 'anda', 'prepara', 'ataque', 'dano', 'morre']
FUNDO = {'floresta': ((127, 154, 92), (109, 138, 76), (42, 40, 60)),
         'praia': ((227, 207, 152), (214, 189, 128), (42, 40, 60)),
         'pantano': ((123, 138, 98), (101, 114, 81), (42, 40, 60)),
         'deserto': ((223, 182, 118), (207, 159, 95), (42, 40, 60)),
         'caverna': ((58, 54, 64), (44, 41, 50), (236, 230, 214)),
         'esgoto': ((92, 88, 84), (70, 66, 64), (236, 230, 214))}


def frame(fn, anim, i):
    cv = Canvas()
    n = FRAMES[anim]
    fn(cv, anim, i / n)
    return cv.px


def main():
    mod, out = sys.argv[1], sys.argv[2]
    S = int(sys.argv[3]) if len(sys.argv) > 3 else 6
    M = importlib.import_module(mod).MONSTROS
    bg, chao, ink = FUNDO[mod]
    CW, RH = 26 * S, 34 * S
    W = 30 * S + CW * len(ANIMS) + 20
    H = 50 + RH * len(M)
    cat = cat_frames()
    total = 48
    imgs = []
    for f in range(total):
        img = Image.new('RGB', (W, H), bg)
        d = ImageDraw.Draw(img)
        for j, a in enumerate(ANIMS):
            d.text((30 * S + j * CW + 10, 14), a, font=font(18), fill=ink)
        for r, (nome, fn) in enumerate(M):
            feet = 50 + r * RH + RH - 30
            d.rectangle([0, feet + S, W, feet + S + 6], fill=chao)
            d.text((10, feet - RH + 46), nome, font=font(16), fill=ink)
            cf = cat['walk%d' % (1 + (f // 2) % 4)]
            for (x, y), c in cf.items():
                d.rectangle([10 + x * S, feet + y * S, 10 + x * S + S - 1, feet + y * S + S - 1], fill=PAL[c])
            for j, a in enumerate(ANIMS):
                n = FRAMES[a]
                # As de movimento em loop; golpe, dano e morte tocam e param um pouco.
                k = f % n if a in ('parado', 'anda') else min(n - 1, f % (n + 6))
                px = frame(fn, a, k)
                ox = 30 * S + j * CW + CW // 2
                for (x, y), c in px.items():
                    d.rectangle([ox + x * S, feet + y * S, ox + x * S + S - 1, feet + y * S + S - 1], fill=c)
        imgs.append(img)
    imgs[0].save(out, save_all=True, append_images=imgs[1:], duration=90, loop=0)


if __name__ == '__main__':
    main()
