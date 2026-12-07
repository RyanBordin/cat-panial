# Monstros do pântano: lentos e chatos (puxam, grudam, somem na água).
import math
from rig import P, leg, wave, ease, poly
from corpo import morto

# ----------------------------------------------------------------- sapo-lodo
S = dict(g=P('#6f8f4a'), d=P('#4f6a35'), l=P('#8fae5e'), y=P('#d9c46a'), k=P('#1e2416'),
         p=P('#c86a6a'), w=P('#e8e4c0'))


def sapo(cv, anim, t):
    z, squash, tongue, throat = 0.0, 0.0, 0.0, 0.0
    if anim == 'parado':
        throat = 0.5 + 0.5 * wave(t, 2)
    elif anim == 'anda':
        # Pulinho curto.
        if t < 0.2:
            squash = t / 0.2
        elif t < 0.8:
            k = (t - 0.2) / 0.6
            z = math.sin(k * math.pi) * 5
            squash = -math.sin(k * math.pi)
        else:
            squash = (1 - t) / 0.2
    elif anim == 'prepara':
        squash = ease(t)
        throat = ease(t) * 1.5
    elif anim == 'ataque':
        tongue = math.sin(t * math.pi) * 16
    elif anim == 'dano':
        squash = -0.5
    elif anim == 'morre':
        squash = 1 + ease(t)
    by = -3.5 - z + squash * 0.6
    # Pernas de trás (dobradas; esticam no pulo).
    if squash < 0:
        cv.line(-4, by + 1, -7, by + 3 - squash * 2, S['d'])
        cv.line(-7, by + 3 - squash * 2, -8, by + 4 - squash * 2, S['d'])
    else:
        cv.ellipse(-3.5, by + 1.5, 2.5, 1.8, S['d'])
        cv.rect(-6, -0 - z, -2, -0 - z, S['d'])
    # Corpo.
    cv.ellipse(0, by, 5.5 + squash * 0.5, 3.2 - squash * 0.5, S['g'], S['d'], S['l'], shade=0.25)
    # Barriga e papo.
    cv.ellipse(2.5, by + 1.2, 2.5 + throat * 0.4, 1.4 + throat * 0.3, S['y'])
    # Pata da frente.
    cv.line(3, by + 2, 4, -z, S['d'])
    # Olho saltado.
    ex, ey = 2.5, by - 3.2 + squash * 0.3
    cv.ellipse(ex, ey, 1.6, 1.4, S['g'])
    cv.put(ex + 0.5, ey - 0.5, S['k'] if anim != 'morre' or t < 0.5 else S['d'])
    if tongue > 0.5:
        cv.line(5, by, 5 + tongue, by - 0.5, S['p'])
        cv.ellipse(5 + tongue, by - 0.5, 1.2, 1.2, S['p'])


# ------------------------------------------------------------------- afogado
AF = dict(pele=P('#8a9a7a'), pele2=P('#66755a'), roupa=P('#5a5248'), roupa2=P('#423c36'),
          olho=P('#d8e0b0'))


def afogado(cv, anim, t):
    morto(cv, anim, t, AF, cabelo=P('#4c6a3a'))
    # Algas pingando.
    if anim not in ('morre',):
        for i, x in enumerate((-2, 1)):
            y = -10 + ((t * 2 + i * 0.5) % 1) * 9
            cv.put(x, y, P('#4c6a3a'))


# ---------------------------------------------------------------- fogo-fátuo
F = dict(c=P('#a8e6d8'), w=P('#eefaf4'), d=P('#6fb8b0'), b=P('#4f8f9a'))


def fatuo(cv, anim, t):
    z, r, flick, alpha_cut = 7.0, 3.2, 0.0, 0
    if anim in ('parado', 'anda'):
        z = 7 + wave(t) * 2
        flick = t
    elif anim == 'prepara':
        r = 3.2 + ease(t) * 1.5
        flick = t * 3
    elif anim == 'ataque':
        r = 3 + t * 8
        z = 6
    elif anim == 'dano':
        r = 2.5
    elif anim == 'morre':
        r = 3.2 * (1 - t)
    by = -z - 3
    if anim == 'ataque':
        # Explosão: anel de luz se abrindo.
        for i in range(14):
            a = i / 14 * 2 * math.pi
            cv.put(math.cos(a) * r, by + math.sin(a) * r * 0.7, F['w'] if i % 2 else F['c'])
        cv.ellipse(0, by, max(0.5, 3 - t * 3), max(0.5, 3 - t * 3), F['w'])
        return
    if r <= 0.3:
        return
    # Chama: bola com a ponta tremendo pra cima.
    tip = wave(flick, 2) * 1.2
    poly(cv, [(-r * 0.8, by - r * 0.3), (tip, by - r * 2.4), (r * 0.8, by - r * 0.3)], F['c'])
    cv.ellipse(0, by, r, r, F['c'], F['d'], shade=0.25)
    cv.ellipse(0, by, r * 0.55, r * 0.55, F['w'])
    # Rastro de faíscas descendo.
    for i in range(3):
        k = (t * 2 + i / 3) % 1
        cv.put(wave(k, 1, i * 0.3) * 2 - 2 - k * 2, by + 2 + k * 6, F['d'] if k < 0.6 else F['b'])


# --------------------------------------------------------------- sanguessuga
L = dict(m=P('#5a4a5e'), d=P('#3e3244'), l=P('#7a6a7e'), r=P('#a64a58'))


def sanguessuga(cv, anim, t):
    # Corpo em gomos que se esticam e encolhem (como lagarta).
    n = 6
    stretch, rise, mouth = 0.0, 0.0, 0.0
    if anim == 'parado':
        stretch = 0.2 * wave(t)
    elif anim == 'anda':
        stretch = wave(t)
    elif anim == 'prepara':
        stretch = -1 * ease(t)
        rise = ease(t) * 3
    elif anim == 'ataque':
        stretch = 1.5 * math.sin(t * math.pi)
        rise = 3 * (1 - t)
        mouth = 1
    elif anim == 'dano':
        stretch = -0.8
    elif anim == 'morre':
        stretch = -0.5 - ease(t) * 0.5
    seg = 2.2 + stretch * 0.5
    for i in range(n):
        x = (i - n / 2) * seg + 1
        hump = max(0, -stretch) * 2 * math.sin(i / (n - 1) * math.pi)
        y = -2 - hump - (rise * (i / n) ** 2)
        rr = 2.2 - abs(i - 2.5) * 0.15
        if anim == 'morre':
            rr *= 1 - t * 0.5
        cv.ellipse(x, y, rr + 0.4, rr, L['m'], L['d'], L['l'], shade=0.35)
        if i % 2:
            cv.put(x, y - rr + 1, L['l'])
    hx = (n - 1 - n / 2) * seg + 1
    hy = -2 - rise
    cv.put(hx + 2, hy, L['r'])
    if mouth:
        cv.put(hx + 3, hy - 1, L['r'])
        cv.put(hx + 3, hy + 1, L['r'])


MONSTROS = [
    ('Sapo-lodo', sapo),
    ('Afogado', afogado),
    ('Fogo-fátuo', fatuo),
    ('Sanguessuga', sanguessuga),
]
