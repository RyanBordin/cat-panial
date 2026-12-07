# Ferramentas para desenhar os monstros quadro a quadro a partir de partes
# (corpo, cabeça, patas, asas). Cada monstro é uma função que recebe a
# animação e a fase (0..1) e desenha num Canvas com a origem nos pés, olhando
# pra direita: x cresce pra frente, y negativo é pra cima.
import math


def P(h):
    h = h.lstrip('#')
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


class Canvas:
    def __init__(self):
        self.px = {}

    def put(self, x, y, c):
        if c is not None:
            self.px[(int(round(x)), int(round(y)))] = c

    def get(self, x, y):
        return self.px.get((int(round(x)), int(round(y))))

    def rect(self, x0, y0, x1, y1, c):
        x0, x1 = sorted((int(round(x0)), int(round(x1))))
        y0, y1 = sorted((int(round(y0)), int(round(y1))))
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                self.put(x, y, c)

    def ellipse(self, cx, cy, rx, ry, c, dark=None, light=None, shade=0.34, hi=0.25):
        """Elipse cheia; `dark` nas linhas de baixo, `light` no alto."""
        if rx <= 0 or ry <= 0:
            return
        y0, y1 = math.floor(cy - ry), math.ceil(cy + ry)
        for y in range(y0, y1 + 1):
            dy = (y + 0.5 - cy) / ry if ry else 0
            if abs(dy) > 1:
                continue
            w = rx * math.sqrt(max(0.0, 1 - dy * dy))
            xa, xb = math.floor(cx - w + 0.5), math.ceil(cx + w - 0.5) - 1
            for x in range(xa, xb + 1):
                col = c
                rel = (y - (cy - ry)) / max(1e-6, 2 * ry)
                if dark is not None and rel > 1 - shade:
                    col = dark
                elif light is not None and rel < hi and abs(x - cx) < rx * 0.6:
                    col = light
                self.put(x, y, col)

    def line(self, x0, y0, x1, y1, c):
        x0, y0, x1, y1 = (int(round(v)) for v in (x0, y0, x1, y1))
        dx, dy = abs(x1 - x0), -abs(y1 - y0)
        sx, sy = (1 if x0 < x1 else -1), (1 if y0 < y1 else -1)
        err = dx + dy
        while True:
            self.put(x0, y0, c)
            if x0 == x1 and y0 == y1:
                break
            e2 = 2 * err
            if e2 >= dy:
                err += dy
                x0 += sx
            if e2 <= dx:
                err += dx
                y0 += sy

    def grid(self, ox, oy, rows, pal):
        for y, r in enumerate(rows):
            for x, ch in enumerate(r):
                if ch in pal:
                    self.put(ox + x, oy + y, pal[ch])

    def bounds(self):
        xs = [x for x, _ in self.px]
        ys = [y for _, y in self.px]
        return min(xs), min(ys), max(xs), max(ys)


def leg(cv, hx, hy, phase, length, c, stride=2.0, lift=1.5, knee=0):
    """Pata de 1 px saindo do quadril (hx, hy) até o chão (y=0), com o pé
    indo pra frente e pra trás e subindo na volta. `phase` 0..1."""
    a = phase * 2 * math.pi
    fx = hx + math.cos(a) * stride
    fy = min(0.0, -max(0.0, math.sin(a)) * lift)
    if knee:
        kx = (hx + fx) / 2 + knee
        ky = (hy + fy) / 2
        cv.line(hx, hy, kx, ky, c)
        cv.line(kx, ky, fx, fy, c)
    else:
        cv.line(hx, hy, fx, fy, c)


def wave(t, k=1.0, off=0.0):
    return math.sin((t * k + off) * 2 * math.pi)


def ease(t):
    return t * t * (3 - 2 * t)


# Quantos quadros cada animação tem (o jogo toca em loop as de movimento
# e uma vez as de golpe).
FRAMES = dict(parado=6, anda=8, prepara=6, ataque=6, dano=3, morre=8)


def poly(cv, pts, c):
    """Polígono cheio (pontos em ordem)."""
    ys = [p[1] for p in pts]
    for y in range(math.floor(min(ys)), math.ceil(max(ys)) + 1):
        yc = y + 0.5
        xs = []
        for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
            if (y0 <= yc < y1) or (y1 <= yc < y0):
                xs.append(x0 + (yc - y0) / (y1 - y0) * (x1 - x0))
        xs.sort()
        for a, b in zip(xs[::2], xs[1::2]):
            for x in range(math.floor(a + 0.5), math.ceil(b - 0.5)):
                cv.put(x, y, c)
        if not xs:
            continue
