# Monstros do deserto: golpes fortes com aviso longo.
import math
from rig import P, leg, wave, ease, poly
from corpo import morto

# ---------------------------------------------------------------- escorpião
Z = dict(o=P('#b8743e'), d=P('#8e5530'), l=P('#d08e52'), k=P('#2a1a12'), r=P('#5a2e1e'))


def escorpiao(cv, anim, t):
    phase, stride, lift, curl, strike, bob, shake = t, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0
    if anim == 'parado':
        curl = 0.15 * wave(t)
    elif anim == 'anda':
        phase = (t * 2) % 1
        stride, lift = 1.2, 1.0
        curl = 0.15 * wave(t, 2)
        bob = abs(wave(t, 4)) * 0.4
    elif anim == 'prepara':
        curl = -0.5 * ease(t)  # ferrão sobe e recua
        shake = (0.6 if int(t * 14) % 2 else -0.6) * ease(t)
    elif anim == 'ataque':
        strike = math.sin(min(1, t * 2) * math.pi / 2) if t < 0.6 else 1 - (t - 0.6) / 0.4
    elif anim == 'dano':
        curl, bob = 0.3, 0.5
    elif anim == 'morre':
        bob = ease(t) * 1.5
        curl = 0.8 * ease(t)
    by = -3 + bob
    if anim != 'morre' or t < 0.4:
        for i, x in enumerate((-4, -2, 0, 2)):
            leg(cv, x, by + 1, phase + i * 0.25, 2, Z['d'], stride, lift, knee=-1)
    # Corpo segmentado.
    for i, x in enumerate(range(-5, 5, 2)):
        cv.ellipse(x + shake, by, 1.8, 1.9 - abs(x) * 0.05, Z['o'], Z['d'], Z['l'], shade=0.35)
    # Pinças.
    for dy, col in ((0.5, Z['d']), (-0.5, Z['o'])):
        reach = 2 + strike * 1.5
        cv.line(4 + shake, by + dy, 6 + reach, by - 1 + dy, col)
        cv.ellipse(7 + reach + shake, by - 1.5 + dy, 1.5, 1.1, col)
    cv.put(5 + shake, by - 1, Z['k'])
    # Rabo: arco que sobe por trás e curva por cima do corpo.
    cx, cy, r = -4.0 + shake + strike * 3, by - 6.5 + strike, 3.6 + strike * 1.0
    a0 = math.radians(250)
    a1 = math.radians(-5 - curl * 60 - strike * 50)
    n = 11
    pts = []
    for i in range(n + 1):
        a = a0 + (a1 - a0) * i / n
        pts.append((cx + math.cos(a) * r, cy - math.sin(a) * r))
    for i, (x, y) in enumerate(pts):
        rr = 1.4 - i * 0.07
        cv.ellipse(x, y, rr, rr, Z['o'], Z['d'])
    ex, ey = pts[-1]
    dx, dy = math.cos(a1 - 1.2), -math.sin(a1 - 1.2)
    cv.line(ex, ey, ex + dx * 1.4, ey + dy * 1.4, Z['r'])
    cv.put(ex + dx * 2.2, ey + dy * 2.2, Z['k'])


# --------------------------------------------------------------- cobra-areia
C = dict(c=P('#c89a52'), d=P('#9a7038'), l=P('#e3c286'), k=P('#241a10'), r=P('#b84a3a'),
         a=P('#d9b47a'))


def cobra(cv, anim, t):
    # Corpo em S que ondula; a cabeça ergue no bote.
    n, amp, head_up, reach, buried = 14, 1.0, 4.0, 0.0, 0.0
    if anim == 'parado':
        amp = 0.6
        head_up = 4 + wave(t) * 0.6
    elif anim == 'anda':
        amp = 1.6
    elif anim == 'prepara':
        head_up = 4 + 3 * ease(t)
        amp = 0.6
        reach = -2 * ease(t)
    elif anim == 'ataque':
        k = math.sin(t * math.pi)
        reach = -2 + 10 * k
        head_up = 7 - 5 * k
    elif anim == 'dano':
        head_up = 2
    elif anim == 'morre':
        head_up = 4 * (1 - ease(t))
        amp = 0.3
        buried = ease(t)
    pts = []
    for i in range(n):
        x = -8 + i * 1.0 + (reach * (i / n) ** 3)
        y = -1 - wave(t, 1, -i * 0.08) * amp * (0.4 + 0.6 * (i % 7) / 7) * (0 if anim == 'morre' else 1)
        if i > n - 5:
            y -= (i - (n - 5)) / 4 * head_up
        pts.append((x, y))
    for i, (x, y) in enumerate(pts):
        r = 1.2 if i < n - 2 else 1.5
        if buried and i < n * buried:
            continue
        cv.ellipse(x, y, r, r, C['c'], C['d'])
        if i % 3 == 1:
            cv.put(x, y - 1, C['l'])
    hx, hy = pts[-1]
    cv.ellipse(hx + 1.5, hy, 2.0, 1.4, C['c'], C['d'])
    cv.put(hx + 2, hy - 1, C['k'])
    if anim in ('parado', 'prepara') and int(t * 6) % 2 == 0:
        cv.line(hx + 3.5, hy + 0.5, hx + 5, hy + 0.5, C['r'])
    if anim == 'ataque':
        cv.put(hx + 3.5, hy + 1, P('#f0e8d8'))
    if buried:
        for i in range(int(4 * buried)):
            cv.put(-6 + i * 3, 0, C['a'])


# ------------------------------------------------------------- besouro-bola
B = dict(b=P('#3e5a6a'), h=P('#6f9aa0'), d=P('#2b3e4a'), a=P('#c79a5a'), e=P('#a57a40'),
         f=P('#dcb47a'), k=P('#141a1e'))


def besouro(cv, anim, t):
    phase, stride, lift, roll, ballx, push, bob = t, 1.2, 1.0, t, 9.5, 0.0, 0.0
    if anim == 'parado':
        stride, lift = 0, 0
        roll = 0
        bob = 0.4 * wave(t)
    elif anim == 'anda':
        phase = (t * 2) % 1
    elif anim == 'prepara':
        stride, lift = 0, 0
        push = -2 * ease(t)
        roll = 0
        bob = 0.5 if int(t * 12) % 2 else 0
    elif anim == 'ataque':
        phase = (t * 3) % 1
        stride = 1.8
        roll = t * 3
        ballx = 9.5 + t * 10
    elif anim == 'dano':
        stride, lift, roll = 0, 0, 0
        push = -1
    elif anim == 'morre':
        stride, lift, roll = 0, 0, 0
        bob = ease(t) * 1.5
    by = -4.5 + bob
    # Bola de areia (rola).
    br = 5.2
    bx = ballx + push * 0.5
    cv.ellipse(bx, -br, br, br, B['a'], B['e'], B['f'], shade=0.3, hi=0.3)
    for i in range(4):
        a = roll * 2 * math.pi + i * math.pi / 2
        cv.put(bx + math.cos(a) * 2.5, -br + math.sin(a) * 2.5, B['e'])
    # Patas (as da frente empurram a bola).
    if anim != 'morre' or t < 0.3:
        for i, x in enumerate((-3, 0, 3)):
            leg(cv, x + push, by + 1, phase + i * 0.33, 3, B['d'], stride, lift, knee=-1)
        cv.line(4 + push, by, bx - br + 0.5, by - 1, B['d'])
    else:
        for x in (-3, 0, 3):
            cv.line(x, by - 3, x + 1, by - 5, B['d'])
    # Casco.
    cv.ellipse(push, by - 0.5, 5.5, 3.5, B['b'], B['d'], B['h'], shade=0.3, hi=0.3)
    cv.line(push - 1, by - 3.5, push - 1, by + 1, B['d'])
    cv.put(push + 5, by, B['k'])
    cv.line(push + 5, by - 2, push + 6.5, by - 4 + wave(t) * 0.5, B['d'])


# ------------------------------------------------------------------- múmia
MU = dict(pele=P('#e4d6b0'), pele2=P('#c2b08a'), roupa=P('#e4d6b0'), roupa2=P('#c2b08a'),
          olho=P('#3a2a20'))


def mumia(cv, anim, t):
    morto(cv, anim, t, MU, faixas=P('#a8946c'), olho=P('#7ac0b0'))
    if anim in ('anda', 'parado'):
        # Ponta de atadura solta balançando atrás.
        for i in range(4):
            cv.put(-3 - i, -8 + i * 0.6 + wave(t, 1, i * 0.15) * (i * 0.4), P('#d6c69e'))


MONSTROS = [
    ('Escorpião', escorpiao),
    ('Cobra-areia', cobra),
    ('Besouro-bola', besouro),
    ('Múmia', mumia),
]
