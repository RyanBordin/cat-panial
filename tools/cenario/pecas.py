# Catálogo das peças redesenhadas: as compradas (refeitas em cima delas) e
# as novas. Cada peça sabe se desenhar num quadro com vento e empurrão.
import math, random
import numpy as np
import base, remaster as RM
from arte import *
import troncos, plantas, ponte as PO

GREEN = lambda h, s, v: (h > 0.18) & (h < 0.5) & (s > 0.2)
YEL = lambda h, s, v: (h > 0.1) & (h < 0.2) & (s > 0.4)
RED = lambda h, s, v: ((h < 0.03) | (h > 0.95)) & (s > 0.65) & (v > 0.45)
WHITE = lambda h, s, v: (s < 0.25) & (v > 0.7)
ANY = lambda h, s, v: s > -1
FLOWY = ramp('5a3a1a', 'b07a20', 'e8b830', 'f8e070', 'fff6c0')
FRED = ramp('3a1420', '7a1e2a', 'b8302e', 'e45a44', 'ff9a78')
FWHITE = ramp('5a5a70', 'a8a8b8', 'dcdce0', 'f4f2ec', 'ffffff')

# nome: (peça comprada, regras de material, rampas, materiais que mexem, tipo)
COMPRADAS = {
    'arbusto': ('arbusto', [('f', GREEN)], [LEAF], [0], 'moita'),
    'arbusto_escuro': ('arbusto', [('f', GREEN)], [LEAF_DARK], [0], 'moita'),
    'arbusto_flor': ('arbusto_flor', [('y', YEL), ('w', WHITE), ('f', GREEN)], [FLOWY, FWHITE, LEAF], [0, 1, 2], 'moita'),
    'arbusto_outono': ('arbusto', [('f', GREEN)], [AUTUMN], [0], 'moita'),
    'arvore': ('arvore', [('f', GREEN), ('t', ANY)], [LEAF, WOOD], [0], 'arvore'),
    'arvore_outono': ('arvore_outono', [('t', lambda h, s, v: (h < 0.1) & (v < 0.45)), ('f', ANY)], [WOOD, AUTUMN], [1], 'arvore'),
    'betula': ('betula', [('f', GREEN), ('t', ANY)], [LEAF_LIGHT, BARK_BIRCH], [0], 'arvore'),
    'cipreste': ('cipreste', [('f', GREEN)], [LEAF_DARK], [0], 'arvore'),
    'macieira': ('macieira', [('r', RED), ('f', GREEN), ('t', ANY)], [FRED, LEAF, WOOD], [0, 1], 'arvore'),
    'cerejeira': ('cerejeira', [('p', lambda h, s, v: (v > 0.62)), ('t', ANY)], [PINK, WOOD], [0], 'arvore'),
    'arvore_seca': ('arvore_seca', [('t', ANY)], [WOOD], [0], 'arvore'),
    'girassol': ('girassol', [('y', YEL), ('f', GREEN), ('d', ANY)], [FLOWY, LEAF, WOOD], [0, 1], 'flor'),
    'flores_verm': ('flores_verm', [('r', RED), ('f', GREEN), ('d', ANY)], [FRED, LEAF, WOOD], [0, 1], 'canteiro'),
    'pedra': ('pedra', [('s', ANY)], [STONE], [], 'pedra'),
    'pedra2': ('pedra2', [('s', ANY)], [STONE_BLUE], [], 'pedra'),
    'pedra_musgo': ('pedra_musgo', [('m', lambda h, s, v: (h > 0.12) & (h < 0.4) & (s > 0.3)), ('s', ANY)], [MOSS, STONE_WARM], [], 'pedra'),
    'pedregulho': ('pedregulho', [('s', ANY)], [STONE], [], 'pedra'),
    'menir': ('menir', [('m', GREEN), ('s', ANY)], [MOSS, STONE], [], 'pedra'),
    'pedra_pequena': ('pedra_pequena', [('s', ANY)], [STONE_WARM], [], 'pedra'),
}


class Peca:
    """Uma peça no mundo. frame(t, empurrao) -> Spr (com origem nos pés)."""
    lado = 1
    kick = -99.0
    raio = 10

    def empurra(self, t, lado):
        if t - self.kick > 0.5:
            self.kick, self.lado = t, lado

    def push(self, t, dur=1.1):
        d = t - self.kick
        if d < 0 or d > dur:
            return 0.0
        x = d / dur
        return self.lado * math.exp(-3.4 * x) * math.cos(math.tau * x * 2.3)


class Comprada(Peca):
    def __init__(self, nome, seed=0, flip=False):
        base_n, reg, ram, mov, kind = COMPRADAS[nome]
        img, mat = RM.remaster(base_n, reg, ram)
        if flip:
            img, mat = img[:, ::-1].copy(), mat[:, ::-1].copy()
        P = 4
        self.img = np.pad(img, ((P, 1), (P, P), (0, 0)))
        self.mat = np.pad(mat, ((P, 1), (P, P)), constant_values=-1)
        self.mov = mov
        self.kind = kind
        h, w = self.mat.shape
        self.w, self.h = w, h
        self.ph = random.Random(seed).uniform(0, 6.28)
        ys = np.nonzero(np.isin(self.mat, mov))[0] if mov else np.array([0])
        self.top = ys.min() if len(ys) else 0
        if kind == 'arvore':
            # o pé da copa: só o que está acima do tronco balança
            tr = np.nonzero(~np.isin(self.mat, mov) & (self.mat >= 0))[0]
            self.pivot = tr.min() + 3 if len(tr) else h
        else:
            self.pivot = h - 2
        self.raio = w * 0.45
        self.leaves = []
        self.cols = [tuple(int(v) for v in ram[mov[-1]][k]) for k in (3, 4, 5)] if mov else []
        self.cache = {}

    def frame(self, t):
        wind = math.sin(t * 2.2 + self.ph) * (0.7 if self.kind != 'arvore' else 1.0)
        p = self.push(t) * (3.0 if self.kind in ('moita', 'canteiro', 'flor') else 1.5)
        A = wind + p
        if not self.mov:
            s = Spr(self.w, self.h, self.w // 2, self.h - 2)
            s.a = self.img
            return s
        H = max(1, self.pivot - self.top)
        dxs = []
        dys = []
        for y in range(self.h):
            k = np.clip((self.pivot - y) / H, 0, 1) ** 1.4
            dxs.append(int(round(A * k)))
            dys.append(0)
        key = (tuple(dxs), tuple(dys))
        if key not in self.cache:
            self.cache[key] = RM.shear(self.img, self.mat, self.mov, dxs, dys)
        s = Spr(self.w, self.h, self.w // 2, self.h - 2)
        s.a = self.cache[key].copy()
        # folhinhas que caem na sacudida
        d = t - self.kick
        if 0 <= d < 1.4 and self.cols and self.kind != 'pedra':
            rr = random.Random(int(self.kick * 1000))
            for i in range(4):
                x0 = rr.uniform(0.25, 0.75) * self.w
                y0 = self.top + rr.uniform(1, 5)
                vx = self.lado * rr.uniform(4, 10)
                x = x0 + vx * d + math.sin(d * 7 + i) * 1.5
                y = y0 + 18 * d * d + 6 * d - 4 * d
                if y < self.h - 1:
                    s.put(x, y, self.cols[i % len(self.cols)])
        return s


class Fixa(Peca):
    def __init__(self, spr):
        self.s = spr
        self.raio = 0

    def frame(self, t):
        return self.s


class Tufo(Peca):
    """Flores do campo, capim: cada haste verga sozinha."""

    def __init__(self, moita, seed=0, forca=2.5):
        self.m = moita
        self.ph = random.Random(seed).uniform(0, 6.28)
        self.raio = 9
        self.forca = forca
        self.cache = {}

    def frame(self, t):
        p = self.push(t)
        ph = self.ph

        def bend(k, kph, h):
            w = math.sin(t * 2.6 + ph + kph * 2.0) * 0.6 * h / 8
            return w + p * self.forca * h / 8
        return self.m.render(bend)


class Samambaia(Peca):
    def __init__(self, seed, size=10):
        self.seed, self.size = seed, size
        self.ph = random.Random(seed).uniform(0, 6.28)
        self.raio = size
        self.cache = {}

    def frame(self, t):
        b = round((math.sin(t * 1.8 + self.ph) * 0.6 + self.push(t) * 2.5) * 2) / 2
        if b not in self.cache:
            self.cache[b] = plantas.samambaia(self.seed, b, size=self.size)
        return self.cache[b]
