# Redesenho em cima das peças compradas: tira o contorno preto (a borda vira o
# tom mais escuro da própria cor), troca as cores pelas rampas do Prismo e
# separa por material (folha, madeira, pedra, flor) para animar.
import colorsys
import numpy as np
from scipy import ndimage
import base
from arte import Spr

def hsv(a):
    c = a[:, :, :3].astype(float) / 255
    f = np.vectorize(colorsys.rgb_to_hsv)
    h, s, v = f(c[:, :, 0], c[:, :, 1], c[:, :, 2])
    return h, s, v


def materiais(a, regras):
    """regras: lista de (nome, função(h,s,v)->máscara). Contorno fica -1."""
    m = base.mask_of(a)
    out_l = base.outline_of(a)
    h, s, v = hsv(a)
    mat = -np.ones(m.shape, int)
    for k, (nome, f) in enumerate(regras):
        sel = m & ~out_l & (mat < 0) & f(h, s, v)
        mat[sel] = k
    # o que sobrou (sem contorno) vai pro material vizinho mais comum
    left = m & ~out_l & (mat < 0)
    if left.any() and (mat >= 0).any():
        idx = ndimage.distance_transform_edt(mat < 0, return_distances=False, return_indices=True)
        mat[left] = mat[idx[0][left], idx[1][left]]
    return mat, out_l


def recolor(a, mat, rampas, spread=None):
    """Cada material: os níveis de brilho viram índices da rampa (do escuro ao
    claro, mantendo a ordem)."""
    out = a.copy()
    lum = base.lum_of(a)
    for k, R in enumerate(rampas):
        sel = mat == k
        if not sel.any() or R is None:
            continue
        R = np.array(R)
        lv = np.round(lum[sel], 3)
        lvls = np.unique(lv)
        lo0, hi0 = (1, len(R) - 2) if spread is None or spread[k] is None else spread[k]
        # níveis parecidos (diferença < 0.03) contam como um só
        groups = np.cumsum(np.r_[0, np.diff(lvls) > 0.03])
        rank = groups[np.searchsorted(lvls, lv)]
        G = groups.max()
        if G == 0:
            idx = np.full(rank.shape, (lo0 + hi0 + 1) // 2)
        elif G == 1:
            idx = np.where(rank == 0, (lo0 + hi0) // 2, hi0)
        else:
            idx = np.round(lo0 + rank / G * (hi0 - lo0)).astype(int)
        out[sel, :3] = R[np.clip(idx, 0, len(R) - 1)]
    return out


def selout(out, mat, out_l, rampas, mask):
    """Contorno preto -> tom escuro do material vizinho. Contorno de dentro
    (entre partes) vira o 2º tom; o de fora, o 1º."""
    if not out_l.any():
        return out
    idx = ndimage.distance_transform_edt(mat < 0, return_distances=False, return_indices=True)
    near = mat[idx[0], idx[1]]
    outer = out_l & ndimage.binary_dilation(~mask, iterations=1)
    for y, x in zip(*np.nonzero(out_l)):
        k = near[y, x]
        R = rampas[k] if 0 <= k < len(rampas) and rampas[k] is not None else None
        if R is None:
            continue
        top_left = (y > 0 and not mask[y - 1, x]) or (x > 0 and not mask[y, x - 1])
        if outer[y, x]:
            c = R[1] if top_left and not ((y + 1 < mask.shape[0] and not mask[y + 1, x])) else R[0]
        else:
            c = R[1]
        out[y, x, :3] = c
    return out


def own_ramp(a, sel):
    """Rampa com as cores da própria peça (do escuro ao claro)."""
    cols = {tuple(int(v) for v in c) for c in a[sel][:, :3]}
    cols = sorted(cols, key=lambda c: c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15)
    dark = tuple(max(0, int(v * 0.55)) for v in cols[0])
    return [dark] + cols


def remaster(name, regras, rampas, spread=None, a=None):
    a = base.piece(name) if a is None else a
    mask = base.mask_of(a)
    mat, ol = materiais(a, regras)
    rampas = list(rampas)
    spread = list(spread) if spread else [None] * len(rampas)
    for k, R in enumerate(rampas):
        if R == 'own':
            rampas[k] = own_ramp(a, mat == k)
            spread[k] = (1, len(rampas[k]) - 1)
    out = recolor(a, mat, rampas, spread)
    out = selout(out, mat, ol, rampas, mask)
    out[~mask] = 0
    out[mask, 3] = 255
    # material do contorno = vizinho
    idx = ndimage.distance_transform_edt(mat < 0, return_distances=False, return_indices=True)
    mat2 = mat[idx[0], idx[1]]
    mat2[~mask] = -1
    return out, mat2


# --- animação por cisalhamento (linhas de cima andam mais) -------------------
def shear(img, mat, moving, dxs, dys=None):
    """dxs[y] = deslocamento da linha y (só pixels dos materiais `moving`)."""
    h, w = mat.shape
    out = np.zeros_like(img)
    still = ~np.isin(mat, moving) & (mat >= 0)
    out[still] = img[still]
    mov = np.isin(mat, moving)
    for y in range(h):
        dx = int(dxs[y])
        dy = int(dys[y]) if dys is not None else 0
        xs = np.nonzero(mov[y])[0]
        Y = y + dy
        if not (0 <= Y < h):
            continue
        for x in xs:
            X = x + dx
            if 0 <= X < w:
                out[Y, X] = img[y, x]
    return out
