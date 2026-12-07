# Lê as peças compradas (pixelartpack) que servem de base para os redesenhos.
import os, sys
import numpy as np
from PIL import Image
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'mundo'))
_argv = sys.argv
sys.argv = [sys.argv[0], os.environ.get('CENARIO_TMP', '/tmp/cenario-gen')]
import gen  # noqa: E402
sys.argv = _argv


def piece(n):
    """RGBA (numpy) da peça comprada `n`, recorte justo."""
    return np.array(gen.piece_img(n).convert('RGBA'))


def mask_of(a):
    return a[:, :, 3] >= 128


def outline_of(a):
    """Pixels de contorno (quase pretos) da peça comprada."""
    lum = a[:, :, :3].astype(int).sum(2)
    return mask_of(a) & (lum < 110)


def lum_of(a):
    c = a[:, :, :3].astype(float) / 255
    return c[:, :, 0] * 0.3 + c[:, :, 1] * 0.55 + c[:, :, 2] * 0.15
