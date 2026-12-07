# Esboços de NPCs minimalistas para o Prismo (Rivera).
# Paleta e proporções tiradas do print de referência do Ryan.
import os, random, re
from PIL import Image, ImageDraw, ImageFont

PAL = {
    '.': (212, 186, 131),  # areia (chão)
    ',': (217, 213, 187),  # creme (calçada / roupa clara)
    'p': (130, 83, 132),   # roxo
    'd': (103, 66, 118),   # roxo escuro
    'm': (175, 124, 140),  # rosado
    'N': (42, 53, 115),    # azul-marinho
    'b': (112, 147, 184),  # azul claro
    't': (55, 83, 117),    # azul petróleo
    'G': (240, 138, 44),   # gato (laranja do jogo)
}
SKINS = ['p', 'm', 'd']
FONT = '/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf'
FONT_R = '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'


def font(sz, bold=True):
    return ImageFont.truetype(FONT if bold else FONT_R, sz)


# ---------------------------------------------------------------- gato
def cat_frames():
    src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'native', 'src', 'frames.rs')).read()
    out = {}
    for name in ['sit_a', 'walk1', 'walk2', 'walk3', 'walk4']:
        m = re.search(r'"%s",\s*&\[(.*?)\]' % name, src, re.S)
        rows = re.findall(r'"([.#]+)"', m.group(1))
        px = {}
        for y, r in enumerate(rows):
            for x, c in enumerate(r):
                if c == '#':
                    px[(x, y - (len(rows) - 1))] = 'G'
        out[name] = px
    return out


# ---------------------------------------------------------------- desenho
class Spr:
    """Pixels de um quadro: {(x, y): letra}, y=0 é a linha dos pés."""

    def __init__(self):
        self.px = {}

    def put(self, x, y, c):
        if c:
            self.px[(x, y)] = c

    def rect(self, x0, y0, x1, y1, c):
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                self.put(x, y, c)


def to_feet(spr, h=16):
    """Converte linhas 0..h-1 (topo = 0) para y relativo aos pés."""
    return {(x, y - (h - 1)): c for (x, y), c in spr.px.items()}


def mirror(px, w=8):
    return {(w - 1 - x, y): c for (x, y), c in px.items()}


def blit(img, px, ox, oy, s, flip=False, w=8):
    d = ImageDraw.Draw(img)
    for (x, y), c in px.items():
        xx = (w - 1 - x) if flip else x
        d.rectangle([ox + xx * s, oy + y * s, ox + xx * s + s - 1, oy + y * s + s - 1], fill=PAL[c] if isinstance(c,str) else c)


def label(img, xy, text, sz=18, fill=(42, 53, 115), bold=True):
    ImageDraw.Draw(img).text(xy, text, font=font(sz, bold), fill=fill)
