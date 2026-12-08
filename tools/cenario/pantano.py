# Peças do pântano: as compradas (pack6.png e pack2 (2).png) refeitas no
# estilo do jogo (sem contorno preto, cores acertadas) e as nossas (taboas,
# juncos, toco no brejo). Árvores, moitas, taboas e juncos mexem no vento e
# quando o gato passa.
import random
import numpy as np
import rivera as RV
from rivera_base import RIV
from arte import *
from plantas import Canvas, bend_points
import deserto as DS

P6 = 'pack6.png'
GARDEN = 'pack2 (2).png'
DESERT = 'pack2 (1).png'
# nome: (folha, x, y, w, h, configuração)
VERDE = RV.PLANTA_VERDE
COMPRADAS = {
    'cabana': (P6, 16, 282, 47, 37, None),
    'cabana_quebrada': (P6, 66, 280, 60, 41, None),
    'galpao': (P6, 127, 280, 50, 36, None),
    'casa_caida': (P6, 178, 275, 58, 41, None),
    'palafita': (P6, 223, 226, 34, 46, None),
    'palafita2': (P6, 256, 227, 32, 45, None),
    'deque': (P6, 182, 248, 35, 20, None),
    'telheiro': (P6, 134, 241, 37, 31, None),
    'barraco': (P6, 34, 243, 41, 28, None),
    'barraco_peq': (P6, 2, 245, 27, 25, None),
    'poco_velho': (P6, 36, 3, 25, 28, None),
    'cerca_podre': (P6, 2, 226, 44, 14, None),
    'arvore_morta_b': (P6, 264, 70, 16, 26, dict(anim='planta', mexe=['madeira', 'escuro', 'pedra_quente'], tipo='moita',
                                                 troca={'escuro': 'madeira'})),
    'galho_morto': (P6, 163, 164, 25, 28, dict(anim='planta', mexe=['madeira', 'escuro', 'pedra_quente'], tipo='moita',
                                               troca={'escuro': 'madeira'})),
    'moita_brejo': (P6, 229, 178, 23, 15, dict(anim='planta', mexe=VERDE + ['amarelo', 'pedra_quente', 'madeira'], tipo='moita')),
    'moita_brejo2': (P6, 229, 166, 21, 11, dict(anim='planta', mexe=VERDE + ['amarelo', 'pedra_quente', 'madeira'], tipo='moita')),
    # árvores do brejo: folhas escuras e tronco escuro
    'mangue': (DESERT, 207, 154, 34, 55, dict(anim='planta', mexe=VERDE, tipo='arvore', troca={'folha': 'folha_escura', 'oliva': 'musgo'})),
    'mangue_baixo': (DESERT, 244, 178, 27, 31, dict(anim='planta', mexe=VERDE, tipo='arvore', troca={'folha': 'folha_escura', 'oliva': 'musgo'})),
}
VIRA = {'cabana', 'cabana_quebrada', 'barraco', 'palafita', 'arvore_morta_b', 'galho_morto', 'moita_brejo',
        'mangue', 'mangue_baixo', 'telheiro', 'deque'}

STEM_B = ramp('1a2e22', '274430', '38603a', '4f7a42', '6c9450')
TABOA = ramp('2a1a12', '4a2e1a', '6e4426', '8e5c34')
JUNCO = ramp('1e3326', '2c4a30', '3f6436', '5a8040', '7c9e50', 'a2bc6a')


def _peca(nome, flip=False):
    s, x, y, w, h, cfg = COMPRADAS[nome]
    key = '_p_' + nome
    RIV[key] = (s, x, y, w, h)
    RV.CFG[key] = cfg or dict(anim=None)
    if cfg and cfg.get('troca') and cfg.get('tipo') == 'arvore':
        # só assim a troca de cores vale (o caminho das plantas de Rivera)
        RV.TROCA[key] = cfg['troca']
    it = RV.peca(key, flip)
    DS._so_a_maior(it)
    it.nome = nome + ('_v' if flip else '')
    it.rivera = False
    return it


class Taboa:
    """Touceira de taboas: folhas compridas e as hastes com a espiga marrom.
    render(bend_fn) como as moitas de plantas.py."""

    def __init__(self, seed, n=6, h=(10, 18), espigas=True):
        rr = random.Random(seed)
        self.items = []
        for i in range(n):
            x = rr.uniform(-6, 6)
            hh = rr.uniform(*h)
            lean = x * 0.3 + rr.uniform(-1.5, 1.5)
            spike = espigas and rr.random() < 0.55
            self.items.append((x, rr.uniform(-1.5, 1.5), hh, lean, rr.random(), spike))
        self.items.sort(key=lambda t: t[1])
        self.seed = seed
        self.w, self.hmax = 30, int(h[1] + 8)

    def render(self, bend_fn):
        cv = Canvas(self.w, self.hmax + 6, self.w // 2, self.hmax + 2)
        for k, (x, y, hh, lean, ph, spike) in enumerate(self.items):
            b = bend_fn(k, ph, hh)
            pts = bend_points(x * 0.4, y, hh, lean, b)
            n = len(pts) - 1
            for i, (px, py) in enumerate(pts):
                t = i / n
                if spike and t > 0.62 and t < 0.92:
                    c = TABOA[2] if (i % 2) else TABOA[3]
                    cv.px(px, py, c)
                    cv.px(px + 1, py, TABOA[1])
                    continue
                c = JUNCO[1] if t < 0.2 else JUNCO[2] if t < 0.5 else JUNCO[3] if t < 0.8 else JUNCO[4]
                cv.px(px, py, c)
                if not spike and t < 0.35:
                    cv.px(px + (1 if lean >= 0 else -1), py, JUNCO[2])
            if spike:
                # folha comprida saindo do pé
                d = 1 if k % 2 else -1
                for i in range(int(hh * 0.6)):
                    cv.px(x * 0.4 + d * (1 + i * 0.25) + b * (i / hh) ** 2, y - i, JUNCO[3] if i > 3 else JUNCO[2])
        for dx in range(-3, 4):
            cv.px(dx, 1, JUNCO[0] if abs(dx) < 3 else None)
        return cv.s


def toco_brejo(seed):
    """Toco podre com musgo (dentro d'água ou no barro)."""
    import troncos as TR
    return TR.toco(7, 6, seed=seed, moss=0.7)


def todas():
    import catalogo as C
    out = []
    for n in COMPRADAS:
        out.append(_peca(n))
        if n in VIRA:
            out.append(_peca(n, True))
    for v in range(4):
        out.append(C.tufo(f'taboa{v}', Taboa(100 + v, n=5 + v % 3, espigas=True), 100 + v, forca=2.5))
    for v in range(3):
        out.append(C.tufo(f'junco{v}', Taboa(120 + v, n=8, h=(7, 13), espigas=False), 120 + v, forca=3))
    for v in range(2):
        out.append(C.fixa(f'toco_brejo{v}', toco_brejo(140 + v)))
    return out
