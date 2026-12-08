# Peças do deserto: as compradas (pack2 (1).png) refeitas no estilo do jogo
# (sem contorno preto, cores acertadas) e as nossas (cactos, capim de duna,
# ossadas, rachaduras). Palmeiras, acácias, agaves e o capim mexem no vento e
# quando o gato passa.
import math, random
import numpy as np
import rivera as RV
from rivera_base import RIV
from arte import *
import plantas as PL

D = 'pack2 (1).png'
# nome: (x, y, w, h) na folha do deserto
COMPRADAS = {
    'palmeira': (165, 212, 38, 60),
    'palmeira_fina': (207, 216, 34, 56),
    'agave': (100, 243, 24, 29),
    'agave2': (131, 243, 26, 29),
    'acacia': (207, 154, 34, 55),
    'acacia_pequena': (244, 178, 27, 31),
    'cranio': (271, 170, 34, 36),
    'fossil': (306, 181, 40, 26),
    'rochas_arenito': (257, 90, 46, 37),
    'rocha_alta': (303, 109, 33, 52),
    'rocha_alta2': (341, 114, 36, 46),
    'pedra_arenito': (231, 105, 18, 18),
    'pedra_arenito2': (245, 136, 21, 20),
    'pedra_arenito3': (276, 137, 23, 19),
    'pedras_baixas': (146, 138, 28, 18),
    'tenda': (418, 262, 90, 73),
    'santuario': (242, 218, 61, 70),
    'placa_deserto': (38, 249, 23, 52),
    'poco_areia': (211, 26, 58, 70),
    'arco_portal': (406, 347, 98, 69),
    'casa_cupula': (289, 384, 62, 64),
    'casa_baixa': (224, 392, 64, 56),
    'torre_areia': (453, 420, 53, 91),
    'quiosque': (163, 432, 58, 80),
    'muro_areia': (289, 456, 62, 56),
    'arco_pequeno': (355, 386, 43, 44),
    'jarro': (36, 216, 26, 34),
}
PLANTAS = {
    'palmeira': ('arvore', RV.PLANTA_VERDE),
    'palmeira_fina': ('arvore', RV.PLANTA_VERDE),
    'acacia': ('arvore', RV.PLANTA_VERDE),
    'acacia_pequena': ('arvore', RV.PLANTA_VERDE),
    'agave': ('moita', RV.PLANTA_VERDE + ['amarelo']),
    'agave2': ('moita', RV.PLANTA_VERDE + ['amarelo']),
}
VIRA = {'palmeira', 'palmeira_fina', 'acacia', 'acacia_pequena', 'agave', 'agave2', 'cranio', 'fossil',
        'rochas_arenito', 'rocha_alta', 'rocha_alta2', 'pedra_arenito2', 'pedra_arenito3', 'pedras_baixas', 'tenda'}

CACTO = ramp('16302a', '1f4a32', '2c6638', '3f823c', '5c9e44', '86bc58', 'b8d880')
FLOR_CACTO = ramp('6a1a3a', 'c0306a', 'f06a9a', 'ffb0cc')
OSSO = ramp('4a4038', '7a6c5c', 'a89a86', 'd4c8b2', 'f2ead8')
AREIA_SECA = ramp('5a3a22', '8a6034', 'b48a4c', 'd4b06a', 'ecd296', 'fbeec4')


def _peca(nome, flip=False):
    """A comprada refeita (com o mesmo caminho de Rivera)."""
    x, y, w, h = COMPRADAS[nome]
    key = '_d_' + nome
    RIV[key] = (D, x, y, w, h)
    tipo = PLANTAS.get(nome)
    if tipo:
        RV.CFG[key] = dict(anim='planta', mexe=tipo[1], tipo=tipo[0])
    else:
        RV.CFG[key] = dict(anim=None)
    it = RV.peca(key, flip)
    _so_a_maior(it)
    it.nome = nome + ('_v' if flip else '')
    it.rivera = False
    return it


def _so_a_maior(it):
    """Tira pedacinhos de peças vizinhas que vieram no recorte: fica só o
    maior pedaço (com uma folga em volta, para não cortar folhas soltas)."""
    from scipy import ndimage
    al = np.zeros(it.img.shape[:2], bool)
    for f in it.vento + it.sacode_d + it.sacode_e:
        al |= f[:, :, 3] > 0
    lab, k = ndimage.label(ndimage.binary_dilation(al, iterations=2))
    if k <= 1:
        return
    big = np.argmax(ndimage.sum(al, lab, range(1, k + 1))) + 1
    fora = lab != big
    for f in it.vento + it.sacode_d + it.sacode_e:
        f[fora] = 0
    ys, xs = np.nonzero(~fora & al)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    it.vento = [f[y0:y1, x0:x1].copy() for f in it.vento]
    it.sacode_d = [f[y0:y1, x0:x1].copy() for f in it.sacode_d]
    it.sacode_e = [f[y0:y1, x0:x1].copy() for f in it.sacode_e]


# --- nossas -------------------------------------------------------------------
def _cacto_corpo(s, x, y0, y1, r, R):
    """Um gomo de cacto em pé (coluna arredondada com costelas e espinhos):
    de y0 (base) até y1 (topo), raio r. Luz da esquerda."""
    for y in range(int(y1), int(y0) + 1):
        top = y - y1
        rr_ = r if top > r else max(1, int(round(math.sqrt(max(0, r * r - (r - top) ** 2)))))
        for dx in range(-rr_, rr_ + 1):
            t = (dx + rr_) / max(1, 2 * rr_)
            k = 5 - int(t * 4.2)
            if dx in (-rr_, rr_):
                k = 1 if dx == rr_ else 2
            elif (dx + 100) % 3 == 0:
                k = max(1, k - 1)       # costela
            if top <= 1:
                k = min(6, k + 1)
            s.put(x + dx, y, R[k])
    # espinhos (pontinhos claros nas costelas)
    for y in range(int(y1) + 2, int(y0), 3):
        for dx in range(-r + 1, r, 3):
            if (y + dx) % 2 == 0:
                s.put(x + dx, y, R[6])


def cacto(seed, alto=28, bracos=2, flor=False):
    rr = random.Random(seed)
    W, H = 30, alto + 6
    s = Spr(W, H, W // 2, H - 2)
    x0, base = W // 2, H - 2
    r = 3
    # braços: saem de lado, sobem em L
    lados = rr.sample([-1, 1], k=min(2, bracos)) if bracos else []
    for lado in lados:
        hy = base - rr.randint(int(alto * 0.35), int(alto * 0.6))
        L = rr.randint(5, 7)
        top = hy - rr.randint(6, 11)
        for i in range(r, L + 1):
            for dy in range(-2, 3):
                k = 3 if dy < 0 else 2
                if dy == -2:
                    k = 4
                if dy == 2:
                    k = 1
                s.put(x0 + lado * i, hy + dy, CACTO[k])
        _cacto_corpo(s, x0 + lado * L, hy + 1, top, 2, CACTO)
    _cacto_corpo(s, x0, base, base - alto, r, CACTO)
    if flor:
        for dx in (-1, 0, 1):
            s.put(x0 + dx, base - alto - 1, FLOR_CACTO[2])
        s.put(x0, base - alto - 2, FLOR_CACTO[3])
        s.put(x0 - 1, base - alto, FLOR_CACTO[1])
    return s.trim()


def cacto_bola(seed, r=6):
    """Cacto redondo (barril) com flores no alto."""
    W = 2 * r + 4
    s = Spr(W, W, W // 2, W - 2)
    cx, cy = W // 2, W - 2 - r
    for y in range(W):
        for x in range(W):
            dx, dy = (x - cx) / r, (y - cy) / (r * 0.95)
            d = dx * dx + dy * dy
            if d <= 1:
                k = 5 - int((dx + 1) * 2.1) + (1 if dy < -0.5 else 0)
                if abs(dx) > 0.86 or d > 0.86:
                    k = 1
                elif (x - cx) % 3 == 0:
                    k = max(1, k - 1)
                s.put(x, y, CACTO[int(np.clip(k, 0, 6))])
    rr = random.Random(seed)
    for _ in range(3):
        x = cx + rr.randint(-2, 2)
        s.put(x, cy - r, FLOR_CACTO[2])
        s.put(x, cy - r - 1, FLOR_CACTO[3])
    return s.trim()


def figo_da_india(seed):
    """Palma (raquetes ovais empilhadas)."""
    rr = random.Random(seed)
    s = Spr(28, 26, 14, 24)
    pads = [(14, 18, 5, 6)]
    for i in range(rr.randint(3, 5)):
        px, py, rx, ry = rr.choice(pads)
        a = rr.uniform(-1.2, 1.2)
        nx, ny = px + math.sin(a) * ry * 1.2, py - math.cos(a) * ry * 1.3
        pads.append((nx, ny, rr.randint(3, 4), rr.randint(4, 5)))
    for px, py, rx, ry in pads:
        for y in range(int(py - ry), int(py + ry) + 1):
            for x in range(int(px - rx), int(px + rx) + 1):
                dx, dy = (x - px) / rx, (y - py) / ry
                d = dx * dx + dy * dy
                if d <= 1:
                    k = 4 - int((dx + 1) * 1.5) + (1 if dy < -0.4 else 0)
                    if d > 0.75:
                        k = 1
                    s.put(x, y, CACTO[int(np.clip(k, 1, 6))])
        if rr.random() < 0.5:
            s.put(px, py - ry, FLOR_CACTO[2])
    for px, py, rx, ry in pads:
        for _ in range(3):
            s.put(px + rr.randint(-rx + 1, rx - 1), py + rr.randint(-ry + 1, ry - 1), CACTO[6])
    return s.trim()


def ossada(seed):
    """Costelas saindo da areia."""
    rr = random.Random(seed)
    s = Spr(34, 16, 17, 14)
    for i in range(5):
        x = 6 + i * 5 + rr.randint(-1, 1)
        h = 9 - abs(i - 2) * 2 + rr.randint(0, 2)
        for j in range(h):
            xx = x + int(round(math.sin(j / h * 1.4) * 3))
            s.put(xx, 14 - j, OSSO[3 if j < h - 1 else 4])
            s.put(xx + 1, 14 - j, OSSO[1])
    for x in range(4, 30):
        s.put(x, 14, OSSO[2] if x % 4 else OSSO[1])
    return s.trim()


def duna_capim(seed):
    return PL.Moita('capim_seco', seed, n=7, h=(4, 9), spread=5)


def _tufo(nome, moita, seed):
    import catalogo as C
    it = C.tufo(nome, moita, seed, forca=3)
    return it


def todas():
    out = []
    for n in COMPRADAS:
        out.append(_peca(n))
        if n in VIRA:
            out.append(_peca(n, True))
    import catalogo as C
    for i, (alto, br, fl) in enumerate([(30, 2, True), (24, 1, False), (34, 2, False), (18, 0, True), (26, 1, True)]):
        out.append(C.fixa(f'cacto{i}', cacto(40 + i, alto, br, fl)))
    for i, r in enumerate((6, 4)):
        out.append(C.fixa(f'cacto_bola{i}', cacto_bola(i, r)))
    for i in range(2):
        out.append(C.fixa(f'palma{i}', figo_da_india(70 + i)))
    out.append(C.fixa('ossada', ossada(3)))
    for v in range(3):
        out.append(_tufo(f'capim_duna{v}', duna_capim(80 + v), 80 + v))
    return out
