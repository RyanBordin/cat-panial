# Base para desenhar as peças de cenário do Prismo (pedras, troncos, moitas,
# flores...). Tudo é desenhado aqui, em pixel 1:1 com o mapa, sem contorno
# preto: a borda de cada peça é o tom mais escuro da própria cor (como o gato
# e os monstros), com luz vindo do alto à esquerda.
import math, random
import numpy as np
from PIL import Image
from scipy import ndimage


def hexc(h):
    h = h.lstrip('#')
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def ramp(*hs):
    return [hexc(h) for h in hs]


# Rampas: do mais escuro ao mais claro (escuro puxa pro roxo/azul, claro pro
# amarelo).
STONE = ramp('2c2a38', '454257', '625e72', '817c8e', 'a29daa', 'c6c1c7')
STONE_WARM = ramp('33282b', '50403c', '6f5a50', '8e7765', 'ad957c', 'cdb699')
STONE_BLUE = ramp('232a3a', '384459', '526178', '6f7f94', '93a2b2', 'bfcbd2')
MOSS = ramp('1f3327', '2e4a2e', '416434', '5a7d3a', '7a9645', 'a1b25a')
LEAF = ramp('112a22', '1a4230', '235c36', '2f763b', '45913f', '6aad48', '9cc85a')
LEAF_DARK = ramp('121f22', '183029', '21432f', '2e5a35', '41733b', '5d8e44', '82aa54')
LEAF_LIGHT = ramp('203d2c', '2e5732', '427338', '5d8f3d', '7dab46', 'a2c456', 'c9dc78')
AUTUMN = ramp('3e1d24', '6a2a26', '96392a', 'bf532d', 'de7a36', 'f0a347', 'f8cd6c')
GOLDEN = ramp('3c2a1e', '6a4626', '9a6a2c', 'c79536', 'e3bb48', 'f3d96c', 'fbefa0')
PINK = ramp('4a2638', '7a3a52', 'aa5a72', 'd5809a', 'eca8bd', 'f8cfdb', 'fff0f2')
WOOD = ramp('241a1c', '3c2924', '5a3d2e', '7a5538', '9a6f47', 'bc8f5c', 'd8b07a')
WOOD_GREY = ramp('262428', '3e3a3c', '5a5452', '78706a', '978d84', 'b6ab9e')
RINGS = ramp('7a5538', 'a87c50', 'c99e68', 'e2c088', 'f0d8a4')
BARK_BIRCH = ramp('2a2a30', '55545c', 'b9b6b0', 'dcd8cf', 'f2efe8')
SHADOW = (24, 30, 34, 88)


class Spr:
    """Imagem RGBA com a origem nos pés: (ox, oy) é o ponto do chão."""

    def __init__(self, w, h, ox=None, oy=None):
        self.a = np.zeros((h, w, 4), np.uint8)
        self.ox = w // 2 if ox is None else ox
        self.oy = h - 1 if oy is None else oy

    @property
    def w(self):
        return self.a.shape[1]

    @property
    def h(self):
        return self.a.shape[0]

    def put(self, x, y, c, a=255):
        x, y = int(round(x)), int(round(y))
        if 0 <= x < self.w and 0 <= y < self.h and c is not None:
            self.a[y, x, :3] = c[:3]
            self.a[y, x, 3] = c[3] if len(c) > 3 else a

    def get(self, x, y):
        x, y = int(round(x)), int(round(y))
        if 0 <= x < self.w and 0 <= y < self.h and self.a[y, x, 3]:
            return tuple(int(v) for v in self.a[y, x, :3])
        return None

    def paste(self, other, x, y):
        """Cola `other` com os pés em (x, y) deste."""
        x0, y0 = int(round(x - other.ox)), int(round(y - other.oy))
        for yy in range(other.h):
            for xx in range(other.w):
                if other.a[yy, xx, 3]:
                    X, Y = x0 + xx, y0 + yy
                    if 0 <= X < self.w and 0 <= Y < self.h:
                        if other.a[yy, xx, 3] == 255 or not self.a[Y, X, 3]:
                            self.a[Y, X] = other.a[yy, xx]
                        else:
                            k = other.a[yy, xx, 3] / 255
                            self.a[Y, X, :3] = (self.a[Y, X, :3] * (1 - k) + other.a[yy, xx, :3] * k).astype(np.uint8)

    def img(self):
        return Image.fromarray(self.a, 'RGBA')

    def trim(self):
        ys, xs = np.nonzero(self.a[:, :, 3])
        x0, x1, y0, y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
        s = Spr(x1 - x0, y1 - y0, self.ox - x0, self.oy - y0)
        s.a = self.a[y0:y1, x0:x1].copy()
        return s

    def flip(self):
        s = Spr(self.w, self.h, self.w - 1 - self.ox, self.oy)
        s.a = self.a[:, ::-1].copy()
        return s


def noise2(w, h, scale, seed, octaves=3):
    rr = np.random.RandomState(seed)
    out = np.zeros((h, w))
    amp, tot = 1.0, 0.0
    for o in range(octaves):
        s = max(1, scale / (2 ** o))
        gw, gh = int(w / s) + 3, int(h / s) + 3
        g = rr.rand(gh, gw)
        z = ndimage.zoom(g, (h / (gh - 2) + 0.01, w / (gw - 2) + 0.01), order=3)[:h, :w]
        out += z[:h, :w] * amp
        tot += amp
        amp *= 0.5
    return out / tot


def blob(w, h, seed, rough=0.18, flat_bottom=0.0, points=14):
    """Máscara de forma irregular (polígono com raio ruidoso)."""
    rr = random.Random(seed)
    cx, cy = (w - 1) / 2, (h - 1) / 2
    rads = [1 - rough + rr.random() * rough * 2 for _ in range(points)]
    # suaviza
    rads = [(rads[i - 1] + rads[i] * 2 + rads[(i + 1) % points]) / 4 for i in range(points)]
    yy, xx = np.mgrid[0:h, 0:w]
    dx, dy = (xx - cx) / (w / 2), (yy - cy) / (h / 2)
    ang = (np.arctan2(dy, dx) / math.tau * points) % points
    i0 = np.floor(ang).astype(int)
    f = ang - i0
    r = np.array(rads)
    rad = r[i0 % points] * (1 - f) + r[(i0 + 1) % points] * f
    m = np.hypot(dx, dy) <= rad
    if flat_bottom:
        m &= yy <= h - 1
    return m


def quant(v, ramp_, lo=0.0, hi=1.0, bias=0.0):
    """Valor 0..1 -> índice da rampa."""
    n = len(ramp_)
    k = np.clip((v - lo) / (hi - lo) + bias, 0, 0.999)
    return (k * n).astype(int)


LIGHT = np.array([-0.55, -0.75, 0.62])
LIGHT = LIGHT / np.linalg.norm(LIGHT)


def light_from_height(z, facets=None):
    gy, gx = np.gradient(z)
    nx, ny, nz = -gx, -gy, np.ones_like(z)
    if facets is not None:
        nx = nx + facets[0]
        ny = ny + facets[1]
    n = np.sqrt(nx * nx + ny * ny + nz * nz)
    return (nx * LIGHT[0] + ny * LIGHT[1] + nz * LIGHT[2]) / n, ny / n


def voronoi(w, h, n, seed):
    rr = np.random.RandomState(seed)
    pts = rr.rand(n, 2) * [w, h]
    yy, xx = np.mgrid[0:h, 0:w]
    d = (xx[None] - pts[:, 0, None, None]) ** 2 + (yy[None] - pts[:, 1, None, None]) ** 2
    return d.argmin(0)


def edges(mask):
    """Bordas de uma máscara: (baixo/direita, cima/esquerda)."""
    m = mask
    down = m & ~np.roll(m, -1, 0)
    right = m & ~np.roll(m, -1, 1)
    up = m & ~np.roll(m, 1, 0)
    left = m & ~np.roll(m, 1, 1)
    return down | right, up | left


def shadow(w, h):
    """Sombra oval no chão (meio transparente)."""
    s = Spr(w, h, w // 2, h // 2)
    yy, xx = np.mgrid[0:h, 0:w]
    m = ((xx - (w - 1) / 2) / (w / 2)) ** 2 + ((yy - (h - 1) / 2) / (h / 2)) ** 2 <= 1
    s.a[m] = SHADOW
    return s
