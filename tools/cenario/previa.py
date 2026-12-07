# Prévia: um pedaço de floresta com as peças novas, vento e o gato passando
# por dentro das moitas e do capim. Uso: python3 previa.py <pasta de saída>
import math, os, random, re, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', 'mundo'))
import base  # noqa
from terreno import Terrain  # noqa
from gen import PAL_FOREST, DIRT  # noqa
import pecas as PC, troncos as TR, plantas as PL, ponte as PO, pedras as PD  # noqa
from arte import *  # noqa

OUT = sys.argv[1] if len(sys.argv) > 1 else '/tmp/cenario'
os.makedirs(OUT, exist_ok=True)
S = 3
W, H = 400, 236


def cat_frames():
    src = open(os.path.join(HERE, '..', '..', 'native', 'src', 'frames.rs')).read()
    out = []
    for i in range(1, 9):
        m = re.search(r'"r_walk%d",\s*&\[(.*?)\]' % i, src, re.S)
        rows = re.findall(r'"([.#]+)"', m.group(1))
        out.append(rows)
    return out


CAT = cat_frames()
ORANGE = (240, 138, 48)


def chao():
    t = Terrain(W, H, 4)
    t.height[:] = 1
    t.grass(PAL_FOREST)
    # trilha
    pts = t.curve([(-10, 150), (90, 140), (170, 168), (260, 150), (330, 120), (410, 128)])
    path = t.route(pts, 22, 3)
    t.paint_path(path, *DIRT)
    side = t.route(t.curve([(196, 150), (204, 90), (206, 40), (204, -10)]), 16, 2)
    t.paint_path(side, *DIRT)
    t.stream([(-10, 30), (100, 22), (200, 30), (300, 22), (410, 32)], 22)
    return t


def main():
    t = chao()
    ground = Image.fromarray(t.img).convert('RGBA')
    pb = PO.ponte(26, 40, seed=3).img()
    ground.alpha_composite(pb, (205 - pb.size[0] // 2, 8))
    # riacho com a ponte nova
    rs = [(300, -5), (312, 40), (300, 80)]
    rr = random.Random(2)
    items = []   # (y_pés, x, peça)

    def add(p, x, y):
        items.append([y, x, p])

    # moitas e árvores refeitas (com variações)
    add(PC.Comprada('arvore', 1), 40, 92)
    add(PC.Comprada('arvore_outono', 2, flip=True), 120, 70)
    add(PC.Comprada('betula', 3), 172, 80)
    add(PC.Comprada('macieira', 4, flip=True), 362, 82)
    add(PC.Comprada('cerejeira', 5), 252, 62)
    add(PC.Comprada('cipreste', 6), 160, 96)
    add(PC.Comprada('arvore_seca', 7), 330, 214)
    add(PC.Comprada('arbusto', 1), 78, 138)
    add(PC.Comprada('arbusto_flor', 2), 150, 150)
    add(PC.Comprada('arbusto_escuro', 3, flip=True), 226, 186)
    add(PC.Comprada('arbusto_outono', 4), 296, 136)
    add(PC.Comprada('arbusto', 5, flip=True), 20, 200)
    add(PC.Comprada('arbusto_flor', 6, flip=True), 270, 214)
    # pedras: compradas refeitas + variações novas
    add(PC.Comprada('pedra', 1), 96, 104)
    add(PC.Comprada('pedra_musgo', 2), 380, 196)
    add(PC.Comprada('menir', 3), 18, 118)
    add(PC.Fixa(PD.from_pack('pedregulho', seed=3, flip=True, scale=0.7)), 186, 210)
    add(PC.Fixa(PD.from_pack('pedra2', seed=4, scale=0.6, ramp=STONE_BLUE)), 236, 104)
    add(PC.Comprada('pedra_pequena', 1), 128, 112)
    # troncos em ângulos diferentes, toco e galhos
    add(PC.Fixa(TR.tronco(36, 5, 8, seed=1, moss=0.35)), 60, 228)
    add(PC.Fixa(TR.tronco(28, 4, 130, seed=2)), 216, 228)
    add(PC.Fixa(TR.tronco(24, 4, 70, seed=3)), 386, 112)
    add(PC.Fixa(TR.toco(seed=1)), 344, 166)
    add(PC.Fixa(TR.toco(5, 5, seed=4, moss=0.5)), 110, 214)
    for x, y, a in [(30, 140, 20), (196, 132, 150), (300, 186, 60)]:
        add(PC.Fixa(TR.galho(16, a, seed=x, leaves=LEAF)), x, y)
    # plantinhas
    kinds = ['margarida', 'papoula', 'amarela', 'azul', 'rosa', 'lavanda', 'laranja']
    for i, (x, y) in enumerate([(60, 120), (140, 122), (180, 186), (246, 190), (318, 98), (20, 168), (100, 190), (284, 172), (390, 160)]):
        k = kinds[i % len(kinds)]
        add(PC.Tufo(PL.Moita(k, i, big=k in ('margarida', 'papoula')), i), x, y)
    for i, (x, y) in enumerate([(104, 152), (118, 148), (190, 150), (236, 146), (256, 156), (346, 130), (44, 172), (168, 138)]):
        add(PC.Tufo(PL.Moita('capim', 30 + i, n=9, h=(5, 11), spread=5), 30 + i, forca=3), x, y)
    for i, (x, y) in enumerate([(12, 100), (226, 120), (372, 218)]):
        add(PC.Samambaia(i), x, y)
    for i, (x, y, k) in enumerate([(52, 104, 'vermelho'), (316, 210, 'marrom'), (210, 98, 'roxo')]):
        add(PC.Fixa(PL.cogumelos(i, k)), x, y)
    for i, (x, y) in enumerate([(160, 176), (290, 162), (70, 168)]):
        add(PC.Fixa(PL.pedrinhas(i)), x, y)

    # gato: anda pela trilha passando pelas moitas
    route = [(-20, 156), (70, 152), (150, 164), (222, 166), (300, 150), (420, 132)]

    def cat_at(f, n):
        u = f / n * (len(route) - 1)
        i = min(int(u), len(route) - 2)
        fr = u - i
        (ax, ay), (bx, by) = route[i], route[i + 1]
        return ax + (bx - ax) * fr, ay + (by - ay) * fr

    N = 150
    frames = []
    for f in range(N):
        tt = f / 15.0
        cx, cy = cat_at(f, N)
        im = ground.copy()
        # cata o empurrão
        for it in items:
            y, x, p = it
            if p.raio and abs(cx - x) < p.raio and -6 < cy - y < 20:
                p.empurra(tt, 1)
        cat_spr = Spr(48, 24, 24, 21)
        rows = CAT[(f // 2) % 8]
        for yy, r in enumerate(rows):
            for xx, ch in enumerate(r):
                if ch == '#':
                    for a in range(2):
                        for b in range(2):
                            cat_spr.put(xx * 2 + a, (yy - len(rows) + 1) * 2 + b + 20, ORANGE)
        cat_spr = cat_spr.trim()
        cat_spr.ox, cat_spr.oy = cat_spr.w // 2, cat_spr.h - 1
        draw = sorted(items + [[cy, cx, None]], key=lambda i: i[0])
        for y, x, p in draw:
            if p is None:
                sh = shadow(14, 4).img()
                im.alpha_composite(sh, (int(cx - 7), int(cy - 2)))
                im.alpha_composite(cat_spr.img(), (int(round(cx - cat_spr.ox)), int(round(cy - cat_spr.oy))))
                continue
            s = p.frame(tt)
            if p.raio:
                sw = max(6, int(s.w * 0.5))
                im.alpha_composite(shadow(sw, 4).img(), (int(x - sw // 2), int(y - 2)))
            im.alpha_composite(s.img(), (int(round(x - s.ox)), int(round(y - s.oy))))
        frames.append(im.convert('RGB').resize((W * S, H * S), Image.NEAREST))
    frames[0].save(os.path.join(OUT, 'floresta-nova.gif'), save_all=True, append_images=frames[1:], duration=66, loop=0)
    frames[30].save(os.path.join(OUT, 'floresta-nova.png'))
    tmp = os.path.join(OUT, '_q')
    os.makedirs(tmp, exist_ok=True)
    for i, fr in enumerate(frames):
        fr.save(os.path.join(tmp, '%04d.png' % i))
    subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-framerate', '15', '-i', os.path.join(tmp, '%04d.png'),
                    '-vf', 'loop=1:150:0', '-pix_fmt', 'yuv420p', '-c:v', 'libx264', '-crf', '18',
                    os.path.join(OUT, 'floresta-nova.mp4')])


if __name__ == '__main__':
    main()
