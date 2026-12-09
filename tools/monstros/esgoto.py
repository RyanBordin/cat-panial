# Monstros do esgoto de Rivera: rato (rápido, anda em bando), ratazana (o
# rato gordo, aguenta mais e morde forte), barata gigante (corre muito e dá
# bote curto) e a gosma do esgoto (prima da gosma da floresta, deixa lento).
import math
from rig import P, leg, wave, ease, poly
import floresta

# -------------------------------------------------------------------- ratos
RATO = dict(b=P('#7a6e6a'), d=P('#5a504e'), l=P('#988c86'), p=P('#d89a9a'), pd=P('#b07a7c'),
            k=P('#1e1a1c'), w=P('#f0ece4'), e=P('#e04848'))
RATAZANA = dict(b=P('#6a5a48'), d=P('#4a3e32'), l=P('#86745e'), p=P('#c88a86'), pd=P('#9a6a66'),
                k=P('#1e1a1c'), w=P('#f0ece4'), e=P('#f0c040'))


def _rato(cv, anim, t, C, gordo):
    phase, stride, lift, bob, lean, mouth, flip, sniff = t, 0.0, 0.0, 0.0, 0.0, False, 0.0, 0.0
    tail_up = 0.0
    if anim == 'parado':
        sniff = wave(t, 3) * 0.6
        bob = 0.3 * wave(t)
        tail_up = 0.5 + 0.5 * wave(t)
    elif anim == 'anda':
        stride, lift = (2.4 if not gordo else 1.8), 1.2
        phase = (t * 2) % 1
        bob = abs(wave(t, 2)) * 0.7
        tail_up = 0.3 * wave(t, 2)
    elif anim == 'prepara':
        k = ease(t)
        lean = -1.6 * k
        tail_up = 2.5 * k
        bob = (0.5 if int(t * 12) % 2 else 0) + k * 0.8
        mouth = t > 0.5
    elif anim == 'ataque':
        k = math.sin(min(1, t * 2.0) * math.pi / 2)
        lean = -1.6 + 5.0 * k
        mouth = True
        tail_up = 1.5 * (1 - k)
        bob = -0.8 * math.sin(t * math.pi)
    elif anim == 'dano':
        lean, bob = -2.0, 1.0
    elif anim == 'morre':
        flip = ease(min(1, t * 1.6))
    rx, ry = (4.2, 2.2) if not gordo else (6.4, 3.4)
    hip = -1.0 - ry + bob * 0.5
    bx = lean
    if flip > 0.5:
        # de barriga pra cima, perninhas pro alto, tremendo
        cy = -ry + 0.5
        cv.ellipse(0, cy, rx, ry * 0.9, C['l'], C['b'])
        for i, x in enumerate((-3, -1, 2, 4)):
            tw = wave(t, 3, i * 0.25) * (1 - t) * 0.8
            cv.line(x, cy - ry + 0.5, x + tw, cy - ry - 2, C['pd'])
        cv.line(-rx, cy, -rx - 5, cy + 0.5, C['p'])
        cv.put(rx + 1, cy, C['d'])
        cv.put(rx + 1.5, cy - 1, C['k'])
        return
    # rabo comprido, curvo, atrás
    tx0, ty0 = bx - rx + 0.5, hip + 0.5
    pts = []
    for i in range(9):
        k = i / 8
        x = tx0 - k * (8 if not gordo else 9)
        y = ty0 + k * 2.2 - math.sin(k * math.pi) * (1.0 + tail_up) + wave(t, 1, k * 0.6) * 0.6 * k
        pts.append((x, y))
    for (a, b) in zip(pts, pts[1:]):
        cv.line(a[0], a[1], b[0], b[1], C['p'])
    # patas de trás e da frente (atrás do corpo, as do lado de lá mais escuras)
    if anim != 'morre' or flip < 0.2:
        for x, ph, col in ((bx - rx * 0.5, phase + 0.5, C['pd']), (bx + rx * 0.5, phase, C['pd'])):
            leg(cv, x - 0.5, hip + ry * 0.8, ph, 2, col, stride * 0.7, lift * 0.7)
        for x, ph, col in ((bx - rx * 0.5 + 1, phase, C['p']), (bx + rx * 0.5 + 1, phase + 0.5, C['p'])):
            leg(cv, x, hip + ry * 0.8, ph, 2, col, stride * 0.7, lift * 0.7)
    # corpo
    cv.ellipse(bx, hip, rx, ry, C['b'], C['d'], C['l'], shade=0.32, hi=0.3)
    if gordo:
        # pelo arrepiado nas costas
        for i in range(-3, 3):
            cv.put(bx + i * 1.6, hip - ry - 0.4 + (i % 2) * 0.5, C['d'])
    # cabeça: focinho fino pra frente
    hx, hy = bx + rx - 0.5 + sniff * 0.3, hip - ry * 0.35
    if flip > 0:
        hy += flip * 2
    poly(cv, [(hx - 2, hy - 2.2), (hx + 1.5, hy - 1.6), (hx + 4.2 + sniff * 0.4, hy + 0.2),
              (hx + 1.5, hy + 1.8), (hx - 2, hy + 1.8)], C['b'])
    cv.put(hx + 4.4 + sniff * 0.4, hy + 0.2, C['p'])          # narizinho
    cv.ellipse(hx - 0.8, hy - 2.6, 1.4, 1.4, C['l'], C['p'])  # orelha
    cv.put(hx + 1.2, hy - 0.8, C['e'] if anim in ('prepara', 'ataque') else C['k'])
    # bigode
    cv.put(hx + 4.6 + sniff, hy - 0.6, C['l'])
    cv.put(hx + 4.6 + sniff, hy + 1.0, C['l'])
    if mouth:
        cv.put(hx + 3.0, hy + 1.6, C['k'])
        cv.put(hx + 3.6, hy + 2.2, C['w'])   # dentão
        cv.put(hx + 2.4, hy + 2.2, C['w'])
    if anim == 'dano':
        cv.put(hx + 1.2, hy - 0.8, C['w'])
    if anim == 'morre' and flip <= 0.5 and t > 0.1:
        cv.put(hx + 1.2, hy - 0.8, C['w'])


def rato(cv, anim, t):
    _rato(cv, anim, t, RATO, False)


def ratazana(cv, anim, t):
    _rato(cv, anim, t, RATAZANA, True)


# ------------------------------------------------------------ barata gigante
B = dict(b=P('#7a4228'), d=P('#4e2a1a'), l=P('#b06a3e'), s=P('#e0a070'), k=P('#1c1412'),
         a=P('#5a3422'), w=P('#c8a88a'))


def barata(cv, anim, t):
    phase, stride, lift, lean, wings, flip, bob = t, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0
    ant = wave(t, 2) * 0.8
    if anim == 'parado':
        ant = wave(t, 1) * 1.6
        bob = 0.2 * wave(t, 2)
    elif anim == 'anda':
        stride, lift = 2.2, 1.0
        phase = (t * 3) % 1
        ant = wave(t, 3) * 1.0
    elif anim == 'prepara':
        k = ease(t)
        lean = -1.2 * k
        wings = 0.4 * k + (0.2 if int(t * 14) % 2 else 0)
        ant = 2.0 * k
    elif anim == 'ataque':
        k = math.sin(min(1, t * 2.2) * math.pi / 2)
        lean = -1.2 + 6 * k
        wings = 1.0 - 0.6 * k
    elif anim == 'dano':
        lean, wings = -1.5, 0.3
    elif anim == 'morre':
        flip = ease(min(1, t * 1.6))
    if flip > 0.5:
        cy = -2.5
        cv.ellipse(0, cy, 6, 2.2, B['w'], B['a'])
        for i, x in enumerate((-4, -2, 0, 2, 4)):
            tw = wave(t, 4, i * 0.2) * (1 - t) * 1.0
            cv.line(x, cy - 2, x + tw + (i - 2) * 0.6, cy - 4.5, B['d'])
        return
    by = -3.0 + bob
    bx = lean
    # patas (6), finas, dobradas
    for i, x in enumerate((-3.5, 0.0, 3.0)):
        ph = phase + (0.5 if i % 2 else 0)
        leg(cv, bx + x - 0.5, by + 1, ph + 0.5, 3, B['d'], stride, lift, knee=-1.2)
        leg(cv, bx + x + 0.5, by + 1, ph, 3, B['a'], stride, lift, knee=-1.2)
    # corpo achatado e brilhante
    cv.ellipse(bx, by, 6.5, 2.4, B['b'], B['d'], B['l'], shade=0.35, hi=0.35)
    cv.line(bx - 5, by - 1.6, bx + 2, by - 2.2, B['s'])        # brilho do casco
    if wings > 0:
        for side, col in ((-1, B['a']), (1, B['l'])):
            ang = wings * (0.9 if side == 1 else 0.6)
            tip = (bx - 7 + ang * 2, by - 1 - ang * 6)
            poly(cv, [(bx + 2, by - 2), (bx - 1, by - 3 - ang * 3), tip, (bx - 6, by - 1)], col)
    # cabeça e antenas compridas
    hx, hy = bx + 6.5, by + 0.2
    cv.ellipse(hx, hy, 1.6, 1.4, B['d'])
    cv.put(hx + 0.6, hy - 0.4, B['k'])
    for k, col in ((0, B['d']), (1, B['a'])):
        a0 = hx + 1
        cv.line(a0, hy - 1, a0 + 4 + k, hy - 4 - ant - k, col)
        cv.line(a0 + 4 + k, hy - 4 - ant - k, a0 + 8 + k, hy - 3.5 - ant * 1.5 - k, col)


# ---------------------------------------------------------- gosma do esgoto
GE = dict(a=P('#7c8a4a'), b=P('#5e6a36'), c=P('#46502a'), f=P('#c4cc7a'), k=P('#1e2414'),
          m=P('#9aa660'))


def gosma_esgoto(cv, anim, t):
    antes = floresta.G
    floresta.G = GE
    try:
        floresta.gosma(cv, anim, t)
    finally:
        floresta.G = antes
    # bolhinhas de lodo
    if anim in ('parado', 'anda'):
        cv.put(-3 + wave(t) * 0.5, -7 - (t * 4) % 4, GE['f'])


MONSTROS = [
    ('Rato', rato),
    ('Ratazana', ratazana),
    ('Barata', barata),
    ('Gosma do esgoto', gosma_esgoto),
]
