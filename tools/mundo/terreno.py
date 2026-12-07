# Terreno orgânico para os mapas de fora: alturas (barrancos e baixadas),
# escadas onde a trilha sobe, riacho com ponte, mata variada e detalhes
# miúdos no chão (florzinhas, folhas, pedrinhas, cogumelos, samambaias).
#
# Tudo trabalha em pixels do mapa (numpy H x W). O desenho em 3/4: um
# lugar mais alto mostra a parede de terra (ou de pedra) logo abaixo da
# borda de baixo; dos lados e em cima, só um contorno.
import math, random
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

CLIFF = 22          # altura da parede de um degrau de terreno (pixels)

def noise(W, H, scale, seed, octaves=3):
    """Ruído suave (0 a 1), do tamanho do mapa."""
    rng = np.random.default_rng(seed)
    out = np.zeros((H, W))
    amp, tot = 1.0, 0.0
    for o in range(octaves):
        s = max(4, int(scale / (2 ** o)))
        small = rng.random((H // s + 3, W // s + 3))
        im = Image.fromarray((small * 255).astype(np.uint8)).resize(((W // s + 3) * s, (H // s + 3) * s), Image.BICUBIC)
        out += np.array(im, float)[s:s + H, s:s + W] / 255 * amp
        tot += amp
        amp *= 0.5
    out /= tot
    lo, hi = np.percentile(out, 1), np.percentile(out, 99)
    return np.clip((out - lo) / (hi - lo), 0, 1)

def smooth_mask(mask, r=6):
    """Arredonda as bordas de uma máscara (sem quinas de pixel)."""
    f = ndimage.gaussian_filter(mask.astype(float), r)
    return f > 0.5

def shade(c, k):
    return tuple(int(max(0, min(255, v * k))) for v in c[:3])

class Terrain:
    """O chão de um mapa de fora, pintado em camadas."""

    def __init__(self, W, H, seed):
        self.W, self.H = W, H
        self.rnd = random.Random(seed)
        self.seed = seed
        self.img = np.zeros((H, W, 4), np.uint8)
        self.img[:, :, 3] = 255
        self.height = np.ones((H, W), np.int8)     # 0 baixada, 1 normal, 2 alto
        self.walk = np.zeros((H, W), bool)          # trilhas e clareiras
        self.path = np.zeros((H, W), bool)          # só as trilhas (terra)
        self.water = np.zeros((H, W), bool)
        self.bridge = np.zeros((H, W), bool)
        self.face = np.zeros((H, W), bool)          # paredes de barranco
        self.stairs = np.zeros((H, W), bool)
        self.edge = np.zeros((H, W), bool)          # beiradas (não passa)
        self.blocked = np.zeros((H, W), bool)       # árvores, cercas...
        self.stone = np.zeros((H, W), bool)         # barranco de pedra (muro)

    # --- grama -----------------------------------------------------------
    def grass(self, palettes):
        """palettes[nível] = (base, escura, clara). Grama com manchas
        suaves (duas tonalidades misturadas pelo ruído) e tufinhos."""
        n = noise(self.W, self.H, 90, self.seed + 1, 2)
        fine = noise(self.W, self.H, 14, self.seed + 2, 1)
        for lvl, (base, dark, light) in palettes.items():
            m = self.height == lvl
            a = np.array(base, float)
            b = np.array(dark, float)
            c = np.array(light, float)
            # manchas: mistura base/escura/clara em degraus (pixel art)
            t = n * 0.7 + fine * 0.3
            col = np.where((t < 0.33)[..., None], b, np.where((t > 0.72)[..., None], c, a))
            # meio-tom pontilhado na transição
            dith = ((np.indices((self.H, self.W)).sum(0) % 2) == 0)
            mid = (t > 0.29) & (t < 0.37) & dith
            col[mid] = a
            mid2 = (t > 0.68) & (t < 0.76) & dith
            col[mid2] = a
            self.img[m, :3] = col[m].astype(np.uint8)
        # tufinhos de grama
        ys = self.rnd.sample(range(self.H * self.W), self.H * self.W // 140)
        for i in ys:
            y, x = divmod(i, self.W)
            if y < 3 or x < 2 or x >= self.W - 3:
                continue
            base = self.img[y, x, :3].astype(int)
            dk = np.clip(base * 0.78, 0, 255).astype(np.uint8)
            lt = np.clip(base * 1.18, 0, 255).astype(np.uint8)
            self.img[y, x] = (*dk, 255)
            self.img[y, x + 2] = (*dk, 255)
            self.img[y - 1, x + 1] = (*dk, 255)
            self.img[y - 2, x + 1] = (*lt, 255)

    # --- trilhas -----------------------------------------------------------
    def route(self, pts, width, wobble=4.0):
        mask = np.zeros((self.H, self.W), bool)
        yy, xx = np.mgrid[0:self.H, 0:self.W]
        for (ax, ay), (bx, by) in zip(pts, pts[1:]):
            n = int(math.hypot(bx - ax, by - ay) / 5) + 1
            for i in range(n + 1):
                t = i / n
                x, y = ax + (bx - ax) * t, ay + (by - ay) * t
                r = width / 2 + wobble * math.sin(x * 0.045 + y * 0.06) + self.rnd.uniform(-1, 1)
                x0, x1 = int(max(0, x - r - 2)), int(min(self.W, x + r + 3))
                y0, y1 = int(max(0, y - r - 2)), int(min(self.H, y + r + 3))
                if x0 >= x1 or y0 >= y1:
                    continue
                mask[y0:y1, x0:x1] |= (xx[y0:y1, x0:x1] - x) ** 2 + (yy[y0:y1, x0:x1] - y) ** 2 <= r * r
        return mask

    def curve(self, pts, steps=12):
        """Catmull-Rom: deixa a trilha curvinha passando pelos pontos."""
        out = []
        P = [pts[0]] + list(pts) + [pts[-1]]
        for i in range(1, len(P) - 2):
            p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
            for s in range(steps):
                t = s / steps
                t2, t3 = t * t, t * t * t
                out.append(tuple(0.5 * ((2 * p1[k]) + (-p0[k] + p2[k]) * t + (2 * p0[k] - 5 * p1[k] + 4 * p2[k] - p3[k]) * t2
                                        + (-p0[k] + 3 * p1[k] - 3 * p2[k] + p3[k]) * t3) for k in (0, 1)))
        out.append(pts[-1])
        return out

    def blob(self, cx, cy, rx, ry, rough=0.22, seed=0):
        yy, xx = np.mgrid[0:self.H, 0:self.W]
        r = random.Random(seed + int(cx * 7 + cy * 13))
        ang = np.arctan2(yy - cy, xx - cx)
        k = 1 + rough * (np.sin(ang * 2 + r.uniform(0, 6)) * 0.5 + np.sin(ang * 3 + r.uniform(0, 6)) * 0.35
                         + np.sin(ang * 5 + r.uniform(0, 6)) * 0.25)
        return ((xx - cx) / (rx * k)) ** 2 + ((yy - cy) / (ry * k)) ** 2 <= 1

    def paint_path(self, mask, base, dark, light):
        self.path |= mask
        n = noise(self.W, self.H, 20, self.seed + 9, 1)
        col = np.where((n < 0.3)[..., None], np.array(dark, float), np.where((n > 0.75)[..., None], np.array(light, float), np.array(base, float)))
        self.img[mask, :3] = col[mask].astype(np.uint8)
        # borda: grama por cima da terra (meio pontilhado)
        er = mask & ~ndimage.binary_erosion(mask, iterations=2)
        dith = (np.indices((self.H, self.W)).sum(0) % 2) == 0
        self.img[er & dith, :3] = dark
        out1 = ndimage.binary_dilation(mask) & ~mask
        self.img[out1, :3] = (self.img[out1, :3].astype(int) * 0.82).astype(np.uint8)
        # pedrinhas
        ys, xs = np.nonzero(ndimage.binary_erosion(mask, iterations=3))
        for i in self.rnd.sample(range(len(xs)), min(len(xs) // 160, 6000)):
            y, x = ys[i], xs[i]
            self.img[y, x, :3] = light
            if y + 1 < self.H:
                self.img[y + 1, x, :3] = dark

    # --- alturas ----------------------------------------------------------
    def cliffs(self, earth, rim_light, outline=(46, 40, 44), stone_col=(150, 142, 132), natural=False):
        """Desenha as paredes onde a altura cai indo para baixo, o contorno
        dos lados e de cima e a beirada clara do alto. Marca o que não dá
        para atravessar (menos onde há escada)."""
        H, W = self.H, self.W
        hgt = self.height
        dist = np.full((H, W), 0, np.int16)
        top_h = np.zeros((H, W), np.int8)
        for k in range(1, CLIFF + 1):
            up = np.full((H, W), -9, np.int8)
            up[k:, :] = hgt[:-k, :]
            new = (dist == 0) & (up > hgt)
            dist[new] = k
            top_h[new] = up[new]
        face = dist > 0
        # a parede só desce até CLIFF; nada de parede em cima de outra
        self.face = face
        stairs = self.stairs
        # Cores da parede de terra (ou pedra).
        rr = random.Random(self.seed + 31)
        col_noise = noise(W, H, 10, self.seed + 33, 1)
        rock_noise = noise(W, H, 7, self.seed + 35, 2) if natural else None
        for y, x in zip(*np.nonzero(face & ~stairs)):
            k = dist[y, x]
            st = self.stone[y, x]
            base = earth if not st else stone_col
            if k <= 2:
                c = shade(base, 1.18)            # beirada iluminada
            elif k >= CLIFF - 1:
                c = shade(base, 0.62)            # pé da parede (sombra)
            else:
                f = 0.86 + 0.22 * col_noise[y, x]
                if st and natural:
                    # rocha bruta: lascas e veios, sem fiadas
                    f = 0.72 + 0.5 * rock_noise[y, x]
                    if rock_noise[y, x] > 0.62 and rock_noise[y - 1, x] <= 0.62:
                        f = 1.3
                    elif (x * 7 + (x // 9) * 13) % 23 == 0 and k > 4:
                        f = 0.6
                elif st:
                    # pedras: fiadas desencontradas
                    row = (k - 3) // 6
                    if (k - 3) % 6 == 0 or (x + row * 7) % 14 == 0:
                        f = 0.68
                else:
                    if k % 7 == 0:
                        f *= 0.78                # camadas de terra
                    elif k % 7 == 1:
                        f *= 1.06
                c = shade(base, f)
            self.img[y, x, :3] = c
        # raízes e trepadeiras penduradas na parede de terra
        cols = np.nonzero((dist == 1) & ~stairs & ~self.stone)
        for i in rr.sample(range(len(cols[0])), len(cols[0]) // 9):
            y, x = cols[0][i], cols[1][i]
            L = rr.randrange(3, CLIFF - 4)
            green = rr.random() < 0.6
            for j in range(L):
                yy = y + j
                if yy < H and face[yy, x]:
                    self.img[yy, x, :3] = (74, 116, 70) if green else (96, 66, 50)
                    if green and j % 3 == 1 and x + 1 < W:
                        self.img[yy, x + 1, :3] = (96, 146, 84)
        # sombra no chão logo abaixo da parede
        below = np.zeros((H, W), bool)
        below[1:, :] = face[:-1, :]
        below &= ~face
        for s in range(3):
            sh = np.zeros((H, W), bool)
            sh[s:, :] = below[:H - s, :] if s else below
            sh &= ~face
            self.img[sh, :3] = (self.img[sh, :3].astype(float) * (0.66 + s * 0.1)).astype(np.uint8)
        # escadas de pedra onde a trilha corta a parede
        for y, x in zip(*np.nonzero(face & stairs)):
            k = dist[y, x]
            edge_l = not (face[y, x - 1] and stairs[y, x - 1]) if x > 0 else True
            edge_r = not (face[y, x + 1] and stairs[y, x + 1]) if x + 1 < W else True
            if edge_l or edge_r:
                c = (92, 84, 80)
            elif k % 5 == 0:
                c = (120, 112, 106)
            elif k % 5 == 1:
                c = (206, 198, 186)
            else:
                c = (174, 166, 156)
            self.img[y, x, :3] = c
        # contorno nos lados e em cima dos altos, e beirada clara em cima
        higher = np.zeros((H, W), bool)
        for dy, dx in [(0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (1, -1)]:
            sh = np.full((H, W), -9, np.int8)
            ys = slice(max(0, dy), H + min(0, dy))
            yd = slice(max(0, -dy), H + min(0, -dy))
            xs = slice(max(0, dx), W + min(0, dx))
            xd = slice(max(0, -dx), W + min(0, -dx))
            sh[yd, xd] = hgt[ys, xs]
            higher |= sh > hgt
        line = higher & ~face
        line2 = ndimage.binary_dilation(line) & ~face & (hgt < ndimage.maximum_filter(hgt, 3))
        self.img[line2 & ~self.path, :3] = outline
        top_edge = np.zeros((H, W), bool)
        for d in (1, 2):
            lower = np.full((H, W), 9, np.int8)
            lower[:, d:] = np.minimum(lower[:, d:], hgt[:, :-d])
            lower[:, :-d] = np.minimum(lower[:, :-d], hgt[:, d:])
            lower[d:, :] = np.minimum(lower[d:, :], hgt[:-d, :])
            top_edge |= (lower < hgt)
        top_edge &= ~face
        self.img[top_edge & ~self.path, :3] = rim_light
        # não atravessa: a parede (menos escadas) e a beirada dos lados
        self.edge = (line2 | (face & ~stairs)) & ~self.path
        self.edge |= face & ~stairs

    # --- água ---------------------------------------------------------------
    def stream(self, pts, width, deep=(62, 112, 160), mid=(88, 141, 190), light=(150, 196, 220), bank=(110, 92, 70)):
        mask = self.route(self.curve(pts, 10), width, wobble=3)
        self.water |= mask
        inner = ndimage.binary_erosion(mask, iterations=3)
        deepm = ndimage.binary_erosion(mask, iterations=int(width * 0.3))
        b = mask & ~inner
        self.img[b, :3] = bank
        self.img[inner, :3] = mid
        self.img[deepm, :3] = deep
        # brilhos na água, em tracinhos
        ys, xs = np.nonzero(inner)
        for i in self.rnd.sample(range(len(xs)), len(xs) // 90):
            y, x = ys[i], xs[i]
            for j in range(self.rnd.randrange(2, 5)):
                if x + j < self.W and inner[y, x + j]:
                    self.img[y, x + j, :3] = light
        return mask

    def bridge_at(self, x0, y0, x1, y1):
        """Ponte de tábuas (vertical: liga em cima e embaixo)."""
        m = np.zeros((self.H, self.W), bool)
        m[y0:y1, x0:x1] = True
        self.bridge |= m
        for y in range(y0, y1):
            for x in range(x0, x1):
                if x in (x0, x0 + 1, x1 - 2, x1 - 1):
                    c = (70, 44, 34)          # corrimão
                elif (y - y0) % 5 == 0:
                    c = (92, 60, 42)
                else:
                    c = (150, 104, 66) if (y // 5 + x // 9) % 2 else (138, 94, 60)
                self.img[y, x, :3] = c
        # sombra da ponte na água dos lados
        for y in range(y0, y1):
            for x in (x0 - 1, x1):
                if 0 <= x < self.W and self.water[y, x]:
                    self.img[y, x, :3] = (50, 84, 120)

    # --- detalhes miúdos no chão -------------------------------------------
    def details(self, where, density=1.0):
        """Florzinhas, folhas, pedrinhas, cogumelos e samambaias pintados no
        chão (o gato anda por cima)."""
        d = Image.fromarray(self.img)
        dr = ImageDraw.Draw(d)
        rr = self.rnd
        n = int(where.sum() / 900 * density)
        ys, xs = np.nonzero(where)
        if len(xs) == 0:
            return
        FLOWERS = [(240, 240, 236), (246, 214, 92), (236, 132, 160), (150, 170, 236), (232, 96, 80), (200, 150, 230)]
        for _ in range(n):
            i = rr.randrange(len(xs))
            x, y = int(xs[i]), int(ys[i])
            if x < 4 or y < 6 or x > self.W - 6 or y > self.H - 3:
                continue
            kind = rr.random()
            if kind < 0.42:
                # tufo de florzinhas (3 a 6)
                c = rr.choice(FLOWERS)
                for _ in range(rr.randrange(3, 7)):
                    fx, fy = x + rr.randrange(-6, 7), y + rr.randrange(-4, 5)
                    if 0 < fx < self.W - 1 and 0 < fy < self.H - 1 and where[fy, fx]:
                        dr.point([(fx, fy + 1)], fill=(64, 104, 62))
                        dr.point([(fx, fy)], fill=c)
                        if rr.random() < 0.5:
                            dr.point([(fx - 1, fy), (fx + 1, fy)], fill=c)
                            dr.point([(fx, fy - 1)], fill=c)
                            dr.point([(fx, fy)], fill=(250, 226, 120))
            elif kind < 0.58:
                # folhas caídas
                c = rr.choice([(196, 120, 64), (170, 90, 54), (214, 168, 80), (120, 140, 70)])
                for _ in range(rr.randrange(2, 5)):
                    fx, fy = x + rr.randrange(-8, 9), y + rr.randrange(-5, 6)
                    dr.line([fx, fy, fx + 1, fy], fill=c)
            elif kind < 0.7:
                # pedrinhas
                for _ in range(rr.randrange(1, 4)):
                    fx, fy = x + rr.randrange(-5, 6), y + rr.randrange(-3, 4)
                    dr.rectangle([fx, fy, fx + 1, fy], fill=(150, 146, 140))
                    dr.point([(fx, fy + 1), (fx + 1, fy + 1)], fill=(84, 82, 80))
            elif kind < 0.8:
                # cogumelinho
                c = rr.choice([(214, 70, 60), (226, 180, 120), (180, 120, 190)])
                dr.rectangle([x, y - 2, x + 1, y], fill=(236, 226, 206))
                dr.rectangle([x - 1, y - 4, x + 2, y - 3], fill=c)
                dr.point([(x, y - 4)], fill=(250, 240, 230))
                dr.point([(x - 1, y + 1), (x + 2, y + 1)], fill=(40, 60, 40))
            else:
                # samambaia / matinho
                g = rr.choice([(70, 120, 70), (96, 148, 82), (58, 100, 66)])
                for j in range(-3, 4):
                    h = 5 - abs(j)
                    dr.line([x + j, y, x + j * 2, y - h], fill=g)
        self.img = np.array(d)

    def stamp(self, img, x, y):
        im = Image.fromarray(self.img)
        im.alpha_composite(img, (int(x), int(y)))
        self.img = np.array(im)

    def stamp_many(self, items):
        """items: (img, x, y) em ordem de desenho."""
        im = Image.fromarray(self.img)
        for img, x, y in items:
            im.alpha_composite(img, (int(x), int(y)))
        self.img = np.array(im)

    def poisson(self, allowed, r, tries=30000, seed=0):
        """Pontos espalhados (nunca mais perto que r) dentro de allowed."""
        rr = random.Random(self.seed + seed)
        ys, xs = np.nonzero(allowed)
        if len(xs) == 0:
            return []
        cell = r / math.sqrt(2)
        grid = {}
        pts = []
        for _ in range(tries):
            i = rr.randrange(len(xs))
            x, y = int(xs[i]) + rr.random(), int(ys[i]) + rr.random()
            gx, gy = int(x / cell), int(y / cell)
            ok = True
            for ox in range(-2, 3):
                for oy in range(-2, 3):
                    p = grid.get((gx + ox, gy + oy))
                    if p and (p[0] - x) ** 2 + (p[1] - y) ** 2 < r * r:
                        ok = False
                        break
                if not ok:
                    break
            if ok:
                grid[(gx, gy)] = (x, y)
                pts.append((int(x), int(y)))
        return pts


def note_highs(t, items, min_h=40):
    """Guarda o retângulo (do desenho) de cada árvore alta desenhada no
    chão: o jogo deixa o gato subir nelas (objetos `alto`)."""
    hs = getattr(t, 'highs', [])
    for _, im, x0, y0 in items:
        a = np.array(im)[:, :, 3] >= 128
        ys, xs = np.nonzero(a)
        if len(ys) == 0:
            continue
        h = int(ys.max() - ys.min() + 1)
        if h < min_h:
            continue
        hs.append((x0 + int(xs.min()), y0 + int(ys.min()), int(xs.max() - xs.min() + 1), h))
    t.highs = hs
