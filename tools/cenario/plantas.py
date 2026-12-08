# Plantas miúdas desenhadas aqui: flores do campo, capim alto, samambaia e
# cogumelos. Cada haste é uma curva que verga: vento (devagar) e o gato
# passando (empurra pro lado e volta balançando).
import math, random
import numpy as np
from arte import Spr, LEAF, LEAF_DARK, LEAF_LIGHT, hexc, ramp

STEM = ramp('1a3a2a', '2a5a34', '3f7a3c', '5f9a44', '86b856')
GRASS = ramp('1e3d2c', '2d5934', '43773b', '62954a', '8ab45c', 'b4d07a')

# Cores das flores: (sombra, cor, luz, miolo)
FLORES = {
    'margarida': (hexc('9aa0b4'), hexc('eeeae2'), hexc('ffffff'), hexc('f0c040')),
    'papoula': (hexc('7a1a26'), hexc('d23a32'), hexc('f4785a'), hexc('2a1a1e')),
    'amarela': (hexc('9a6a1a'), hexc('f0c03a'), hexc('fff09a'), hexc('c07a20')),
    'azul': (hexc('2e3c7a'), hexc('5a78d0'), hexc('9cb6f4'), hexc('e8e0b0')),
    'rosa': (hexc('8a3058'), hexc('e0709a'), hexc('fab0c8'), hexc('f8e070')),
    'lavanda': (hexc('4a2a6a'), hexc('8a5ac0'), hexc('bc96e8'), hexc('8a5ac0')),
    'laranja': (hexc('8a3a1a'), hexc('ec7a30'), hexc('ffb060'), hexc('6a2a18')),
}


def bend_points(x0, y0, h, lean, bend, n=None):
    """Pontos da haste: base (x0,y0), altura h, inclinação própria `lean`
    (px no topo) e vergada `bend` (px no topo, muda por quadro)."""
    n = n or max(2, int(h))
    pts = []
    for i in range(n + 1):
        t = i / n
        x = x0 + lean * t + bend * t * t
        y = y0 - h * t + abs(bend) * t * t * 0.35
        pts.append((x, y))
    return pts


class Canvas:
    def __init__(self, w, h, ox, oy):
        self.s = Spr(w, h, ox, oy)

    def px(self, x, y, c):
        self.s.put(x + self.s.ox, y + self.s.oy, c)


def flor_cabeca(cv, x, y, kind, big=False):
    c0, c1, c2, mid = FLORES[kind]
    x, y = int(round(x)), int(round(y))
    if kind == 'lavanda':
        for i in range(4):
            cv.px(x + (i % 2), y - i, c1 if i % 2 else c2)
            cv.px(x - 1 + (i % 2), y - i, c0)
        return
    if kind == 'azul':  # sininho
        cv.px(x, y - 1, c1); cv.px(x - 1, y, c1); cv.px(x, y, c2); cv.px(x + 1, y, c0)
        cv.px(x - 1, y + 1, c0); cv.px(x + 1, y + 1, c0); cv.px(x, y + 1, mid)
        return
    # flor redonda 3x3 (ou 5 com pétalas)
    for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
        cv.px(x + dx, y + dy, c1)
    cv.px(x - 1, y - 1, c2 if big else None)
    cv.px(x, y - 1, c2)
    cv.px(x + 1, y + 1, c0)
    cv.px(x, y + 1, c0 if not big else c1)
    if big:
        for dx, dy in ((-2, 0), (2, 0), (0, -2), (0, 2), (1, -1), (-1, 1)):
            cv.px(x + dx, y + dy, c1 if dy <= 0 else c0)
        cv.px(x - 1, y - 1, c2)
        cv.px(x + 1, y - 1, c1)
    cv.px(x, y, mid)


def folhas_base(cv, x, y, rr, pal=STEM, n=3):
    for i in range(n):
        d = rr.choice([-1, 1])
        L = rr.randrange(2, 4)
        for j in range(L):
            cv.px(x + d * (j + 1), y - (1 if j == L - 1 else 0), pal[3] if j < L - 1 else pal[4])
            cv.px(x + d * (j + 1), y + 1 - (1 if j == L - 1 else 0), pal[1])


class Moita:
    """Um tufo de plantas (flores ou capim). render(bends) -> Spr."""

    def __init__(self, kind, seed, n=None, h=(4, 9), spread=6, big=False):
        rr = random.Random(seed)
        self.kind = kind
        self.big = big
        self.items = []
        n = n or rr.randrange(4, 7)
        for i in range(n):
            x = rr.uniform(-spread, spread)
            y = rr.uniform(-2, 2)
            hh = rr.uniform(*h)
            lean = x * (0.7 if kind.startswith('capim') else 0.25) + rr.uniform(-1, 1)
            self.items.append((x, y, hh, lean, rr.random()))
        self.items.sort(key=lambda t: t[1])
        self.seed = seed
        self.w = int(spread * 2 + 16)
        self.hmax = int(h[1] + 10)

    def render(self, bend_fn):
        cv = Canvas(self.w, self.hmax + 6, self.w // 2, self.hmax + 2)
        rr = random.Random(self.seed)
        for k, (x, y, hh, lean, ph) in enumerate(self.items):
            b = bend_fn(k, ph, hh)
            if self.kind in ('capim', 'capim_seco'):
                pal = GRASS if self.kind == 'capim' else ramp('4a3a22', '6e5630', '927540', 'b49656', 'd2b874', 'eadb9c')
                pts = bend_points(x * 0.35, y, hh, lean, b)
                for i, (px, py) in enumerate(pts):
                    t = i / (len(pts) - 1)
                    c = pal[1] if t < 0.25 else pal[2] if t < 0.55 else pal[3] if t < 0.85 else pal[4]
                    cv.px(px, py, c)
                    if t < 0.3:
                        cv.px(px + (1 if lean >= 0 else -1), py, pal[1] if t < 0.15 else pal[2])
                if k == len(self.items) - 1:
                    for dx in range(-2, 3):
                        cv.px(dx, 1, pal[0] if abs(dx) < 2 else None)
                continue
            pts = bend_points(x, y, hh, lean, b)
            folhas_base(cv, int(round(x)), int(round(y)), rr)
            for i, (px, py) in enumerate(pts[:-1]):
                cv.px(px, py, STEM[2] if i % 3 else STEM[1])
                if i == len(pts) // 2 and hh > 6:
                    d = 1 if (k % 2) else -1
                    cv.px(px + d, py, STEM[3]); cv.px(px + 2 * d, py - 1, STEM[4])
            tx, ty = pts[-1]
            flor_cabeca(cv, tx, ty, self.kind, self.big)
        return cv.s


def samambaia(seed, bend=0.0, fronds=7, size=10):
    """Samambaia: folhas em arco saindo do centro, com folíolos dos dois lados."""
    rr = random.Random(seed)
    cv = Canvas(size * 4 + 8, size * 2 + 10, size * 2 + 4, size + 6)
    fr = []
    for i in range(fronds):
        a = math.pi * (0.08 + 0.84 * i / (fronds - 1)) + rr.uniform(-0.1, 0.1)
        fr.append((a, size * rr.uniform(0.8, 1.1)))
    # as de trás (mais em pé) primeiro
    fr.sort(key=lambda f: -math.sin(f[0]))
    fr.sort(key=lambda f: abs(math.cos(f[0])))
    fr.reverse()
    for a, L in fr:
        ca, sa = -math.cos(a), math.sin(a)
        n = int(L * 1.6)
        prev = None
        for i in range(n + 1):
            t = i / n
            x = ca * L * 1.5 * t + bend * t * t
            y = -sa * L * 1.1 * t + L * 0.75 * t * t
            X, Y = int(round(x)), int(round(y))
            if (X, Y) == prev:
                continue
            prev = (X, Y)
            # folíolos: perpendiculares, encurtando na ponta
            w = int(round((1 - t) * 2.6 + 0.4)) if t > 0.1 else 0
            for j in range(1, w + 1):
                cv.px(X - (1 if ca > 0 else -1) * (j // 2), Y - j, GRASS[4] if j == w else GRASS[3])
                cv.px(X + (1 if ca > 0 else -1) * (j // 2), Y + j, GRASS[2] if j < w else GRASS[1])
            cv.px(X, Y, GRASS[2] if t < 0.6 else GRASS[3])
    cv.px(0, 0, GRASS[0]); cv.px(-1, 0, GRASS[1]); cv.px(1, 0, GRASS[1])
    return cv.s


def cogumelos(seed, kind='vermelho', n=3):
    rr = random.Random(seed)
    pal = {'vermelho': (hexc('6a1a1e'), hexc('c8362e'), hexc('f06a4a'), hexc('fff2e0')),
           'marrom': (hexc('4a2e1e'), hexc('9a6a40'), hexc('c89a66'), hexc('f0dcbc')),
           'roxo': (hexc('3a2050'), hexc('7a4aa0'), hexc('b088d8'), hexc('f0e8ff'))}[kind]
    c0, c1, c2, dot = pal
    stem = (hexc('b8a890'), hexc('e8dcc4'), hexc('fff6e6'))
    cv = Canvas(24, 18, 12, 14)
    items = sorted([(rr.uniform(-5, 5), rr.uniform(-1.5, 1.5), rr.choice([2, 3, 3, 4]), rr.randrange(2, 5)) for _ in range(n)],
                   key=lambda t: t[1])
    for x, y, r, h in items:
        x, y = int(round(x)), int(round(y))
        for j in range(h):
            cv.px(x, y - j, stem[1]); cv.px(x + 1, y - j, stem[0]); cv.px(x - 1, y - j, stem[2] if r > 2 else None)
        top = y - h
        for dx in range(-r, r + 1):
            hgt = 2 if abs(dx) < r else 1
            if r >= 3 and abs(dx) < r - 1:
                hgt = 3
            for dy in range(hgt):
                c = c1
                if dy == hgt - 1 and hgt > 1 and dx > 0:
                    c = c0
                if dy == 0 and dx < 0:
                    c = c2
                cv.px(x + dx, top - dy, c)
            cv.px(x + dx, top + 1, c0 if abs(dx) < r else None)
        if kind == 'vermelho':
            cv.px(x - 1, top - 1, dot)
            if r >= 3:
                cv.px(x + 1, top - 2, dot); cv.px(x + 2, top, dot)
        else:
            cv.px(x - 1, top - 2 if r >= 3 else top - 1, c2)
    return cv.s.trim()


def pedrinhas(seed, n=4):
    from arte import STONE
    rr = random.Random(seed)
    cv = Canvas(20, 10, 10, 6)
    for i in range(n):
        x, y = rr.randrange(-6, 6), rr.randrange(-2, 3)
        w = rr.choice([1, 2, 2, 3])
        for dx in range(w):
            cv.px(x + dx, y - 1, STONE[4] if dx == 0 else STONE[3])
            cv.px(x + dx, y, STONE[2])
        cv.px(x + w, y, STONE[1])
    return cv.s.trim()
