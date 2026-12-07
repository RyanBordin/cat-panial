# Monstros da praia: bichos de casco (de frente o golpe não entra).
import math
from rig import P, leg, wave, ease, poly
from floresta import ave

# --------------------------------------------------------------- caranguejo
R = dict(r=P('#d5664a'), d=P('#a9473a'), l=P('#e88a5e'), c=P('#e88a5e'), k=P('#2a1c1c'),
         w=P('#f3e4c4'), p=P('#b8503c'))


def caranguejo(cv, anim, t):
    # Anda de lado: as pernas vão e voltam rápido, o corpo balança.
    phase, stride, lift, bob, claw, open_ = t, 0.0, 0.0, 0.0, 0.0, 0.0
    if anim == 'parado':
        bob = 0.4 + 0.4 * wave(t)
        claw = 0.5 * wave(t, 1, 0.2)
        open_ = 0.5 + 0.5 * wave(t, 2)
    elif anim == 'anda':
        phase = (t * 2) % 1
        stride, lift = 1.5, 1.4
        bob = abs(wave(t, 4)) * 0.7
        claw = wave(t, 2) * 0.7
    elif anim == 'prepara':
        claw = -2.5 * ease(t)
        open_ = 2 * ease(t)
        bob = 0.8 if int(t * 12) % 2 else 0
    elif anim == 'ataque':
        k = math.sin(min(1, t * 2) * math.pi / 2)
        claw = -2.5 + 6 * k if t < 0.5 else 3.5 - (t - 0.5) * 6
        open_ = 2 * (1 - k)
    elif anim == 'dano':
        bob = -1
        open_ = 2
    elif anim == 'morre':
        bob = 2.5 * ease(t)
    by = -4.5 + bob
    if anim != 'morre' or t < 0.3:
        for i, x in enumerate((-5, -3, 3, 5)):
            ph = phase + (0.5 if i % 2 else 0)
            leg(cv, x, by + 1, ph, 3, R['d'], stride, lift, knee=(-1 if x < 0 else 1))
    else:
        for x in (-6, -4, 4, 6):
            cv.line(x * 0.8, by, x, by - 2 + t, R['d'])
    # Casco.
    cv.ellipse(0, by - 0.5, 6.5, 3.2, R['r'], R['d'], R['l'], shade=0.3, hi=0.3)
    cv.put(-3, by - 1, R['l'])
    cv.put(2, by - 1, R['l'])
    # Olhinhos em palito.
    if anim != 'morre':
        for ex in (-2, 2):
            ey = by - 4 - (0.5 * wave(t, 2, ex * 0.1) if anim == 'parado' else 0)
            cv.line(ex, by - 3, ex, ey, R['d'])
            cv.put(ex, ey - 1, R['w'])
            cv.put(ex + 0.6, ey - 1, R['k'])
    else:
        cv.put(-2, by - 3, R['k'])
        cv.put(2, by - 3, R['k'])
    # Pinças (as duas pra cima, a da frente mais à frente).
    for side, base in ((-1, -6), (1, 6)):
        lift_c = claw if side == 1 else claw * 0.6
        px, py = base + side * 1.5, by - 3 - lift_c
        cv.line(base, by - 1, px, py, R['d'])
        cv.ellipse(px + side * 0.5, py - 1, 1.7, 1.4, R['r'], R['d'])
        cv.put(px + side * 1.5, py - 2.5 - open_ * 0.6, R['r'])
        cv.put(px + side * 0.5, py - 2.5 - open_ * 0.6, R['r'])


# ------------------------------------------------------------------ eremita
E = dict(s=P('#d8bc8e'), t=P('#b08c62'), u=P('#8e6e4c'), o=P('#d98a6a'), q=P('#b86a50'),
         k=P('#2a1c1c'), w=P('#eedcb8'))


def eremita(cv, anim, t):
    out, phase, stride, roll, bob = 1.0, t, 1.2, 0.0, 0.0
    if anim == 'parado':
        bob = 0.3 + 0.3 * wave(t)
        out = 0.8 + 0.2 * wave(t)
        stride = 0
    elif anim == 'anda':
        phase = (t * 2) % 1
        bob = abs(wave(t, 2)) * 0.6
    elif anim == 'prepara':
        out = 1 - ease(t)  # se recolhe na concha
        stride = 0
    elif anim == 'ataque':
        out = 0
        roll = t  # rola pra frente
    elif anim == 'dano':
        out = 0.2
        stride = 0
    elif anim == 'morre':
        out = 1.0
        bob = ease(t) * 1.5
        stride = 0
    by = -5 + bob
    if out > 0.3 and anim != 'morre':
        for i, x in enumerate((2, 4, 6)):
            leg(cv, x, by + 2, phase + i * 0.33, 2, E['q'], stride, 1.0, knee=1)
    # Concha espiral (gira quando rola).
    ang = roll * 2 * math.pi
    cv.ellipse(-0.5, by - 0.5, 5.8, 4.6, E['s'], E['u'], E['w'], shade=0.25, hi=0.3)
    for i in range(10):
        a = ang + i * 0.7
        r = 4 - i * 0.37
        cv.put(-0.5 + math.cos(a) * r, by - 0.5 + math.sin(a) * r * 0.8, E['t'])
    cv.put(-0.5, by - 0.5, E['u'])
    # Cabeça e pinça saindo da concha.
    if out > 0.05:
        hx = 4 + out * 2.5
        cv.ellipse(hx, by + 1, 1.8 * out + 0.4, 1.6, E['o'], E['q'])
        cv.put(hx + 1, by - 1 - out, E['k'])
        cv.line(hx, by, hx + 1, by - 1 - out, E['q'])
        if anim == 'parado' or anim == 'anda':
            cv.put(hx + 2, by + 2 + wave(t, 2) * 0.5, E['o'])
    if anim == 'morre' and t > 0.4:
        # Sai fugindo da concha (vazia fica).
        k = (t - 0.4) / 0.6
        cv.ellipse(6 + k * 8, -2, 2, 1.5, E['o'], E['q'])


# ---------------------------------------------------------------- água-viva
A = dict(p=P('#d58fb8'), q=P('#e9b7d3'), d=P('#b06a98'), w=P('#f6e6ef'), y=P('#fff3a0'))


def aguaviva(cv, anim, t):
    pulse, z, zap = 0.0, 4.0, False
    if anim in ('parado', 'anda'):
        pulse = wave(t)
        z = 4 + wave(t, 1, 0.25) * 1.5 + (1 if anim == 'anda' else 0)
    elif anim == 'prepara':
        pulse = -ease(t)
        z = 4
        zap = int(t * 10) % 2 == 0
    elif anim == 'ataque':
        pulse = 1 - 2 * abs(t - 0.5) * 2
        zap = True
        z = 4
    elif anim == 'dano':
        pulse, z = -1, 3
    elif anim == 'morre':
        pulse = -1
        z = 4 - 4 * ease(t)
    by = -6 - z
    w = 5.0 - pulse * 0.8
    h = 3.6 + pulse * 0.7
    # Tentáculos ondulando (atrás).
    for i, x in enumerate((-3, -1, 1, 3)):
        L = 6 + (i % 2) * 2 + pulse * 1.2
        if anim == 'morre':
            L *= (1 - t * 0.7)
        prev = (x, by + h * 0.6)
        for k in range(1, int(L) + 1):
            xx = x + wave(t, 1, k * 0.15 + i * 0.2) * (0.4 + k * 0.12)
            yy = by + h * 0.6 + k
            cv.line(prev[0], prev[1], xx, yy, A['d'] if k % 3 else A['q'])
            prev = (xx, yy)
    # Sino.
    cv.ellipse(0, by, w, h, A['p'], A['d'], A['q'], shade=0.25, hi=0.35)
    cv.rect(-w + 1, by + h * 0.5, w - 1, by + h * 0.5, A['d'])
    cv.put(-1.5, by - h * 0.4, A['w'])
    cv.put(2, by, A['w'])
    if zap:
        for i in range(6):
            a = i / 6 * 2 * math.pi + t * 3
            r = 7 + (i % 2) * 2
            cv.put(math.cos(a) * r, by + math.sin(a) * r * 0.8, A['y'])
            cv.put(math.cos(a) * (r + 1), by + math.sin(a) * (r + 1) * 0.8, A['y'])


# ----------------------------------------------------------------- gaivota
gaivota = ave(dict(g=P('#f1ece0'), h=P('#c9ccd2'), d=P('#9aa0aa'), w=P('#2a2a2a'), y=P('#e0a83e')))

MONSTROS = [
    ('Caranguejo', caranguejo),
    ('Eremita', eremita),
    ('Água-viva', aguaviva),
    ('Gaivota', gaivota),
]
