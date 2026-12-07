# Troncos caídos em qualquer ângulo, tocos e galhos. Desenhados em 3D simples
# (cilindro em vista 3/4) e pintados com as rampas de madeira, sem contorno
# preto. As cores e a casca seguem o tronco comprado.
import math, random
import numpy as np
from scipy import ndimage
from arte import Spr, WOOD, RINGS, MOSS, noise2

L3 = np.array([-0.55, -0.45, 0.70])
L3 = L3 / np.linalg.norm(L3)
SQ = 0.72          # achatamento do chão (vista 3/4)


def _proj(gx, gy, z):
    return gx, gy * SQ - z


GROOVES = [0.35, 0.8, 1.25, 1.75, 2.2, 2.7]


def tronco(length, radius, ang_deg, seed=0, ramp=WOOD, rings=RINGS, moss=0.0, knots=2, broken_end=False):
    rr = random.Random(seed)
    a = math.radians(ang_deg)
    ax = np.array([math.cos(a), math.sin(a), 0.0])
    perp = np.array([-math.sin(a), math.cos(a), 0.0])
    up = np.array([0, 0, 1.0])
    size = int(length + radius * 4 + 8)
    W = H = size * 2
    cx, cy = W // 2, H // 2
    depth = np.full((H, W), -1e9)
    col = np.zeros((H, W), float)      # intensidade
    kind = np.zeros((H, W), int)       # 0 vazio, 1 casca, 2 corte
    tex = np.zeros((H, W), float)
    ring = np.zeros((H, W), float)
    bark_n = noise2(int(length * 4) + 8, 64, 3, seed, 2)
    knot_u = [rr.uniform(0.2, 0.8) * length for _ in range(knots)]
    knot_p = [rr.uniform(0.25, 0.75) * math.pi for _ in range(knots)]
    view = np.array([0, 0.6, 0.8])
    us = np.arange(-length / 2, length / 2, 0.2)
    phis = np.arange(-0.15, math.pi + 0.15, 0.04)
    for u in us:
        # tronco um pouco irregular
        rad = radius
        for phi in phis:
            n = math.cos(phi) * perp + math.sin(phi) * up
            p = ax * u + n * rad + up * radius
            sx, sy = _proj(p[0], p[1], p[2])
            X, Y = int(round(cx + sx)), int(round(cy + sy))
            d = p @ view
            if d > depth[Y, X]:
                depth[Y, X] = d
                li = n @ L3
                col[Y, X] = li
                kind[Y, X] = 1
                uu = u + length / 2
                t = 0.0
                for gi, gp in enumerate(GROOVES):
                    if abs(phi - gp) < 0.09 and bark_n[gi * 9 % 64, int(uu * 1.5) % bark_n.shape[1]] > 0.42:
                        t = -0.5
                for ku, kp in zip(knot_u, knot_p):
                    dd = (uu - ku) ** 2 + ((phi - kp) * rad) ** 2
                    if dd < 2.2:
                        t = -0.5 if dd > 0.9 else 0.25
                tex[Y, X] = t
    # cortes (as duas pontas)
    for sgn in (-1, 1):
        nrm = ax * sgn
        if nrm @ view < -0.05:
            continue
        for rr_ in np.arange(0, radius + 0.01, 0.2):
            for th in np.arange(0, math.tau, 0.03):
                n2 = math.cos(th) * perp + math.sin(th) * up
                p = ax * sgn * length / 2 + n2 * rr_ + up * radius
                sx, sy = _proj(p[0], p[1], p[2])
                X, Y = int(round(cx + sx)), int(round(cy + sy))
                d = p @ view + 0.5
                if d > depth[Y, X]:
                    depth[Y, X] = d
                    kind[Y, X] = 2
                    col[Y, X] = nrm @ L3
                    ring[Y, X] = rr_ / radius
    m = kind > 0
    m = ndimage.binary_closing(m, iterations=1) & m | m
    ys, xs = np.nonzero(m)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    R = np.array(ramp)
    RG = np.array(rings)
    out = np.zeros((H, W, 4), np.uint8)
    nR = len(ramp)
    bark = kind == 1
    # faixas: sombra, meio, luz, brilho
    band = np.digitize(col, [0.05, 0.4, 0.72, 0.9]) + 1
    band = band + np.where(tex < -0.3, -1, 0) + np.where(tex > 0.2, 1, 0)
    out[bark, :3] = R[np.clip(band[bark], 1, nR - 1)]
    cut = kind == 2
    if cut.any():
        rq = ring[cut] * radius
        ri = np.where((np.floor(rq / 1.7) % 2) == 0, 3, 2)
        ri = np.where(rq < 0.8, 1, ri)
        cc = RG[np.clip(ri, 0, len(rings) - 1)]
        cc = np.where((rq > radius - 1.0)[:, None], R[3], cc)
        out[cut, :3] = cc
    out[m, 3] = 255
    # musgo no alto
    if moss > 0:
        nz = noise2(W, H, 3, seed + 5, 2)
        top = bark & (col > 0.55) & (nz > 1 - moss)
        M = np.array(MOSS)
        out[top, :3] = M[np.clip((col[top] * 5).astype(int), 2, 4)]
    # borda escura embaixo/direita
    down = m & ~np.roll(m, -1, 0)
    side = m & ~np.roll(m, -1, 1)
    out[down | side, :3] = R[0]
    s = Spr(x1 - x0, y1 - y0)
    s.a = out[y0:y1, x0:x1].copy()
    s.ox, s.oy = cx - x0, cy - y0 + int(radius * 0.3)
    return s


def toco(radius=7, height=7, seed=0, ramp=WOOD, rings=RINGS, moss=0.25, roots=4):
    """Toco: cilindro em pé com o corte em cima e raízes."""
    rr = random.Random(seed)
    W, H = int(radius * 4 + 14), int(height + radius * 3 + 14)
    cx, base_y = W // 2, H - 8
    depth = np.full((H, W), -1e9)
    out = np.zeros((H, W, 4), np.uint8)
    R, RG = np.array(ramp), np.array(rings)
    nR = len(ramp)
    tex = noise2(64, 64, 3, seed, 2)
    m = np.zeros((H, W), bool)
    # raízes (antes, atrás do tronco)
    for i in range(roots):
        a = rr.uniform(0.1, math.pi - 0.1) if i else rr.uniform(0, math.pi)
        a = math.pi * (i + 0.5) / roots + rr.uniform(-0.2, 0.2)
        ln = radius * rr.uniform(0.9, 1.4)
        for t in np.arange(0, 1, 0.02):
            rx = math.cos(a) * (radius * 0.8 + ln * t)
            ry = math.sin(a) * (radius * 0.8 + ln * t) * SQ
            z = (1 - t) * 3
            th = (1 - t) * 2.2 + 0.6
            for dz in np.arange(0, th, 0.5):
                X, Y = int(round(cx + rx)), int(round(base_y + ry - z - dz))
                if 0 <= X < W and 0 <= Y < H:
                    d = ry
                    if d > depth[Y, X]:
                        depth[Y, X] = d
                        li = 0.3 + 0.5 * (dz / th) - 0.2 * math.cos(a)
                        out[Y, X, :3] = R[int(np.clip(1 + li * (nR - 2), 1, nR - 2))]
                        m[Y, X] = True
    # corpo
    for z in np.arange(0, height, 0.4):
        for th in np.arange(0, math.pi, 0.02):
            rad = radius * (1 + 0.15 * max(0, 1 - z / 3))
            nx, ny = math.cos(th), math.sin(th)
            X = int(round(cx + nx * rad))
            Y = int(round(base_y + ny * rad * SQ - z))
            d = ny * rad + 10
            if 0 <= X < W and 0 <= Y < H and d > depth[Y, X]:
                depth[Y, X] = d
                li = -0.55 * nx - 0.45 * ny * 0.3 + 0.35
                g = tex[int(th * 20) % 64, int(z * 3) % 64]
                groove = math.sin(th * radius * 2.5 + g * 4) > 0.7
                li += -0.25 if groove else (g - 0.5) * 0.3
                out[Y, X, :3] = R[int(np.clip(1 + li * (nR - 2), 1, nR - 1))]
                m[Y, X] = True
    # corte em cima
    topy = base_y - height
    for rr_ in np.arange(0, radius + 0.01, 0.2):
        for th in np.arange(0, math.tau, 0.02):
            X = int(round(cx + math.cos(th) * rr_))
            Y = int(round(topy + math.sin(th) * rr_ * SQ))
            q = rr_ / radius
            if q > 0.88:
                c = R[3] if math.sin(th) < 0 else R[2]
            else:
                c = RG[3] if (math.floor(rr_ / 1.7) % 2) == 0 else RG[2]
                if rr_ < 0.8:
                    c = RG[1]
            out[Y, X, :3] = c
            m[Y, X] = True
    # rachadura no corte
    for i in range(int(radius * 0.7)):
        X = int(cx + i * 0.6)
        Y = int(round(topy - 1 + i * 0.35))
        if m[Y, X]:
            out[Y, X, :3] = RG[0]
    if moss > 0:
        nz = noise2(W, H, 3, seed + 9, 2)
        mm = m & (nz > 1 - moss) & (np.mgrid[0:H, 0:W][0] > topy + radius * SQ)
        M = np.array(MOSS)
        out[mm, :3] = M[3]
        out[mm & (nz > 1 - moss * 0.5), :3] = M[4]
    out[m, 3] = 255
    down = m & ~np.roll(m, -1, 0)
    side = m & (~np.roll(m, -1, 1))
    out[down | side, :3] = R[0]
    s = Spr(W, H, cx, base_y)
    s.a = out
    return s.trim()


def galho(length, ang_deg, seed=0, ramp=WOOD, leaves=None, twigs=3):
    """Galho caído: linha grossa de 2 px com raminhos (e folhinhas)."""
    rr = random.Random(seed)
    W = H = int(length * 2 + 12)
    cx, cy = W // 2, H // 2
    out = np.zeros((H, W, 4), np.uint8)
    R = np.array(ramp)
    a = math.radians(ang_deg)
    pts = []
    x, y = cx - math.cos(a) * length / 2, cy - math.sin(a) * length / 2 * SQ
    bend = rr.uniform(-0.04, 0.04)
    for i in range(int(length)):
        pts.append((x, y))
        a += bend
        x += math.cos(a)
        y += math.sin(a) * SQ
    def dot(X, Y, c):
        X, Y = int(round(X)), int(round(Y))
        if 0 <= X < W and 0 <= Y < H:
            out[Y, X, :3] = c
            out[Y, X, 3] = 255
    for i, (x, y) in enumerate(pts):
        dot(x, y + 1, R[1])
        dot(x, y, R[4] if i % 5 else R[3])
    for t in range(twigs):
        i = rr.randrange(len(pts) // 5, len(pts) - 2)
        x, y = pts[i]
        b = a + rr.choice([-1, 1]) * rr.uniform(0.6, 1.0)
        for j in range(rr.randrange(3, 6)):
            x += math.cos(b); y += math.sin(b) * SQ
            dot(x, y, R[3])
        if leaves:
            L = np.array(leaves)
            dot(x, y, L[4]); dot(x + 1, y, L[3]); dot(x, y + 1, L[2])
    s = Spr(W, H, cx, cy)
    s.a = out
    return s.trim()
