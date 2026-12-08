# As salas da masmorra infinita (a caverna funda): 50 moldes pequenos de
# caverna, no mesmo desenho da caverna dos fundos (chão de pedra com
# rachaduras, cascalho, musgo e pocinhas; rocha em volta com parede em 3/4).
#
# O jogo sorteia um molde a cada nível e espalha, na hora, as pedras,
# estalagmites, cristais e os monstros (native/src/masmorra.rs). Aqui só
# vai o que é fixo de cada sala: o chão, o que é parede/água, o meio (onde
# nasce a escada) e onde o gato chega.
#
# Uso: python3 salas.py            -> native/src/masmorra.bin
#      python3 salas.py previa.png -> também a folha com as 50 salas
import math, os, random, struct, sys, zlib
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(AQUI, '..', 'mundo'))
sys.path.insert(0, AQUI)
from terreno import Terrain, shade  # noqa: E402
import pecas  # noqa: E402

T = 16
PAL_CAVE = {1: ((62, 58, 70), (52, 49, 60), (74, 70, 82)),
            2: ((34, 31, 40), (28, 26, 34), (42, 39, 48))}
ROCK = (88, 80, 96)
SAIDA = os.path.join(AQUI, '..', '..', 'native', 'src', 'masmorra.bin')


def cave_details(t, where, density=1.0):
    """Rachaduras, cascalho, poças e musgo no chão de pedra (como a caverna)."""
    im = Image.fromarray(t.img)
    d = ImageDraw.Draw(im)
    rr = t.rnd
    ys, xs = np.nonzero(where)
    n = int(where.sum() / 700 * density)
    for _ in range(n):
        i = rr.randrange(len(xs))
        x, y = int(xs[i]), int(ys[i])
        k = rr.random()
        if k < 0.35:
            px, py = x, y
            for _ in range(rr.randrange(3, 8)):
                nx, ny = px + rr.randrange(-3, 4), py + rr.randrange(-2, 3)
                d.line([px, py, nx, ny], fill=(36, 33, 42))
                px, py = nx, ny
        elif k < 0.7:
            for _ in range(rr.randrange(2, 6)):
                fx, fy = x + rr.randrange(-6, 7), y + rr.randrange(-4, 5)
                d.rectangle([fx, fy, fx + 1, fy], fill=(96, 90, 104))
                d.point([(fx, fy + 1), (fx + 1, fy + 1)], fill=(34, 31, 40))
        elif k < 0.76:
            a, b = rr.randrange(2, 8), rr.randrange(1, 3)
            d.ellipse([x - a, y - b, x + a + rr.randrange(3), y + b], fill=(44, 52, 70))
            d.line([x - a + 1, y - b, x + a - 1, y - b], fill=(34, 31, 40))
            d.point([(x - a // 2, y)], fill=(110, 130, 160))
        else:
            for _ in range(rr.randrange(3, 7)):
                fx, fy = x + rr.randrange(-5, 6), y + rr.randrange(-3, 4)
                d.point([(fx, fy)], fill=rr.choice([(60, 86, 66), (72, 100, 72), (52, 74, 60)]))
    t.img = np.array(im)


# --- Formas -------------------------------------------------------------------
# Cada família desenha o chão (e às vezes água e pilares de rocha) com o
# sorteio da sala. Todas passam pelo meio do mapa (é lá que a escada nasce).

def f_salao(t, r, W, H):
    """Um salão só, redondo ou oval, com a borda bem torta."""
    cx, cy = W / 2 + r.uniform(-20, 20), H / 2 + r.uniform(-14, 14)
    m = t.blob(cx, cy, W * r.uniform(0.33, 0.42), H * r.uniform(0.3, 0.38), r.uniform(0.25, 0.4), r.randrange(99))
    # uma barriga a mais de um lado
    a = r.uniform(0, math.tau)
    m |= t.blob(cx + math.cos(a) * W * 0.22, cy + math.sin(a) * H * 0.2, W * 0.16, H * 0.14, 0.3, r.randrange(99))
    return m, None, None


def f_dupla(t, r, W, H):
    """Dois salões ligados por um túnel largo que passa pelo meio."""
    horiz = r.random() < 0.65
    if horiz:
        a = (W * 0.24, H / 2 + r.uniform(-30, 30))
        b = (W * 0.76, H / 2 + r.uniform(-30, 30))
        rx, ry = W * 0.17, H * 0.3
    else:
        a = (W / 2 + r.uniform(-30, 30), H * 0.26)
        b = (W / 2 + r.uniform(-30, 30), H * 0.74)
        rx, ry = W * 0.3, H * 0.18
    m = t.blob(*a, rx, ry, 0.3, r.randrange(99)) | t.blob(*b, rx * r.uniform(0.8, 1.1), ry * r.uniform(0.8, 1.1), 0.3, r.randrange(99))
    mid = (W / 2 + r.uniform(-10, 10), H / 2 + r.uniform(-10, 10))
    m |= t.route(t.curve([a, mid, b]), r.uniform(64, 84), wobble=6)
    m |= t.blob(*mid, 46, 36, 0.25, r.randrange(99))
    return m, None, None


def f_trevo(t, r, W, H):
    """Um salão no meio e três ou quatro bolsões em volta."""
    cx, cy = W / 2, H / 2
    m = t.blob(cx, cy, W * 0.2, H * 0.2, 0.28, r.randrange(99))
    n = r.choice([3, 4, 4])
    a0 = r.uniform(0, math.tau)
    for i in range(n):
        a = a0 + i / n * math.tau + r.uniform(-0.3, 0.3)
        px, py = cx + math.cos(a) * W * 0.3, cy + math.sin(a) * H * 0.28
        m |= t.blob(px, py, W * r.uniform(0.11, 0.15), H * r.uniform(0.11, 0.16), 0.3, r.randrange(99))
        m |= t.route([(cx, cy), (px, py)], r.uniform(54, 70), wobble=5)
    return m, None, None


def f_cobra(t, r, W, H):
    """Um corredor largo e torto, com uma câmara no meio."""
    k = r.uniform(-1, 1)
    pts = [(W * 0.1, H * (0.5 + 0.3 * k)), (W * 0.3, H * (0.5 - 0.25 * k)), (W * 0.5, H * 0.5),
           (W * 0.7, H * (0.5 + 0.25 * k)), (W * 0.9, H * (0.5 - 0.3 * k))]
    if r.random() < 0.4:
        pts = [(y / H * W, x / W * H) for x, y in pts]
    m = t.route(t.curve(pts), r.uniform(70, 92), wobble=8)
    m |= t.blob(W / 2, H / 2, W * 0.17, H * 0.19, 0.3, r.randrange(99))
    for p in (pts[0], pts[-1]):
        m |= t.blob(*p, 48, 40, 0.3, r.randrange(99))
    return m, None, None


def f_colunas(t, r, W, H):
    """Salão grande com pilares de rocha (longe do meio)."""
    cx, cy = W / 2, H / 2
    m = t.blob(cx, cy, W * 0.41, H * 0.38, 0.22, r.randrange(99))
    rocha = np.zeros_like(m)
    n = r.randrange(3, 6)
    for i in range(n):
        for _ in range(30):
            a = r.uniform(0, math.tau)
            d = r.uniform(0.45, 0.75)
            px, py = cx + math.cos(a) * W * 0.4 * d, cy + math.sin(a) * H * 0.37 * d
            if math.hypot(px - cx, (py - cy) * 1.3) > 80:
                rocha |= t.blob(px, py, r.uniform(14, 24), r.uniform(10, 16), 0.3, r.randrange(99))
                break
    return m, None, rocha


def f_lago(t, r, W, H):
    """Salão com um lago escuro de um lado (o gato nada)."""
    cx, cy = W / 2, H / 2
    m = t.blob(cx, cy, W * 0.4, H * 0.36, 0.28, r.randrange(99))
    a = r.choice([0, math.pi]) + r.uniform(-0.5, 0.5)
    lx, ly = cx + math.cos(a) * W * 0.26, cy + math.sin(a) * H * 0.2
    agua = t.blob(lx, ly, W * r.uniform(0.1, 0.15), H * r.uniform(0.1, 0.16), 0.25, r.randrange(99)) & m
    agua &= ~t.blob(cx, cy, 70, 56, 0.1, 1)
    return m, agua, None


def f_cruz(t, r, W, H):
    """Cruz: o meio e quatro braços tortos."""
    cx, cy = W / 2, H / 2
    m = t.blob(cx, cy, W * 0.17, H * 0.19, 0.25, r.randrange(99))
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)]:
        L = r.uniform(0.34, 0.42)
        p = (cx + dx * W * L, cy + dy * H * L)
        q = (cx + dx * W * L * 0.5 + dy * r.uniform(-20, 20), cy + dy * H * L * 0.5 + dx * r.uniform(-16, 16))
        m |= t.route(t.curve([(cx, cy), q, p]), r.uniform(56, 72), wobble=5)
        m |= t.blob(*p, 36, 28, 0.3, r.randrange(99))
    return m, None, None


def f_ele(t, r, W, H):
    """Dois salões num canto e no outro, o túnel dobrando pelo meio."""
    sx, sy = r.choice([-1, 1]), r.choice([-1, 1])
    a = (W / 2 - sx * W * 0.28, H / 2 - sy * H * 0.26)
    b = (W / 2 + sx * W * 0.28, H / 2 + sy * H * 0.26)
    m = t.blob(*a, W * 0.16, H * 0.18, 0.3, r.randrange(99)) | t.blob(*b, W * 0.16, H * 0.18, 0.3, r.randrange(99))
    joelho = (a[0], b[1]) if r.random() < 0.5 else (b[0], a[1])
    m |= t.route(t.curve([a, ((a[0] + joelho[0]) / 2, (a[1] + joelho[1]) / 2), (W / 2, H / 2), b]), r.uniform(64, 80), wobble=6)
    m |= t.blob(W / 2, H / 2, 66, 50, 0.25, r.randrange(99))
    return m, None, None


def f_ilhas(t, r, W, H):
    """Salão com poças grandes espalhadas (água rasa de nadar) e pedra."""
    cx, cy = W / 2, H / 2
    m = t.blob(cx, cy, W * 0.41, H * 0.38, 0.3, r.randrange(99))
    agua = np.zeros_like(m)
    for i in range(r.randrange(2, 4)):
        for _ in range(40):
            px, py = r.uniform(W * 0.2, W * 0.8), r.uniform(H * 0.22, H * 0.78)
            if math.hypot(px - cx, (py - cy) * 1.3) > 90:
                agua |= t.blob(px, py, r.uniform(20, 34), r.uniform(12, 20), 0.3, r.randrange(99))
                break
    return m, agua & m, None


def f_galerias(t, r, W, H):
    """Três galerias compridas em paralelo, ligadas pelo meio."""
    horiz = r.random() < 0.5
    m = None
    for k in (-1, 0, 1):
        if horiz:
            pts = [(W * 0.12, H / 2 + k * H * 0.28 + r.uniform(-8, 8)), (W / 2, H / 2 + k * H * 0.28 + r.uniform(-14, 14)),
                   (W * 0.88, H / 2 + k * H * 0.28 + r.uniform(-8, 8))]
        else:
            pts = [(W / 2 + k * W * 0.28 + r.uniform(-8, 8), H * 0.12), (W / 2 + k * W * 0.28 + r.uniform(-14, 14), H / 2),
                   (W / 2 + k * W * 0.28 + r.uniform(-8, 8), H * 0.88)]
        pts = [(x + r.uniform(-10, 10), y + r.uniform(-10, 10)) for x, y in pts]
        g = t.route(t.curve(pts), r.uniform(44, 62) if k else r.uniform(60, 76), wobble=11)
        m = g if m is None else m | g
    if horiz:
        cross = [(W * r.uniform(0.18, 0.34), H * 0.2, H * 0.8), (W / 2, H * 0.2, H * 0.8), (W * r.uniform(0.66, 0.82), H * 0.2, H * 0.8)]
        cross = [cross[1]] + r.sample([cross[0], cross[2]], r.choice([1, 2]))
        for x, y0, y1 in cross:
            m |= t.route(t.curve([(x, y0), (x + r.uniform(-24, 24), (y0 + y1) / 2), (x + r.uniform(-20, 20), y1)]), r.uniform(44, 58), wobble=9)
    else:
        cross = [(H * r.uniform(0.18, 0.34), W * 0.2, W * 0.8), (H / 2, W * 0.2, W * 0.8), (H * r.uniform(0.66, 0.82), W * 0.2, W * 0.8)]
        cross = [cross[1]] + r.sample([cross[0], cross[2]], r.choice([1, 2]))
        for y, x0, x1 in cross:
            m |= t.route(t.curve([(x0, y), ((x0 + x1) / 2, y + r.uniform(-24, 24)), (x1, y + r.uniform(-20, 20))]), r.uniform(44, 58), wobble=9)
    m |= t.blob(W / 2, H / 2, 50, 40, 0.25, r.randrange(99))
    return m, None, None


FAMILIAS = [('salao', f_salao), ('dois saloes', f_dupla), ('trevo', f_trevo), ('cobra', f_cobra),
            ('colunas', f_colunas), ('lago', f_lago), ('cruz', f_cruz), ('L', f_ele),
            ('pocas', f_ilhas), ('galerias', f_galerias)]
TAMANHOS = [(384, 288), (416, 320), (448, 336), (480, 352), (512, 384)]


class Sala:
    pass


def sala(i):
    fam_nome, fam = FAMILIAS[i % len(FAMILIAS)]
    W, H = TAMANHOS[(i // len(FAMILIAS) + i) % len(TAMANHOS)]
    seed = 7000 + i * 31
    r = random.Random(seed)
    t = Terrain(W, H, seed)
    chao, agua, rocha = fam(t, r, W, H)
    # Moldura de rocha em volta (a parede de baixo precisa de espaço).
    borda = np.zeros((H, W), bool)
    borda[14:H - 10, 14:W - 14] = True
    chao &= borda
    chao = ndimage.binary_opening(chao, iterations=2)
    if rocha is not None:
        chao &= ~rocha
    # Só o pedaço maior (nada de bolsão fechado).
    lab, n = ndimage.label(chao)
    if n > 1:
        sizes = ndimage.sum(chao, lab, range(1, n + 1))
        chao = lab == (1 + int(np.argmax(sizes)))
    if agua is None:
        agua = np.zeros((H, W), bool)
    agua &= ndimage.binary_erosion(chao, iterations=8)
    t.height[:] = 2
    t.height[chao] = 1
    t.stone[:] = True
    t.grass(PAL_CAVE)
    if agua.any():
        t.water |= agua
        t.img[agua, :3] = (30, 44, 66)
        t.img[ndimage.binary_erosion(agua, iterations=5), :3] = (24, 36, 56)
        edge = agua & ~ndimage.binary_erosion(agua)
        t.img[edge, :3] = (86, 80, 96)
    t.cliffs(ROCK, (70, 64, 78), outline=(16, 14, 20), stone_col=ROCK, natural=True)
    anda = chao & ~t.face & ~t.water
    cave_details(t, anda, 2.6)
    topo = t.height == 2
    ys, xs = np.nonzero(topo)
    for k in r.sample(range(len(xs)), len(xs) // 260):
        t.img[ys[k], xs[k], :3] = r.choice([(60, 56, 70), (74, 70, 96), (90, 120, 150)])
    # Blocos de 16: parede (1), água de nadar (2), chão (0).
    rows, cols = H // T, W // T
    duro = ~chao | t.face | t.edge
    hb = duro[:rows * T, :cols * T].reshape(rows, T, cols, T).mean(axis=(1, 3))
    wf = (t.water & chao)[:rows * T, :cols * T].reshape(rows, T, cols, T).mean(axis=(1, 3))
    solid = np.where(hb > 0.38, 1, 0).astype(np.uint8)
    solid[(wf > 0.55) & (hb <= 0.38)] = 2
    solid[0, :] = 1; solid[-1, :] = 1; solid[:, 0] = 1; solid[:, -1] = 1
    # Só os blocos de chão ligados ao maior pedaço.
    livre = solid == 0
    lab, n = ndimage.label(livre)
    if n > 1:
        sizes = ndimage.sum(livre, lab, range(1, n + 1))
        maior = lab == (1 + int(np.argmax(sizes)))
        solid[livre & ~maior] = 1
        livre = maior
    # O meio: o ponto com folga (escada de 40x34 e o gato em volta) mais
    # perto do centro do mapa.
    folga = ndimage.distance_transform_edt(np.pad(livre, 1))[1:-1, 1:-1]
    cand = np.argwhere(folga >= 2.3)
    if len(cand) == 0:
        cand = np.argwhere(folga >= 2)
    cr, cc = rows / 2, cols / 2
    j = int(np.argmin((cand[:, 0] + 0.5 - cr) ** 2 + (cand[:, 1] + 0.5 - cc) ** 2 - folga[cand[:, 0], cand[:, 1]] * 0.6))
    meio = (int(cand[j][1] * T + T // 2), int(cand[j][0] * T + T // 2))
    # Chegada: longe do meio, com folga.
    cand = np.argwhere(folga >= 2)
    dist = np.hypot(cand[:, 1] * T + 8 - meio[0], cand[:, 0] * T + 8 - meio[1])
    j = int(np.argmax(dist + folga[cand[:, 0], cand[:, 1]] * 4))
    chegada = (int(cand[j][1] * T + T // 2), int(cand[j][0] * T + T // 2))
    s = Sala()
    s.i, s.familia, s.W, s.H = i, fam_nome, W, H
    s.img = t.img[:, :, :3].copy()
    s.solid, s.meio, s.chegada = solid, meio, chegada
    return s


# --- Arquivo ---------------------------------------------------------------------
# masmorra.bin (little endian):
#   "MSM1", n_pal u16, n_pal x u32 (0 = transparente)
#   n_pecas u16; cada: nome (u8 + bytes), w u16, h u16, pe i16, luz u8,
#                onde (u8 + bytes), peso u8 (x10), rle_len u32, rle
#   n_salas u16; cada: w u16, h u16, meio (u16, u16), chegada (u16, u16),
#                bg_len u32, bg (deflate cru do RLE dos blocos de 16 únicos),
#                bg_map (u16 por bloco), solid (u8 por bloco)
# RLE: trincas (repetições - 1, índice u16), como no casa_build.rs.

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


def main():
    salas = [sala(i) for i in range(50)]
    ps = pecas.todas()
    pal, index = [0], {}

    def cor(c):
        k = (int(c[0]) << 16) | (int(c[1]) << 8) | int(c[2])
        if k not in index:
            index[k] = len(pal)
            pal.append(k)
        return index[k]

    out = bytearray(b'MSM1')
    corpo = bytearray()
    corpo += struct.pack('<H', len(ps))
    for nome, im, pe, luz, onde, peso in ps:
        a = np.array(im)
        h, w = a.shape[:2]
        idx = [cor(a[y, x]) if a[y, x, 3] >= 100 else 0 for y in range(h) for x in range(w)]
        nb = nome.encode()
        ob = onde.encode()
        dados = rle(idx)
        corpo += struct.pack('<B', len(nb)) + nb + struct.pack('<HHhB', w, h, pe, luz)
        corpo += struct.pack('<B', len(ob)) + ob + struct.pack('<B', int(peso * 10))
        corpo += struct.pack('<I', len(dados)) + dados
    corpo += struct.pack('<H', len(salas))
    for s in salas:
        rows, cols = s.H // T, s.W // T
        flat = s.img.reshape(-1, 3)
        keys = (flat[:, 0].astype(np.int64) << 16) | (flat[:, 1].astype(np.int64) << 8) | flat[:, 2]
        uniq_cores = np.unique(keys)
        for k in uniq_cores:
            k = int(k)
            if k not in index:
                index[k] = len(pal)
                pal.append(k)
        lut = {int(k): index[int(k)] for k in uniq_cores}
        idximg = np.vectorize(lut.get, otypes=[np.int64])(keys).reshape(s.H, s.W)
        blocos, mapa, vistos = [], [], {}
        for r in range(rows):
            for c in range(cols):
                b = idximg[r * T:(r + 1) * T, c * T:(c + 1) * T]
                key = b.tobytes()
                if key not in vistos:
                    vistos[key] = len(blocos)
                    blocos.append(b.flatten().tolist())
                mapa.append(vistos[key])
        z = zlib.compressobj(9, zlib.DEFLATED, -15)
        bg = z.compress(rle([v for b in blocos for v in b])) + z.flush()
        corpo += struct.pack('<HHHHHH', s.W, s.H, *s.meio, *s.chegada)
        corpo += struct.pack('<I', len(bg)) + bg
        corpo += struct.pack(f'<{len(mapa)}H', *mapa)
        corpo += s.solid.astype(np.uint8).tobytes()
    assert len(pal) < 65536
    out += struct.pack('<H', len(pal)) + struct.pack(f'<{len(pal)}I', *pal)
    out += corpo
    open(SAIDA, 'wb').write(out)
    print(f'{len(salas)} salas, {len(ps)} peças, {len(pal)} cores, {len(out) // 1024} KB -> {os.path.normpath(SAIDA)}')
    if len(sys.argv) > 1:
        previa(salas, sys.argv[1])


def previa(salas, caminho):
    """Folha com as 50 salas (meio = escada, ponto verde = chegada)."""
    esc = pecas.escada()
    cw, ch = 512, 384
    cols = 5
    rows = -(-len(salas) // cols)
    k = 0.5
    folha = Image.new('RGB', (int(cols * (cw * k + 8)) + 8, int(rows * (ch * k + 22)) + 8), (14, 12, 18))
    d = ImageDraw.Draw(folha)
    for n, s in enumerate(salas):
        im = Image.fromarray(s.img).convert('RGBA')
        im.alpha_composite(esc, (s.meio[0] - esc.size[0] // 2, s.meio[1] - esc.size[1] // 2))
        dd = ImageDraw.Draw(im)
        x, y = s.chegada
        dd.ellipse([x - 5, y - 5, x + 5, y + 5], outline=(120, 240, 140), width=2)
        im = im.resize((int(s.W * k), int(s.H * k)), Image.NEAREST)
        ox = 8 + (n % cols) * int(cw * k + 8)
        oy = 8 + (n // cols) * int(ch * k + 22)
        folha.paste(im, (ox, oy + 14))
        d.text((ox, oy), f'{n + 1:02d} {s.familia}', fill=(200, 196, 210))
    folha.save(caminho)


if __name__ == '__main__':
    main()
