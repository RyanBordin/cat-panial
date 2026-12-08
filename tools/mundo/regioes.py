# Gera as regiões grandes que saem da bifurcação da floresta (mapas do Tiled):
#   deserto.tmx   dunas, platôs de arenito com escadas, um oásis com água
#                 de nadar, acampamento, ruínas de uma vila antiga e o vale
#                 dos ossos
#   (pantano.tmx e praia.tmx vêm depois)
#
# Essas regiões não têm subterrâneo: são grandes, com muita área. Usa o
# terreno e as peças do gen.py (as de cenário são nossas, de tools/cenario:
# sem contorno preto, as plantas mexem). As peças vão na folha
# regioes-objetos.tsx (a floresta continua com a dela).
#
# Uso: python regioes.py [pasta de saída]   (padrão: pixelartpack/mapas)
import math, os, random, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image, ImageDraw
import numpy as np
from scipy import ndimage

import gen
from gen import P, Map, T, OUT, sheet, piece_img, terrain_solid, occupied
from terreno import Terrain, CLIFF, noise, smooth_mask, shade, note_highs

# --- folha de objetos das regiões ------------------------------------------------
RP = dict(P)
NAMES = sorted(RP)
FIRST = 300001


def rog(n):
    return FIRST + NAMES.index(n)


def write_objs():
    s = ['<?xml version="1.0" encoding="UTF-8"?>',
         f'<tileset version="1.10" tiledversion="1.11.0" name="regioes-objetos" tilewidth="96" tileheight="128" tilecount="{len(NAMES)}" columns="0">',
         ' <grid orientation="orthogonal" width="1" height="1"/>']
    for i, n in enumerate(NAMES):
        src, x, y, w, h = RP[n]
        im = sheet(src)
        rel = src[len('mapas/'):] if src.startswith('mapas/') else '../' + src
        s.append(f' <tile id="{i}" x="{x}" y="{y}" width="{w}" height="{h}">\n  <properties>\n   <property name="nome" value="{n}"/>\n  </properties>\n  <image source="{rel}" width="{im.size[0]}" height="{im.size[1]}"/>\n </tile>')
    s.append('</tileset>')
    open(os.path.join(OUT, 'regioes-objetos.tsx'), 'w').write('\n'.join(s) + '\n')


def new_map(name, cols, rows, camera=288):
    m = Map(name, cols, rows, camera)
    m.objs_file, m.obj_first, m.og, m.pieces = 'regioes-objetos.tsx', FIRST, rog, RP
    return m


# --- ajudas -----------------------------------------------------------------------
DITH = None


def dith(H, W):
    global DITH
    if DITH is None or DITH.shape != (H, W):
        DITH = (np.indices((H, W)).sum(0) % 2) == 0
    return DITH


def mix(a, b, k):
    return tuple(int(a[i] * (1 - k) + b[i] * k) for i in range(3))


def water_tiles(m, t, frac=0.55):
    """Blocos de 16 que são água de nadar (a maior parte do bloco é água)."""
    rows, cols = m.rows, m.cols
    wf = t.water[:rows * T, :cols * T].reshape(rows, T, cols, T).mean(axis=(1, 3))
    return wf > frac


def snap(mask, r=5):
    """A água encaixada nos blocos de 16 (o jogo sabe da água por bloco):
    bloco com mais da metade de água vira água inteiro, e a borda é
    arredondada de novo para não ficar quadrada."""
    H, W = mask.shape
    rows, cols = H // T, W // T
    frac = mask[:rows * T, :cols * T].reshape(rows, T, cols, T).mean(axis=(1, 3)) > 0.5
    px = np.zeros((H, W), bool)
    px[:rows * T, :cols * T] = np.kron(frac, np.ones((T, T), bool)).astype(bool)
    return smooth_mask(px, r) | (ndimage.binary_erosion(px, iterations=r) & px)


def lagoa(t, mask, deep_iter, cores, seed, lily=0.0, sparkle=90):
    """Água parada dentro de `mask`: margem, raso, fundo, brilhos e (se
    lily) folhas boiando. cores = (margem, raso, meio, fundo, brilho)."""
    bank, shallow, mid, deep, light = cores
    inner = ndimage.binary_erosion(mask, iterations=3)
    meio = ndimage.binary_erosion(mask, iterations=max(4, deep_iter // 2))
    fundo = ndimage.binary_erosion(mask, iterations=deep_iter)
    t.img[mask, :3] = bank
    t.img[inner, :3] = shallow
    t.img[meio, :3] = mid
    t.img[fundo, :3] = deep
    # transição pontilhada entre raso e meio, e entre meio e fundo
    d = dith(t.H, t.W)
    e1 = meio & ~ndimage.binary_erosion(meio, iterations=2) & d
    t.img[e1, :3] = shallow
    e2 = fundo & ~ndimage.binary_erosion(fundo, iterations=2) & d
    t.img[e2, :3] = mid
    # a margem de cima fica na sombra (a água está mais baixa que o chão)
    top = inner & ~np.roll(inner, 3, 0)
    t.img[top, :3] = shade(shallow, 0.78)
    t.water |= mask
    rr = random.Random(seed)
    ys, xs = np.nonzero(meio)
    if len(xs):
        for i in rr.sample(range(len(xs)), len(xs) // sparkle):
            y, x = ys[i], xs[i]
            for j in range(rr.randrange(2, 5)):
                if x + j < t.W and meio[y, x + j]:
                    t.img[y, x + j, :3] = light
    if lily:
        im = Image.fromarray(t.img)
        dr = ImageDraw.Draw(im)
        ys, xs = np.nonzero(ndimage.binary_erosion(mask, iterations=6))
        for i in rr.sample(range(len(xs)), int(len(xs) / 900 * lily)):
            x, y = int(xs[i]), int(ys[i])
            dr.ellipse([x, y, x + 6, y + 3], fill=(84, 150, 92), outline=(44, 88, 60))
            dr.line([x + 3, y + 1, x + 5, y + 1], fill=(44, 88, 60))
            if rr.random() < 0.3:
                dr.point([(x + 2, y + 1), (x + 3, y)], fill=(248, 190, 214))
        t.img = np.array(im)


def bake(t, items, block=True, erode=2):
    """Desenha peças no chão (ordem de baixo para cima) e bloqueia o que
    cobrem. items: (y_base, img, x0, y0)."""
    items.sort(key=lambda i: i[0])
    t.stamp_many([(im, x0, y0) for _, im, x0, y0 in items])
    if not block:
        return
    for _, im, x0, y0 in items:
        a = np.array(im)[:, :, 3] >= 128
        a = ndimage.binary_erosion(a, iterations=erode)
        ys, xs = np.nonzero(a)
        ys = ys + y0
        xs = xs + x0
        ok = (ys >= 0) & (ys < t.H) & (xs >= 0) & (xs < t.W)
        t.blocked[ys[ok], xs[ok]] = True


_var = {}


def var_img(n, v):
    if (n, v) not in _var:
        im = piece_img(n)
        if v == 1:
            im = im.transpose(Image.FLIP_LEFT_RIGHT)
        _var[(n, v)] = im
    return _var[(n, v)]


def wall_of(t, allowed, keep_out, pool, seed, r=20):
    """Parede natural (rochas, cactos, árvores) desenhada no chão e
    bloqueada: preenche `allowed` sem invadir `keep_out`."""
    pts = t.poisson(allowed, r, tries=60000, seed=seed)
    rr = random.Random(seed)
    names = [p[0] for p in pool]
    weights = [p[1] for p in pool]
    pad = np.pad(keep_out, 220)
    items = []
    for x, y in pts:
        n = rr.choices(names, weights)[0]
        im = var_img(n, rr.randrange(2))
        w, h = im.size
        x0, y0 = x - w // 2, y - h + 3
        if pad[y0 + h // 2 + 220:y + 2 + 220, x0 + 4 + 220:x0 + w - 4 + 220].any():
            continue
        items.append((y, im, x0, y0))
    bake(t, items)
    note_highs(t, items, min_h=44)
    return items


def scatter(m, t, where, names, r, seed, pe=7, keep=None, tries=8000):
    """Objetos soltos (o gato passa atrás) dentro de where."""
    pts = t.poisson(where, r, tries=tries, seed=seed)
    rr = random.Random(seed)
    occ = occupied(m, t) if keep is None else keep
    n_ok = 0
    for x, y in pts:
        n = rr.choice(names)
        w = RP[n][3]
        if occ[max(0, y - 8):y + 3, max(0, x - w // 2):x + w // 2].any():
            continue
        m.thing_c(n, x, y + 2, pe=pe)
        occ[max(0, y - 12):y + 5, max(0, x - w // 2 - 3):x + w // 2 + 3] = True
        n_ok += 1
    return n_ok


# --- deserto ---------------------------------------------------------------------
SAND = {0: ((206, 168, 112), (188, 150, 98), (222, 186, 128)),     # baixadas (mais escuras)
        1: ((232, 202, 146), (216, 184, 128), (244, 220, 166)),    # dunas
        2: ((214, 176, 122), (196, 158, 108), (230, 196, 140)),    # alto dos platôs
        3: ((224, 168, 112), (206, 150, 100), (238, 188, 130))}    # mesas (não se sobe)
SANDSTONE = (196, 140, 92)
RIM_SAND = (248, 228, 180)
PACKED = ((196, 160, 110), (178, 142, 96), (214, 180, 128))      # trilha de areia batida
OASIS_GRASS = ((126, 160, 82), (106, 140, 72), (150, 180, 96))


def areia(t, pals, seed):
    """Areia com manchas, dunas em ondinhas (linhas escuras com a luz em
    cima) e grãozinhos."""
    H, W = t.H, t.W
    n = noise(W, H, 120, seed + 1, 2)
    fine = noise(W, H, 16, seed + 2, 1)
    warp = noise(W, H, 260, seed + 3, 2)
    yy, xx = np.mgrid[0:H, 0:W]
    d = dith(H, W)
    for lvl, (base, dark, light) in pals.items():
        m = t.height == lvl
        if not m.any():
            continue
        tt = n * 0.7 + fine * 0.3
        a, b, c = (np.array(v, float) for v in (base, dark, light))
        col = np.where((tt < 0.3)[..., None], b, np.where((tt > 0.74)[..., None], c, a))
        mid = ((tt > 0.27) & (tt < 0.34) & d) | ((tt > 0.7) & (tt < 0.77) & d)
        col[mid] = a
        t.img[m, :3] = col[m].astype(np.uint8)
    # ondinhas das dunas: faixas tortas (o vento desenha)
    ph = xx * 0.055 + yy * 0.21 + warp * 14 + np.sin(xx * 0.013) * 2.2
    w = np.sin(ph)
    rid = (w > 0.93)
    lit = (w > 0.78) & (w <= 0.93) & ~np.roll(rid, -1, 0)
    strength = noise(W, H, 200, seed + 4, 2) > 0.38     # nem todo canto tem ondinha
    flat = t.height != 2
    for mask, k in ((rid & strength & flat, 0.9), (lit & strength & flat & d, 1.05)):
        t.img[mask, :3] = (t.img[mask, :3].astype(float) * k).clip(0, 255).astype(np.uint8)
    # grãozinhos (claro e escuro)
    rr = random.Random(seed + 5)
    for i in rr.sample(range(H * W), H * W // 110):
        y, x = divmod(i, W)
        base = t.img[y, x, :3].astype(int)
        t.img[y, x, :3] = np.clip(base * (0.82 if i % 3 else 1.12), 0, 255).astype(np.uint8)


def rachaduras(t, where, seed, density=1.0):
    """Barro rachado (fundo de rio seco): linhas finas em polígonos."""
    rr = random.Random(seed)
    im = Image.fromarray(t.img)
    d = ImageDraw.Draw(im)
    ys, xs = np.nonzero(where)
    if not len(xs):
        return
    n = int(len(xs) / 500 * density)
    for _ in range(n):
        i = rr.randrange(len(xs))
        x, y = int(xs[i]), int(ys[i])
        L = rr.randrange(3, 6)
        px, py = x, y
        for _ in range(L):
            nx, ny = px + rr.randint(-6, 6), py + rr.randint(-4, 4)
            if 0 <= nx < t.W and 0 <= ny < t.H and where[ny, nx]:
                c = tuple(int(v * 0.72) for v in t.img[py, px, :3])
                d.line([px, py, nx, ny], fill=c)
                px, py = nx, ny
    t.img = np.array(im)


def detalhes_deserto(t, where, seed, density=1.0):
    """Pedrinhas, gravetos secos, conchinhas fósseis e pegadas de bicho
    pintados na areia (o gato anda por cima)."""
    rr = random.Random(seed)
    im = Image.fromarray(t.img)
    d = ImageDraw.Draw(im)
    ys, xs = np.nonzero(where)
    if not len(xs):
        return
    for _ in range(int(len(xs) / 900 * density)):
        i = rr.randrange(len(xs))
        x, y = int(xs[i]), int(ys[i])
        if x < 6 or y < 6 or x > t.W - 8 or y > t.H - 6:
            continue
        k = rr.random()
        base = tuple(int(v) for v in t.img[y, x, :3])
        if k < 0.35:
            for _ in range(rr.randrange(1, 4)):
                fx, fy = x + rr.randrange(-5, 6), y + rr.randrange(-3, 4)
                d.rectangle([fx, fy, fx + 1, fy], fill=(176, 142, 108))
                d.point([(fx, fy + 1), (fx + 1, fy + 1)], fill=(122, 92, 70))
                d.point([(fx, fy)], fill=(224, 196, 156))
        elif k < 0.55:
            # graveto seco
            c = (128, 92, 62)
            ang = rr.uniform(0, math.pi)
            L = rr.randrange(4, 8)
            d.line([x, y, x + math.cos(ang) * L, y + math.sin(ang) * L * 0.5], fill=c)
            d.point([(x + 2, y - 1)], fill=c)
        elif k < 0.7:
            # pegadas (rastro de bicho)
            dx = rr.choice([-1, 1])
            for j in range(rr.randrange(3, 7)):
                fx, fy = x + dx * j * 5, y + (2 if j % 2 else -1)
                d.point([(fx, fy), (fx + 1, fy)], fill=shade(base, 0.8))
        elif k < 0.8:
            # conchinha fóssil
            d.point([(x, y), (x + 1, y), (x - 1, y + 1), (x + 2, y + 1)], fill=(244, 232, 210))
            d.point([(x, y + 1), (x + 1, y + 1)], fill=(198, 170, 140))
        else:
            # tufinho seco rasteiro
            g = rr.choice([(150, 140, 78), (172, 150, 88), (120, 118, 70)])
            for j in range(-2, 3):
                h = 3 - abs(j)
                d.line([x + j, y, x + j * 2, y - h], fill=g)
    t.img = np.array(im)


def deserto():
    m = new_map('deserto', 180, 136)
    W, H = m.W, m.H
    t = Terrain(W, H, 5151)
    rr = random.Random(5151)
    # Pontos principais (pixels)
    ENTRY = (0, 1180)           # vem da floresta (pela esquerda)
    CAMP = (520, 1150)          # acampamento na entrada
    OASIS = (1180, 760)         # oásis no meio
    RUINS = (2280, 620)         # a vila (nordeste), em volta das ruínas antigas
    BONES = (1640, 1720)        # vale dos ossos (sul)
    MESA = (720, 420)           # platô grande (noroeste)
    CANYON = (2380, 1640)       # cânion seco (sudeste)
    routes = [
        [ENTRY, (180, 1170), (360, 1190), CAMP, (760, 1080), (960, 920), OASIS],
        [OASIS, (1420, 700), (1700, 620), (1980, 640), RUINS],
        [OASIS, (1220, 1060), (1360, 1340), (1500, 1560), BONES],
        [BONES, (1900, 1700), (2140, 1620), CANYON],
        [OASIS, (980, 640), (860, 560), MESA],
        [RUINS, (2440, 860), (2500, 1180), (2460, 1420), CANYON],
        [CAMP, (520, 1420), (760, 1700), (1100, 1820), (1400, 1800), BONES],
    ]
    curves = [t.curve(r) for r in routes]
    path = np.zeros((H, W), bool)
    for c in curves:
        path |= t.route(c, 34, wobble=6)
    # Áreas abertas (onde se anda à vontade)
    open_ = np.zeros((H, W), bool)
    for (x, y), rx, ry in [(CAMP, 260, 190), (OASIS, 420, 320), (RUINS, 460, 330), (BONES, 360, 240),
                           (MESA, 330, 230), (CANYON, 300, 260), ((1700, 1080), 280, 220), ((620, 1720), 260, 180),
                           ((1980, 300), 240, 170), ((300, 640), 200, 170), ((2560, 1000), 170, 200)]:
        open_ |= t.blob(x, y, rx, ry, 0.3, int(x + y))
    walk = path | open_
    # Alturas: platôs de arenito (2) e baixadas (0). O cânion e o fundo do
    # rio seco são baixos.
    n = noise(W, H, 340, 51, 3)
    t.height[smooth_mask(n > 0.68, 10)] = 2
    t.height[smooth_mask(n < 0.24, 10)] = 0
    mesa = t.blob(MESA[0], MESA[1] - 20, 300, 190, 0.3, 7)
    t.height[mesa] = 2
    ruins_hill = t.blob(RUINS[0] + 40, RUINS[1] - 40, 380, 250, 0.25, 8)
    t.height[ruins_hill] = 2
    canyon = t.route(t.curve([(1900, 1520), (2150, 1500), CANYON, (2560, 1860), (W + 20, 1980)]), 230, wobble=24)
    t.height[canyon] = 0
    rio_seco = t.curve([(560, 320), (900, 380), (1060, 520), OASIS])
    leito = t.route(rio_seco, 70, wobble=10)
    t.height[leito] = 0
    oasis_low = t.blob(OASIS[0], OASIS[1] + 20, 300, 200, 0.2, 9)
    t.height[oasis_low] = 0
    # o acampamento e o vale dos ossos no nível do meio
    for (x, y), rx, ry in [(CAMP, 220, 160), (BONES, 260, 170), ((1700, 1080), 200, 150)]:
        t.height[t.blob(x, y, rx, ry, 0.2, int(x))] = 1
    for lvl in (0, 2):
        lab, k = ndimage.label(t.height == lvl)
        sizes = ndimage.sum(np.ones_like(lab), lab, range(1, k + 1))
        for i, sz in enumerate(sizes, 1):
            if sz < 12000:
                t.height[lab == i] = 1
    # Mesas: o miolo de tudo que não é trilha nem área aberta vira um
    # paredão de arenito (alto demais, ninguém sobe). Na beira, rochas.
    mesa_zone = smooth_mask(~ndimage.binary_dilation(walk, iterations=44), 12)
    t.height[mesa_zone] = 3
    t.blocked |= mesa_zone
    t.stone[:] = True               # paredes dos platôs: arenito bruto
    areia(t, SAND, 5151)
    # Trilhas de areia batida
    t.paint_path(path, *PACKED)
    # Fundo do rio seco e do cânion: barro rachado
    barro = (leito | canyon) & (t.height == 0)
    t.img[barro & ~path, :3] = (np.array(t.img[barro & ~path, :3], float) * 0.93).astype(np.uint8)
    rachaduras(t, barro & ~path, 61, density=2.5)
    # Oásis: grama em volta e a lagoa (de nadar)
    grama = t.blob(OASIS[0], OASIS[1] + 10, 330, 230, 0.22, 21) & ~path
    gn = noise(W, H, 30, 23, 2)
    gcol = np.where((gn < 0.35)[..., None], np.array(OASIS_GRASS[1]), np.where((gn > 0.7)[..., None], np.array(OASIS_GRASS[2]), np.array(OASIS_GRASS[0])))
    borda = grama & ~ndimage.binary_erosion(grama, iterations=10)
    t.img[grama & ~borda, :3] = gcol[grama & ~borda]
    t.img[borda & dith(H, W), :3] = gcol[borda & dith(H, W)]
    agua = snap(t.blob(OASIS[0] - 20, OASIS[1] + 20, 230, 140, 0.3, 22) & ~t.blob(OASIS[0] + 40, OASIS[1] + 10, 46, 30, 0.2, 23))
    lagoa(t, agua, 26, ((186, 162, 112), (98, 178, 186), (66, 150, 176), (46, 118, 160), (196, 236, 240)), 24, lily=1.2)
    # um laguinho pequeno no fundo do cânion (sobra de chuva)
    poça = snap(t.blob(2520, 1880, 90, 50, 0.3, 25))
    lagoa(t, poça, 14, ((160, 126, 92), (104, 168, 170), (72, 140, 160), (52, 112, 146), (196, 236, 240)), 26)
    t.stairs = path.copy()
    escadas_extras(m, t)
    # paredões do deserto bem mais altos que os barrancos da floresta
    import terreno
    terreno.CLIFF = 40
    try:
        t.cliffs(SANDSTONE, RIM_SAND, outline=(122, 82, 56), stone_col=SANDSTONE, natural=True)
    finally:
        terreno.CLIFF = CLIFF
    # Paredes naturais (rochas altas, cactos e acácias) fechando o mapa e
    # separando as áreas: tudo que não é trilha nem área aberta.
    keep = ndimage.binary_dilation(walk | t.water, iterations=8)
    allowed = ~keep & ~t.face & ~mesa_zone
    parede = [('rocha_alta', 6), ('rocha_alta_v', 6), ('rocha_alta2', 6), ('rocha_alta2_v', 6),
              ('rochas_arenito', 5), ('rochas_arenito_v', 5), ('cacto0', 3), ('cacto2', 3), ('cacto1', 2),
              ('acacia', 2), ('acacia_v', 2), ('pedra_arenito2', 2), ('agave', 2), ('palma0', 2), ('cacto_bola0', 1)]
    wall_of(t, allowed, keep, parede, 31, r=30)
    # em cima das mesas: pedras e cactos esparsos (só enfeite)
    topo = ndimage.binary_erosion(mesa_zone, iterations=10)
    wall_of(t, topo, ~topo, [('pedra_arenito', 3), ('pedra_arenito3', 3), ('pedras_baixas', 3), ('cacto3', 2),
                             ('cacto_bola1', 2), ('agave2', 1), ('capim_duna1', 3), ('rochas_arenito', 1)], 33, r=46)
    # Detalhes miúdos pintados no chão
    livre = walk & ~t.face & ~t.water
    detalhes_deserto(t, livre & ~path, 41, density=2.2)
    detalhes_deserto(t, path, 42, density=0.5)
    m.ground = Image.fromarray(t.img)
    # --- objetos ------------------------------------------------------------
    # Oásis: palmeiras em volta da água (anel), agaves e capim
    ring = ndimage.binary_dilation(agua, iterations=26) & ~ndimage.binary_dilation(agua, iterations=8) & ~path
    ring &= ~t.face
    scatter(m, t, ring, ['palmeira', 'palmeira_v', 'palmeira_fina', 'palmeira_fina_v'], 46, 51, pe=6)
    scatter(m, t, ring | (grama & ~t.water & ~path), ['agave', 'agave_v', 'agave2', 'agave2_v', 'capim_duna0',
                                                      'capim_duna1', 'capim_duna2', 'capim0', 'capim2', 'capim1', 'capim3',
                                                      'flor_amarela0', 'flor_laranja1'], 30, 52, pe=None)
    ilha_c = (OASIS[0] + 40, OASIS[1] + 10)
    m.thing_c('palmeira', ilha_c[0] - 10, ilha_c[1] + 6, pe=6)
    m.thing_c('palmeira_fina_v', ilha_c[0] + 16, ilha_c[1] + 10, pe=6)
    # Acampamento: tendas, poço, jarros, fogueira de pedras
    for n, dx, dy in [('tenda', -120, -50), ('tenda_v', 110, -70), ('poco_areia', 0, 40), ('jarro', -40, 60),
                      ('jarro', 52, 66), ('placa_deserto', -190, 40), ('pedras_baixas', 140, 90),
                      ('agave', -150, 110), ('palmeira', 200, 20), ('palmeira_fina_v', -230, -40)]:
        m.thing_c(n, CAMP[0] + dx, CAMP[1] + dy, pe=8 if n != 'tenda' and n != 'tenda_v' else 18)
    # A vila, no alto (sobe-se pela escada da trilha): as ruínas antigas no
    # meio (o arco virou a entrada da praça) e casas de gente em volta.
    ruinas = [('arco_portal', -40, 10), ('casa_cupula', -230, -40), ('torre_areia', 210, -90), ('quiosque', 150, 120),
              ('casa_baixa', -260, 150), ('muro_areia', 40, -150), ('arco_pequeno', -110, 170),
              ('santuario', 290, 70), ('poco_areia', -40, 220), ('jarro', 80, 200), ('jarro', -170, 60)]
    placed = []
    for n, dx, dy in ruinas:
        x, y = RUINS[0] + dx, RUINS[1] + dy
        h = RP[n][4]
        m.thing_c(n, x, y, pe=min(26, h // 3))
        placed.append((x, y, RP[n][3], h))
    vila_ok = t.blob(RUINS[0] + 20, RUINS[1] - 20, 470, 330, 0.2, 81) & (t.height == 2)
    vila_ok &= ~ndimage.binary_dilation(t.face | t.blocked | t.water, iterations=12)
    vila_ok &= ~ndimage.binary_dilation(path, iterations=4)
    def cabe(x, y, w, h, folga=16):
        x0, x1, y0 = x - w // 2 - 4, x + w // 2 + 4, y - h // 2
        if x0 < 0 or x1 >= W or y + 6 >= H or y0 < 0:
            return False
        if not vila_ok[y0:y + 6, x0:x1].all():
            return False
        return all(abs(x - px) > (w + pw) / 2 + folga or not (y - h - folga < py and py - ph - folga < y)
                   for px, py, pw, ph in placed)
    def pôr(nomes, quantos, seed, folga=16, pe=None):
        rv = random.Random(seed)
        ys, xs = np.nonzero(vila_ok)
        feitos = []
        for _ in range(4000):
            if len(feitos) >= quantos:
                break
            k = rv.randrange(len(xs))
            x, y = int(xs[k]), int(ys[k])
            n = rv.choice(nomes)
            w, h = RP[n][3], RP[n][4]
            if cabe(x, y, w, h, folga):
                m.thing_c(n, x, y, pe=pe if pe is not None else min(26, h // 3))
                placed.append((x, y, w, h))
                feitos.append((n, x, y))
        return feitos
    casas = pôr(['casa_cupula', 'casa_baixa', 'casa_baixa', 'casa_cupula', 'torre_areia', 'muro_areia'], 14, 83)
    feira = pôr(['tenda', 'tenda_v', 'quiosque'], 4, 84)
    pôr(['palmeira', 'palmeira_v', 'palmeira_fina', 'palmeira_fina_v'], 9, 85, folga=10, pe=6)
    pôr(['jarro', 'poco_areia', 'agave', 'agave_v', 'placa_deserto'], 10, 86, folga=8, pe=6)
    # Moradores (cada um perto de uma casa ou barraca) e o mercador na feira.
    papéis = ['aguadeiro', 'tecela', 'anciao_do_deserto', 'guarda_caravana', 'oleira',
              'morador_deserto1', 'morador_deserto2', 'morador_deserto3']
    lugares = feira + casas
    m.points.append(('npc_mercador_deserto', lugares[0][1], lugares[0][2] + 24))
    for papel, (_, x, y) in zip(papéis, lugares[1:]):
        m.points.append((f'npc_{papel}', x, y + 24))
    # Vale dos ossos
    for n, dx, dy in [('cranio', -60, -20), ('fossil', 80, 30), ('ossada', -120, 60), ('cranio_v', 160, -60),
                      ('fossil_v', -200, -50), ('ossada', 40, 110), ('acacia_pequena', -10, -110),
                      ('acacia_pequena_v', 220, 90), ('cranio', -250, 110)]:
        m.thing_c(n, BONES[0] + dx, BONES[1] + dy, pe=6)
    # Pelo resto do deserto: cactos, pedras, agaves, palmas e capim de duna
    occ = occupied(m, t)
    soltos = walk & ~path & ~t.face & ~t.water & ~ndimage.binary_dilation(path, iterations=10)
    soltos &= ~ndimage.binary_dilation(t.blocked, iterations=4)
    scatter(m, t, soltos, ['cacto0', 'cacto1', 'cacto2', 'cacto3', 'cacto4', 'cacto_bola0', 'cacto_bola1',
                           'palma0', 'palma1', 'pedra_arenito', 'pedra_arenito2', 'pedra_arenito3',
                           'pedra_arenito2_v', 'pedra_arenito3_v', 'pedras_baixas', 'pedras_baixas_v',
                           'agave', 'agave2_v', 'rochas_arenito', 'acacia_pequena', 'ossada'], 70, 61, pe=7, keep=occ)
    scatter(m, t, soltos, ['capim_duna0', 'capim_duna1', 'capim_duna2', 'capim_seco'], 40, 62, pe=None, keep=occ)
    # beira das trilhas: capim seco e pedrinhas
    beira = ndimage.binary_dilation(path, iterations=8) & ~ndimage.binary_dilation(path, iterations=2)
    beira &= walk & ~t.face & ~t.water
    scatter(m, t, beira, ['capim_duna0', 'capim_duna2', 'capim_seco', 'pedrinhas0', 'pedrinhas2'], 46, 63, pe=None, keep=occ)
    # Bordas do mapa e o que não passa
    m.block(0, 0, W, 8); m.block(0, H - 8, W, H); m.block(0, 0, 8, H); m.block(W - 8, 0, W, H)
    # Só o paredão (a face do barranco) trava; a beirada de cima e dos lados é
    # uma linha no chão, e quem vê uma linha espera passar por cima.
    t.edge[:] = False
    terrain_solid(t, m)
    m.agua = water_tiles(m, t)
    m.solid &= ~m.agua
    # Volta para a floresta (borda esquerda)
    m.free(0, ENTRY[1] - 40, 16, ENTRY[1] + 40)
    m.doors.append(('floresta', 'de_deserto', 0, ENTRY[1] - 40, 8, 80))
    m.points.append(('de_floresta', 60, ENTRY[1]))
    m.points.append(('entrada', 60, ENTRY[1]))
    m.highs = getattr(t, 'highs', [])
    m.write()
    return m, t


# --- pântano -----------------------------------------------------------------------
BOG = {0: ((78, 104, 70), (66, 90, 62), (92, 118, 78)),        # brejo baixo
       1: ((92, 120, 76), (80, 106, 68), (108, 136, 86)),      # morrinhos
       2: ((104, 132, 82), (90, 118, 74), (120, 148, 92))}     # barranco alto
MUD = ((104, 84, 60), (86, 68, 50), (124, 102, 74))
PLANK = ((128, 92, 62), (104, 72, 50), (152, 112, 76))
SWAMP_WATER = ((84, 92, 64), (78, 112, 96), (62, 98, 88), (44, 78, 74), (150, 182, 160))
SHALLOW = (96, 120, 92)


def passarela(t, mask):
    """Passarela de tábuas onde a trilha passa pela água funda: tábuas
    atravessadas (conforme o rumo de cada pedaço), beirada escura e as
    estacas aparecendo embaixo."""
    lab, k = ndimage.label(mask)
    for i in range(1, k + 1):
        sel = lab == i
        ys, xs = np.nonzero(sel)
        horiz = (xs.max() - xs.min()) > (ys.max() - ys.min())
        coord = xs if horiz else ys
        base, dark, light = PLANK
        cols = np.where((coord % 6 == 0)[:, None], np.array(dark), np.where((coord % 6 == 1)[:, None], np.array(light), np.array(base)))
        # veio da madeira
        alt = ((xs // 6 + ys // 6) % 2 == 0) & (coord % 6 > 1)
        cols[alt] = (np.array(base) * 0.94).astype(int)
        t.img[ys, xs, :3] = cols.astype(np.uint8)
        edge = sel & ~ndimage.binary_erosion(sel, iterations=2)
        t.img[edge, :3] = (70, 48, 34)
        # sombra e estacas embaixo
        below = np.zeros_like(sel)
        below[2:, :] = sel[:-2, :]
        below &= ~sel & t.water
        t.img[below, :3] = (np.array(t.img[below, :3], float) * 0.6).astype(np.uint8)
        for x in range(xs.min() + 3, xs.max(), 14 if horiz else 9999):
            col = np.nonzero(sel[:, x])[0]
            if len(col):
                y = col.max() + 1
                t.img[y:y + 4, x:x + 2, :3] = (62, 42, 30)
        t.bridge |= sel


def pantano():
    m = new_map('pantano', 170, 130)
    W, H = m.W, m.H
    t = Terrain(W, H, 7373)
    ENTRY = (1360, 0)           # vem da floresta (por cima)
    MARGEM = (1320, 300)        # primeira clareira, ainda meio seca
    VILA = (1900, 900)          # vila de palafitas no meio do brejo
    MORTA = (600, 1250)         # mata morta (sudoeste)
    ILHA = (1100, 1500)         # ilha do meio (cabana quebrada)
    LAGOA = (2300, 1600)        # lagoa grande (sudeste)
    TRILHA_O = (420, 520)       # clareira dos juncos (oeste)
    routes = [
        [ENTRY, (1350, 120), MARGEM, (1500, 520), (1700, 700), VILA],
        [MARGEM, (1000, 360), (760, 420), TRILHA_O],
        [TRILHA_O, (440, 800), (520, 1040), MORTA],
        [MORTA, (800, 1380), ILHA],
        [ILHA, (1400, 1300), (1640, 1120), VILA],
        [VILA, (2200, 1100), (2360, 1340), LAGOA],
        [ILHA, (1500, 1700), (1900, 1800), LAGOA],
        [VILA, (2300, 700), (2500, 420)],
        [(1000, 360), (1040, 560), (1000, 760), (1000, 900)],      # até o poço grande do meio
        [(1000, 900), (1060, 1120), (1100, 1300), ILHA],
    ]
    curves = [t.curve(r) for r in routes]
    path = np.zeros((H, W), bool)
    for c in curves:
        path |= t.route(c, 30, wobble=6)
    open_ = np.zeros((H, W), bool)
    for (x, y), rx, ry in [(MARGEM, 260, 180), (VILA, 360, 280), (MORTA, 330, 260), (ILHA, 240, 180),
                           (LAGOA, 380, 300), (TRILHA_O, 260, 200), ((2500, 420), 220, 180), ((1000, 900), 260, 220),
                           ((1500, 1900), 280, 140), ((2100, 400), 160, 130)]:
        open_ |= t.blob(x, y, rx, ry, 0.35, int(x * 3 + y))
    walk = path | open_
    # Alturas: quase tudo baixo (brejo); morrinhos secos e um barranco.
    n = noise(W, H, 260, 73, 3)
    t.height[:] = 0
    t.height[smooth_mask(n > 0.55, 10)] = 1
    t.height[smooth_mask(n > 0.8, 10)] = 2
    for (x, y), rx, ry in [(MARGEM, 200, 140), (ILHA, 170, 120), (VILA, 200, 150)]:
        t.height[t.blob(x, y, rx, ry, 0.2, int(y))] = 1
    for lvl in (1, 2):
        lab, k = ndimage.label(t.height == lvl)
        sizes = ndimage.sum(np.ones_like(lab), lab, range(1, k + 1))
        for i, sz in enumerate(sizes, 1):
            if sz < 9000:
                t.height[lab == i] = lvl - 1
    mata_zone = smooth_mask(~ndimage.binary_dilation(walk, iterations=40), 12)
    t.blocked |= mata_zone
    areia(t, BOG, 7373)          # (o mesmo pintor: manchas e grãozinhos)
    # sem ondinhas de duna no brejo: repinta as manchas por cima
    gn = noise(W, H, 60, 74, 2)
    for lvl, (base, dark, light) in BOG.items():
        sel = t.height == lvl
        col = np.where((gn < 0.33)[..., None], np.array(dark), np.where((gn > 0.7)[..., None], np.array(light), np.array(base)))
        t.img[sel, :3] = col[sel].astype(np.uint8)
    # barro (manchas marrons) e tufinhos
    lama = smooth_mask(noise(W, H, 90, 75, 2) > 0.66, 4) & (t.height == 0)
    mn = noise(W, H, 12, 76, 1)
    mcol = np.where((mn < 0.35)[..., None], np.array(MUD[1]), np.where((mn > 0.72)[..., None], np.array(MUD[2]), np.array(MUD[0])))
    t.img[lama, :3] = mcol[lama].astype(np.uint8)
    bl = lama & ~ndimage.binary_erosion(lama, iterations=2) & dith(H, W)
    t.img[bl, :3] = BOG[0][0]
    # Água funda (de nadar): o riacho lento e os poços
    rio = t.route(t.curve([(-20, 300), (300, 340), (700, 640), (900, 980), (1300, 1080), (1700, 1340),
                           (2000, 1500), (2300, 1560), (W + 20, 1500)], 10), 90, wobble=16)
    funda = rio.copy()
    for (x, y), rx, ry in [(LAGOA, 260, 170), ((1000, 900), 150, 110), ((2100, 650), 130, 90), ((700, 1650), 160, 100),
                           ((1620, 1560), 120, 70), ((260, 1000), 110, 150)]:
        funda |= t.blob(x, y, rx, ry, 0.35, int(x + 7 * y))
    funda &= ~t.blob(LAGOA[0] + 60, LAGOA[1], 60, 40, 0.3, 5)        # ilhota na lagoa
    funda = snap(funda & ~mata_zone)
    # rasa: em volta da funda (anda, com juncos); a passarela vai por cima
    rasa = ndimage.binary_dilation(funda, iterations=16) & ~funda & ~mata_zone
    rasa = smooth_mask(rasa, 3) & ~funda
    t.height[funda | rasa] = 0
    t.img[rasa, :3] = SHALLOW
    rn = noise(W, H, 18, 77, 1)
    t.img[rasa & (rn > 0.62) & dith(H, W), :3] = (108, 132, 100)
    t.img[rasa & (rn < 0.3), :3] = (86, 108, 84)
    lagoa(t, funda, 22, SWAMP_WATER, 78, lily=2.5, sparkle=160)
    # trilhas de terra batida (e passarela onde cruzam a água funda)
    seco = path & ~funda
    t.paint_path(seco & ~rasa, *MUD)
    t.img[seco & rasa, :3] = (110, 98, 74)
    deck = ndimage.binary_dilation(path & funda, iterations=2) & (funda | rasa)
    passarela(t, deck)
    t.stairs = path.copy()
    escadas_extras(m, t)
    t.cliffs((96, 76, 56), (128, 156, 100))
    # Mata do brejo fechando tudo: árvores escuras, mangues, árvores mortas
    keep = ndimage.binary_dilation(walk | funda | rasa, iterations=6)
    allowed = ~keep & ~t.face
    mata = [('arbusto_escuro', 4), ('arbusto_escuro_v', 4), ('mangue', 6), ('mangue_v', 6), ('mangue_baixo', 4),
            ('mangue_baixo_v', 4), ('cipreste', 3), ('arvore_seca', 2), ('arvore_seca_v', 2), ('arvore_morta_b', 2),
            ('moita_brejo', 3), ('arvore', 2), ('arvore_v', 2)]
    wall_of(t, allowed, keep, mata, 81, r=17)
    wall_of(t, mata_zone & ~keep, ~mata_zone, mata, 82, r=15)
    livre = walk & ~t.face & ~funda & ~deck
    t.details(livre & ~path & ~lama, density=0.8)
    m.ground = Image.fromarray(t.img)
    # --- objetos ----------------------------------------------------------------
    occ = occupied(m, t)
    occ |= deck | funda
    # Vila de palafitas
    for n, dx, dy in [('palafita', -140, -60), ('palafita2', 120, -90), ('cabana', -40, -150), ('barraco', 170, 60),
                      ('deque', -10, 80), ('telheiro', -200, 70), ('poco_velho', 60, -20), ('cerca_podre', -110, 140),
                      ('barraco_peq', 240, -30), ('palafita_v', 20, 170)]:
        x, y = VILA[0] + dx, VILA[1] + dy
        m.thing_c(n, x, y, pe=min(22, RP[n][4] // 3))
        occ[y - 24:y + 6, x - RP[n][3] // 2:x + RP[n][3] // 2] = True
    # Moradores da vila de palafitas
    for papel, dx, dy in [('ribeirinho', -100, 10), ('erveira', -40, -100), ('pescador_brejo', 0, 120),
                          ('barqueira', 160, 110), ('morador_brejo1', 90, -40), ('morador_brejo2', -200, 120)]:
        m.points.append((f'npc_{papel}', VILA[0] + dx, VILA[1] + dy))
    # Ilha do meio: cabana quebrada e árvores mortas
    for n, dx, dy in [('cabana_quebrada', 0, -20), ('arvore_morta_b', -90, 30), ('galho_morto', 80, 40),
                      ('toco_brejo0', -40, 70), ('cerca_podre', 60, -70)]:
        m.thing_c(n, ILHA[0] + dx, ILHA[1] + dy, pe=10)
    # Mata morta
    morta_area = t.blob(MORTA[0], MORTA[1], 300, 230, 0.3, 91) & livre & ~path & ~rasa
    scatter(m, t, morta_area, ['arvore_morta_b', 'arvore_morta_b_v', 'galho_morto', 'galho_morto_v', 'arvore_seca',
                               'arvore_seca_v', 'toco_brejo0', 'toco_brejo1', 'tronco_musgo', 'toco_grande'], 44, 92, pe=8, keep=occ)
    m.thing_c('casa_caida', MORTA[0] + 40, MORTA[1] - 60, pe=14)
    m.thing_c('galpao', 2460, 400, pe=12)
    # Juncos e taboas na água rasa e na beira
    beira = (rasa | (ndimage.binary_dilation(rasa, iterations=6) & livre)) & ~path & ~deck
    scatter(m, t, beira, ['taboa0', 'taboa1', 'taboa2', 'taboa3', 'junco0', 'junco1', 'junco2'], 20, 93, pe=None, keep=occ)
    # Pelo resto: moitas, árvores soltas, cogumelos, samambaias, tocos
    soltos = livre & ~path & ~rasa & ~ndimage.binary_dilation(path, iterations=8)
    soltos &= ~ndimage.binary_dilation(t.blocked, iterations=4)
    scatter(m, t, soltos, ['mangue_baixo', 'mangue_baixo_v', 'arbusto_escuro', 'moita_brejo', 'moita_brejo_v',
                           'moita_brejo2', 'toco_brejo0', 'toco_brejo1', 'pedra_musgo', 'pedra_musgo_v', 'tronco_musgo',
                           'arvore_morta_b', 'mangue'], 64, 94, pe=7, keep=occ)
    scatter(m, t, soltos, ['samambaia0', 'samambaia1', 'samambaia2', 'cogumelo_marrom', 'cogumelo_roxo', 'junco1',
                           'capim0', 'capim3', 'flor_lavanda0', 'flor_azul1'], 30, 95, pe=None, keep=occ)
    m.block(0, 0, W, 8); m.block(0, H - 8, W, H); m.block(0, 0, 8, H); m.block(W - 8, 0, W, H)
    # Só o paredão (a face do barranco) trava; a beirada de cima e dos lados é
    # uma linha no chão, e quem vê uma linha espera passar por cima.
    t.edge[:] = False
    terrain_solid(t, m)
    t.water &= ~t.bridge
    rasa_t = water_tiles(m, t, 0.5)
    m.agua = rasa_t & ~m.solid | (rasa_t & water_tiles(m, t, 0.5))
    m.solid &= ~m.agua
    # a passarela anda por cima: nunca é água nem parede
    rows, cols = m.rows, m.cols
    dk = t.bridge[:rows * T, :cols * T].reshape(rows, T, cols, T).mean(axis=(1, 3)) > 0.3
    m.agua &= ~dk
    m.solid &= ~dk
    m.free(ENTRY[0] - 40, 0, ENTRY[0] + 40, 16)
    m.doors.append(('floresta', 'de_pantano', ENTRY[0] - 40, 0, 80, 8))
    m.points.append(('de_floresta', ENTRY[0], 60))
    m.points.append(('entrada', ENTRY[0], 60))
    m.highs = getattr(t, 'highs', [])
    m.write()
    return m, t


# --- praia (arquipélago) ----------------------------------------------------------
BEACH = {0: ((238, 216, 166), (224, 198, 148), (248, 230, 184)),     # areia da praia
         1: ((116, 172, 84), (98, 152, 74), (136, 190, 98))}         # mato no alto das ilhas
WET = (206, 182, 136)
SEA = dict(foam=(236, 246, 240), raso=(104, 206, 206), meio=(64, 168, 196), fundo=(44, 124, 178),
           abismo=(36, 100, 160), brilho=(200, 240, 246))
ROCHA_PRAIA = (150, 128, 104)


def mar(t, water):
    """O mar: espuma na beira, raso verde-água, meio e fundo azul. O fundo
    é um desenho que se repete a cada 64 px (encaixado nos blocos), para o
    jogo não guardar milhares de blocos de água iguais."""
    H, W = t.H, t.W
    dist = ndimage.distance_transform_edt(water)
    d = dith(H, W)
    yy, xx = np.mgrid[0:H, 0:W]
    col = np.zeros((H, W, 3), np.uint8)
    col[:] = SEA['abismo']
    # o fundo repetido: manchas mais claras e risquinhos de onda
    px, py = xx % 64, yy % 64
    patch = ((px - 20) ** 2 / 300 + (py - 40) ** 2 / 90) < 1
    col[patch] = SEA['fundo']
    col[patch & ~(((px - 20) ** 2 / 200 + (py - 40) ** 2 / 50) < 1) & d] = SEA['abismo']
    onda = ((py == 12) & (px >= 40) & (px < 50)) | ((py == 13) & (px >= 38) & (px < 40)) | \
           ((py == 44) & (px >= 6) & (px < 14)) | ((py == 45) & (px >= 4) & (px < 6))
    col[onda] = SEA['meio']
    brilho = ((py == 11) & (px >= 42) & (px < 47)) | ((py == 28) & (px >= 30) & (px < 32))
    col[brilho] = SEA['brilho']
    # perto da terra: raso e meio (com transição pontilhada), espuma
    for lim, c, dd in ((70, SEA['fundo'], 6), (40, SEA['meio'], 5), (18, SEA['raso'], 4)):
        sel = dist <= lim
        col[sel] = c
        borda = sel & (dist > lim - dd) & d
        col[borda] = col[borda] // 2 + np.array(c, np.uint8) // 2
    perto = dist <= 40
    rr = random.Random(77)
    # brilhinhos e ondinhas no raso
    ys, xs = np.nonzero(perto & (dist > 6))
    for i in rr.sample(range(len(xs)), len(xs) // 260):
        y, x = ys[i], xs[i]
        for j in range(rr.randrange(2, 6)):
            if x + j < W and perto[y, x + j]:
                col[y, x + j] = SEA['brilho'] if j % 3 else SEA['foam']
    # espuma: a linha da beira e uma segunda onda mais fraca
    col[(dist > 0) & (dist <= 2)] = SEA['foam']
    onda2 = (dist > 5) & (dist <= 6.5) & ((xx // 3 + yy // 2) % 4 != 0)
    col[onda2] = mix(SEA['raso'], SEA['foam'], 0.55)
    t.img[water, :3] = col[water]
    t.water |= water


def detalhes_praia(t, where, wet, seed, density=1.0):
    """Conchas, estrelas-do-mar, pedrinhas e algas pintadas na areia."""
    im = Image.fromarray(t.img)
    dr = ImageDraw.Draw(im)
    rr = random.Random(seed)
    ys, xs = np.nonzero(where)
    n = int(len(xs) / 1100 * density)
    for _ in range(n):
        i = rr.randrange(len(xs))
        x, y = int(xs[i]), int(ys[i])
        if x < 6 or y < 6 or x > t.W - 8 or y > t.H - 6:
            continue
        k = rr.random()
        molhado = wet[y, x]
        if k < 0.3:      # concha (leque)
            c = rr.choice([(248, 236, 222), (240, 196, 200), (236, 214, 170)])
            dr.polygon([(x, y + 3), (x + 2, y), (x + 4, y + 3)], fill=c)
            dr.point([(x + 1, y + 2), (x + 3, y + 2)], fill=shade(c, 0.78))
            dr.point([(x + 2, y + 3)], fill=shade(c, 0.7))
        elif k < 0.42:   # estrela-do-mar
            c = rr.choice([(232, 120, 72), (226, 92, 84), (240, 170, 80)])
            dr.point([(x + 2, y), (x, y + 2), (x + 1, y + 2), (x + 2, y + 1), (x + 2, y + 2), (x + 3, y + 2),
                      (x + 4, y + 2), (x + 1, y + 4), (x + 3, y + 4)], fill=c)
            dr.point([(x + 2, y + 2)], fill=shade(c, 0.75))
        elif k < 0.6:    # caramujo
            dr.ellipse([x, y, x + 3, y + 2], fill=(214, 176, 140), outline=(156, 118, 90))
        elif k < 0.8 and molhado:     # alga trazida pela onda
            for j in range(rr.randrange(4, 9)):
                dr.point([(x + j, y + int(math.sin(j * 1.3) * 1.2))], fill=(70, 120, 80))
        else:            # pedrinhas
            for _ in range(rr.randrange(1, 4)):
                dx, dy = rr.randrange(-3, 4), rr.randrange(-2, 3)
                dr.rectangle([x + dx, y + dy, x + dx + 1, y + dy], fill=(176, 162, 140))
                dr.point([(x + dx, y + dy + 1)], fill=(140, 126, 108))
    t.img = np.array(im)


def pier(t, x0, y0, x1, y1):
    """Píer de tábuas saindo da praia para o mar (o gato anda por cima)."""
    m = np.zeros((t.H, t.W), bool)
    m[y0:y1, x0:x1] = True
    passarela(t, m & (t.water | ndimage.binary_dilation(t.water, iterations=10)))
    for x in range(x0 + 2, x1 - 2, 18):          # estacas
        t.img[y1:y1 + 6, x:x + 3, :3] = (78, 56, 40)
    return m


def praia():
    m = new_map('praia', 220, 150)
    W, H = m.W, m.H
    t = Terrain(W, H, 8181)
    ENTRY = (W, 1220)          # vem da floresta (pela direita)
    VILA = (3130, 980)         # vila dos pescadores, na beira do continente
    yy, xx = np.mgrid[0:H, 0:W]
    costa = 2900 + (noise(W, H, 420, 81, 2) - 0.5) * 320
    land = xx > costa
    land &= ~t.blob(2930, 1700, 260, 200, 0.3, 82)      # uma enseada
    # As ilhas: (x, y, rx, ry). As grandes têm um alto de mato no meio.
    ILHAS = [(2560, 1150, 170, 120), (2380, 640, 210, 140), (2250, 1640, 240, 160), (1960, 1100, 270, 200),
             (1900, 400, 190, 120), (1690, 1950, 210, 130), (1560, 700, 240, 170), (1440, 1380, 180, 120),
             (1140, 1000, 290, 210), (1220, 300, 170, 110), (1080, 1800, 250, 160), (790, 580, 210, 150),
             (700, 1360, 240, 170), (420, 960, 210, 140), (340, 300, 180, 120), (390, 1930, 260, 170),
             (140, 1480, 110, 90), (2620, 2150, 150, 100), (2700, 300, 130, 90), (1960, 2250, 140, 70)]
    ilhas = []
    for i, (x, y, rx, ry) in enumerate(ILHAS):
        b = t.blob(x, y, rx, ry, 0.32, 100 + i)
        ilhas.append(b)
        land |= b
    # ilhotas de pedra e areia
    rr = random.Random(83)
    for i in range(26):
        x, y = rr.randrange(120, 2800), rr.randrange(120, H - 120)
        if not ndimage.binary_dilation(land, iterations=1)[y, x]:
            land |= t.blob(x, y, rr.randrange(34, 70), rr.randrange(24, 46), 0.35, 200 + i)
    # bancos de areia ligando algumas ilhas (dá para ir a pé)
    for a, b in [(0, 3), (6, 4), (8, 7), (12, 13), (10, 5)]:
        (ax, ay), (bx, by) = ILHAS[a][:2], ILHAS[b][:2]
        land |= t.route(t.curve([(ax, ay), ((ax + bx) // 2 + 40, (ay + by) // 2 - 30), (bx, by)]), 40, wobble=10)
    land[:, :24] = False
    land[:24, :] = False
    land[-24:, :] = False
    water = snap(~land)
    land = ~water
    # Alturas: areia baixa; o miolo das ilhas grandes e o fundo do continente
    # sobem (mato, com barranco de pedra).
    t.height[:] = 0
    alto = np.zeros((H, W), bool)
    for (x, y, rx, ry), b in zip(ILHAS, ilhas):
        if rx >= 200:
            alto |= ndimage.binary_erosion(b, iterations=56) & t.blob(x, y, rx * 0.8, ry * 0.75, 0.3, x + y)
    alto |= xx > costa + 300 + (noise(W, H, 200, 84, 2) - 0.5) * 120
    alto = smooth_mask(alto & land, 8)
    t.height[alto] = 1
    # Trilhas: da entrada à vila e à praia; nas ilhas, do mar ao alto
    routes = [[ENTRY, (W - 140, 1210), (3300, 1150), VILA, (2990, 1020)],
              [VILA, (3160, 1260), (3080, 1480), (2990, 1520)],
              [VILA, (3120, 760), (3020, 560), (2960, 420)]]
    for (x, y, rx, ry) in ILHAS:
        if rx >= 200:
            routes.append([(x, y), (x + rx + 30, y + 10)])
            routes.append([(x, y), (x - rx // 2, y - ry - 30)])
    path = np.zeros((H, W), bool)
    for r in routes:
        path |= t.route(t.curve(r), 30, wobble=5)
    path &= land
    # Areia, mato no alto e a areia molhada na beira
    areia(t, BEACH, 8181)
    gn = noise(W, H, 50, 85, 2)
    base, dark, light = BEACH[1]
    gcol = np.where((gn < 0.33)[..., None], np.array(dark), np.where((gn > 0.7)[..., None], np.array(light), np.array(base)))
    t.img[alto, :3] = gcol[alto].astype(np.uint8)
    dl = ndimage.distance_transform_edt(land)
    wet = land & (dl <= 14)
    t.img[wet & (dl <= 10), :3] = WET
    t.img[wet & (dl > 10) & dith(H, W), :3] = WET
    t.img[land & (dl <= 2), :3] = shade(WET, 0.88)
    t.paint_path(path & alto, (196, 170, 120), (178, 152, 106), (214, 188, 136))
    t.stairs = path.copy()
    escadas_extras(m, t)
    mar(t, water)
    t.cliffs(ROCHA_PRAIA, (176, 214, 120), outline=(96, 78, 64), stone_col=ROCHA_PRAIA, natural=True)
    # Píeres da vila
    def costa_em(y):
        return 2760 + int(np.nonzero(land[y, 2760:])[0][0])
    piers = []
    for py in (740, 930):
        cx = costa_em(py + 12)
        piers.append((cx - 180, py))
        pier(t, cx - 180, py, cx + 40, py + 26)
    # Mata no alto: palmeiras, árvores e moitas (com caminho livre)
    keep = ndimage.binary_dilation(path, iterations=22) | ~ndimage.binary_erosion(alto, iterations=14)
    keep |= ndimage.binary_dilation(t.face, iterations=6)
    keep |= t.blob(VILA[0], VILA[1], 300, 260, 0.2, 86)
    mata = [('palmeira', 6), ('palmeira_v', 6), ('palmeira_fina', 4), ('palmeira_fina_v', 4), ('arvore', 3),
            ('arvore_v', 3), ('arbusto', 3), ('arbusto_v', 3), ('arbusto_escuro', 2), ('arbusto_flor', 2),
            ('mangue_baixo', 2), ('agave', 1)]
    interior = alto & ~keep
    wall_of(t, interior, keep, mata, 87, r=26)
    livre = land & ~t.face & ~t.blocked
    detalhes_praia(t, livre & ~alto & ~path, wet, 88, density=1.4)
    t.details(livre & alto & ~path, density=1.0)
    m.ground = Image.fromarray(t.img)
    # --- objetos ----------------------------------------------------------------
    occ = occupied(m, t) | t.water | t.bridge
    # Vila dos pescadores
    vila = [('cabana', -60, -120), ('barraco', 100, -150), ('galpao', -40, 120), ('telheiro', 110, 40),
            ('barraco_peq', 200, 190), ('cabana', 220, -40), ('palafita', -170, -60), ('palafita2', -190, 200),
            ('poco', 40, -20), ('cerca_podre', -90, 210), ('placa', 280, 230), ('jarro', 150, 70),
            ('jarro', -10, 140), ('tronco', 60, 260), ('deque', -110, 40)]
    for n, dx, dy in vila:
        x, y = VILA[0] + dx, VILA[1] + dy
        m.thing_c(n, x, y, pe=min(22, RP[n][4] // 3))
        occ[y - 24:y + 8, x - RP[n][3] // 2 - 4:x + RP[n][3] // 2 + 4] = True
    for k, (x, y) in enumerate(piers):
        m.thing_c('palafita_v' if k else 'palafita2', x + 24, y - 2, pe=14)
    # O que tem em cada ilha
    def em(i, dx, dy):
        return ILHAS[i][0] + dx, ILHAS[i][1] + dy
    especiais = [
        (8, [('santuario', 0, -10), ('arco_pequeno', -110, 40), ('muro_areia', 120, 20), ('arco_portal', 10, 120),
             ('jarro', 70, 60)]),                                     # ilha das ruínas
        (15, [('casa_caida', 0, 0), ('tronco', -80, 30), ('tronco_30', 90, -20), ('galho_morto', 40, 60)]),  # naufrágio
        (12, [('ossada', 0, 0), ('cranio', -60, 30), ('fossil', 80, -20)]),       # ossos de baleia
        (6, [('torre_areia', 0, -20), ('placa_deserto', 60, 30)]),               # torre de vigia
        (3, [('tenda', 0, 20), ('poco_areia', 110, 40), ('jarro', -70, 50)]),   # acampamento
        (14, [('cabana_quebrada', 0, 0), ('cerca_podre', 70, 40)]),
    ]
    for i, coisas in especiais:
        for n, dx, dy in coisas:
            x, y = em(i, dx, dy)
            m.thing_c(n, x, y, pe=min(20, RP[n][4] // 3))
            occ[y - 24:y + 8, x - RP[n][3] // 2 - 4:x + RP[n][3] // 2 + 4] = True
    # Palmeiras na areia, perto do mar; pedras, troncos e capim pela praia
    areia_livre = livre & ~alto & ~path & ~wet & ~ndimage.binary_dilation(t.face, iterations=4)
    perto_mar = areia_livre & (dl <= 70)
    scatter(m, t, perto_mar, ['palmeira', 'palmeira_v', 'palmeira_fina', 'palmeira_fina_v', 'palmeira'], 80, 89,
            pe=6, keep=occ)
    scatter(m, t, areia_livre, ['pedra', 'pedra_v', 'pedra2', 'pedra_pequena', 'pedregulho_pequeno', 'tronco_30',
                                'tronco_125', 'capim_duna0', 'capim_duna1', 'capim_duna2', 'agave', 'agave_v',
                                'pedra_arenito2', 'pedras_baixas'], 72, 90, pe=7, keep=occ)
    scatter(m, t, areia_livre, ['capim_duna0', 'capim_duna2', 'capim0', 'capim3'], 44, 91, pe=None, keep=occ)
    m.block(0, 0, W, 8); m.block(0, H - 8, W, H); m.block(0, 0, 8, H); m.block(W - 8, 0, W, H)
    # Só o paredão (a face do barranco) trava; a beirada de cima e dos lados é
    # uma linha no chão, e quem vê uma linha espera passar por cima.
    t.edge[:] = False
    terrain_solid(t, m)
    m.agua = water_tiles(m, t, 0.5)
    rows, cols = m.rows, m.cols
    dk = t.bridge[:rows * T, :cols * T].reshape(rows, T, cols, T).mean(axis=(1, 3)) > 0.3
    m.agua &= ~dk
    m.solid &= ~m.agua
    m.solid &= ~dk
    # Moradores da vila
    papéis = [('pescadora', 40, 30), ('rendeira', -60, -80), ('salva_vidas', -150, 100), ('menina_das_conchas', 30, 200),
              ('velho_do_mar', 160, -100), ('peixeira', 120, 90), ('morador_praia1', 220, 20), ('morador_praia2', -20, -200)]
    for papel, dx, dy in papéis:
        m.points.append((f'npc_{papel}', VILA[0] + dx, VILA[1] + dy))
    m.free(W - 16, ENTRY[1] - 40, W, ENTRY[1] + 40)
    m.doors.append(('floresta', 'de_praia', W - 8, ENTRY[1] - 40, 8, 80))
    m.points.append(('de_floresta', W - 60, ENTRY[1]))
    m.points.append(('entrada', W - 60, ENTRY[1]))
    m.highs = getattr(t, 'highs', [])
    m.write()
    return m, t


# --- tudo andável ----------------------------------------------------------------
# Um pedaço de chão separado do resto por um barranco sem escada fica
# ilhado (o gato vê o caminho e não chega). Depois de gerar, procuramos esses
# pedaços e abrimos uma escada no barranco mais curto até a parte alcançada;
# aí geramos o mapa de novo com elas.
EXTRAS = {}


def escadas_extras(m, t):
    extra = EXTRAS.get(m.name)
    if extra is not None:
        t.stairs |= extra
        t.path |= extra


def ilhados(m, t, minimo=10):
    """Pedaços de chão livre (em blocos) que a entrada não alcança, e por
    onde abrir escada até a parte alcançada. Devolve (máscara em pixels das
    escadas novas, blocos ilhados que sobraram)."""
    rows, cols = m.rows, m.cols
    livre = ~m.solid
    ex, ey = next((x, y) for n, x, y in m.points if n == 'entrada')
    def alcance(livre, start):
        lab, _ = ndimage.label(livre)
        c = lab[min(rows - 1, start[1] // T), min(cols - 1, start[0] // T)]
        if c == 0:
            # a entrada encosta na borda: o bloco livre mais perto
            ys, xs = np.nonzero(livre)
            k = np.argmin((ys - start[1] // T) ** 2 + (xs - start[0] // T) ** 2)
            c = lab[ys[k], xs[k]]
        return lab == c
    def frac(a):
        return a[:rows * T, :cols * T].reshape(rows, T, cols, T).mean(axis=(1, 3))
    # dá para abrir escada: bloco travado só por barranco/beirada (sem árvore,
    # pedra, água, nem a borda do mapa)
    abre = m.solid & (frac(t.blocked) < 0.15) & (frac(t.water) < 0.1) & ~m.agua
    abre[:2, :] = abre[-2:, :] = False
    abre[:, :2] = abre[:, -2:] = False
    chegou = alcance(livre, (ex, ey))
    lab, k = ndimage.label(livre & ~chegou)
    tam = ndimage.sum(np.ones_like(lab), lab, range(1, k + 1))
    novas = np.zeros((rows, cols), bool)
    for i in np.argsort(-tam):
        if tam[i] < minimo:
            break
        comp = lab == i + 1
        if chegou[comp].any():
            continue
        # busca em largura a partir do pedaço, só por blocos que dá para abrir
        prev = {}
        fila = [tuple(p) for p in np.argwhere(comp)]
        dist = {p: 0 for p in fila}
        achou = None
        j = 0
        while j < len(fila) and achou is None:
            r, c = fila[j]
            j += 1
            if dist[(r, c)] > 8:
                continue
            for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                q = (r + dr, c + dc)
                if not (0 <= q[0] < rows and 0 <= q[1] < cols) or q in dist:
                    continue
                if chegou[q] or (livre[q] and not comp[q] and False):
                    prev[q] = (r, c)
                    achou = q
                    break
                if abre[q]:
                    dist[q] = dist[(r, c)] + 1
                    prev[q] = (r, c)
                    fila.append(q)
        if achou is None:
            continue
        q = prev[achou]
        while q in prev:
            novas[q] = True
            q = prev[q]
        chegou |= comp
        chegou |= novas
    # escada de 3 blocos de largura (só onde dá)
    larga = ndimage.binary_dilation(novas, structure=np.ones((1, 3), bool)) & (abre | novas)
    px = np.zeros((t.H, t.W), bool)
    px[:rows * T, :cols * T] = np.kron(larga, np.ones((T, T), bool)).astype(bool)
    sobra = ndimage.label(livre & ~alcance(livre | larga, (ex, ey)))[0]
    tam2 = ndimage.sum(np.ones_like(sobra), sobra, range(1, sobra.max() + 1)) if sobra.max() else []
    return px, [int(v) for v in sorted(tam2, reverse=True) if v >= minimo]


def gerar(nome, fn):
    """Gera o mapa; se tem chão ilhado, abre as escadas e gera de novo."""
    m, t = fn()
    px, antes = ilhados(m, t)
    if px.any():
        EXTRAS[nome] = px
        m, t = fn()
        _, depois = ilhados(m, t)
        print(f'{nome}: {len(antes)} pedaços ilhados; depois das escadas, {len(depois)} {depois[:6]}')
    return m, t


if __name__ == '__main__':
    write_objs()
    which = sys.argv[2:] or ['deserto', 'pantano', 'praia']
    if 'deserto' in which:
        gerar('deserto', deserto)
    if 'pantano' in which:
        gerar('pantano', pantano)
    if 'praia' in which:
        gerar('praia', praia)
