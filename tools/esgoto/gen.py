# O esgoto de Rivera: um mapa do tamanho da cidade, nas mesmas coordenadas
# (descer num bueiro da praça dá embaixo da praça). Galerias quadradas
# (calçada + canal no meio + calçada, parede de tijolo) correndo embaixo
# das ruas principais, e de vez em quando a parede quebra e abre caverna:
# a Vila do Cano (mendigos), o Esconderijo da gangue dos gatos (porão de
# fábrica abandonado), a Toca do Rato-rei, o Ninho das baratas, a Mina
# velha, a Catacumba, a Lagoa do jacaré, o Alagado do cais e o esgoto da
# Prefeitura. Planta aprovada pelo Ryan: /mnt/project-files/esgoto/planta-v3.png
#
# Tudo desenhado aqui (nada do pixelartpack): o exe leva o mapa pronto em
# native/src/esgoto.bin.
#
# Uso: python3 gen.py               -> native/src/esgoto.bin
#      python3 gen.py previa_pasta  -> também as prévias (mapa inteiro e recortes)
#      ESGOTO_TMX=pasta python3 gen.py -> também esgoto.tmx (+ folhas) para o
#        Tiled; posto em pixelartpack/mapas, o jogo usa ele no lugar do embutido
import math, os, random, struct, sys, zlib
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
sys.path.insert(0, os.path.join(AQUI, '..', 'mundo'))
from terreno import noise, shade  # noqa: E402
import pecas_esgoto as pecas  # noqa: E402

T = 16
W, H = 4800, 3360          # igual a Rivera (300 x 210 blocos)
COLS, ROWS = W // T, H // T
FACE = 32                  # altura da parede em 3/4 (2 blocos)
SAIDA = os.path.join(AQUI, '..', '..', 'native', 'src', 'esgoto.bin')
SEED = 2026

# --- Planta -----------------------------------------------------------------
# Galerias: as ruas principais de Rivera (tools/rivera/gen.py, STREETS),
# endireitadas em ângulos retos numa grade de 80 px.
RUAS = [
    [(2400, 3280), (2400, 3120), (2390, 2960), (2410, 2800), (2440, 2620), (2430, 2380), (2430, 2100)],
    [(2430, 1500), (2420, 1330), (2450, 1160), (2430, 960), (2440, 800), (2430, 640)],
    [(2000, 1860), (1700, 1930), (1420, 2000), (1150, 2080), (900, 2180), (720, 2420), (560, 2700)],
    [(2860, 1820), (3200, 1760), (3550, 1760), (3900, 1820), (4250, 1900), (4520, 1960)],
    [(2800, 1560), (3080, 1330), (3380, 1120), (3700, 920), (4000, 780), (4350, 680)],
    [(2060, 1560), (1760, 1300), (1460, 1040), (1160, 860), (860, 680), (560, 520)],
    [(1350, 2780), (1800, 2830), (2410, 2800), (2900, 2730), (3400, 2690), (3900, 2620), (4300, 2600)],
    [(3900, 1820), (3980, 2100), (3960, 2380), (3900, 2620)],
    [(2440, 800), (2100, 860), (1780, 980), (1460, 1040)],
    [(2440, 800), (2780, 860), (3100, 960), (3380, 1120)],
    [(4000, 780), (4250, 1000), (4380, 1240), (4300, 1500), (4250, 1900)],
    [(1420, 2000), (1460, 2300), (1500, 2560), (1350, 2780)],
    [(900, 2180), (620, 1980), (420, 1760), (360, 1500)],
    [(2060, 1560), (1860, 1700), (2000, 1860)],
    [(2800, 1560), (3000, 1700), (2860, 1820)],
    [(2430, 2100), (2140, 2200), (1880, 2380), (1700, 2600), (1800, 2830)],
    [(2430, 2100), (2760, 2220), (3050, 2380), (3250, 2560), (3400, 2690)],
    # ligações a mais (o Coletor fecha a volta da praça)
    [(2060, 1560), (2430, 1500), (2800, 1560)],
    [(2000, 1860), (2430, 2100), (2860, 1820)],
]

# Zonas: nome, centro, raios (px), tipo do chão das cavernas
ZONAS = {
    'prefeitura': ((2430, 560), (420, 230)),
    'coletor': ((2430, 1780), (560, 330)),
    'lirios': ((3900, 760), (520, 330)),
    'mina': ((950, 720), (520, 380)),
    'catacumba': ((4250, 1420), (380, 330)),
    'cais': ((4020, 2620), (520, 280)),
    'vila': ((900, 2420), (560, 420)),
    'rato_rei': ((430, 1900), (300, 280)),
    'gangue': ((1060, 1600), (380, 330)),
    'baratas': ((1640, 1240), (330, 260)),
    'jacare': ((3150, 2980), (380, 220)),
}

# Entradas: número, lugar em Rivera (px), nome. No esgoto, o gato chega no
# mesmo lugar, numa saleta com a escada de mão que sobe.
ENTRADAS = [
    (1, (1000, 2560), 'Grade do deságue no rio'),
    (2, (1158, 2818), 'Alçapão do chafariz seco'),
    (3, (2430, 1960), 'Bueiro grande da praça'),
    (4, (2870, 580), 'Poço do prefeito'),
    (5, (4300, 1500), 'Lápide fora do lugar'),
    (6, (990, 760), 'Boca da mina velha'),
    (7, (4100, 2700), 'Cano do cais'),
    (8, (3728, 1340), 'Bueiro perto de casa'),
    (9, (2736, 2878), 'Poço dos desejos'),
    (10, (1060, 1330), 'Janela do galpão'),
]


def snap(v, g=80):
    return int(round(v / g) * g)


def manh(pts):
    out = [(snap(pts[0][0]), snap(pts[0][1]))]
    for i, (x, y) in enumerate(pts[1:]):
        x, y = snap(x), snap(y)
        px, py = out[-1]
        if (x, y) == (px, py):
            continue
        out.append((x, py) if i % 2 == 0 else (px, y))
        out.append((x, y))
    # tira pontos repetidos
    res = [out[0]]
    for p in out[1:]:
        if p != res[-1]:
            res.append(p)
    return res


# --- Blocos -------------------------------------------------------------------
# chão por bloco: 0 rocha, 1 calçada, 2 canal, 3 grade (anda por cima da água),
# 4 caverna, 5 fábrica, 6 ladrilho (prefeitura, salão), 7 água funda (nada),
# 8 terra batida (vila)
ROCHA, CALCADA, CANAL, GRADE, CAVERNA, FABRICA, LADRILHO, FUNDA, TERRA = range(9)


class Planta:
    def __init__(self):
        self.k = np.zeros((ROWS, COLS), np.int8)
        self.canal_dir = np.zeros((ROWS, COLS), np.int8)   # 1 horizontal, 2 vertical
        self.zona = np.full((ROWS, COLS), '', object)
        self.rr = random.Random(SEED)
        self.nos = set()
        self.segs = []

    def caixa(self, r0, r1, c0, c1, kind, so_rocha=False):
        r0, r1 = max(1, r0), min(ROWS - 2, r1)
        c0, c1 = max(1, c0), min(COLS - 2, c1)
        if r0 > r1 or c0 > c1:
            return
        sub = self.k[r0:r1 + 1, c0:c1 + 1]
        if so_rocha:
            sub[sub == ROCHA] = kind
        else:
            sub[:] = kind

    def galeria(self, a, b):
        (x0, y0), (x1, y1) = a, b
        c0, r0, c1, r1 = x0 // T, y0 // T, x1 // T, y1 // T
        self.nos.update([(r0, c0), (r1, c1)])
        self.segs.append(((r0, c0), (r1, c1)))
        if r0 == r1:
            ca, cb = sorted((c0, c1))
            self.caixa(r0 - 4, r0 + 3, ca - 3, cb + 2, CALCADA, so_rocha=True)
        else:
            ra, rb = sorted((r0, r1))
            self.caixa(ra - 4, rb + 3, c0 - 3, c0 + 2, CALCADA, so_rocha=True)

    def canais(self):
        for (r0, c0), (r1, c1) in self.segs:
            if r0 == r1:
                ca, cb = sorted((c0, c1))
                sub = self.k[r0:r0 + 2, ca - 1:cb + 1]
                sub[sub == CALCADA] = CANAL
                self.canal_dir[r0:r0 + 2, ca - 1:cb + 1] = 1
                for c in range(ca + 6, cb - 3, 11):       # pontes
                    s = self.k[r0:r0 + 2, c:c + 2]
                    s[s == CANAL] = GRADE
            else:
                ra, rb = sorted((r0, r1))
                sub = self.k[ra:rb + 2, c0 - 1:c0 + 1]
                sub[sub == CALCADA] = CANAL
                self.canal_dir[ra:rb + 2, c0 - 1:c0 + 1] = 2
                for r in range(ra + 6, rb - 3, 11):
                    s = self.k[r:r + 2, c0 - 1:c0 + 1]
                    s[s == CANAL] = GRADE
        # nos cruzamentos e curvas, uma grade grande por cima da água
        for r, c in self.nos:
            s = self.k[r - 2:r + 4, c - 3:c + 3]
            s[s == CANAL] = GRADE


def blob_local(cx, cy, rx, ry, rough, seed):
    """Máscara (em pixels) de uma bolha torta, só na caixa dela."""
    r = random.Random(seed)
    x0, x1 = int(max(0, cx - rx * 1.5)), int(min(W, cx + rx * 1.5))
    y0, y1 = int(max(0, cy - ry * 1.5)), int(min(H, cy + ry * 1.5))
    yy, xx = np.mgrid[y0:y1, x0:x1]
    ang = np.arctan2(yy - cy, xx - cx)
    k = 1 + rough * (np.sin(ang * 2 + r.uniform(0, 6)) * 0.5 + np.sin(ang * 3 + r.uniform(0, 6)) * 0.35
                     + np.sin(ang * 5 + r.uniform(0, 6)) * 0.25 + np.sin(ang * 9 + r.uniform(0, 6)) * 0.12)
    m = ((xx - cx) / (rx * k)) ** 2 + ((yy - cy) / (ry * k)) ** 2 <= 1
    return m, (y0, y1, x0, x1)


def tunel(mask, pts, largura, seed):
    """Túnel torto (caverna) passando pelos pontos, pintado em `mask`."""
    r = random.Random(seed)
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        n = int(math.hypot(bx - ax, by - ay) / 4) + 1
        for i in range(n + 1):
            t = i / n
            x, y = ax + (bx - ax) * t, ay + (by - ay) * t
            rad = largura / 2 + 5 * math.sin(x * 0.05 + y * 0.07) + r.uniform(-1.5, 1.5)
            x0, x1 = int(max(0, x - rad - 1)), int(min(W, x + rad + 2))
            y0, y1 = int(max(0, y - rad - 1)), int(min(H, y + rad + 2))
            yy, xx = np.mgrid[y0:y1, x0:x1]
            mask[y0:y1, x0:x1] |= (xx - x) ** 2 + (yy - y) ** 2 <= rad * rad


def monta_planta():
    p = Planta()
    for rua in RUAS:
        m = manh(rua)
        for a, b in zip(m, m[1:]):
            p.galeria(a, b)
    p.canais()
    rr = p.rr
    cave = np.zeros((H, W), bool)     # chão de caverna (pixels)
    agua = np.zeros((H, W), bool)     # água funda de nadar (pixels)
    salas = []                        # (r0, r1, c0, c1, kind, zona) em blocos

    def sala(cx, cy, w, h, kind, zona):
        c0, r0 = (cx - w // 2) // T, (cy - h // 2) // T
        c1, r1 = c0 + w // T - 1, r0 + h // T - 1
        salas.append((r0, r1, c0, c1, kind, zona))

    # Prefeitura: salas de ladrilho com o arquivo
    sala(2430, 520, 400, 208, LADRILHO, 'prefeitura')
    sala(2160, 560, 160, 128, LADRILHO, 'prefeitura')
    sala(2720, 600, 192, 128, LADRILHO, 'prefeitura')
    # Coletor: o Salão da Fonte, embaixo da praça
    sala(2430, 1780, 560, 368, LADRILHO, 'coletor')
    # Esconderijo da gangue: porão de fábrica
    for (x0, y0, x1, y1) in [(860, 1460, 1260, 1720), (760, 1520, 860, 1640), (1260, 1500, 1380, 1620),
                             (900, 1720, 1060, 1860), (1080, 1720, 1240, 1820), (940, 1380, 1180, 1460)]:
        x0, y0, x1, y1 = snap(x0, 16), snap(y0, 16), snap(x1, 16), snap(y1, 16)
        sala((x0 + x1) // 2, (y0 + y1) // 2, x1 - x0, y1 - y0, FABRICA, 'gangue')
    # Catacumba: criptas retas
    sala(4250, 1400, 240, 160, LADRILHO, 'catacumba')
    for (r0, r1, c0, c1, kind, zona) in salas:
        p.caixa(r0, r1, c0, c1, kind)
        p.zona[max(0, r0):r1 + 1, max(0, c0):c1 + 1] = zona

    # Cavernas abertas (pixels)
    def caverna(zona, cx, cy, rx, ry, rough=0.3, kind=CAVERNA, lago=None):
        m, (y0, y1, x0, x1) = blob_local(cx, cy, rx, ry, rough, rr.randrange(9999))
        cave[y0:y1, x0:x1] |= m
        if lago:
            lm, (a0, a1, b0, b1) = blob_local(*lago, 0.3, rr.randrange(9999))
            agua[a0:a1, b0:b1] |= lm
        return m, (y0, y1, x0, x1)

    cav = []
    cav.append(('vila', caverna('vila', 880, 2380, 330, 250, 0.28)))
    cav.append(('vila', caverna('vila', 700, 2560, 200, 140, 0.3)))
    cav.append(('rato_rei', caverna('rato_rei', 430, 1900, 220, 190, 0.35)))
    cav.append(('rato_rei', caverna('rato_rei', 300, 2060, 110, 90, 0.35)))
    cav.append(('baratas', caverna('baratas', 1640, 1260, 220, 150, 0.4)))
    cav.append(('baratas', caverna('baratas', 1780, 1170, 90, 70, 0.4)))
    cav.append(('mina', caverna('mina', 940, 700, 280, 170, 0.32)))
    cav.append(('mina', caverna('mina', 700, 560, 130, 100, 0.35)))
    cav.append(('catacumba', caverna('catacumba', 4240, 1560, 200, 110, 0.3)))
    cav.append(('jacare', caverna('jacare', 3150, 2990, 340, 190, 0.3, lago=(3170, 3010, 230, 120))))
    cav.append(('cais', caverna('cais', 4040, 2640, 420, 190, 0.25, lago=(4040, 2660, 340, 130))))
    cav.append(('gangue', caverna('gangue', 760, 1460, 120, 90, 0.35)))
    cav.append(('lirios', caverna('lirios', 3960, 600, 150, 90, 0.3)))
    # Túneis das cavernas até a galeria mais perto (a parede quebrada)
    andavel = np.isin(p.k, [CALCADA, LADRILHO, FABRICA])
    rs, cs = np.nonzero(andavel)
    for i, (zona, (m, (y0, y1, x0, x1))) in enumerate(cav):
        ys, xs = np.nonzero(m)
        cy, cx = ys.mean() + y0, xs.mean() + x0
        px, py = cs * T + 8, rs * T + 8
        j = int(np.argmin((px - cx) ** 2 + (py - cy) ** 2))
        tx, ty = int(px[j]), int(py[j])
        mx = (cx + tx) / 2 + rr.uniform(-40, 40)
        my = (cy + ty) / 2 + rr.uniform(-40, 40)
        tunel(cave, [(cx, cy), (mx, my), (tx, ty)], rr.uniform(44, 60), 100 + i)
    # Túneis a mais, ligando cavernas vizinhas (os caminhos que os bichos cavaram)
    for a, b, w in [((430, 1900), (880, 2380), 48), ((1060, 1720), (880, 2300), 44),
                    ((1060, 1460), (940, 800), 44), ((1260, 1560), (1640, 1260), 44),
                    ((300, 2060), (700, 2560), 40)]:
        mid = ((a[0] + b[0]) / 2 + rr.uniform(-80, 80), (a[1] + b[1]) / 2 + rr.uniform(-60, 60))
        tunel(cave, [a, mid, b], w, rr.randrange(9999))
    return p, cave, agua, cav


def entradas(p, cave, agua):
    """A saleta de cada entrada e o corredor até a galeria/caverna mais perto."""
    res = []
    for n, (x, y), nome in ENTRADAS:
        c, r = x // T, y // T
        # saleta 6 x 6 blocos, com a escada na parede de cima
        p.caixa(r - 4, r + 2, c - 3, c + 2, CALCADA, so_rocha=True)
        agua[(r - 6) * T:(r + 4) * T, (c - 5) * T:(c + 4) * T] = False
        p.zona[r - 4:r + 3, c - 3:c + 3] = p.zona[r - 4:r + 3, c - 3:c + 3]
        # já cai em chão? (caverna ou galeria em volta)
        livre = np.isin(p.k, [CALCADA, LADRILHO, FABRICA, GRADE])
        livre_px = cave[::T, ::T][:ROWS, :COLS]
        alvo = livre | livre_px
        alvo[r - 5:r + 4, c - 4:c + 4] = False
        rs, cs = np.nonzero(alvo)
        j = int(np.argmin(np.abs(rs - r) + np.abs(cs - c)))
        tr, tc = int(rs[j]), int(cs[j])
        if abs(tr - r) + abs(tc - c) > 3:
            # corredor em L (calçada só, sem canal), 4 blocos de largura
            a, b = sorted((c, tc))
            p.caixa(r - 2, r + 1, a - 1, b + 1, CALCADA, so_rocha=True)
            a, b = sorted((r, tr))
            p.caixa(a - 3, b + 1, tc - 2, tc + 1, CALCADA, so_rocha=True)
        res.append((n, x, y, nome))
    return res


# --- Pintura -----------------------------------------------------------------
def tile(pat, shape):
    th, tw = pat.shape[:2]
    return np.tile(pat, (shape[0] // th + 1, shape[1] // tw + 1, 1))[:shape[0], :shape[1]]


def pinta(p, cave, agua, rr):
    # chão por pixel
    kpx = np.repeat(np.repeat(p.k, T, 0), T, 1)
    dpx = np.repeat(np.repeat(p.canal_dir, T, 0), T, 1)
    kpx[(kpx == ROCHA) & cave] = CAVERNA
    # a caverna come a calçada onde passa (parede quebrada), não o canal
    kpx[agua & (kpx != ROCHA)] = FUNDA
    kpx[agua & (kpx == ROCHA)] = FUNDA
    # zonas por pixel (a mais perto, ponderada pelos raios)
    zona = np.full((H, W), -1, np.int8)
    nomes = list(ZONAS)
    best = np.full((H // 8 + 1, W // 8 + 1), 9.0)
    small = np.full(best.shape, -1, np.int8)
    yy, xx = np.mgrid[0:best.shape[0], 0:best.shape[1]] * 8
    for i, k in enumerate(nomes):
        (cx, cy), (rx, ry) = ZONAS[k]
        d = ((xx - cx) / (rx * 1.15)) ** 2 + ((yy - cy) / (ry * 1.15)) ** 2
        upd = (d < best) & (d < 1.0)
        best[upd] = d[upd]
        small[upd] = i
    zona = np.repeat(np.repeat(small, 8, 0), 8, 1)[:H, :W]
    # cavernas na Vila: terra batida
    vila = zona == nomes.index('vila')
    kpx[(kpx == CAVERNA) & vila & ndimage.binary_erosion(kpx == CAVERNA, iterations=30)] = TERRA

    baixo = kpx != ROCHA
    img = np.zeros((H, W, 3), np.uint8)
    R = np.random.RandomState(SEED)

    # rocha: textura que repete a cada 64 px (o fundo deduplica)
    pat = np.zeros((64, 64, 3), np.uint8)
    pat[:] = (27, 25, 31)
    r64 = R.rand(64, 64)
    pat[r64 < 0.06] = (34, 31, 39)
    pat[r64 > 0.985] = (44, 40, 50)
    img[:] = tile(pat, (H, W))

    # calçada: lajes de 16 alinhadas aos blocos, três tons
    lajes = np.zeros((32, 32, 3), np.uint8)
    tons = [(92, 88, 84), (86, 82, 80), (98, 94, 88), (88, 86, 86)]
    for i, (yy0, xx0) in enumerate([(0, 0), (0, 16), (16, 0), (16, 16)]):
        lajes[yy0:yy0 + 16, xx0:xx0 + 16] = tons[i]
        lajes[yy0 + 15, xx0:xx0 + 16] = (64, 60, 58)
        lajes[yy0:yy0 + 16, xx0 + 15] = (68, 64, 62)
        lajes[yy0, xx0:xx0 + 15] = shade(tons[i], 1.1)
    m = kpx == CALCADA
    img[m] = tile(lajes, (H, W))[m]

    # ladrilho (prefeitura, salão, cripta): xadrez 16
    lad = np.zeros((32, 32, 3), np.uint8)
    lad[:] = (122, 108, 88)
    lad[0:16, 16:32] = (104, 92, 76)
    lad[16:32, 0:16] = (104, 92, 76)
    lad[[0, 16], :] = (80, 70, 60)
    lad[:, [0, 16]] = (80, 70, 60)
    m = kpx == LADRILHO
    img[m] = tile(lad, (H, W))[m]

    # fábrica: placas de concreto de 32 com rebite
    conc = np.zeros((32, 32, 3), np.uint8)
    conc[:] = (84, 86, 90)
    conc[0, :] = (62, 64, 68)
    conc[:, 0] = (62, 64, 68)
    conc[1, 1:] = (96, 98, 102)
    for (a, b) in [(3, 3), (3, 28), (28, 3), (28, 28)]:
        conc[a, b] = (120, 122, 126)
    m = kpx == FABRICA
    img[m] = tile(conc, (H, W))[m]

    # caverna e terra: ruído pontilhado
    nz = noise(W, H, 40, SEED + 1, 2)
    fine = noise(W, H, 9, SEED + 2, 1)
    t = nz * 0.7 + fine * 0.3
    dith = (np.indices((H, W)).sum(0) % 2) == 0
    for kind, (base, dark, light) in [(CAVERNA, ((62, 56, 58), (52, 47, 50), (74, 68, 68))),
                                      (TERRA, ((84, 70, 56), (72, 60, 48), (98, 84, 66)))]:
        m = kpx == kind
        a, b, c = (np.array(v, np.uint8) for v in (base, dark, light))
        col = np.where((t < 0.34)[..., None], b, np.where((t > 0.7)[..., None], c, a))
        mid = ((t > 0.3) & (t < 0.38) & dith) | ((t > 0.66) & (t < 0.74) & dith)
        col[mid] = a
        img[m] = col[m]

    # canal: água turva com correnteza (listras na direção da água)
    def agua_pat(horiz):
        a = np.zeros((32, 32, 3), np.uint8)
        a[:] = (44, 60, 50)
        rr2 = random.Random(5 if horiz else 6)
        for _ in range(10):
            x, y = rr2.randrange(32), rr2.randrange(32)
            for j in range(rr2.randrange(3, 7)):
                if horiz:
                    a[y, (x + j) % 32] = (62, 82, 66)
                else:
                    a[(y + j) % 32, x] = (62, 82, 66)
        for _ in range(4):
            x, y = rr2.randrange(32), rr2.randrange(32)
            a[y, x] = (90, 110, 86)
        return a
    m = kpx == CANAL
    img[m & (dpx != 2)] = tile(agua_pat(True), (H, W))[m & (dpx != 2)]
    img[m & (dpx == 2)] = tile(agua_pat(False), (H, W))[m & (dpx == 2)]

    # grade por cima da água
    g = np.zeros((8, 8, 3), np.uint8)
    g[:] = (26, 34, 30)
    g[0, :] = (78, 80, 88)
    g[:, 0] = (78, 80, 88)
    g[0, 0] = (124, 126, 134)
    g[1, 1:] = (40, 42, 48)
    m = kpx == GRADE
    img[m] = tile(g, (H, W))[m]

    # água funda (lagoa, alagado)
    m = kpx == FUNDA
    img[m] = (30, 46, 54)
    deep = ndimage.binary_erosion(m, iterations=10)
    img[deep] = (24, 38, 48)
    ys, xs = np.nonzero(m & ~deep)
    for i in R.choice(len(xs), len(xs) // 120, replace=False) if len(xs) else []:
        img[ys[i], xs[i]:xs[i] + 3] = (70, 96, 104)
    borda = m & ~ndimage.binary_erosion(m, iterations=2)
    img[borda] = (70, 70, 66)

    # meio-fio do canal (a pedra que separa a calçada da água)
    agua_c = (kpx == CANAL)
    anda = np.isin(kpx, [CALCADA, LADRILHO, FABRICA, CAVERNA, TERRA])
    perto = ndimage.binary_dilation(anda, iterations=2) & agua_c
    img[perto] = (118, 112, 104)
    sob = np.zeros_like(perto)
    sob[1:, :] = perto[:-1, :]
    sob &= agua_c & ~perto
    img[sob] = (30, 40, 34)

    # paredes em 3/4: onde a rocha está em cima do chão
    rocha = ~baixo
    dist = np.zeros((H, W), np.int16)
    for k in range(1, FACE + 1):
        up = np.zeros((H, W), bool)
        up[k:, :] = rocha[:-k, :]
        new = (dist == 0) & up & baixo
        dist[new] = k
    face = dist > 0
    # não sobe parede por cima da água funda nem do canal no meio
    zfab = zona == nomes.index('gangue')
    zpref = (zona == nomes.index('prefeitura')) | (zona == nomes.index('catacumba'))
    natural = (kpx == CAVERNA) | (kpx == TERRA) | (kpx == FUNDA)
    xs_all = np.indices((H, W))[1]
    row = (dist - 3) // 8
    brick_m = ((dist - 3) % 8 == 0) | (((xs_all + row * 8) % 16) == 0)
    rn = noise(W, H, 7, SEED + 5, 2)
    face_img = np.zeros((H, W, 3), np.float32)
    # tijolo das galerias
    base = np.array((104, 70, 58), np.float32)
    base_pref = np.array((150, 122, 82), np.float32)
    base_fab = np.array((96, 98, 104), np.float32)
    base_rock = np.array((84, 74, 76), np.float32)
    b = np.where(zpref[..., None], base_pref, base)
    b = np.where(zfab[..., None], base_fab, b)
    b = np.where(natural[..., None], base_rock, b)
    f = np.ones((H, W), np.float32)
    f[brick_m & ~natural & ~zfab] = 0.66
    # fábrica: chapas de 32 com rebites
    fab_seam = zfab & (((xs_all % 32) == 0) | ((dist - 3) % 14 == 0))
    f[fab_seam & ~natural] = 0.7
    fab_rib = zfab & ((xs_all % 32) == 3) & ((dist % 7) == 4)
    f[fab_rib & ~natural] = 1.35
    # rocha bruta nas cavernas
    rf = 0.72 + 0.5 * rn
    f = np.where(natural, rf, f)
    f[dist <= 2] = 1.2
    f[dist >= FACE - 1] = 0.6
    face_img = np.clip(b * f[..., None], 0, 255)
    img[face] = face_img[face].astype(np.uint8)
    # escorridos de lodo e musgo nas paredes de tijolo
    topo = np.nonzero((dist == 3) & ~natural)
    for i in R.choice(len(topo[0]), len(topo[0]) // 14, replace=False):
        y, x = topo[0][i], topo[1][i]
        L = R.randint(4, FACE - 4)
        cor = (64, 92, 60) if R.rand() < 0.7 else (40, 36, 34)
        for j in range(L):
            if y + j < H and face[y + j, x]:
                img[y + j, x] = cor
    # sombra no chão logo abaixo da parede
    below = np.zeros((H, W), bool)
    below[1:, :] = face[:-1, :]
    below &= ~face & baixo
    for s in range(4):
        sh = np.zeros((H, W), bool)
        sh[s:, :] = below[:H - s, :] if s else below
        sh &= ~face & baixo
        img[sh] = (img[sh].astype(float) * (0.62 + s * 0.09)).astype(np.uint8)
    # contorno e beirada da rocha
    perto_baixo = ndimage.binary_dilation(baixo) & rocha
    img[perto_baixo] = (12, 10, 16)
    rim = ndimage.binary_dilation(perto_baixo, iterations=2) & rocha & ~perto_baixo
    img[rim] = (52, 48, 58)
    return img, kpx, face, zona, nomes


def detalhes(img, onde, R, dens):
    """Rachaduras, sujeira, cascalho e manchas pintadas no chão."""
    ys, xs = np.nonzero(onde)
    if not len(xs):
        return
    n = int(len(xs) / 900 * dens)
    for i in R.choice(len(xs), n):
        x, y = int(xs[i]), int(ys[i])
        k = R.rand()
        if k < 0.3:      # rachadura
            px, py = x, y
            for _ in range(R.randint(3, 8)):
                nx, ny = px + R.randint(-3, 4), py + R.randint(-2, 3)
                for (a, b) in ((px, py), (nx, ny)):
                    if 0 <= b < H and 0 <= a < W and onde[b, a]:
                        img[b, a] = (img[b, a] * 0.6).astype(np.uint8)
                px, py = nx, ny
        elif k < 0.6:    # mancha de sujeira
            a, b = R.randint(2, 7), R.randint(1, 4)
            y0, y1, x0, x1 = max(0, y - b), min(H, y + b), max(0, x - a), min(W, x + a)
            sub = img[y0:y1, x0:x1]
            msk = onde[y0:y1, x0:x1] & (R.rand(y1 - y0, x1 - x0) < 0.6)
            sub[msk] = (sub[msk] * np.array([0.8, 0.85, 0.75])).astype(np.uint8)
        else:            # cascalho
            for _ in range(R.randint(2, 6)):
                fx, fy = x + R.randint(-6, 7), y + R.randint(-4, 5)
                if 0 < fy < H - 1 and 0 < fx < W - 2 and onde[fy, fx]:
                    img[fy, fx:fx + 2] = (110, 104, 100)
                    img[fy + 1, fx:fx + 2] = (40, 36, 40)


def solidos(kpx, face):
    duro = (kpx == ROCHA) | face
    hb = duro.reshape(ROWS, T, COLS, T).mean(axis=(1, 3))
    canal = (kpx == CANAL).reshape(ROWS, T, COLS, T).mean(axis=(1, 3))
    funda = (kpx == FUNDA).reshape(ROWS, T, COLS, T).mean(axis=(1, 3))
    s = np.where(hb > 0.38, 1, 0).astype(np.uint8)
    s[(canal > 0.4) & (s == 0)] = 1          # gato não entra no canal
    s[(funda > 0.55) & (s == 0)] = 2         # na lagoa e no alagado se nada
    s[0, :] = 1; s[-1, :] = 1; s[:, 0] = 1; s[:, -1] = 1
    return s


# --- Peças e pontos -------------------------------------------------------------
class Coisas:
    def __init__(self, solid):
        self.solid = solid
        self.objs = []        # (indice da peça, x, y)
        self.pts = []         # (nome, x, y)
        self.portas = []      # (dest, chega, x, y, w, h)
        self.ocupado = np.zeros_like(solid, bool)
        self.lista = pecas.todas()
        self.idx = {n: i for i, (n, *_r) in enumerate(self.lista)}

    def poe(self, nome, fx, fy, marca=True):
        """Põe a peça com o pé no (fx, fy)."""
        i = self.idx[nome]
        _, im, pe, luz, _, _ = self.lista[i]
        w, h = im.size
        x, y = int(fx - w / 2), int(fy - h)
        self.objs.append((i, x, y))
        if luz:
            self.pts.append((f'luz_{luz}', int(fx), int(fy) - 6))
        if marca:
            c0, c1 = max(0, (x) // T), min(COLS - 1, (x + w) // T)
            r = min(ROWS - 1, max(0, int(fy) // T))
            self.ocupado[r, c0:c1 + 1] = True
        return x, y, w, h

    def livre(self, fx, fy):
        c, r = int(fx) // T, int(fy) // T
        if not (0 <= c < COLS and 0 <= r < ROWS):
            return False
        return self.solid[r, c] == 0 and not self.ocupado[r, c]


def poe_coisas(p, kpx, solid, zona, nomes, ents, cav):
    rr = random.Random(SEED + 9)
    cz = Coisas(solid)
    zn = lambda x, y: nomes[zona[int(y), int(x)]] if zona[int(y), int(x)] >= 0 else ''

    # entradas: saleta com a escada de mão na parede de cima
    for n, x, y, nome in ents:
        c, r = x // T, y // T
        # a parede de cima da saleta
        rr0 = r - 4
        while rr0 < r + 2 and solid[rr0, c] != 0:
            rr0 += 1
        fx, fy = c * T + 8, rr0 * T + 6
        cz.poe('escada_mao', fx, fy + 2, marca=False)
        cz.pts.append((f'luz_44', fx, fy + 10))
        cz.portas.append(('rivera', f'esgoto_{n}', fx - 8, fy - 6, 16, 10))
        cz.pts.append((f'de_rivera_{n}', fx, fy + 28))
        cz.ocupado[rr0:rr0 + 3, c - 1:c + 2] = True

    # bueiros: fachos de luz da rua, nos nós das galerias e pelo caminho
    luzes = 0
    for (r0, c0), (r1, c1) in p.segs:
        n = max(abs(r1 - r0), abs(c1 - c0))
        for k in range(0, n + 1, 14):
            r = r0 + (r1 - r0) * k // max(1, n)
            c = c0 + (c1 - c0) * k // max(1, n)
            if r0 == r1:
                y = (r - 2) * T + 8
            else:
                y = r * T + 8
            x = (c - 2) * T + 8 if r0 != r1 else c * T + 8
            cz.pts.append(('luz_40', x, y))
            cz.pts.append(('bueiro', x, y))
            luzes += 1

    # Vila do Cano: fogueira no meio, barracos em volta, mendigos
    vx, vy = 880, 2400
    cz.poe('fogueira', vx, vy)
    for i in range(7):
        a = i / 7 * math.tau + 0.3
        bx, by = vx + math.cos(a) * 150, vy + math.sin(a) * 100
        if cz.livre(bx, by) and cz.livre(bx - 20, by) and cz.livre(bx + 20, by):
            cz.poe(f'barraco{i % 4}', bx, by)
            cz.poe('colchao' if i % 2 else 'colchao2', bx + rr.uniform(-40, 40), by + 24, marca=False)
    for i, papel in enumerate(['mendigo_chefe', 'mendigo_cozinheira', 'mendigo_musico', 'mendigo_velha',
                               'mendigo_menino', 'mendigo_contador']):
        a = i / 6 * math.tau
        cz.pts.append((f'npc_{papel}', int(vx + math.cos(a) * 70), int(vy + math.sin(a) * 48 + 10)))
    cz.poe('panela', vx + 22, vy + 6, marca=False)

    # Esconderijo da gangue: máquinas velhas, pilares, caminhas, tigelas
    for (mx, my, k) in [(920, 1520, 0), (1200, 1530, 1), (980, 1810, 2), (1180, 1790, 0)]:
        if cz.livre(mx, my):
            cz.poe(f'maquina{k}', mx, my)
    for x in range(900, 1260, 90):
        for y in (1600, 1690):
            if cz.livre(x, y):
                cz.poe('pilar', x, y)
    camas = [(1000, 1440), (1060, 1440), (1120, 1440), (800, 1590), (1300, 1580)]
    for i, (x, y) in enumerate(camas):
        if cz.livre(x, y):
            cz.poe(f'caminha{i}', x, y)
            cz.poe('tigela' if i % 2 else 'tigela2', x + 18, y + 6, marca=False)
    for (x, y) in [(1060, 1500), (960, 1780), (1300, 1560), (1160, 1760), (800, 1560)]:
        if cz.livre(x, y):
            cz.poe('lampiao', x, y)
    for i, g in enumerate(['gangue1', 'gangue2', 'gangue3', 'gangue4', 'gangue5', 'gangue6']):
        x, y = camas[i % len(camas)]
        cz.pts.append((f'gato_{g}', x + rr.randrange(-30, 30), y + 30 + rr.randrange(0, 40)))

    # Prefeitura: placa e arquivo
    cz.poe('placa_prefeitura', 2430, 470)
    for x in range(2270, 2600, 40):
        if cz.livre(x, 440):
            cz.poe('arquivo', x, 440)
    # Salão da Fonte: colunas em volta
    for x in range(2200, 2680, 96):
        for y in (1660, 1900):
            if cz.livre(x, y):
                cz.poe('pilar', x, y)

    # Monstros por zona: os do esgoto (ratos em bando, ratazana, barata,
    # gosma de lodo) e, nas cavernas mais fundas, os da caverna.
    def monstros(zona_nome, kinds, n):
        (cx, cy), (rx, ry) = ZONAS[zona_nome]
        k = 0
        for _ in range(n * 40):
            if k >= n:
                break
            x, y = cx + rr.uniform(-rx, rx) * 0.8, cy + rr.uniform(-ry, ry) * 0.8
            if cz.livre(x, y):
                cz.pts.append((f'm_{rr.choice(kinds)}', int(x), int(y)))
                k += 1
    monstros('rato_rei', ['rato', 'rato', 'rato', 'ratazana'], 14)
    monstros('baratas', ['barata'], 9)
    monstros('mina', ['golem', 'morcego', 'morcego'], 4)
    monstros('catacumba', ['esqueleto'], 5)
    monstros('jacare', ['sanguessuga', 'gosma_esgoto'], 4)
    monstros('cais', ['gosma_esgoto'], 4)
    monstros('lirios', ['barata', 'rato'], 4)
    # galerias: gosmas e morcegos soltos, longe das entradas
    livres = np.argwhere(solid == 0)
    k = 0
    for _ in range(4000):
        if k >= 30:
            break
        r, c = livres[rr.randrange(len(livres))]
        x, y = c * T + 8, r * T + 8
        if zn(x, y) in ('gangue', 'vila', 'coletor', 'prefeitura'):
            continue
        if any(math.hypot(x - ex, y - ey) < 260 for _, ex, ey, _ in ents):
            continue
        if cz.livre(x, y):
            q = rr.random()
            if q < 0.45:
                # bando de ratos (três a cinco, juntinhos)
                for j in range(rr.randrange(3, 6)):
                    px, py = x + rr.uniform(-28, 28), y + rr.uniform(-18, 18)
                    if cz.livre(px, py):
                        cz.pts.append(('m_rato', int(px), int(py)))
            else:
                cz.pts.append((f'm_{rr.choice(["ratazana", "barata", "gosma_esgoto", "barata"])}', x, y))
            k += 1

    # Enfeites soltos pelo chão, conforme o lugar
    cat = {}
    for i, (nome, im, pe, luz, onde, peso) in enumerate(cz.lista):
        for o in onde:
            cat.setdefault(o, []).append((i, peso))
    livres = np.argwhere(solid == 0)
    quer = len(livres) // 16
    feitos = 0
    for _ in range(quer * 6):
        if feitos >= quer:
            break
        r, c = livres[rr.randrange(len(livres))]
        fx, fy = c * T + rr.uniform(2, 14), r * T + rr.uniform(4, 15)
        z = zn(fx, fy)
        kk = kpx[int(fy), int(fx)]
        if z == 'vila':
            o = 'v'
        elif z == 'gangue':
            o = 'f'
        elif z == 'prefeitura':
            o = 'p'
        elif kk in (CAVERNA, TERRA):
            o = 'c'
        else:
            o = 'g'
        lst = cat.get(o)
        if not lst:
            continue
        tot = sum(w for _, w in lst)
        q = rr.random() * tot
        for i, w in lst:
            q -= w
            if q < 0:
                break
        nome, im, pe, luz, onde, peso = cz.lista[i]
        if pe > 0 and not cz.livre(fx, fy):
            continue
        if pe > 0 and solid[min(ROWS - 1, int(fy) // T + 1), int(fx) // T] != 0 and rr.random() < 0.5:
            continue
        w, h = im.size
        if fx - w / 2 < 0 or fx + w / 2 >= W or fy - h < 0:
            continue
        cz.poe(nome, fx, fy, marca=pe > 0)
        feitos += 1
    return cz


# --- Arquivo -------------------------------------------------------------------
# esgoto.bin (little endian):
#   "ESG1", n_pal u16, n_pal x u32
#   n_pecas u16; cada: nome (u8 + bytes), w u16, h u16, pe i16, luz u8, rle_len u32, rle
#   w u16, h u16, bg_len u32, bg (deflate cru do RLE dos blocos de 16 únicos),
#   bg_map (u16 por bloco), solid (u8 por bloco)
#   n_objs u16; cada: peça u16, x i16, y i16
#   n_pontos u16; cada: nome (u8 + bytes), x u16, y u16
#   n_portas u16; cada: dest (u8 + bytes), chega (u8 + bytes), x, y, w, h u16
#   n_entradas u8; cada: número u8, x u16, y u16 (em Rivera), nome (u8 + bytes)
def rle(idx):
    out = bytearray()
    i, n = 0, len(idx)
    while i < n:
        v = idx[i]
        k = 1
        while i + k < n and idx[i + k] == v and k < 256:
            k += 1
        out.append(k - 1)
        out += struct.pack('<H', v)
        i += k
    return bytes(out)


def txt(s):
    b = s.encode()
    return struct.pack('<B', len(b)) + b


def grava(img, solid, cz, ents):
    pal, index = [0], {}

    def cor(c):
        k = (int(c[0]) << 16) | (int(c[1]) << 8) | int(c[2])
        if k not in index:
            index[k] = len(pal)
            pal.append(k)
        return index[k]

    corpo = bytearray()
    corpo += struct.pack('<H', len(cz.lista))
    for nome, im, pe, luz, onde, peso in cz.lista:
        a = np.array(im)
        h, w = a.shape[:2]
        idx = [cor(a[y, x]) if a[y, x, 3] >= 100 else 0 for y in range(h) for x in range(w)]
        dados = rle(idx)
        corpo += txt(nome) + struct.pack('<HHhB', w, h, pe, luz)
        corpo += struct.pack('<I', len(dados)) + dados
    flat = img.reshape(-1, 3)
    keys = (flat[:, 0].astype(np.int64) << 16) | (flat[:, 1].astype(np.int64) << 8) | flat[:, 2]
    uniq, inv = np.unique(keys, return_inverse=True)
    for k in uniq:
        cor(((int(k) >> 16) & 255, (int(k) >> 8) & 255, int(k) & 255))
    lut = np.array([index[int(k)] for k in uniq], np.int64)
    idximg = lut[inv].reshape(H, W)
    blocos = idximg.reshape(ROWS, T, COLS, T).transpose(0, 2, 1, 3).reshape(ROWS * COLS, T * T)
    ub, mapa = np.unique(blocos, axis=0, return_inverse=True)
    mapa = mapa.reshape(-1)
    print(f'{len(ub)} blocos únicos de {ROWS * COLS}, {len(pal)} cores')
    assert len(ub) < 65536 and len(pal) < 65536
    z = zlib.compressobj(9, zlib.DEFLATED, -15)
    bg = z.compress(rle(ub.reshape(-1).tolist())) + z.flush()
    corpo += struct.pack('<HH', W, H)
    corpo += struct.pack('<I', len(bg)) + bg
    corpo += mapa.astype('<u2').tobytes()
    corpo += solid.astype(np.uint8).tobytes()
    corpo += struct.pack('<H', len(cz.objs))
    for i, x, y in cz.objs:
        corpo += struct.pack('<Hhh', i, x, y)
    corpo += struct.pack('<H', len(cz.pts))
    for n, x, y in cz.pts:
        corpo += txt(n) + struct.pack('<HH', int(x), int(y))
    corpo += struct.pack('<H', len(cz.portas))
    for d, a, x, y, w, h in cz.portas:
        corpo += txt(d) + txt(a) + struct.pack('<HHHH', int(x), int(y), w, h)
    corpo += struct.pack('<B', len(ents))
    for n, x, y, nome in ents:
        corpo += struct.pack('<BHH', n, x, y) + txt(nome)
    out = bytearray(b'ESG1')
    out += struct.pack('<H', len(pal)) + struct.pack(f'<{len(pal)}I', *pal)
    out += corpo
    open(SAIDA, 'wb').write(out)
    print(f'{len(cz.objs)} peças no mapa, {len(cz.pts)} pontos, {len(cz.portas)} portas, '
          f'{len(out) // 1024} KB -> {os.path.normpath(SAIDA)}')


def escreve_tmx(img, solid, cz, pasta):
    """O mesmo mapa em Tiled (esgoto.tmx + folhas), no formato dos outros
    mapas da pasta pixelartpack/mapas: dá para abrir e mexer no Tiled. Se
    esgoto.tmx estiver na pasta, o jogo usa ele no lugar do embutido."""
    os.makedirs(pasta, exist_ok=True)
    # chão: os blocos de 16 diferentes, numa folha de 32 colunas
    blocos = img.reshape(ROWS, T, COLS, T, 3).transpose(0, 2, 1, 3, 4).reshape(ROWS * COLS, T * T * 3)
    ub, grid = np.unique(blocos, axis=0, return_inverse=True)
    grid = grid.reshape(ROWS, COLS)
    n = len(ub)
    blk, wat = n, n + 1
    cols = 32
    rows = -(-(n + 2) // cols)
    ts = np.zeros((rows * T, cols * T, 4), np.uint8)
    for i in range(n):
        r, c = divmod(i, cols)
        ts[r * T:(r + 1) * T, c * T:(c + 1) * T, :3] = ub[i].reshape(T, T, 3)
        ts[r * T:(r + 1) * T, c * T:(c + 1) * T, 3] = 255
    for i, cor in ((blk, (255, 0, 0, 90)), (wat, (0, 90, 255, 90))):
        r, c = divmod(i, cols)
        ts[r * T:(r + 1) * T, c * T:(c + 1) * T] = cor
    Image.fromarray(ts).save(os.path.join(pasta, 'esgoto-chao.png'))
    open(os.path.join(pasta, 'esgoto-chao.tsx'), 'w').write('\n'.join([
        '<?xml version="1.0" encoding="UTF-8"?>',
        f'<tileset version="1.10" tiledversion="1.11.0" name="esgoto-chao" tilewidth="{T}" tileheight="{T}" tilecount="{rows * cols}" columns="{cols}">',
        f' <image source="esgoto-chao.png" width="{cols * T}" height="{rows * T}"/>',
        f' <tile id="{blk}">\n  <properties>\n   <property name="solido" type="bool" value="true"/>\n  </properties>\n </tile>',
        f' <tile id="{wat}">\n  <properties>\n   <property name="agua" type="bool" value="true"/>\n  </properties>\n </tile>',
        '</tileset>']) + '\n')
    # peças: uma folha só, em fila
    lista = cz.lista
    PW = sum(im.size[0] + 1 for _, im, *_r in lista)
    PH = max(im.size[1] for _, im, *_r in lista)
    folha = Image.new('RGBA', (PW, PH))
    pos, x = [], 0
    for _, im, *_r in lista:
        folha.alpha_composite(im.convert('RGBA'), (x, 0))
        pos.append((x, im.size[0], im.size[1]))
        x += im.size[0] + 1
    folha.save(os.path.join(pasta, 'esgoto-pecas.png'))
    t = ['<?xml version="1.0" encoding="UTF-8"?>',
         f'<tileset version="1.10" tiledversion="1.11.0" name="esgoto-objetos" tilewidth="64" tileheight="64" tilecount="{len(lista)}" columns="0">',
         ' <grid orientation="orthogonal" width="1" height="1"/>']
    for i, ((nome, *_r), (px, w, h)) in enumerate(zip(lista, pos)):
        t.append(f' <tile id="{i}" x="{px}" y="0" width="{w}" height="{h}">\n  <properties>\n   <property name="nome" value="{nome}"/>\n  </properties>\n  <image source="esgoto-pecas.png" width="{PW}" height="{PH}"/>\n </tile>')
    t.append('</tileset>')
    open(os.path.join(pasta, 'esgoto-objetos.tsx'), 'w').write('\n'.join(t) + '\n')
    FIRST = 300001

    def csv(g):
        return ',\n'.join(','.join(str(int(v)) for v in row) for row in g)
    oid = [1]

    def nid():
        oid[0] += 1
        return oid[0] - 1
    s = ['<?xml version="1.0" encoding="UTF-8"?>',
         f'<map version="1.10" tiledversion="1.11.0" orientation="orthogonal" renderorder="right-down" width="{COLS}" height="{ROWS}" tilewidth="{T}" tileheight="{T}" infinite="0" nextlayerid="7" nextobjectid="NEXTOBJ">',
         ' <properties>\n  <property name="camera" type="int" value="288"/>\n </properties>',
         ' <tileset firstgid="1" source="esgoto-chao.tsx"/>',
         f' <tileset firstgid="{FIRST}" source="esgoto-objetos.tsx"/>']
    s.append(f' <layer id="1" name="chao" width="{COLS}" height="{ROWS}">\n  <data encoding="csv">\n{csv(grid + 1)}\n</data>\n </layer>')
    col = np.where(solid == 1, blk + 1, np.where(solid == 2, wat + 1, 0))
    s.append(f' <layer id="2" name="bloqueio" width="{COLS}" height="{ROWS}" opacity="0.6">\n  <data encoding="csv">\n{csv(col)}\n</data>\n </layer>')
    grupos = {'no_chao': [], 'coisas': []}
    for i, x, y in sorted(cz.objs, key=lambda o: o[2] + lista[o[0]][1].size[1]):
        nome, im, pe, *_r = lista[i]
        w, h = im.size
        kind = 'tapete' if pe < 0 else ('livre' if pe == 0 else 'chao')
        g = 'no_chao' if kind == 'tapete' else 'coisas'
        prop = f'>\n   <properties>\n    <property name="pe" type="int" value="{pe}"/>\n   </properties>\n  </object>' if pe > 0 else '/>'
        grupos[g].append(f'  <object id="{nid()}" name="{nome}" type="{kind}" gid="{FIRST + i}" x="{x}" y="{y + h}" width="{w}" height="{h}"{prop}')
    for lid, g in ((3, 'no_chao'), (4, 'coisas')):
        s.append(f' <objectgroup id="{lid}" name="{g}">\n' + '\n'.join(grupos[g]) + '\n </objectgroup>')
    out = [' <objectgroup id="5" name="gato">']
    for dest, arr, x, y, w, h in cz.portas:
        out.append(f'  <object id="{nid()}" name="{dest}" type="porta" x="{x}" y="{y}" width="{w}" height="{h}">\n   <properties>\n    <property name="chegada" value="{arr}"/>\n   </properties>\n  </object>')
    for n_, x, y in cz.pts:
        out.append(f'  <object id="{nid()}" name="{n_}" type="ponto" x="{x}" y="{y}">\n   <point/>\n  </object>')
    out.append(' </objectgroup>')
    s.append('\n'.join(out))
    s.append('</map>')
    open(os.path.join(pasta, 'esgoto.tmx'), 'w').write(('\n'.join(s) + '\n').replace('NEXTOBJ', str(oid[0])))
    print(f'Tiled: {pasta}/esgoto.tmx ({n} blocos de chão, {len(cz.objs)} objetos)')


def compoe(img, cz):
    """O mapa com as peças por cima (só para as prévias)."""
    im = Image.fromarray(img).convert('RGBA')
    ordem = sorted(cz.objs, key=lambda o: o[2] + cz.lista[o[0]][1].size[1])
    for i, x, y in ordem:
        im.alpha_composite(cz.lista[i][1], (max(0, x), max(0, y)))
    return im.convert('RGB')


def previas(img, cz, solid, pasta):
    os.makedirs(pasta, exist_ok=True)
    full = compoe(img, cz)
    full.resize((W // 3, H // 3), Image.LANCZOS).save(os.path.join(pasta, 'esgoto-inteiro.png'))
    for nome, (cx, cy) in [('vila-do-cano', (880, 2400)), ('esconderijo-gangue', (1060, 1620)),
                           ('salao-da-fonte', (2430, 1780)), ('prefeitura', (2430, 560)),
                           ('galeria', (3300, 1760)), ('lagoa-jacare', (3150, 2990))]:
        x0, y0 = max(0, cx - 360), max(0, cy - 220)
        full.crop((x0, y0, x0 + 720, y0 + 440)).resize((1440, 880), Image.NEAREST).save(
            os.path.join(pasta, f'{nome}.png'))
    # mapa de colisão
    s = np.zeros((ROWS, COLS, 3), np.uint8)
    s[solid == 0] = (200, 200, 200)
    s[solid == 2] = (60, 120, 200)
    Image.fromarray(s).resize((COLS * 4, ROWS * 4), Image.NEAREST).save(os.path.join(pasta, 'colisao.png'))


def checa(solid, cz):
    livre = solid != 1
    lab, n = ndimage.label(livre)
    sizes = ndimage.sum(livre, lab, range(1, n + 1))
    grande = 1 + int(np.argmax(sizes))
    for nome, x, y in cz.pts:
        if nome.startswith('de_rivera_'):
            c, r = x // T, y // T
            ok = lab[r, c] == grande
            if not ok:
                print('  entrada fora do caminho principal:', nome, (x, y), 'pedaço', lab[r, c])
    print(f'pedaços andáveis: {n}, maior {int(sizes.max())} blocos de {int(livre.sum())}')
    return lab, grande


def main():
    rr = random.Random(SEED)
    p, cave, agua, cav = monta_planta()
    ents = entradas(p, cave, agua)
    img, kpx, face, zona, nomes = pinta(p, cave, agua, rr)
    R = np.random.RandomState(SEED + 3)
    anda = np.isin(kpx, [CALCADA, LADRILHO, FABRICA]) & ~face
    detalhes(img, anda, R, 2.2)
    detalhes(img, np.isin(kpx, [CAVERNA, TERRA]) & ~face, R, 3.0)
    solid = solidos(kpx, face)
    # pedacinhos soltos viram rocha (o que não liga a nada)
    livre = solid != 1
    lab, n = ndimage.label(livre)
    sizes = ndimage.sum(livre, lab, range(1, n + 1))
    for i, s in enumerate(sizes, 1):
        if s < 40:
            solid[lab == i] = 1
    # pontos de luz dos bueiros pintados no chão (um quadrado de grade clara)
    cz = poe_coisas(p, kpx, solid, zona, nomes, ents, cav)
    for nm, x, y in cz.pts:
        if nm == 'bueiro':
            y0, y1, x0, x1 = y - 14, y + 14, x - 14, x + 14
            sub = img[y0:y1, x0:x1].astype(float)
            yy, xx = np.mgrid[y0:y1, x0:x1]
            barra = ((xx - x0) % 7 == 0) | ((yy - y0) % 7 == 0)
            k = np.where(barra, 0.85, 1.25)
            img[y0:y1, x0:x1] = np.clip(sub * k[..., None] + 8, 0, 255).astype(np.uint8)
    cz.pts = [q for q in cz.pts if q[0] != 'bueiro']
    cz.pts.append(('entrada', *[q for q in cz.pts if q[0] == 'de_rivera_3'][0][1:]))
    checa(solid, cz)
    grava(img, solid, cz, ents)
    if os.environ.get('ESGOTO_TMX'):
        escreve_tmx(img, solid, cz, os.environ['ESGOTO_TMX'])
    if len(sys.argv) > 1:
        previas(img, cz, solid, sys.argv[1])
        Image.fromarray(img).save(os.path.join(sys.argv[1], 'esgoto-chao.png'))


if __name__ == '__main__':
    main()
