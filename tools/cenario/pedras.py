# Pedras: forma e textura da pedra comprada, luz e cores nossas.
import math, random
import numpy as np
from scipy import ndimage
from arte import Spr, STONE, STONE_WARM, STONE_BLUE, MOSS, voronoi, LIGHT, noise2
import base


def shade_rock(mask, detail=None, seed=0, ramp=STONE, moss=0.0, facets=7, cracks=2):
    h, w = mask.shape
    dt = ndimage.distance_transform_edt(np.pad(mask, 1))[1:-1, 1:-1]
    z = (dt / max(1, dt.max())) ** 0.55 * min(w, h) * 0.55
    z = ndimage.gaussian_filter(z, 0.8)
    vor = voronoi(w, h, facets, seed)
    rr = np.random.RandomState(seed + 7)
    tilt = rr.uniform(-0.7, 0.7, (facets, 2))
    gy, gx = np.gradient(z)
    nx = -gx + tilt[vor, 0]
    ny = -gy + tilt[vor, 1]
    nz = np.ones_like(z) * 0.9
    n = np.sqrt(nx * nx + ny * ny + nz * nz)
    li = (nx * LIGHT[0] + ny * LIGHT[1] + nz * LIGHT[2]) / n
    if detail is not None:
        d = detail - ndimage.gaussian_filter(detail, 2)
        li = li + d * 1.4
    # a base da pedra (perto do chão) mais escura
    yy = np.mgrid[0:h, 0:w][0]
    bottom = np.zeros_like(li)
    for x in range(w):
        col = np.nonzero(mask[:, x])[0]
        if len(col):
            b = col.max()
            bottom[:, x] = np.clip(1 - (b - yy[:, x]) / 4.0, 0, 1)
    li = li - bottom * 0.25
    k = np.clip((li - 0.42) / 0.55, 0, 0.999) ** 1.15
    idx = (k * (len(ramp) - 1)).astype(int) + 1
    idx = np.clip(idx, 1, len(ramp) - 1)
    # facetas: aresta clara onde a faceta de cima encontra a de baixo
    fe = (vor != np.roll(vor, 1, 0)) & mask & np.roll(mask, 1, 0)
    idx[fe & (idx < len(ramp) - 1) & (idx > 2)] -= 1
    out = np.zeros((h, w, 4), np.uint8)
    R = np.array(ramp)
    out[mask, :3] = R[idx[mask]]
    out[mask, 3] = 255
    # rachaduras
    rnd = random.Random(seed)
    ys, xs = np.nonzero(ndimage.binary_erosion(mask, iterations=2))
    for _ in range(cracks if len(xs) else 0):
        i = rnd.randrange(len(xs))
        x, y = xs[i], ys[i]
        for s in range(rnd.randrange(3, 7)):
            if mask[y, x]:
                out[y, x, :3] = R[1]
                if x - 1 >= 0 and mask[y, x - 1] and idx[y, x - 1] >= 3:
                    out[y, x - 1, :3] = R[min(len(ramp) - 1, idx[y, x - 1] + 1)]
            x += rnd.choice([-1, 0, 1, 1])
            y += 1
            if not (0 <= x < w and 0 <= y < h):
                break
    # musgo no alto (onde a superfície olha pra cima)
    if moss > 0:
        nzv = noise2(w, h, 4, seed + 3, 2)
        up = (ny / n) < -0.05
        mm = mask & up & (nzv > 1 - moss) & ndimage.binary_erosion(mask, iterations=1)
        mm |= mask & (nzv > 1 - moss * 0.6) & (yy < h * 0.45)
        M = np.array(MOSS)
        mi = np.clip((li - 0.35) / 0.6 * (len(MOSS) - 1), 1, len(MOSS) - 2).astype(int)
        out[mm, :3] = M[mi[mm]]
        # bordinha do musgo
        lip = mask & ~mm & np.roll(mm, 1, 0)
        out[lip, :3] = M[0]
    # borda: escuro embaixo/direita, um tom abaixo em cima/esquerda
    down = mask & ~np.roll(mask, -1, 0)
    right = mask & ~np.roll(mask, -1, 1)
    up_e = mask & ~np.roll(mask, 1, 0)
    left = mask & ~np.roll(mask, 1, 1)
    out[down | right, :3] = R[0]
    tl = (up_e | left) & ~(down | right)
    out[tl, :3] = np.minimum(out[tl, :3], R[3])
    out[tl & (idx >= 4), :3] = R[3]
    return out


def from_pack(name, seed=0, flip=False, scale=1.0, angle=0, **kw):
    a = base.piece(name)
    m = base.mask_of(a)
    det = base.lum_of(a)
    if angle:
        m = ndimage.rotate(m.astype(float), angle, order=1, reshape=True) > 0.5
        det = None
    if scale != 1.0:
        m = ndimage.zoom(m.astype(float), scale, order=1) > 0.5
        det = ndimage.zoom(det, scale, order=1) if det is not None else None
    if flip:
        m = m[:, ::-1]
        det = det[:, ::-1] if det is not None else None
    m = ndimage.binary_opening(m, iterations=1) | ndimage.binary_erosion(m, iterations=0)
    ys, xs = np.nonzero(m)
    m = m[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    if det is not None:
        det = det[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    s = Spr(m.shape[1], m.shape[0])
    s.a = shade_rock(m, det, seed=seed, **kw)
    return s


PEDRAS = {
    # nome: (peça base, opções)
    'pedra': ('pedra', {}),
    'pedra2': ('pedra2', {'ramp': STONE_BLUE}),
    'pedra_musgo': ('pedra_musgo', {'moss': 0.45}),
    'pedregulho': ('pedregulho', {'ramp': STONE_WARM}),
    'menir': ('menir', {'moss': 0.3, 'facets': 5}),
    'pedra_pequena': ('pedra_pequena', {'facets': 3, 'cracks': 0}),
    'pedra3': ('pedra3', {}) if 'pedra3' in base.gen.P else ('pedra', {}),
}
