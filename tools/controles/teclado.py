"""O teclado (65%: o 60% com as setas) e o mouse da aba "Teclado e mouse",
no mesmo estilo dos controles. Cada pixel guarda a tecla (o código virtual
do Windows) a que pertence, para acender a tecla escolhida.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from desenho import lerp, shade, INKL  # noqa: E402

W, H = 104, 66
U = 6  # uma tecla comum

CAIXA = (58, 54, 66)
CAIXA_LUZ = (88, 84, 98)
CAIXA_SOMBRA = (36, 33, 42)
TAMPA = (233, 220, 203)    # as teclinhas da interface (0xe9dccb)
TAMPA_LUZ = (250, 244, 232)
LADO = (168, 154, 140)     # 0xa89a8c
TAMPA_ESCURA = (150, 140, 160)  # modificadores
LADO_ESCURO = (104, 96, 116)

# Cada fileira: (largura em teclas, código, escura?). 16 de largura.
L = lambda c: (1, ord(c), False)  # noqa: E731
FILEIRAS = [
    [(1, 0x1B, True)] + [L(c) for c in "1234567890"] + [(1, 0xBD, False), (1, 0xBB, False),
                                                        (2, 0x08, True), (1, 0x2E, True)],
    [(1.5, 0x09, True)] + [L(c) for c in "QWERTYUIOP"] + [(1, 0xDB, False), (1, 0xDD, False),
                                                          (1.5, 0xDC, False), (1, 0x21, True)],
    [(1.75, 0x14, True)] + [L(c) for c in "ASDFGHJKL"] + [(1, 0xBA, False), (1, 0xDE, False),
                                                         (2.25, 0x0D, True), (1, 0x22, True)],
    [(2.25, 0x10, True)] + [L(c) for c in "ZXCVBNM"] + [(1, 0xBC, False), (1, 0xBE, False),
                                                       (1, 0xBF, False), (1.75, 0x10, True),
                                                       (1, 0x26, True), (1, 0x23, True)],
    [(1.25, 0x11, True), (1.25, 0x5B, True), (1.25, 0x12, True), (6.25, 0x20, False),
     (1, 0x12, True), (1, 0x5D, True), (1, 0x11, True),
     (1, 0x25, True), (1, 0x28, True), (1, 0x27, True)],
]


class Pic:
    def __init__(self):
        self.c = [[None] * W for _ in range(H)]
        self.k = [[0] * W for _ in range(H)]

    def put(self, x, y, col, vk=None):
        if 0 <= x < W and 0 <= y < H:
            self.c[y][x] = col
            if vk is not None:
                self.k[y][x] = vk


def caixa(pic, x0, y0, w, h, cut=2):
    s = set()
    for y in range(y0, y0 + h):
        for x in range(x0, x0 + w):
            cx = min(x - x0, x0 + w - 1 - x)
            cy = min(y - y0, y0 + h - 1 - y)
            if cx + cy >= cut:
                s.add((x, y))
    for x, y in s:
        if (x, y - 1) not in s:
            col = CAIXA_LUZ
        elif (x, y + 1) not in s or (x, y + 2) not in s:
            col = CAIXA_SOMBRA
        else:
            col = CAIXA
        pic.put(x, y, col)
    for x, y in s:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            q = (x + dx, y + dy)
            if q not in s:
                pic.put(*q, INKL)
    return s


def tecla(pic, x, y, w, vk, escura):
    """Uma tecla de w pixels: tampa de 4 de altura e o lado embaixo."""
    tampa, luz, lado = (TAMPA_ESCURA, lerp(TAMPA_ESCURA, (255, 255, 255), .3), LADO_ESCURO) \
        if escura else (TAMPA, TAMPA_LUZ, LADO)
    for i in range(w):
        pic.put(x + i, y, luz, vk)
        for j in (1, 2, 3):
            pic.put(x + i, y + j, tampa, vk)
        pic.put(x + i, y + 4, lado, vk)
    # Cantinhos arredondados.
    pic.put(x, y, tampa, vk)
    pic.put(x + w - 1, y, tampa, vk)


def mouse(pic, x0, y0):
    """Um mouse de 15 x 22, com os dois botões e a rodinha."""
    w, h = 15, 22
    cx = x0 + w / 2
    s = set()
    for y in range(y0, y0 + h):
        for x in range(x0, x0 + w):
            dx = (x + .5 - cx) / (w / 2)
            t = (y - y0) / h
            # Mais estreito em cima, redondo nas pontas.
            dy = ((y + .5 - (y0 + 8)) / 8.5) if y < y0 + 8 else ((y + .5 - (y0 + 12)) / 10.5 if y > y0 + 12 else 0)
            if dx * dx + dy * dy <= 1.0:
                s.add((x, y))
    meio = x0 + w // 2
    for x, y in s:
        if y < y0 + 9:
            vk = 0x01 if x < meio else (0x02 if x > meio else None)
            if vk is None:
                pic.put(x, y, CAIXA_SOMBRA)
                continue
            top = (x, y - 1) not in s
            pic.put(x, y, TAMPA_LUZ if top else (LADO if y == y0 + 8 else TAMPA), vk)
        else:
            bot = (x, y + 1) not in s or (x, y + 2) not in s
            side = (x - 1, y) not in s or (x + 1, y) not in s
            pic.put(x, y, LADO if bot else (lerp(TAMPA, LADO, .5) if side else TAMPA))
    for x, y in s:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            q = (x + dx, y + dy)
            if q not in s:
                pic.put(*q, INKL)
    # Rodinha (botão do meio).
    for y in range(y0 + 2, y0 + 7):
        pic.put(meio, y, (60, 56, 70), 0x04)
    pic.put(meio, y0 + 3, (110, 104, 122), 0x04)
    pic.put(meio, y0 + 4, (110, 104, 122), 0x04)
    # Fio.
    for y in range(y0 - 4, y0):
        pic.put(meio, y, INKL)


def teclado():
    pic = Pic()
    kw = 16 * U + 3  # 99
    kh = 5 * 5 + 1 + 4
    x0, y0 = 2, 2
    caixa(pic, x0, y0, kw + 2, kh)
    for r, fileira in enumerate(FILEIRAS):
        x = x0 + 2.5
        y = y0 + 2 + r * 5
        for (u, vk, escura) in fileira:
            a = int(round(x))
            b = int(round(x + u * U))
            tecla(pic, a, y, b - a - 1, vk, escura)
            x += u * U
    mouse(pic, 44, 40)
    return pic


HOTC = (0xe8, 0x89, 0x3f)


def render(pic, acesas=(), scale=4, bg=(43, 33, 53)):
    from PIL import Image
    img = Image.new("RGB", (W * scale, H * scale), bg)
    px = img.load()
    for y in range(H):
        for x in range(W):
            c = pic.c[y][x]
            if c is None:
                continue
            if pic.k[y][x] in acesas and c != INKL:
                lum = (c[0] * 3 + c[1] * 6 + c[2]) / 2550
                c = lerp(shade(HOTC, .55), lerp(HOTC, (255, 240, 200), .6), min(1, .15 + lum * .75))
            for j in range(scale):
                for i in range(scale):
                    px[x * scale + i, y * scale + j] = c
    return img


if __name__ == "__main__":
    render(teclado(), set(int(a, 16) for a in sys.argv[2:])).save(sys.argv[1])
