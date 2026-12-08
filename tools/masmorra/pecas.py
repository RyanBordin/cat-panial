# Peças da masmorra (todas desenhadas aqui, nada do pixelartpack):
# estalagmites, rochas, cristais, cogumelos que brilham, ossos, teias,
# pocinhas e a escada que nasce no meio da sala.
# As de pedra e cristal seguem o mesmo desenho das da caverna (fundos.py).
import math, random, os, sys
from PIL import Image, ImageDraw
import numpy as np
from scipy import ndimage

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mundo'))
from terreno import shade  # noqa: E402


def canvas(w, h):
    im = Image.new('RGBA', (w, h))
    return im, ImageDraw.Draw(im)


def contorno(im, cor=(30, 26, 34, 255)):
    a = np.array(im)
    m = a[:, :, 3] > 0
    edge = ndimage.binary_dilation(m) & ~m
    a[edge] = cor
    return Image.fromarray(a)


def estalagmite(w, h, seed, base=(104, 96, 110)):
    W = w + 2
    im, d = canvas(W, h + 1)
    rr = random.Random(seed)
    for y in range(h):
        t = y / (h - 1)
        half = max(0.6, (w / 2 - 1) * (t ** 0.8))
        wob = rr.uniform(-0.6, 0.6)
        x0, x1 = W / 2 - half + wob, W / 2 + half + wob
        for x in range(int(x0), int(math.ceil(x1))):
            k = (x - x0) / max(1, x1 - x0)
            f = 1.25 if k < 0.3 else (0.7 if k > 0.75 else 1.0)
            if y % 5 == 0 and 0.2 < k < 0.8:
                f *= 0.88
            d.point([(x, y + 1)], fill=shade(base, f) + (255,))
    return contorno(im)


def cristais(col, seed):
    w, h = 20, 20
    im, d = canvas(w, h)
    rr = random.Random(seed)
    light = tuple(min(255, int(c * 1.45 + 40)) for c in col)
    dark = shade(col, 0.6)
    for i in range(5):
        cx = 3 + i * 3.5 + rr.uniform(-1, 1)
        hh = rr.randrange(6, 16)
        lean = rr.uniform(-2.5, 2.5)
        pts = [(cx - 2, h - 1), (cx + 2, h - 1), (cx + 2 + lean, h - hh + 2), (cx + lean, h - hh - 1), (cx - 2 + lean, h - hh + 2)]
        d.polygon(pts, fill=col + (255,), outline=(24, 20, 34, 255))
        d.line([(cx - 1 + lean * 0.3, h - 3), (cx - 1 + lean * 0.9, h - hh + 2)], fill=light + (255,))
        d.point([(cx + 1, h - 3)], fill=dark + (255,))
    return im


def cogumelos(cor=(80, 220, 200), seed=0):
    w, h = 18, 12
    im, d = canvas(w, h)
    rr = random.Random(seed)
    esc = shade(cor, 0.32)
    clara = tuple(min(255, c + 110) for c in cor)
    for x, y, r in [(3, 7, 3), (9, 5, 4), (14, 8, 2)]:
        x += rr.choice([-1, 0, 1])
        d.rectangle([x, y, x + 1, h - 1], fill=(210, 230, 220, 255))
        d.ellipse([x - r, y - r + 1, x + r + 1, y + 1], fill=cor + (255,), outline=esc + (255,))
        d.point([(x, y - r + 2)], fill=clara + (255,))
    return im


def ossos(seed=0):
    w, h = 22, 10
    im, d = canvas(w, h)
    B, Bd = (226, 218, 196, 255), (120, 110, 96, 255)
    d.line([2, 7, 14, 3], fill=Bd, width=3); d.line([2, 6, 14, 2], fill=B, width=1)
    for x, y in [(1, 6), (14, 2)]:
        d.ellipse([x - 1, y - 1, x + 2, y + 2], fill=B, outline=Bd)
    d.ellipse([13, 4, 21, 9], fill=B, outline=Bd)   # crânio pequeno
    d.point([(15, 6), (18, 6)], fill=(30, 26, 30, 255))
    if seed % 2:
        im = im.transpose(Image.FLIP_LEFT_RIGHT)
    return im


def rocha(w, h, seed, base=(86, 80, 94)):
    im, d = canvas(w, h)
    rr = random.Random(seed)
    pts = []
    for i in range(10):
        a = i / 10 * math.tau
        rx, ry = w / 2 - 1, h / 2 - 1
        k = rr.uniform(0.8, 1.0)
        pts.append((w / 2 + math.cos(a) * rx * k, h / 2 + math.sin(a) * ry * k + (1 if math.sin(a) > 0 else 0)))
    d.polygon(pts, fill=base + (255,), outline=(28, 24, 32, 255))
    d.ellipse([w * 0.2, h * 0.15, w * 0.55, h * 0.45], fill=shade(base, 1.22) + (255,))
    d.line([w * 0.3, h * 0.75, w * 0.8, h * 0.7], fill=shade(base, 0.7) + (255,))
    return im


def teia(seed=0):
    """Teia de aranha no chão (rente à parede), fininha."""
    w, h = 24, 16
    im, d = canvas(w, h)
    rr = random.Random(seed)
    c = (190, 190, 200, 150)
    cx, cy = w / 2, h / 2
    raios = []
    for i in range(7):
        a = i / 7 * math.tau + rr.uniform(-0.2, 0.2)
        raios.append(a)
        d.line([cx, cy, cx + math.cos(a) * w / 2, cy + math.sin(a) * h / 2], fill=c)
    for r in (0.3, 0.6, 0.9):
        pts = [(cx + math.cos(a) * w / 2 * r, cy + math.sin(a) * h / 2 * r) for a in raios]
        d.line(pts + [pts[0]], fill=c)
    return im


def cascalho(seed=0):
    w, h = 16, 9
    im, d = canvas(w, h)
    rr = random.Random(seed)
    for _ in range(7):
        x, y = rr.randrange(1, w - 3), rr.randrange(1, h - 2)
        d.rectangle([x, y, x + 1, y], fill=(104, 98, 112, 255))
        d.point([(x, y + 1), (x + 1, y + 1)], fill=(36, 32, 42, 255))
    return im


def escada():
    """O buraco com a escada de pedra que desce (nasce no meio da sala
    quando o último monstro cai). Visto de cima em 3/4: a boca no chão,
    os degraus descendo para o escuro."""
    w, h = 40, 34
    im, d = canvas(w, h)
    RIM, RIM_L, RIM_D = (108, 100, 118, 255), (148, 140, 156, 255), (52, 46, 60, 255)
    # borda de pedras em volta da boca
    d.rounded_rectangle([0, 2, w - 1, h - 1], 6, fill=RIM_D)
    d.rounded_rectangle([1, 1, w - 2, h - 3], 6, fill=RIM)
    for x in range(3, w - 3, 6):
        d.line([x, 1, x + 3, 1], fill=RIM_L)
        d.point([(x + 5, 2)], fill=RIM_D)
    # o buraco
    x0, y0, x1, y1 = 6, 6, w - 7, h - 7
    d.rectangle([x0, y0, x1, y1], fill=(10, 8, 14, 255))
    # degraus: do mais claro (perto) ao escuro (fundo), descendo para cima
    n = 6
    for i in range(n):
        t = i / (n - 1)
        top = y1 - 3 - i * 3
        if top < y0:
            break
        c = shade((150, 140, 150), 1.0 - t * 0.85)
        e = shade((150, 140, 150), 0.55 - t * 0.45)
        d.rectangle([x0 + 1 + i // 2, top, x1 - 1 - i // 2, top + 1], fill=c + (255,))
        d.line([x0 + 1 + i // 2, top + 2, x1 - 1 - i // 2, top + 2], fill=e + (255,))
    # parede do buraco (lado de lá, em sombra) e contorno
    d.line([x0, y0, x1, y0], fill=(30, 26, 34, 255))
    d.line([x0, y0, x0, y1], fill=(36, 30, 40, 255))
    d.line([x1, y0, x1, y1], fill=(36, 30, 40, 255))
    return im


# Nome, imagem, pé (o que ocupa o chão, -1 = deita no chão), luz, onde vai
# (p = perto da parede, m = no meio, c = canto escondido).
PECAS = []


def peca(nome, im, pe, luz=0, onde='p', peso=1.0):
    PECAS.append((nome, im, pe, luz, onde, peso))


def todas():
    if PECAS:
        return PECAS
    peca('estalagmite', estalagmite(12, 22, 1), 6, onde='p', peso=2)
    peca('estalagmite2', estalagmite(8, 14, 2), 5, onde='pm', peso=2)
    peca('estalagmite3', estalagmite(16, 30, 3), 7, onde='p', peso=1.2)
    peca('estalagmite4', estalagmite(10, 18, 4, base=(96, 90, 116)), 5, onde='p', peso=1)
    peca('rocha', rocha(22, 16, 1), 8, onde='p', peso=1.2)
    peca('rocha2', rocha(14, 10, 2), 6, onde='pm', peso=2)
    peca('rocha3', rocha(30, 20, 3), 10, onde='p', peso=0.8)
    peca('rocha4', rocha(18, 12, 4, base=(78, 74, 92)), 7, onde='pm', peso=1)
    peca('cristais', cristais((96, 140, 230), 1), 4, luz=28, onde='c', peso=1)
    peca('cristais_roxos', cristais((170, 110, 220), 2), 4, luz=28, onde='c', peso=1)
    peca('cristais_verdes', cristais((90, 200, 150), 3), 4, luz=26, onde='c', peso=0.6)
    peca('cogumelos_luz', cogumelos(), 0, luz=22, onde='c', peso=1)
    peca('cogumelos_rosa', cogumelos((220, 110, 180), 1), 0, luz=20, onde='c', peso=0.6)
    peca('ossos', ossos(0), 0, onde='cm', peso=1)
    peca('ossos2', ossos(1), 0, onde='cm', peso=0.8)
    peca('teia', teia(0), -1, onde='c', peso=0.7)
    peca('teia2', teia(1), -1, onde='c', peso=0.5)
    peca('cascalho', cascalho(0), -1, onde='m', peso=1.2)
    peca('cascalho2', cascalho(1), -1, onde='m', peso=1.2)
    peca('escada', escada(), -1, luz=0, onde='-', peso=0)
    return PECAS
