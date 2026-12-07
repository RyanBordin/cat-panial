# Moitas e copas de árvore feitas de tufos (bolinhas de folhas). Cada tufo
# tem luz própria, então a copa pode balançar tufo a tufo: vento (devagar,
# sempre) e sacudida (quando o gato passa por dentro).
import math, random
import numpy as np
from scipy import ndimage
from arte import Spr, LEAF, LIGHT, WOOD, noise2


class Tufo:
    def __init__(self, x, y, r, tone=0.0):
        self.x, self.y, self.r, self.tone = x, y, r, tone


def tufos_para(mask, seed, rmin=3.0, rmax=5.0, density=1.0):
    """Tufos que cobrem a máscara (forma da peça comprada)."""
    rr = random.Random(seed)
    h, w = mask.shape
    ys, xs = np.nonzero(mask)
    cov = np.zeros_like(mask)
    tufos = []
    yy, xx = np.mgrid[0:h, 0:w]
    dt = ndimage.distance_transform_edt(np.pad(mask, 1))[1:-1, 1:-1]
    for _ in range(4000):
        left = mask & ~cov
        if left.sum() < mask.sum() * 0.01:
            break
        ly, lx = np.nonzero(left)
        i = rr.randrange(len(lx))
        x, y = lx[i], ly[i]
        r = min(rmax, max(rmin, dt[y, x] + rr.uniform(0.5, 2.0))) * rr.uniform(0.85, 1.1)
        # puxa o centro pra dentro da forma
        tufos.append(Tufo(x + rr.uniform(-0.5, 0.5), y + rr.uniform(-0.3, 0.6), r, rr.uniform(-0.08, 0.08)))
        cov |= (xx - x) ** 2 + (yy - y) ** 2 <= (r * 0.8) ** 2
    return tufos


def render_copa(tufos, w, h, ramp=LEAF, offsets=None, base_y=None, seed=0, extras=None, ao=0.25, rim=True):
    """Desenha os tufos (de trás pra frente). offsets[i] = (dx, dy)."""
    R = np.array(ramp)
    n = len(ramp)
    out = np.zeros((h, w, 4), np.uint8)
    owner = -np.ones((h, w), int)
    order = sorted(range(len(tufos)), key=lambda i: tufos[i].y)
    yy, xx = np.mgrid[0:h, 0:w]
    base_y = h - 1 if base_y is None else base_y
    top = min(t.y - t.r for t in tufos)
    tex = noise2(w + 8, h + 8, 2, seed + 11, 1)
    # volume da copa inteira (uma bola grande), pra ler como um só objeto
    allx = [t.x for t in tufos]; ally = [t.y for t in tufos]
    gx0, gx1 = min(t.x - t.r for t in tufos), max(t.x + t.r for t in tufos)
    gy0, gy1 = min(t.y - t.r for t in tufos), max(t.y + t.r for t in tufos)
    gcx, gcy, grx, gry = (gx0 + gx1) / 2, (gy0 + gy1) / 2, (gx1 - gx0) / 2, (gy1 - gy0) / 2
    gnx, gny = (xx - gcx) / grx, (yy - gcy) / gry
    gz = np.sqrt(np.clip(1 - gnx ** 2 - gny ** 2, 0.05, 1))
    glob = gnx * LIGHT[0] + gny * LIGHT[1] + gz * LIGHT[2]
    for i in order:
        t = tufos[i]
        dx, dy = offsets[i] if offsets is not None else (0, 0)
        cx, cy = t.x + dx, t.y + dy
        r = t.r
        d2 = ((xx - cx) / r) ** 2 + ((yy - cy) / (r * 0.92)) ** 2
        m = d2 <= 1.0
        if not m.any():
            continue
        z = np.sqrt(np.clip(1 - d2, 0, 1))
        nx, ny = (xx - cx) / r, (yy - cy) / r
        li = nx * LIGHT[0] + ny * LIGHT[1] + z * LIGHT[2]
        # sombra de baixo (tufos perto do chão mais escuros)
        hfac = np.clip((cy - top) / max(1, base_y - top), 0, 1)
        li = li - hfac * ao + t.tone
        # textura de folhinhas: um tom acima em pontinhos no lado da luz
        tx = tex[(yy - int(round(dy))) % (h + 8), (xx - int(round(dx))) % (w + 8)]
        li = li * 0.6 + glob * 0.55
        li = li + (tx - 0.5) * 0.12
        k = np.clip((li - 0.05) / 1.0, 0, 0.999) ** 1.1
        idx = 1 + (k * (n - 1)).astype(int)
        idx = np.clip(idx, 1, n - 1)
        # beirada de baixo do tufo: escura (separa um tufo do outro)
        if rim:
            edge = m & (d2 > 0.55) & (ny > 0.2)
            idx[edge] = np.maximum(1, np.minimum(idx[edge], 2))
        out[m, :3] = R[idx[m]]
        out[m, 3] = 255
        owner[m] = i
    msk = out[:, :, 3] > 0
    # contorno: o tom mais escuro embaixo e dos lados
    down = msk & ~np.roll(msk, -1, 0)
    side = msk & (~np.roll(msk, -1, 1) | ~np.roll(msk, 1, 1))
    out[down, :3] = R[0]
    sd = side & ~down
    out[sd, :3] = np.minimum(out[sd, :3], R[1])
    if extras:
        for ex in extras:
            ex(out, owner, offsets)
    return out, owner


def mancha_flores(tufos, seed, cols, n=8, shape='flor'):
    """Florzinhas presas em tufos (andam junto com eles)."""
    rr = random.Random(seed)
    pts = []
    for _ in range(n):
        i = rr.randrange(len(tufos))
        t = tufos[i]
        a = rr.uniform(0, math.tau)
        rad = rr.uniform(0.1, 0.65) * t.r
        pts.append((i, math.cos(a) * rad, math.sin(a) * rad * 0.9 - 0.5))

    def draw(out, owner, offsets):
        h, w = owner.shape
        for i, ox, oy in pts:
            t = tufos[i]
            dx, dy = offsets[i] if offsets is not None else (0, 0)
            x, y = int(round(t.x + dx + ox)), int(round(t.y + dy + oy))
            if not (1 <= x < w - 1 and 1 <= y < h - 1) or owner[y, x] != i:
                continue
            c0, c1, c2 = cols  # sombra, cor, miolo/brilho
            if shape == 'flor':
                for X, Y in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                    if owner[Y, X] >= 0:
                        out[Y, X, :3] = c1
                out[y + 1, x, :3] = c0 if owner[y + 1, x] >= 0 else out[y + 1, x, :3]
                out[y, x, :3] = c2
            elif shape == 'fruta':
                for X, Y in ((x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)):
                    if 0 <= X < w and 0 <= Y < h and owner[Y, X] >= 0:
                        out[Y, X, :3] = c1
                if y + 1 < h and x + 1 < w:
                    out[y + 1, x + 1, :3] = c0
                out[y, x, :3] = c2
            else:  # ponto
                out[y, x, :3] = c1
                if owner[y - 1, x] >= 0:
                    out[y - 1, x, :3] = c2
    return draw


# --- movimento ---------------------------------------------------------------
def vento(tufos, base_y, top, f, n=16, amp=1.0, seed=0):
    """Balanço lento: o alto da copa vai e volta 1 px."""
    rr = random.Random(seed)
    ph = [rr.uniform(0, 0.25) for _ in tufos]
    off = []
    for i, t in enumerate(tufos):
        hf = np.clip((base_y - t.y) / max(1, base_y - top), 0, 1) ** 1.3
        s = math.sin(math.tau * (f / n + ph[i] * hf))
        off.append((round(amp * hf * s * 1.2 + 0.0001), 0))
    return off


def sacode(tufos, base_y, top, f, n=12, amp=3.0, seed=0, lado=1):
    """Sacudida que vai morrendo (gato passou). lado = de onde veio o empurrão."""
    rr = random.Random(seed)
    ph = [rr.uniform(-0.6, 0.6) for _ in tufos]
    off = []
    t_ = f / n
    env = math.exp(-3.2 * t_)
    for i, t in enumerate(tufos):
        hf = np.clip((base_y - t.y) / max(1, base_y - top), 0.15, 1)
        s = math.sin(math.tau * (t_ * 2.4) + ph[i] * 0.5)
        dx = lado * amp * env * hf * (s if f else 0.6)
        dy = -abs(env * hf * math.sin(math.tau * t_ * 2.4 + ph[i])) * 0.8
        off.append((round(dx), round(dy)))
    return off


def tufos_domo(mask, seed, r=4.5, step=0.95, jitter=0.6, shrink_top=0.8):
    """Tufos em fileiras (como as moitas desenhadas à mão): cada fileira é uma
    faixa de bolinhas, as de baixo na frente."""
    rr = random.Random(seed)
    ys, xs = np.nonzero(mask)
    y0, y1 = ys.min(), ys.max()
    tufos = []
    rows = max(1, int(round((y1 - y0 + 1 - r) / (r * step))))
    for j in range(rows + 1):
        fy = j / max(1, rows)
        rad = r * (shrink_top + (1 - shrink_top) * fy) * rr.uniform(0.92, 1.08)
        y = y0 + rad * 0.9 + (y1 - y0 - rad * 1.7) * fy
        row = np.nonzero(mask[int(round(min(y1, max(y0, y))))])[0]
        if len(row) == 0:
            continue
        x0, x1 = row.min() + rad * 0.8, row.max() - rad * 0.8
        n = max(1, int(round((x1 - x0) / (rad * 1.35))) + 1)
        off = rr.uniform(-0.5, 0.5)
        for i in range(n):
            x = x0 + (x1 - x0) * ((i + 0.5 + off * 0.3) / n if n > 1 else 0.5) if n > 1 else (x0 + x1) / 2
            if n > 1:
                x = x0 + (x1 - x0) * i / (n - 1)
            tufos.append(Tufo(x + rr.uniform(-jitter, jitter), y + rr.uniform(-jitter, jitter) * 0.6,
                              rad * rr.uniform(0.95, 1.08), rr.uniform(-0.05, 0.05)))
    return tufos


def flores_visiveis(tufos, img_owner, seed, cols, n=8, shape='flor', margin=1):
    """Escolhe pontos onde o tufo aparece (no quadro parado) e prende neles."""
    rr = random.Random(seed)
    h, w = img_owner.shape
    inner = ndimage.binary_erosion(img_owner >= 0, iterations=margin + 1)
    ys, xs = np.nonzero(inner)
    pts = []
    tries = 0
    while len(pts) < n and tries < 500 and len(xs):
        tries += 1
        k = rr.randrange(len(xs))
        x, y = xs[k], ys[k]
        if any(abs(x - px) + abs(y - py) < 4 for _, _, _, px, py in pts):
            continue
        i = img_owner[y, x]
        pts.append((i, x - tufos[i].x, y - tufos[i].y, x, y))
    pts = [(i, ox, oy) for i, ox, oy, _, _ in pts]
    base = mancha_flores(tufos, seed, cols, 0, shape)

    def draw(out, owner, offsets):
        for i, ox, oy in pts:
            t = tufos[i]
            dx, dy = offsets[i] if offsets is not None else (0, 0)
            x, y = int(round(t.x + dx + ox)), int(round(t.y + dy + oy))
            if not (1 <= x < w - 1 and 1 <= y < h - 1) or owner[y, x] < 0:
                continue
            c0, c1, c2 = cols
            if shape == 'flor':
                for X, Y in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                    if owner[Y, X] >= 0:
                        out[Y, X, :3] = c1
                if owner[y + 1, x] >= 0:
                    out[y + 1, x, :3] = c0
                out[y, x, :3] = c2
            elif shape == 'fruta':
                for X, Y in ((x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)):
                    if X < w and Y < h and owner[Y, X] >= 0:
                        out[Y, X, :3] = c1
                if owner[y + 1, x + 1] >= 0:
                    out[y + 1, x + 1, :3] = c0
                out[y, x, :3] = c2
            elif shape == 'botao':
                out[y, x, :3] = c1
                out[y, x + 1, :3] = c0 if owner[y, x + 1] >= 0 else out[y, x + 1, :3]
                if owner[y - 1, x] >= 0:
                    out[y - 1, x, :3] = c2
    return draw


def render_bandas(tufos, w, h, ramp=LEAF, offsets=None, extras=None, base_tone=None, flecks=True, seed=0):
    """Estilo limpo (como as moitas compradas): cada tufo tem 3 tons, corpo,
    tampa clara no alto à esquerda e beirada escura embaixo; as fileiras de
    trás são mais claras (pegam mais luz)."""
    R = np.array(ramp)
    n = len(ramp)
    out = np.zeros((h, w, 4), np.uint8)
    owner = -np.ones((h, w), int)
    order = sorted(range(len(tufos)), key=lambda i: tufos[i].y)
    yy, xx = np.mgrid[0:h, 0:w]
    ys = [t.y for t in tufos]
    y0, y1 = min(ys), max(ys)
    rr = random.Random(seed)
    fl = {i: [(rr.uniform(-0.5, 0.3), rr.uniform(-0.6, 0.0)) for _ in range(2)] for i in range(len(tufos))}
    for i in order:
        t = tufos[i]
        dx, dy = offsets[i] if offsets is not None else (0, 0)
        cx, cy, r = t.x + dx, t.y + dy, t.r
        d2 = ((xx - cx) / r) ** 2 + ((yy - cy) / (r * 0.9)) ** 2
        m = d2 <= 1.0
        if not m.any():
            continue
        fy = (t.y - y0) / max(1, y1 - y0)
        tone = base_tone(fy) if base_tone else int(round(n - 2.6 - fy * 2.2 + t.tone * 10))
        tone = max(2, min(n - 2, tone))
        idx = np.full((h, w), tone)
        nx, ny = (xx - cx) / r, (yy - cy) / (r * 0.9)
        cap = m & ((nx + 0.25) ** 2 + (ny + 0.4) ** 2 < 0.42)
        hi = m & ((nx + 0.3) ** 2 + (ny + 0.55) ** 2 < 0.07)
        rim = m & (d2 > 0.5) & (ny > 0.15)
        idx[cap] = tone + 1
        idx[hi] = min(n - 1, tone + 2)
        idx[rim] = tone - 1
        out[m, :3] = R[idx[m]]
        out[m, 3] = 255
        owner[m] = i
        if flecks:
            for fx, fy_ in fl[i]:
                X, Y = int(round(cx + fx * r)), int(round(cy + fy_ * r))
                if 0 <= X < w and 0 <= Y < h and m[Y, X]:
                    out[Y, X, :3] = R[min(n - 1, tone + 2)]
                    if X + 1 < w and m[Y, X + 1]:
                        out[Y, X + 1, :3] = R[min(n - 1, tone + 1)]
    msk = out[:, :, 3] > 0
    down = msk & ~np.roll(msk, -1, 0)
    side = msk & (~np.roll(msk, -1, 1) | ~np.roll(msk, 1, 1))
    out[down, :3] = R[0]
    sd = side & ~down
    out[sd, :3] = np.minimum(out[sd, :3], R[1])
    if extras:
        for ex in extras:
            ex(out, owner, offsets)
    return out, owner
