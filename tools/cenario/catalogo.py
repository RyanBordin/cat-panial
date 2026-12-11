# Todas as peças de cenário do Prismo com seus quadros:
#   vento   VENTO_N quadros, uma volta em VENTO_T segundos (sempre)
#   sacode  SACODE_N quadros em SACODE_T segundos, empurrão pra direita
#           (sacode_d) e pra esquerda (sacode_e), quando o gato encosta
# Todos os quadros de uma peça têm o mesmo tamanho; o quadro 0 do vento é a
# imagem parada (a que vai no mapa e no Tiled).
import math
import numpy as np
import pecas as PC, troncos as TR, plantas as PL, ponte as PO, pedras as PD
from arte import *

VENTO_N, VENTO_T = 12, 2.8
SACODE_N, SACODE_T = 14, 1.1


def _crop(frames):
    """Recorta todos os quadros na mesma caixa (a união do que aparece)."""
    al = np.zeros(frames[0].shape[:2], bool)
    for f in frames:
        al |= f[:, :, 3] > 0
    ys, xs = np.nonzero(al)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    return [f[y0:y1, x0:x1].copy() for f in frames], (x0, y0)


def _push(i, lado):
    x = i / SACODE_N
    return lado * math.exp(-3.4 * x) * math.cos(math.tau * x * 2.3)


class Item:
    def __init__(self, nome, vento, sacode_d=None, sacode_e=None, kind='chao', pe=None, raio=0):
        allf = vento + (sacode_d or []) + (sacode_e or [])
        allf, _ = _crop(allf)
        nv, ns = len(vento), len(sacode_d or [])
        self.nome = nome
        self.vento = allf[:nv]
        self.sacode_d = allf[nv:nv + ns]
        self.sacode_e = allf[nv + ns:]
        self.kind, self.pe = kind, pe
        self.periodo = None

    @property
    def img(self):
        return self.vento[0]

    @property
    def animada(self):
        return len(self.vento) > 1 or len(self.sacode_d) > 0


def comprada(nome, base_nome, flip=False, seed=0, pe=None):
    c = PC.Comprada(base_nome, seed, flip)
    if not c.mov:
        return Item(nome, [c.render(0).a], kind='chao', pe=pe)
    wa = c.wind_amp()
    vento = [c.render(math.sin(math.tau * i / VENTO_N) * wa).a for i in range(VENTO_N)]
    sd, se = [], []
    for lado, out in ((1, sd), (-1, se)):
        for i in range(SACODE_N):
            d = i / SACODE_N * SACODE_T
            out.append(c.render(_push(i, lado) * c.push_mult(), d, lado, seed=7 + len(nome)).a)
    return Item(nome, vento, sd, se, pe=pe)


def _canvas(spr, W=80, H=60, ox=40, oy=50):
    """Põe o Spr (com pés em ox,oy) numa tela fixa, pra alinhar os quadros."""
    a = np.zeros((H, W, 4), np.uint8)
    x0, y0 = ox - spr.ox, oy - spr.oy
    sa = spr.a
    h, w = sa.shape[:2]
    X0, Y0 = max(0, x0), max(0, y0)
    X1, Y1 = min(W, x0 + w), min(H, y0 + h)
    sub = sa[Y0 - y0:Y1 - y0, X0 - x0:X1 - x0]
    m = sub[:, :, 3] > 0
    a[Y0:Y1, X0:X1][m] = sub[m]
    return a


def tufo(nome, moita, seed=0, forca=2.5):
    t = PC.Tufo(moita, seed, forca)
    vento = [_canvas(t.render(i / VENTO_N * math.tau / 2.6, 0.0)) for i in range(VENTO_N)]
    sd = [_canvas(t.render(0, _push(i, 1), wind=0.3)) for i in range(SACODE_N)]
    se = [_canvas(t.render(0, _push(i, -1), wind=0.3)) for i in range(SACODE_N)]
    return Item(nome, vento, sd, se, kind='livre')


def samambaia(nome, seed, size=10):
    s = PC.Samambaia(seed, size)
    vento = [_canvas(s.render(math.sin(math.tau * i / VENTO_N) * 0.6)) for i in range(VENTO_N)]
    sd = [_canvas(s.render(_push(i, 1) * 2.5)) for i in range(SACODE_N)]
    se = [_canvas(s.render(_push(i, -1) * 2.5)) for i in range(SACODE_N)]
    return Item(nome, vento, sd, se, kind='livre')


def fixa(nome, spr, kind='chao', pe=None):
    return Item(nome, [spr.a], kind=kind, pe=pe)


def todas():
    out = []
    add = out.append
    # --- refeitas em cima das compradas (os nomes antigos continuam) -------
    for n in ['arbusto', 'arbusto_flor', 'arvore', 'arvore_outono', 'betula', 'cipreste', 'macieira', 'cerejeira',
              'arvore_seca', 'girassol', 'flores_verm', 'flores_brancas', 'flores_amarelas', 'flores_azuis', 'roseira',
              'pedra', 'pedra2', 'pedra3', 'pedra_musgo', 'pedregulho', 'menir', 'pedra_pequena']:
        add(comprada(n, n))
    # variações: viradas e de estação
    for n, b, fl in [('arbusto_v', 'arbusto', True), ('arbusto_escuro', 'arbusto_escuro', False),
                     ('arbusto_escuro_v', 'arbusto_escuro', True), ('arbusto_outono', 'arbusto_outono', False),
                     ('arbusto_flor_v', 'arbusto_flor', True), ('arvore_v', 'arvore', True),
                     ('arvore_outono_v', 'arvore_outono', True), ('betula_v', 'betula', True),
                     ('macieira_v', 'macieira', True), ('cerejeira_v', 'cerejeira', True),
                     ('arvore_seca_v', 'arvore_seca', True), ('roseira_v', 'roseira', True),
                     ('pedra_v', 'pedra', True), ('pedra_musgo_v', 'pedra_musgo', True),
                     ('pedregulho_v', 'pedregulho', True), ('menir_v', 'menir', True)]:
        add(comprada(n, b, fl, seed=len(n)))
    add(fixa('pedra_media', PD.from_pack('pedra', seed=2, flip=True, scale=0.7)))
    add(fixa('pedra_musgo_grande', PD.from_pack('pedra_musgo', seed=5, scale=1.3, moss=0.5)))
    add(fixa('pedregulho_pequeno', PD.from_pack('pedregulho', seed=3, flip=True, scale=0.7, ramp=STONE_WARM)))
    add(fixa('pedra_azul', PD.from_pack('pedra', seed=5, angle=35, ramp=STONE_BLUE)))
    add(fixa('pedra_azul_pequena', PD.from_pack('pedra2', seed=4, scale=0.6, ramp=STONE_BLUE)))
    # --- troncos, tocos e galhos ------------------------------------------
    add(fixa('tronco', TR.tronco(36, 5, 8, seed=1)))
    for a in (30, 55, 80, 100, 125, 150, 172):
        add(fixa(f'tronco_{a}', TR.tronco(32, 5, a, seed=a, moss=0.3 if a in (150,) else 0)))
    add(fixa('tronco_musgo', TR.tronco(36, 5, 172, seed=9, moss=0.4)))
    add(fixa('tronco_fino', TR.tronco(24, 3.5, 20, seed=11)))
    add(fixa('tronco_fino_v', TR.tronco(24, 3.5, 160, seed=12)))
    add(fixa('toco', TR.toco(seed=1)))
    add(fixa('toco_pequeno', TR.toco(5, 5, seed=4, moss=0.5)))
    add(fixa('toco_grande', TR.toco(8, 9, seed=6, moss=0.15)))
    for i, a in enumerate((10, 50, 140, 170)):
        add(fixa(f'galho{i}', TR.galho(16, a, seed=a, leaves=LEAF if i % 2 == 0 else None), kind='tapete'))
    # --- plantinhas (o gato passa por dentro) -----------------------------
    kinds = ['margarida', 'papoula', 'amarela', 'azul', 'rosa', 'lavanda', 'laranja']
    for i, k in enumerate(kinds):
        for v in range(2):
            add(tufo(f'flor_{k}{v}', PL.Moita(k, i * 10 + v, big=k in ('margarida', 'papoula')), i * 10 + v))
    for v in range(4):
        add(tufo(f'capim{v}', PL.Moita('capim', 30 + v, n=9, h=(5, 11), spread=5), 30 + v, forca=3))
    add(tufo('capim_seco', PL.Moita('capim_seco', 20, n=8, h=(5, 10), spread=4), 20, forca=3))
    for v in range(3):
        add(samambaia(f'samambaia{v}', v, size=(10, 8, 12)[v]))
    for i, k in enumerate(['vermelho', 'marrom', 'roxo']):
        add(fixa(f'cogumelo_{k}', PL.cogumelos(i, k), kind='livre'))
    for i in range(3):
        add(fixa(f'pedrinhas{i}', PL.pedrinhas(i), kind='tapete'))
    # --- Rivera (rivera.py) ------------------------------------------------
    import rivera
    out += rivera.todas()
    # --- deserto (deserto.py): sempre no fim, para não mexer nas de cima ----
    import deserto
    out += deserto.todas()
    # --- pântano (pantano.py) ---------------------------------------------
    import pantano
    out += pantano.todas()
    # --- moitas de esconder por bioma (moitas_bioma.py): sempre no fim ------
    import moitas_bioma
    out += moitas_bioma.todas(Item, VENTO_N, SACODE_N, _push)
    return out


def ponte(w, h, seed=0):
    return PO.ponte(w, h, seed=seed)
