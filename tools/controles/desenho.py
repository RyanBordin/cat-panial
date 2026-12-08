"""Os dois controles da tela de Controles (Xbox e PlayStation), em pixel art.
Proporções das referências (contorno, tamanho dos botões). Arte nossa, sem marcas.

Saída: grade de cores + grade de peças (para acender o botão escolhido).
"""
import sys
from PIL import Image, ImageDraw

W, H = 104, 66
OUT = None
INKL = (16, 12, 20)
PARTS = ["", "A", "B", "X", "Y", "LB", "RB", "LT", "RT", "L3", "R3",
         "START", "BACK", "UP", "DOWN", "LEFT", "RIGHT"]
PID = {n: i for i, n in enumerate(PARTS)}
WHITE = (255, 255, 255)
FD = 7


def lerp(a, b, t):
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))


def shade(c, f):
    return tuple(max(0, min(255, int(v * f))) for v in c)


class Pic:
    def __init__(self):
        self.c = [[OUT] * W for _ in range(H)]
        self.p = [[0] * W for _ in range(H)]
        self.g = set()

    def put(self, x, y, col, part=None):
        if 0 <= x < W and 0 <= y < H:
            self.c[y][x] = col
            if part is not None:
                self.p[y][x] = PID[part]


def mask_poly(pts):
    im = Image.new("1", (W, H), 0)
    ImageDraw.Draw(im).polygon(pts, fill=1)
    px = im.load()
    return {(x, y) for y in range(H) for x in range(W) if px[x, y]}


def disk(cx, cy, d):
    """Disco de diâmetro d (inteiro), centrado no pixel cx (d ímpar) ou
    entre pixels (d par)."""
    r = d / 2
    ox = cx + (0.5 if d % 2 else 0)
    oy = cy + (0.5 if d % 2 else 0)
    s = set()
    for y in range(int(oy - r) - 1, int(oy + r) + 2):
        for x in range(int(ox - r) - 1, int(ox + r) + 2):
            if (x + .5 - ox) ** 2 + (y + .5 - oy) ** 2 <= r * r - 0.3 * r:
                s.add((x, y))
    return s


def rect(x0, y0, w, h, cut=1):
    s = set()
    for y in range(y0, y0 + h):
        for x in range(x0, x0 + w):
            cx = min(x - x0, x0 + w - 1 - x)
            cy = min(y - y0, y0 + h - 1 - y)
            if cx + cy >= cut:
                s.add((x, y))
    return s


def paint(pic, s, base, light=None, dark=None, part=None, outline=True,
          dark_rows=1, light_rows=1, side_dark=False):
    light = light or lerp(base, WHITE, .3)
    dark = dark or shade(base, .65)
    for x, y in s:
        if any((x, y - k) not in s for k in range(1, light_rows + 1)):
            col = light
        elif any((x, y + k) not in s for k in range(1, dark_rows + 1)):
            col = dark
        elif side_dark and ((x - 1, y) not in s or (x + 1, y) not in s):
            col = dark
        else:
            col = base
        pic.put(x, y, col, part)
    if outline:
        for x, y in s:
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                q = (x + dx, y + dy)
                if q not in s and 0 <= q[0] < W and 0 <= q[1] < H:
                    pic.put(q[0], q[1], INKL, part if pic.p[q[1]][q[0]] == 0 else None)


def glyph(pic, cx, cy, rows, col, part):
    h, w = len(rows), len(rows[0])
    for j, row in enumerate(rows):
        for i, ch in enumerate(row):
            if ch == "#":
                p = (cx - w // 2 + i, cy - h // 2 + j)
                pic.put(p[0], p[1], col, part)
                if part:
                    pic.g.add(p)


LETTERS = {"A": [".#.", "###", "#.#"], "B": ["##.", "###", "##."],
           "X": ["#.#", ".#.", "#.#"], "Y": ["#.#", ".#.", ".#."]}
SYMBOLS = {"A": ["#.#", ".#.", "#.#"], "B": [".#.", "#.#", ".#."],
           "X": ["###", "#.#", "###"], "Y": [".#.", "#.#", "###"]}


def face(pic, cx, cy, part, base, ink, style):
    paint(pic, disk(cx, cy, FD), base, part=part)
    g = LETTERS[part] if style == "xbox" else SYMBOLS[part]
    glyph(pic, cx, cy, g, ink, part)


def stick(pic, cx, cy, d, well, cap, part):
    paint(pic, disk(cx, cy, d), well, dark=shade(well, .8), light=shade(well, .8))
    inner = disk(cx, cy, d - 4)
    paint(pic, inner, cap, part=part, outline=True)
    # Concavidade: um anel mais escuro no meio da cabeça.
    for p in disk(cx, cy, d - 8):
        pic.put(*p, shade(cap, .82), part)


def dpad(pic, cx, cy, ring, col, well=None):
    if well:
        paint(pic, disk(cx, cy, 13), well, dark=shade(well, .85), light=shade(well, .85))
    a = 1  # meia largura do braço (braço de 3)
    n = 4
    cross = {(x, y) for x in range(cx - n, cx + n + 1) for y in range(cy - a, cy + a + 1)} | \
            {(x, y) for x in range(cx - a, cx + a + 1) for y in range(cy - n, cy + n + 1)}
    paint(pic, cross, col)
    for x, y in cross:
        dx, dy = x - cx, y - cy
        if abs(dx) <= a and abs(dy) <= a:
            continue
        part = ("UP" if dy < 0 else "DOWN") if abs(dy) > abs(dx) else ("LEFT" if dx < 0 else "RIGHT")
        pic.p[y][x] = PID[part]
    pic.put(cx, cy, shade(col, .7))


def mirror_pts(pts, cx):
    return [(2 * cx - x, y) for x, y in reversed(pts)]


def body_poly(half, cx):
    return half + mirror_pts(half, cx)


def xbox():
    pic = Pic()
    ox, oy = 6, 6  # o corpo (92 x 57 da referência) começa aqui
    T = lambda pts: [(x + ox, y + oy) for x, y in pts]
    cx = 46 + ox
    body = (52, 52, 58)
    # Gatilhos: atrás dos ombros, saindo para cima e para fora.
    for side, (tp, bp) in ((0, ("LT", "LB")), (1, ("RT", "RB"))):
        m = (lambda pts: pts) if side == 0 else (lambda pts: [(2 * cx - x, y) for x, y in pts])
        trig = mask_poly(m(T([(-3, 0), (1, -6), (17, -6), (21, -3), (19, 2), (1, 5)])))
        paint(pic, trig, (70, 70, 80), part=tp, dark_rows=2)
        bump = mask_poly(m(T([(12, 3), (16, 0), (30, 0), (32, 3), (30, 5), (12, 6)])))
        paint(pic, bump, (40, 40, 46), light=(74, 74, 84), part=bp)
    half = [(46, 2), (18, 2), (15, 3), (13, 5), (12, 8), (10, 10), (8, 15), (6, 19),
            (4, 25), (2, 31), (0, 38), (0, 49), (2, 53), (5, 56), (10, 56), (13, 53),
            (19, 47), (25, 42)]
    s = mask_poly(T(body_poly(half, 46)))
    paint(pic, s, body, light=(86, 86, 96), dark=(30, 30, 36), dark_rows=3, side_dark=True)
    # Face de cima levemente mais clara (como a referência escura).
    top = mask_poly(T([(14, 6), (78, 6), (82, 14), (76, 30), (16, 30), (10, 14)]))
    for p in top & s:
        if pic.c[p[1]][p[0]] == body:
            pic.put(*p, (60, 60, 68))
    # Placa do botão do meio (o trapézio do topo).
    plate = mask_poly(T([(31, 3), (61, 3), (55, 12), (37, 12)]))
    paint(pic, plate, (44, 44, 50), light=(44, 44, 50), dark=(36, 36, 42))
    paint(pic, disk(46 + ox, 7 + oy, 6), (72, 72, 82))
    glyph(pic, 46 + ox, 7 + oy, ["#.#", ".#.", "###"], (232, 188, 110), None)  # patinha
    stick(pic, 21 + ox, 17 + oy, 15, (34, 34, 40), (74, 74, 84), "L3")
    dpad(pic, 33 + ox, 33 + oy, None, (62, 62, 70), well=(36, 36, 42))
    stick(pic, 58 + ox, 33 + oy, 15, (34, 34, 40), (74, 74, 84), "R3")
    paint(pic, disk(38 + ox, 18 + oy, 4), (82, 82, 92), part="BACK")
    paint(pic, disk(53 + ox, 18 + oy, 4), (82, 82, 92), part="START")
    XC = (40, 40, 46)
    face(pic, 74 + ox, 10 + oy, "Y", XC, (240, 204, 80), "xbox")
    face(pic, 66 + ox, 18 + oy, "X", XC, (90, 150, 240), "xbox")
    face(pic, 82 + ox, 18 + oy, "B", XC, (238, 86, 78), "xbox")
    face(pic, 74 + ox, 26 + oy, "A", XC, (110, 210, 100), "xbox")
    return pic


def ps():
    pic = Pic()
    sc = 1.6
    ox, oy = 6, 6
    T = lambda pts: [(x * sc + ox, y * sc + oy) for x, y in pts]
    P = lambda x, y: (int(round(x * sc + ox)), int(round(y * sc + oy)))
    cxr = 28.5
    body = (110, 98, 140)
    for side, (tp, bp) in ((0, ("LT", "LB")), (1, ("RT", "RB"))):
        m = (lambda pts: pts) if side == 0 else (lambda pts: [(2 * cxr - x, y) for x, y in pts])
        trig = mask_poly(T(m([(3, 0), (5.5, -3.5), (14, -3.5), (16, -1.5), (15, 2), (4, 3)])))
        paint(pic, trig, (60, 78, 120), part=tp, dark_rows=2)
        bump = mask_poly(T(m([(9, 1), (10, 0), (17, 0), (18.5, 1.5), (18.5, 3.5), (9, 3.5)])))
        paint(pic, bump, (44, 60, 96), light=(70, 90, 136), part=bp)
    half = [(28.5, 5), (19, 5), (17.5, 3), (9.5, 3), (8, 5), (6, 8), (5, 11), (4, 14),
            (3, 18), (2, 22), (1, 26), (1, 29), (3, 32), (6, 34), (10, 34), (13, 31),
            (14.5, 28), (15.5, 25), (17, 24), (22, 23)]
    s = mask_poly(T(body_poly(half, cxr)))
    paint(pic, s, body, light=(146, 132, 180), dark=(72, 62, 100), dark_rows=3, side_dark=True)
    # As duas "asas" mais claras onde ficam direcional e botões.
    for c in (P(13, 10.5), P(44, 10.5)):
        for p in disk(c[0], c[1], 21) & s:
            if pic.c[p[1]][p[0]] == body:
                pic.put(*p, (126, 112, 160))
    # Painel do meio.
    x0, y0 = P(21, 7)
    x1, y1 = P(35.5, 16.5)
    paint(pic, rect(x0, y0, x1 - x0, y1 - y0, 2), (98, 88, 128), light=(98, 88, 128),
          dark=(86, 78, 116))
    dpad(pic, *P(13, 10.5), None, (60, 78, 120), well=(92, 80, 122))
    stick(pic, *P(19.5, 21), 15, (60, 52, 84), (60, 78, 120), "L3")
    stick(pic, *P(37.5, 21), 15, (60, 52, 84), (60, 78, 120), "R3")
    paint(pic, rect(36, 18, 3, 4, 1), (60, 78, 120), part="BACK")
    paint(pic, rect(64, 18, 3, 4, 1), (60, 78, 120), part="START")
    c = P(28.5, 19)
    paint(pic, disk(c[0], c[1], 4), (196, 204, 224))
    fc = P(44, 10.5)
    fc = (fc[0] + 2, fc[1])
    cap = (84, 74, 114)
    face(pic, fc[0], fc[1] - 7, "Y", cap, (120, 210, 150), "ps")
    face(pic, fc[0] - 7, fc[1], "X", cap, (240, 150, 210), "ps")
    face(pic, fc[0] + 7, fc[1], "B", cap, (246, 108, 108), "ps")
    face(pic, fc[0], fc[1] + 7, "A", cap, (130, 180, 250), "ps")
    return pic


HOTC = (0xe8, 0x89, 0x3f)


def render(pic, lit=(), scale=4, bg=(43, 33, 53)):
    img = Image.new("RGB", (W * scale, H * scale), bg)
    px = img.load()
    for y in range(H):
        for x in range(W):
            c = pic.c[y][x]
            if c is None:
                continue
            on = PARTS[pic.p[y][x]] in lit
            if on and (x, y) in pic.g:
                c = (26, 20, 32)
            elif on and c != INKL:
                lum = (c[0] * 3 + c[1] * 6 + c[2]) / 2550
                c = lerp(shade(HOTC, .55), lerp(HOTC, (255, 240, 200), .6), min(1, .35 + lum * 1.4))
            for j in range(scale):
                for i in range(scale):
                    px[x * scale + i, y * scale + j] = c
    return img


def draw(style):
    return xbox() if style == "xbox" else ps()


if __name__ == "__main__":
    a, b = render(xbox()), render(ps())
    c = Image.new("RGB", (a.width * 2 + 20, a.height), (0, 0, 0))
    c.paste(a, (0, 0)); c.paste(b, (a.width + 20, 0))
    c.save(sys.argv[1])
