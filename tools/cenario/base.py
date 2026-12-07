# Lê as peças compradas (pixelartpack) que servem de base para os redesenhos.
# (As posições são as mesmas que tools/mundo/gen.py usa.)
import os
import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
PACK = os.environ.get('PIXELARTPACK', os.path.join(HERE, '..', '..', 'pixelartpack'))
GARDEN = 'pack2 (2).png'
ROCKS = 'IMG_6232.png'
G = {'arbusto': (0, 4), 'arbusto_flor': (2, 4), 'arvore': (0, 1), 'betula': (1, 1), 'arvore_outono': (7, 1),
     'cipreste': (8, 1), 'macieira': (0, 2), 'cerejeira': (4, 2), 'arvore_seca': (3, 4), 'girassol': (4, 4),
     'flores_verm': (4, 0), 'flores_brancas': (8, 0), 'flores_amarelas': (6, 1), 'flores_azuis': (4, 1),
     'roseira': (3, 1)}
R = {'pedra': (1, 0), 'pedra2': (2, 0), 'pedra3': (4, 0), 'pedra_musgo': (1, 4), 'pedregulho': (2, 4),
     'menir': (3, 4), 'pedra_pequena': (4, 1)}
_sheets = {}


def sheet(name):
    if name not in _sheets:
        a = np.array(Image.open(os.path.join(PACK, name)).convert('RGBA'))
        a[:, :, 3] = np.where(a[:, :, 3] >= 128, 255, 0)
        _sheets[name] = a
    return _sheets[name]


def _tight(a):
    ys, xs = np.nonzero(a[:, :, 3] >= 128)
    return a[ys.min():ys.max() + 1, xs.min():xs.max() + 1].copy()


def piece(n):
    """RGBA (numpy) da peça comprada `n`, recorte justo."""
    if n in G:
        c, r = G[n]
        s = sheet(GARDEN)
    else:
        c, r = R[n]
        s = sheet(ROCKS)
    return _tight(s[r * 32:r * 32 + 32, c * 32:c * 32 + 32])


def mask_of(a):
    return a[:, :, 3] >= 128


def outline_of(a):
    """Pixels de contorno (quase pretos) da peça comprada."""
    lum = a[:, :, :3].astype(int).sum(2)
    return mask_of(a) & (lum < 110)


def lum_of(a):
    c = a[:, :, :3].astype(float) / 255
    return c[:, :, 0] * 0.3 + c[:, :, 1] * 0.55 + c[:, :, 2] * 0.15
