# Peças de Rivera (tudo que não é casa, prédio ou terreno) refeitas em cima
# das compradas, no estilo do jogo: sem contorno preto (a borda vira o tom
# mais escuro da própria cor) e com as cores trocadas pelas rampas do Prismo,
# material por material (madeira, pedra, folha, pano, metal...).
# Algumas mexem: plantas no vento e no empurrão, roupas e bandeirinhas no
# vento, fogo tremendo, água do chafariz correndo.
import colorsys, math, os, random
import numpy as np
from scipy import ndimage
import base
from arte import *
from rivera_base import RIV

FRED = ramp('3a1420', '7a1e2a', 'b8302e', 'e45a44', 'ff9a78')
FWHITE = ramp('4a4a5e', '7c7c90', 'a8a8b8', 'cfcfd6', 'ecebe8', 'ffffff')
BLUE = ramp('1c2240', '27386a', '30559a', '3f7bc0', '62a2d8', '9ccbea', 'd2ecf6')
PURPLE = ramp('2a1a3a', '45285e', '644084', '845aa6', 'a87ec4', 'cfaee0')
IRON = ramp('16161e', '24242f', '353543', '4a4a5a', '646474', '8a8a98')
CREAM = ramp('4a3a36', '7a6656', 'a88f74', 'cdb491', 'e8d4ae', 'f8ecd0')
WATER = ramp('1c3056', '24497a', '2f68a0', '4a8cc4', '78b4de', 'b4dcf2', 'eefaff')
FIRE = ramp('5a1a14', 'a8321c', 'e05a1c', 'f8902a', 'fcc048', 'fff0a0')

FAM = {  # família de cor -> rampa
    'escuro': IRON, 'branco': FWHITE, 'pedra': STONE, 'vermelho': FRED, 'madeira': WOOD,
    'rosa': PINK, 'laranja': AUTUMN, 'pedra_quente': STONE_WARM, 'amarelo': GOLDEN, 'oliva': MOSS,
    'folha': LEAF, 'musgo': MOSS, 'azul': BLUE, 'azul_cinza': STONE_BLUE, 'roxo': PURPLE, 'creme': CREAM,
    'agua': WATER, 'fogo': FIRE, 'folha_escura': LEAF_DARK, 'folha_clara': LEAF_LIGHT, 'outono': AUTUMN,
    'madeira_cinza': WOOD_GREY, 'casca': BARK_BIRCH,
}


def familia(h, s, v):
    """Família de cor de um pixel (h, s, v em 0..1)."""
    if v < 0.17:
        return 'escuro'
    if s < 0.14 or (s < 0.2 and v > 0.85):
        return 'branco' if v > 0.8 else 'pedra'
    if h < 0.035 or h > 0.95:
        if s > 0.45 and v > 0.42:
            return 'vermelho'
        return 'rosa' if v > 0.62 else 'madeira'
    if h < 0.12:
        if s > 0.55 and v > 0.7:
            return 'laranja'
        if s < 0.3:
            return 'pedra_quente' if v < 0.75 else 'creme'
        return 'madeira'
    if h < 0.19:
        if s < 0.3:
            return 'creme' if v > 0.6 else 'pedra_quente'
        return 'amarelo' if v > 0.55 else 'oliva'
    if h < 0.47:
        return 'folha' if s > 0.28 else 'musgo'
    if h < 0.72:
        return 'azul' if s > 0.3 else 'azul_cinza'
    if h < 0.85:
        return 'roxo'
    return 'rosa'


def _hsv(a):
    c = a[:, :, :3].astype(float) / 255
    f = np.vectorize(colorsys.rgb_to_hsv)
    return f(c[:, :, 0], c[:, :, 1], c[:, :, 2])


def _lum(c):
    c = np.asarray(c, float) / 255
    return c[..., 0] * 0.3 + c[..., 1] * 0.55 + c[..., 2] * 0.15


def recorte(n):
    s, x, y, w, h = RIV[n]
    a = base.sheet(s)[y:y + h, x:x + w].copy()
    ys, xs = np.nonzero(a[:, :, 3] > 0)
    return a[ys.min():ys.max() + 1, xs.min():xs.max() + 1].copy()


def _so_borda(a, ol):
    """Do que tem a cor do contorno, tira os miolos grossos por dentro da peça
    (buracos e sombras desenhados com a mesma cor): esses ficam como cor
    escura de verdade."""
    m = a[:, :, 3] > 0
    edge = ndimage.binary_dilation(~m, iterations=1)
    nb = ndimage.convolve(ol.astype(int), np.ones((3, 3), int), mode='constant')
    grosso = ol & ~edge & (nb >= 6)
    grosso = ndimage.binary_dilation(grosso, iterations=1) & ol & ~edge
    return ol & ~grosso


def contorno(a):
    """Pixels de contorno: as cores escuras que mais aparecem na borda da
    silhueta (cada pacote tem a sua: preto, roxo escuro, marrom escuro)."""
    m = a[:, :, 3] > 0
    edge = m & ndimage.binary_dilation(~m, iterations=1)
    lum = _lum(a[:, :, :3])
    cand = edge & (lum < 0.32)
    if cand.sum() < max(4, 0.2 * edge.sum()):
        return np.zeros_like(m)
    cols, cnt = np.unique(a[cand][:, :3], axis=0, return_counts=True)
    keep = cols[cnt >= max(2, 0.12 * cand.sum())]
    if not len(keep):
        return np.zeros_like(m)
    out = np.zeros_like(m)
    for c in keep:
        d = np.abs(a[:, :, :3].astype(int) - c.astype(int)).sum(2)
        out |= m & (d < 24)
    return _so_borda(a, out)


def _hd(h1, h2):
    d = abs(h1 - h2)
    return min(d, 1 - d)


def materiais(a, sel):
    """Junta as cores da peça em materiais (cores vizinhas na imagem e de
    matiz parecido são o mesmo material: os tons de uma madeira, de uma
    folha...) e dá a cada material uma família pela sua cor do meio.
    Devolve {(y, x): família}."""
    cols, inv = np.unique(a[sel][:, :3], axis=0, return_inverse=True)
    inv = inv.ravel()
    n = len(cols)
    lab = -np.ones(sel.shape, int)
    lab[sel] = inv
    cnt = np.bincount(inv, minlength=n)
    hsv_ = [colorsys.rgb_to_hsv(*(c / 255)) for c in cols.astype(float)]
    # vizinhança entre cores
    adj = np.zeros((n, n), int)
    for dy, dx in ((0, 1), (1, 0)):
        A = lab[:lab.shape[0] - dy, :lab.shape[1] - dx]
        B = lab[dy:, dx:]
        ok = (A >= 0) & (B >= 0) & (A != B)
        np.add.at(adj, (A[ok], B[ok]), 1)
    adj = adj + adj.T
    par = list(range(n))

    def find(i):
        while par[i] != i:
            par[i] = par[par[i]]
            i = par[i]
        return i

    def grey(i):
        return hsv_[i][1] < 0.16

    dark = [hsv_[i][2] < 0.25 for i in range(n)]
    for i in range(n):
        for j in range(i + 1, n):
            if adj[i, j] < 2 or dark[i] or dark[j]:
                continue
            hi, hj = hsv_[i], hsv_[j]
            same = (grey(i) and grey(j)) or (not grey(i) and not grey(j) and _hd(hi[0], hj[0]) < 0.06
                                              and abs(hi[1] - hj[1]) < 0.4)
            if same:
                par[find(i)] = find(j)
    # cores escuras: vão pro material em que mais encostam (se encostam bem)
    for i in range(n):
        if not dark[i]:
            continue
        tot = adj[i].sum()
        best = [(adj[i, j], j) for j in range(n) if not dark[j]]
        if best and tot:
            c, j = max(best)
            if c >= 0.3 * tot and cnt[i] < 2.5 * cnt[j]:
                par[find(i)] = find(j)
    roots = {}
    for i in range(n):
        roots.setdefault(find(i), []).append(i)
    fam_of = {}
    for r, mem in roots.items():
        # cor do meio (pelo brilho, pesada pela quantidade), sem as escuras
        mm = [i for i in mem if not dark[i]] or mem
        mm.sort(key=lambda i: hsv_[i][2])
        w = np.cumsum([cnt[i] for i in mm])
        mid = mm[int(np.searchsorted(w, w[-1] / 2))]
        f = familia(*hsv_[mid])
        for i in mem:
            fam_of[i] = f
    ys, xs = np.nonzero(sel)
    return {(y, x): fam_of[lab[y, x]] for y, x in zip(ys, xs)}


def harmoniza(a, troca=None, forca=None, so=None):
    """(imagem nova, mapa de família por pixel). troca: {família: outra} ;
    forca: função(h,s,v,y,x) -> família ou None para decidir à mão."""
    troca = troca or {}
    m = a[:, :, 3] > 0
    ol = contorno(a)
    fam = np.full(m.shape, '', object)
    for (y, x), f in materiais(a, m & ~ol).items():
        fam[y, x] = troca.get(f, f)
    if forca:
        H, S, V = _hsv(a)
        for y, x in zip(*np.nonzero(m & ~ol)):
            f = forca(H[y, x], S[y, x], V[y, x], y, x)
            if f:
                fam[y, x] = f
    # contorno: família do vizinho mais perto
    has = fam != ''
    if not has.any():
        fam[m] = 'escuro'
        has = m.copy()
    idx = ndimage.distance_transform_edt(~has, return_distances=False, return_indices=True)
    near = fam[idx[0], idx[1]]
    out = np.zeros_like(a)
    kidx = np.full(m.shape, -1, int)
    lum = np.round(_lum(a[:, :, :3]), 3)
    for f in set(fam[has]):
        sel = (fam == f)
        if so is not None and f not in so:
            # fora das famílias pedidas: fica com a própria cor, acertada
            for y, x in zip(*np.nonzero(sel)):
                out[y, x, :3] = grade(a[y, x, :3])
            continue
        R = np.array(FAM[f])
        RL = _lum(R)
        lv = lum[sel]
        lvls = np.unique(lv)
        groups = np.cumsum(np.r_[0, np.diff(lvls) > 0.025])
        G = groups.max() + 1
        glum = np.array([lvls[groups == g].mean() for g in range(G)])
        # cada nível de brilho vai pro tom da rampa de brilho mais parecido,
        # sem juntar dois níveis no mesmo tom (se couber)
        tgt = [int(np.argmin(np.abs(RL - gl))) for gl in glum]
        tgt = [min(max(t, 1), len(R) - 1) for t in tgt]
        for i in range(1, G):
            if tgt[i] <= tgt[i - 1]:
                tgt[i] = min(tgt[i - 1] + 1, len(R) - 1)
        for i in range(G - 2, -1, -1):
            if tgt[i] >= tgt[i + 1] and tgt[i + 1] > 1:
                tgt[i] = tgt[i + 1] - 1
        rank = groups[np.searchsorted(lvls, lv)]
        kk = np.array(tgt)[rank]
        out[sel, :3] = R[kk]
        kidx[sel] = kk
    # contorno: vira o tom da própria cor do vizinho, um pouco mais escuro
    # (2 tons embaixo/à direita, 1 tom em cima/à esquerda e entre partes)
    kn = kidx[idx[0], idx[1]]
    outer = ol & ndimage.binary_dilation(~m, iterations=1)
    for y, x in zip(*np.nonzero(ol)):
        R = FAM[near[y, x]]
        if kn[y, x] < 0:
            Y, X = idx[0][y, x], idx[1][y, x]
            lit = (y > 0 and not m[y - 1, x]) or (x > 0 and not m[y, x - 1])
            below_open = y + 1 >= m.shape[0] or not m[y + 1, x]
            k = 1 if (not outer[y, x]) or (lit and not below_open) else 2
            out[y, x, :3] = mais_escuro(out[Y, X, :3], k)
            continue
        k0 = max(1, kn[y, x])
        lit = (y > 0 and not m[y - 1, x]) or (x > 0 and not m[y, x - 1])
        below_open = y + 1 >= m.shape[0] or not m[y + 1, x]
        if not outer[y, x]:
            k = k0 - 1
        elif lit and not below_open:
            k = k0 - 1
        else:
            k = k0 - 2
        out[y, x, :3] = R[max(0, k)]
    fam2 = np.where(has, fam, near)
    fam2[~m] = ''
    out[m, 3] = 255
    return out, fam2



def _toward(h, alvo, k):
    d = (alvo - h + 0.5) % 1.0 - 0.5
    return (h + d * k) % 1.0


def grade(c, rel=None):
    """A cor da própria peça no jeito do Prismo: sombra puxando de leve pro
    roxo (sem ficar mais saturada), luz puxando pro amarelo, cinzas com um
    pouco de cor."""
    r, g, b = (np.asarray(c[:3], float) / 255)
    h, s, v = colorsys.rgb_to_hsv(r, g, b)
    L = r * 0.3 + g * 0.55 + b * 0.15
    if s < 0.12:
        # cinza: escuro azulado; claro quase neutro, só um pouco morno
        if L < 0.5:
            h, s = 0.7, s + 0.04 + (0.5 - L) * 0.08
        elif s < 0.04:
            h, s = 0.1, s + 0.02
    elif L < 0.42:
        k = 0.42 - L
        h = _toward(h, 0.75, k * 0.3)
        s = s * (1 - k * 0.6)
    elif L > 0.62:
        h = _toward(h, 0.14, (L - 0.62) * 0.25)
    r, g, b = colorsys.hsv_to_rgb(h, min(1, s), v)
    return tuple(int(round(x * 255)) for x in (r, g, b))


def mais_escuro(c, k):
    """k tons mais escura (para a borda): menos brilho, mais cor, puxando pro
    roxo."""
    r, g, b = (np.asarray(c[:3], float) / 255)
    h, s, v = colorsys.rgb_to_hsv(r, g, b)
    for _ in range(k):
        v *= 0.72
        s = min(1, s * 0.95 + 0.04)
        h = _toward(h, 0.75, 0.08)
    r, g, b = colorsys.hsv_to_rgb(h, s, v)
    return tuple(int(round(x * 255)) for x in (r, g, b))


def harmoniza_propria(a, cores_contorno=None):
    """Sem trocar a paleta: tira o contorno (vira a cor vizinha mais escura) e
    acerta as cores no jeito do Prismo. Devolve (imagem, família por pixel)."""
    m = a[:, :, 3] > 0
    if cores_contorno is None:
        ol = contorno(a)
    else:
        ol = m & np.isin(a[:, :, 0].astype(int) * 65536 + a[:, :, 1].astype(int) * 256 + a[:, :, 2],
                         [r * 65536 + g * 256 + b for r, g, b in cores_contorno])
    fam = np.full(m.shape, '', object)
    for (y, x), f in materiais(a, m & ~ol).items():
        fam[y, x] = f
    out = np.zeros_like(a)
    cache = {}
    for y, x in zip(*np.nonzero(m & ~ol)):
        c = tuple(int(v) for v in a[y, x, :3])
        if c not in cache:
            cache[c] = grade(c)
        out[y, x, :3] = cache[c]
    has = m & ~ol
    if not has.any():
        out[m, :3] = [grade(c) for c in a[m][:, :3]]
        fam[m] = 'escuro'
        out[m, 3] = 255
        return out, fam
    idx = ndimage.distance_transform_edt(~has, return_distances=False, return_indices=True)
    outer = ol & ndimage.binary_dilation(~m, iterations=1)
    for y, x in zip(*np.nonzero(ol)):
        Y, X = idx[0][y, x], idx[1][y, x]
        c = out[Y, X, :3]
        lit = (y > 0 and not m[y - 1, x]) or (x > 0 and not m[y, x - 1])
        below_open = y + 1 >= m.shape[0] or not m[y + 1, x]
        # linha de dentro (detalhe, junta): bem escura; borda de fora: 1 tom
        # onde bate a luz, 2 na sombra
        k = 2 if (not outer[y, x]) or not (lit and not below_open) else 1
        out[y, x, :3] = mais_escuro(c, k)
        fam[y, x] = fam[Y, X]
    out[m, 3] = 255
    return out, fam


# --- animações ---------------------------------------------------------------
VENTO_N, SACODE_N = 12, 14


def _push(i, lado):
    x = i / SACODE_N
    return lado * math.exp(-3.4 * x) * math.cos(math.tau * x * 2.3)


def _shear(img, mov, dxs):
    h, w = mov.shape
    out = img.copy()
    out[mov] = 0
    for y in range(h):
        dx = int(dxs[y])
        for x in np.nonzero(mov[y])[0]:
            X = x + dx
            if 0 <= X < w:
                out[y, X] = img[y, x]
    return out


def planta(img, mov, kind='moita', amp=None, pivot=None, empurra=3.0):
    """Vento + sacudida por cisalhamento (o alto mexe mais)."""
    h, w = mov.shape
    P = 4
    img = np.pad(img, ((0, 0), (P, P), (0, 0)))
    mov = np.pad(mov, ((0, 0), (P, P)))
    ys = np.nonzero(mov)[0]
    top = ys.min() if len(ys) else 0
    if pivot is None:
        if kind == 'vaso':
            # o vaso fica: a planta mexe a partir da boca do vaso
            st = ((img[:, :, 3] > 0) & ~mov).sum(1)
            rows = np.nonzero(st >= 0.5 * st.max())[0] if st.max() else []
            pivot = rows[0] + 1 if len(rows) else h - 1
        elif kind == 'arvore':
            still = np.nonzero((img[:, :, 3] > 0) & ~mov)[0]
            pivot = still.min() + 3 if len(still) else h
        else:
            pivot = h - 1
    amp = amp if amp is not None else (1.0 if kind == 'arvore' else 0.7)
    Hh = max(1, pivot - top)

    def fr(A):
        dxs = [int(round(A * np.clip((pivot - y) / Hh, 0, 1) ** 1.4)) for y in range(h)]
        return _shear(img, mov, dxs)
    vento = [fr(math.sin(math.tau * i / VENTO_N) * amp) for i in range(VENTO_N)]
    sd = [fr(_push(i, 1) * empurra) for i in range(SACODE_N)]
    se = [fr(_push(i, -1) * empurra) for i in range(SACODE_N)]
    return vento, sd, se


def pendura(img, mov, amp=1.2, n=VENTO_N):
    """Roupa no varal, bandeirinhas: o que está pendurado balança (embaixo
    mexe mais), cada peça na sua fase."""
    h, w = mov.shape
    P = 3
    img = np.pad(img, ((0, 0), (P, P), (0, 0)))
    mov = np.pad(mov, ((0, 0), (P, P)))
    lab, k = ndimage.label(mov)
    out = []
    for i in range(n):
        f = img.copy()
        f[mov] = 0
        for j in range(1, k + 1):
            ys, xs = np.nonzero(lab == j)
            y0, y1 = ys.min(), ys.max()
            ph = math.tau * i / n + j * 1.7
            for y, x in zip(ys, xs):
                t = (y - y0 + 1) / max(1, y1 - y0 + 1)
                dx = int(round(math.sin(ph) * amp * t + math.sin(ph * 2 + y * 0.6) * 0.4 * t))
                X = x + dx
                if 0 <= X < f.shape[1]:
                    f[y, X] = img[y, x]
        out.append(f)
    return out


def fogo(img, fire, n=8, seed=0):
    """Chamas: cada quadro sobe a cor do fogo com ruído, a ponta das
    chamas aparece e some, e uma faísca sobe."""
    h, w = fire.shape
    P = 6
    img = np.pad(img, ((P, 0), (0, 0), (0, 0)))
    fire = np.pad(fire, ((P, 0), (0, 0)))
    H = h + P
    ys, xs = np.nonzero(fire)
    if not len(ys):
        return [img]
    y0, y1 = ys.min(), ys.max()
    cols = np.zeros(w, int) - 1
    for x in range(w):
        c = np.nonzero(fire[:, x])[0]
        if len(c):
            cols[x] = c.min()
    R = np.array(FIRE)
    rr = random.Random(seed)
    out = []
    for i in range(n):
        f = img.copy()
        nz = noise2(w, H, 3.0, seed * 31 + i, 2)
        for y, x in zip(ys, xs):
            t = (y - y0) / max(1, y1 - y0)        # 0 em cima, 1 embaixo
            k = int(np.clip(round((1 - t) * 4.2 + nz[y, x] * 2.2 - 0.6), 0, 5))
            f[y, x, :3] = R[5 - k] if t > 0.15 else R[min(5, 3 + int(nz[y, x] > 0.5))]
        # pontas das chamas: sobem 1-3 px conforme o quadro
        for x in range(w):
            if cols[x] < 0:
                continue
            L = int(round((math.sin(i / n * math.tau * 2 + x * 1.3) + 1) * 1.2 + nz[0, x] * 1.5))
            for d in range(1, L + 1):
                Y = cols[x] - d
                if Y >= 0:
                    f[Y, x] = (*R[3 if d < L else 4], 255)
        # faísca
        sx = int(xs.mean()) + rr.randint(-3, 3)
        sy = y0 - 2 - (i * 7 // n) % 7
        if 0 <= sy < H and 0 <= sx < w:
            f[sy, sx] = (*R[5], 255)
        out.append(f)
    return out


def agua(img, wet, n=10):
    """Água correndo: as cores da água descem em faixas (brilho andando)."""
    R = np.array(WATER)
    RL = _lum(R)
    ys, xs = np.nonzero(wet)
    base_k = np.array([int(np.argmin(np.abs(RL - _lum(img[y, x, :3])))) for y, x in zip(ys, xs)])
    out = []
    for i in range(n):
        f = img.copy()
        ph = i / n
        for (y, x), k in zip(zip(ys, xs), base_k):
            s = math.sin(math.tau * (ph * 2 - y * 0.18 + x * 0.07))
            kk = int(np.clip(k + (1 if s > 0.75 else -1 if s < -0.85 else 0), 1, len(R) - 1))
            f[y, x, :3] = R[kk]
        out.append(f)
    return out


# --- catálogo de Rivera -------------------------------------------------------
# nome: dict(
#   troca={família: outra}    cores trocadas na mão
#   anim='planta'|'pendura'|'fogo'|'agua'
#   mexe=[famílias que mexem] (planta e pendura)
#   tipo='moita'|'arvore'|'canteiro' (planta)
#   vira=True                 ganha versão virada (_v)
PLANTA_VERDE = ['folha', 'musgo', 'oliva', 'folha_escura', 'folha_clara']
FLORES = ['vermelho', 'rosa', 'amarelo', 'branco', 'azul', 'roxo', 'laranja', 'creme']
CFG = {}


def cfg(nomes, **kw):
    for n in nomes.split():
        CFG[n] = kw


# plantas e árvores
cfg('moita_outono', anim='planta', mexe=['laranja', 'madeira', 'vermelho', 'outono'], tipo='moita',
    troca={'madeira': 'outono', 'vermelho': 'outono'}, vira=True)
cfg('moita_c moita_c2', anim='planta', mexe=PLANTA_VERDE + ['amarelo', 'pedra_quente', 'madeira'], tipo='moita', vira=True)
cfg('mato', anim='planta', mexe=PLANTA_VERDE + ['pedra', 'branco', 'creme', 'azul_cinza', 'pedra_quente'], tipo='moita', vira=True)
cfg('arbusto', anim=None)
cfg('cerca_viva', anim=None)
cfg('flores_verm flores_amarelas flores_rosa', anim=None)
cfg('flores_o1 flores_o2 flores_o3 flores_o4', anim='planta', mexe=PLANTA_VERDE + FLORES + ['madeira'], tipo='moita', vira=True)
cfg('arvore_morta galho_seco', anim='planta', mexe=['madeira', 'escuro', 'pedra_quente'], tipo='moita', vira=True,
    troca={'escuro': 'madeira'})
cfg('arvore_verm', anim='planta', mexe=['vermelho', 'rosa', 'roxo'], tipo='arvore', vira=True)
cfg('arvore_d', anim='planta', mexe=PLANTA_VERDE, tipo='arvore', vira=True)
cfg('topiaria topiaria_vaso', anim='planta', mexe=PLANTA_VERDE, tipo='arvore', troca={'folha': 'folha_escura'})
cfg('arco_flores arco_trelica', anim='planta', mexe=PLANTA_VERDE + FLORES, tipo='canteiro')
cfg('mudas', anim='planta', mexe=PLANTA_VERDE, tipo='moita')
cfg('vaso_flor vaso_flor_rosa vaso_flor_azul vaso_samambaia vaso_bonsai vaso_trevo', anim='planta',
    mexe=PLANTA_VERDE + ['rosa', 'amarelo', 'azul', 'branco', 'roxo'], tipo='vaso', vira=True)
cfg('jardineira', anim=None)
# panos ao vento
cfg('bandeirinhas bandeirinhas3', anim='pendura', mexe=['vermelho', 'laranja', 'amarelo', 'azul', 'folha', 'roxo', 'rosa'])
cfg('varal', anim='pendura', mexe=['amarelo', 'azul', 'folha', 'roxo', 'rosa', 'vermelho', 'laranja', 'branco', 'musgo'])
cfg('espantalho_o', anim='pendura', mexe=['azul', 'vermelho', 'amarelo'], vira=True)
# fogo e água
cfg('fogueira', anim='fogo')
cfg('barril_fogo', anim='fogo')
cfg('lenha_v', anim='fogo')
cfg('chafariz chafariz_outono bebedouro', anim='agua')
# coisas paradas que ficam bem viradas
cfg('carroca banco banco_j banco_pedra banco_c banco_outono banco_outono2 sofa_velho caixas_c caixotes_c barris '
    'entulho entulho2 lixo sacos_lixo cacos caixas_quebradas tijolos lenha_j lenha_o pilha_tabuas colchao '
    'guindaste escada_mao bigorna placa_v casinha_cao casinha_passaro cesto saco_grao sacos_areia feno '
    'aboboras tapete_velho poste_outono caixa_correio quadro_outono lata_lixo barril_c barril_v estatua_t2 '
    'cervo cervo2', vira=True)
# cores que o automático erra
TROCA = {}


class Item:
    """Uma peça pronta: quadros do vento (o 1º é a imagem parada) e da
    sacudida; período do vento em segundos (fogo e água são mais rápidos)."""

    def __init__(self, nome, vento, sd=(), se=(), kind='chao', periodo=None):
        allf = list(vento) + list(sd) + list(se)
        al = np.zeros(allf[0].shape[:2], bool)
        for f in allf:
            al |= f[:, :, 3] > 0
        ys, xs = np.nonzero(al)
        y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
        allf = [f[y0:y1, x0:x1].copy() for f in allf]
        nv, ns = len(vento), len(sd)
        self.nome = nome
        self.vento = allf[:nv]
        self.sacode_d = allf[nv:nv + ns]
        self.sacode_e = allf[nv + ns:]
        self.kind = kind
        self.pe = None
        self.periodo = periodo
        self.rivera = True

    @property
    def img(self):
        return self.vento[0]

    @property
    def animada(self):
        return len(self.vento) > 1 or len(self.sacode_d) > 0


def _fogo_mask(img, fam):
    H, S, V = _hsv(img)
    return ((img[:, :, 3] > 0) & np.isin(fam, ['laranja', 'amarelo', 'vermelho', 'creme', 'fogo']) & (V > 0.75)
            & (S > 0.45) & ((H < 0.16) | (H > 0.97)))


def _agua_mask(img, fam):
    return np.isin(fam, ['azul', 'azul_cinza']) & (img[:, :, 3] > 0)


def peca(n, flip=False):
    c = CFG.get(n, {})
    troca = dict(TROCA.get(n, {}))
    troca.update(c.get('troca', {}))
    a = recorte(n)
    if c.get('anim') == 'agua':
        troca.setdefault('azul', 'agua')
        troca.setdefault('azul_cinza', 'agua')
    if c.get('anim') == 'agua':
        img, fam = harmoniza(a, troca, so={'agua'})
    elif n in TROCA:
        # plantas: folhas e flores nas mesmas rampas da floresta; o resto
        # (vaso, tronco) com a própria cor
        img, fam = harmoniza(a, troca, so=set(PLANTA_VERDE) | {'outono', 'vermelho', 'rosa'} | set(troca.values()))
    else:
        img, fam = harmoniza_propria(a)
    if flip:
        img, fam = img[:, ::-1].copy(), fam[:, ::-1].copy()
    nome = RENOME.get(n, n) + ('_v' if flip else '')
    an = c.get('anim')
    if an == 'planta':
        mov = np.isin(fam, [troca.get(f, f) for f in c['mexe']])
        v, sd, se = planta(img, mov, c.get('tipo', 'moita'))
        kind = 'chao'
        return Item(nome, v, sd, se, kind)
    if an == 'pendura':
        mov = np.isin(fam, c['mexe'])
        return Item(nome, pendura(img, mov), periodo=2.2)
    if an == 'fogo':
        return Item(nome, fogo(img, _fogo_mask(img, fam), seed=len(n)), periodo=0.8)
    if an == 'agua':
        return Item(nome, agua(img, np.isin(fam, ['agua'])), periodo=1.4)
    return Item(nome, [img])


# --- peças que já eram nossas (desenhadas no gerador de Rivera): agora sem
# contorno preto e com as cores do jogo -------------------------------------
def _nossas():
    from PIL import Image, ImageDraw

    def boat(color):
        im = Image.new('RGBA', (52, 22)); d = ImageDraw.Draw(im)
        d.polygon([(2, 6), (49, 6), (42, 19), (9, 19)], fill=color, outline=(40, 26, 22, 255))
        d.line([4, 8, 47, 8], fill=tuple(min(255, c + 40) for c in color[:3]) + (255,))
        d.line([8, 17, 43, 17], fill=tuple(int(c * 0.8) for c in color[:3]) + (255,))
        d.rectangle([14, 9, 36, 15], fill=(80, 52, 36, 255))
        d.line([25, 9, 25, 15], fill=(120, 80, 56, 255))
        return im

    def net():
        im = Image.new('RGBA', (30, 14)); d = ImageDraw.Draw(im)
        d.ellipse([0, 2, 29, 13], fill=(120, 110, 90, 255), outline=(60, 50, 40, 255))
        for x in range(3, 28, 4):
            d.line([x, 3, x - 2, 12], fill=(80, 70, 56, 255))
        d.point([(6, 6), (14, 5), (22, 7)], fill=(150, 140, 116, 255))
        return im

    def hatch():
        im = Image.new('RGBA', (34, 26)); d = ImageDraw.Draw(im)
        d.rectangle([0, 0, 33, 25], fill=(96, 64, 44, 255), outline=(40, 26, 22, 255))
        for y in range(4, 24, 7):
            d.line([2, y, 31, y], fill=(70, 46, 32, 255))
            d.line([2, y + 1, 31, y + 1], fill=(118, 82, 56, 255))
        d.ellipse([24, 10, 29, 15], outline=(160, 150, 120, 255), width=2)
        return im

    def telescope():
        im = Image.new('RGBA', (22, 30)); d = ImageDraw.Draw(im)
        d.line([11, 14, 4, 29], fill=(80, 56, 40, 255), width=2); d.line([11, 14, 18, 29], fill=(80, 56, 40, 255), width=2)
        d.line([11, 14, 11, 29], fill=(80, 56, 40, 255), width=2)
        d.polygon([(2, 10), (20, 2), (21, 6), (3, 14)], fill=(196, 150, 64, 255), outline=(60, 40, 20, 255))
        d.line([4, 10, 19, 3], fill=(236, 200, 110, 255))
        return im

    def varal(w):
        im = Image.new('RGBA', (w, 34)); d = ImageDraw.Draw(im)
        d.line([1, 4, 1, 33], fill=(90, 60, 40, 255), width=2); d.line([w - 2, 4, w - 2, 33], fill=(90, 60, 40, 255), width=2)
        d.line([1, 6, w - 2, 6], fill=(220, 220, 220, 255))
        rr = random.Random(w)
        x = 6
        while x < w - 14:
            c = rr.choice([(220, 90, 80), (90, 130, 200), (240, 230, 200), (120, 170, 90), (230, 190, 80)])
            ww = rr.randrange(7, 13)
            hh = rr.randrange(8, 15)
            d.rectangle([x, 7, x + ww, 7 + hh], fill=c + (255,), outline=(60, 50, 50, 255))
            d.line([x + 1, 8, x + ww - 1, 8], fill=tuple(min(255, int(v * 1.15)) for v in c) + (255,))
            d.line([x + 1, 7 + hh - 1, x + ww - 1, 7 + hh - 1], fill=tuple(int(v * 0.8) for v in c) + (255,))
            x += ww + rr.randrange(3, 7)
        return im

    return {'barco': boat((150, 96, 60, 255)), 'barco2': boat((80, 110, 150, 255)), 'rede': net(),
            'alcapao': hatch(), 'luneta': telescope(), 'varal_b': varal(70), 'varal_b2': varal(52)}


def nossas():
    out = []
    for n, im in _nossas().items():
        a = np.array(im)
        a[:, :, 3] = np.where(a[:, :, 3] >= 128, 255, 0)
        img, fam = harmoniza_propria(a, [(40, 26, 22), (60, 50, 40), (60, 40, 20), (60, 50, 50)])
        if n.startswith('varal'):
            # roupas: tudo abaixo da corda (linha 6) e entre os postes
            mov = np.zeros(fam.shape, bool)
            mov[7:, 3:-3] = img[7:, 3:-3, 3] > 0
            out.append(Item(n, pendura(img, mov), periodo=2.2))
        else:
            out.append(Item(n, [img]))
    return out


def todas():
    out = []
    for n in sorted(RIV):
        if n in JA_FEITAS:
            continue
        out.append(peca(n))
        if CFG.get(n, {}).get('vira'):
            out.append(peca(n, True))
    return out + nossas()


# Peças que já foram refeitas para a floresta e o jardim (catalogo.py): em
# Rivera o gerador usa essas (mesmo desenho) em vez de refazer.
JA_FEITAS = {'arbusto_flor': 'arbusto_flor', 'arbusto_j': 'arbusto', 'arvore_j': 'arvore',
             'arvore_outono': 'arvore_outono', 'arvore_seca': 'arvore_seca', 'betula': 'betula',
             'cerejeira': 'cerejeira', 'cipreste': 'cipreste', 'flores_azuis': 'flores_azuis',
             'flores_brancas': 'flores_brancas', 'girassol': 'girassol', 'macieira': 'macieira',
             'pedra': 'pedra', 'pedra2': 'pedra2', 'roseira': 'roseira', 'tora': 'tronco'}

# Nomes que já existem no catálogo com outro desenho (as da Sun City são
# quadradas, de canteiro): em Rivera ganham nome próprio.
RENOME = {'arbusto': 'sebe', 'flores_verm': 'canteiro_verm', 'flores_amarelas': 'canteiro_amarelo',
          'flores_rosa': 'canteiro_rosa'}
