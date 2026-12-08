# Cena de prévia: o gato na margem, o Seixo na água; ele surge, cospe a
# pedra, o gato desvia e derruba com flechas. Uso: python3 cena_seixo.py saida.gif [variante]
import os, sys
from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'npcs'))
from npcs import cat_frames, PAL  # noqa: E402
from rig import Canvas, FRAMES, P  # noqa: E402
import seixo  # noqa: E402

S = 7
W, H = 100 * S, 46 * S
FEET = 32


def main():
    out = sys.argv[1]
    v = int(sys.argv[2]) if len(sys.argv) > 2 else 0
    nome, reg, cores, _ = seixo.VARIANTES[v]
    fn = seixo.MONSTROS[v][1]
    cat = cat_frames()
    # Roteiro: (animação, quadros por quadro do gif, repetições)
    roteiro = [('parado', 1, 2), ('prepara', 1, 1), ('ataque', 1, 1), ('parado', 1, 1),
               ('prepara', 1, 1), ('ataque', 1, 1), ('dano', 2, 1), ('parado', 1, 1),
               ('prepara', 1, 1), ('ataque', 1, 1), ('morre', 2, 1)]
    seq = []
    for a, rep, vezes in roteiro:
        for _ in range(vezes):
            for i in range(FRAMES[a]):
                seq += [(a, i)] * rep
    seq += [('fim', 0)] * 10
    MX = 80
    pedras, flechas = [], []
    catx, pulo, hit = 14.0, 0, 0
    imgs = []
    n_ataque = 0
    for f, (a, i) in enumerate(seq):
        img = Image.new('RGB', (W, H), P('#7f9a5c'))
        d = ImageDraw.Draw(img)
        d.rectangle([62 * S, (FEET - 6) * S, W, H], fill=P('#4f86a0'))
        d.rectangle([62 * S, (FEET - 6) * S, W, (FEET - 5) * S], fill=P('#a8d0dc'))

        def px(x, y, c):
            d.rectangle([x * S, y * S, x * S + S - 1, y * S + S - 1], fill=c)
        # Seixo.
        if a != 'fim':
            cv = Canvas()
            fn(cv, a, i / FRAMES[a])
            for (x, y), c in cv.px.items():
                px(MX - x, FEET + y, c)  # olhando pra esquerda
            if a == 'ataque' and i == 1:
                n_ataque += 1
                pedras.append([MX - 7.0, FEET - 4.0])
            if a in ('parado', 'anda', 'prepara') or a == 'dano':
                pass
        # Gato: atira depois de desviar.
        if a == 'ataque' and i == 3 and n_ataque >= 2:
            flechas.append([catx + 10, FEET - 4.0])
        for p in pedras:
            p[0] -= 3.2
        for p in list(pedras):
            if p[0] < catx + 9 and p[0] > catx - 2:
                if n_ataque == 1:
                    hit = 4
                pedras.remove(p)
            elif p[0] < 0:
                pedras.remove(p)
        if n_ataque >= 2 and any(p[0] < catx + 30 for p in pedras):
            pulo = 6
        for fl in list(flechas):
            fl[0] += 5
            if fl[0] > MX - 5:
                flechas.remove(fl)
        for p in pedras:
            for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1)):
                px(int(p[0]) + dx, int(p[1]) + dy, cores['s2'] if dy else cores['s'])
        for fl in flechas:
            for k in range(8):
                px(int(fl[0]) - k, int(fl[1]), P('#8a5a3a') if k else P('#e8e4d8'))
        z = 0
        if pulo:
            z = [0, 2, 4, 5, 4, 2][pulo - 1]
            pulo -= 1
        cf = cat['walk1' if not hit else 'walk3']
        for (x, y), c in cf.items():
            col = PAL[c]
            if hit and hit % 2:
                col = (240, 240, 240)
            px(int(catx) + x, FEET + y - z, col)
        hit = max(0, hit - 1)
        imgs.append(img)
    imgs[0].save(out, save_all=True, append_images=imgs[1:], duration=80, loop=0)


if __name__ == '__main__':
    main()
