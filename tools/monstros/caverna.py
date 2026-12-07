# Monstros da caverna: no escuro (uns brilham, outros só na luz do gato).
import math
from rig import P, leg, wave, ease, poly
from corpo import morto

# ------------------------------------------------------------------ morcego
M = dict(b=P('#6a5a7c'), d=P('#4a3e5a'), l=P('#8a7a9c'), w=P('#f0e0f8'), r=P('#c45a6a'))


def morcego(cv, anim, t):
    z, flap, hang, dive = 12.0, t, False, 0.0
    if anim == 'parado':
        hang = True  # pendurado de cabeça pra baixo, respirando
    elif anim == 'anda':
        flap = (t * 2) % 1
        z = 12 + wave(t) * 2
    elif anim == 'prepara':
        flap = (t * 3) % 1
        z = 12 + 2 * ease(t)
    elif anim == 'ataque':
        dive = math.sin(t * math.pi)
        z = 12 - 9 * dive
        flap = 0.25
    elif anim == 'dano':
        flap, z = 0.75, 10
    elif anim == 'morre':
        z = 12 * (1 - ease(t))
        flap = 0.6
    by = -3 - z
    if hang:
        by = -20
        b = wave(t) * 0.3
        cv.line(0, by - 3, 0, by - 2, M['d'])  # pés no teto
        poly(cv, [(-3, by - 2), (3, by - 2), (2, by + 3 + b), (-2, by + 3 + b)], M['d'])
        cv.ellipse(0, by + 3.5, 1.8, 1.6, M['b'])
        cv.put(-1, by + 4, M['w'])
        cv.put(1, by + 4, M['w'])
        return
    a = wave(flap) if dive < 0.3 else 0.3
    # Asas (as duas, de lado é a mesma silhueta aberta).
    for side in (-1, 1):
        tip = (side * 7, by - a * 5)
        mid = (side * 4, by - a * 3 - 1)
        poly(cv, [(side * 1, by - 1), mid, tip, (side * 5, by + 1 - a), (side * 3, by + 1)],
             M['b'] if side == 1 else M['d'])
    cv.ellipse(0, by, 2.4, 2.2, M['b'], M['d'], M['l'])
    cv.put(-1, by - 2.5, M['b'])
    cv.put(1.5, by - 2.5, M['b'])
    cv.put(0.5, by - 0.5, M['w'])
    cv.put(1.5, by - 0.5, M['w'])
    if anim == 'ataque':
        cv.put(1, by + 1.5, M['r'])


# ---------------------------------------------------------------- esqueleto
ES = dict(pele=P('#e8e0cc'), pele2=P('#b8ae98'), roupa=P('#e8e0cc'), roupa2=P('#b8ae98'),
          olho=P('#2a2630'))


def esqueleto(cv, anim, t):
    morto(cv, anim, t, ES, magro=True, desmonta=True)
    if anim in ('prepara', 'ataque'):
        # Osso na mão, como porrete.
        k = ease(t) if anim == 'prepara' else 1 - abs(t - 0.4)
        x = 4 + (anim == 'ataque') * 3 * math.sin(min(1, t * 2) * math.pi / 2)
        cv.line(x, -10 - 2 * k, x + 2, -13 - 2 * k + (anim == 'ataque') * 4 * t, ES['pele2'])


# ------------------------------------------------------------------- aranha
AR = dict(a=P('#6a5a7c'), d=P('#4e4462'), h=P('#8a7c9c'), r=P('#e04a5a'), w=P('#e8e0f0'))


def aranha(cv, anim, t):
    phase, stride, lift, bob, rear, web = t, 0.0, 0.0, 0.0, 0.0, 0.0
    if anim == 'parado':
        bob = 0.4 * wave(t)
    elif anim == 'anda':
        phase = (t * 2) % 1
        stride, lift = 1.6, 1.4
        bob = abs(wave(t, 4)) * 0.5
    elif anim == 'prepara':
        rear = ease(t) * 2.5
    elif anim == 'ataque':
        rear = 2.5 * (1 - t)
        web = t
    elif anim == 'dano':
        bob = 1
    elif anim == 'morre':
        bob = 1.5 * ease(t)
    by = -4 + bob
    # Oito patas (quatro de cada lado aparecem como uma fileira só).
    if anim != 'morre':
        for i, x in enumerate((-5, -3, -1, 1, 3, 5)):
            ph = (phase + i * 0.5 + (i // 2) * 0.25) % 1
            a = ph * 2 * math.pi
            fx = x * 1.7 + 1 + math.cos(a) * stride
            fy = -max(0, math.sin(a)) * lift
            kx, ky = x * 1.1 + 1, by - 6 - (rear * 0.4 if x > 2 else 0) + abs(x) * 0.3
            col = AR['d'] if i % 2 else AR['a']
            cv.line(x * 0.4 + 1, by - 1, kx, ky, col)
            cv.line(kx, ky, fx, fy, col)
    else:
        for x in (-4, -1, 2, 5):
            cv.line(x * 0.6, by - 2, x, by - 4 - t * 2, AR['d'])
            cv.line(x, by - 4 - t * 2, x + 1, by - 2 - t, AR['d'])
    # Abdômen grande atrás e cabeça na frente.
    cv.ellipse(-3, by - 1.5 - rear * 0.2, 4.5, 3.4, AR['a'], AR['d'], AR['h'], shade=0.3, hi=0.3)
    cv.put(-4, by - 3.5, AR['r'])
    cv.put(-3, by - 3.5, AR['r'])
    hx, hy = 3, by - 1 - rear
    cv.ellipse(hx, hy, 2.3, 1.9, AR['a'], AR['d'])
    for ex in (0.5, 1.5, 2.5):
        cv.put(hx + ex, hy - 0.5, AR['r'])
    if web:
        # Bolota de teia indo pra frente.
        wx = hx + 3 + web * 14
        for dx, dy in ((0, 0), (1, 1), (-1, 1), (1, -1), (-1, -1), (2, 0), (-2, 0), (0, 2), (0, -2)):
            cv.put(wx + dx, hy + dy, AR['w'])
        cv.line(hx + 2, hy, wx - 2, hy, AR['w'])


# --------------------------------------------------------- golem de cristal
GO = dict(s=P('#6a6478'), d=P('#4c4858'), l=P('#847e94'), c=P('#7fd8e8'), w=P('#e6fbff'),
          b=P('#4aa0c0'), k=P('#1a1820'))


def cristal(cv, x, y, h, glow):
    cv.line(x, y, x, y - h, GO['c'])
    cv.line(x + 1, y, x + 1, y - h + 1, GO['b'])
    cv.put(x, y - h, GO['w'] if glow else GO['c'])


def golem(cv, anim, t):
    phase, stride, lift, bob, punch, lean, glow, sleep = t, 0.0, 0.0, 0.0, 0.0, 0.0, 1, 0.0
    if anim == 'parado':
        # Dormindo: sentado, respira, os cristais piscam devagar.
        sleep = 1
        bob = 0.5 + 0.5 * wave(t)
        glow = int(t * 3) % 2
    elif anim == 'anda':
        stride, lift = 2.5, 2.0
        bob = abs(wave(t, 2)) * 1.5
        lean = 0.5
    elif anim == 'prepara':
        punch = -4 * ease(t)
        lean = -1.5 * ease(t)
        bob = 0.6 if int(t * 10) % 2 else 0
    elif anim == 'ataque':
        k = math.sin(min(1, t * 2.5) * math.pi / 2)
        punch = -4 + 12 * k if t < 0.6 else 8 - (t - 0.6) * 15
        lean = -1.5 + 4 * k
    elif anim == 'dano':
        lean, bob = -2, 1
    elif anim == 'morre':
        sleep = ease(t)
        glow = int(t * 8) % 2 if t < 0.7 else 0
    sink = 5 * sleep
    hip = -9 + bob * 0.5 + sink
    # Pernas grossas.
    if sleep < 0.5:
        for x, ph, col in ((-3, phase + 0.5, GO['d']), (2, phase, GO['s'])):
            fx = x + math.cos(ph * 2 * math.pi) * stride
            fy = -max(0, math.sin(ph * 2 * math.pi)) * lift
            cv.rect(x - 1, hip, x + 1, (hip + fy) / 2, col)
            cv.rect(fx - 1.5, (hip + fy) / 2, fx + 1.5, fy, col)
    else:
        cv.rect(-6, -3, 6, 0, GO['d'])
    # Tronco de pedra.
    tx = lean
    cv.ellipse(tx, hip - 5, 7.5, 6.5, GO['s'], GO['d'], GO['l'], shade=0.3, hi=0.2)
    # Cristais nas costas e ombros.
    for i, (x, h) in enumerate(((-4, 4), (-2, 6), (0, 4), (2, 3))):
        cristal(cv, tx + x, hip - 10, h + (1 if glow and i % 2 else 0), glow)
    # Cabeça pequena afundada nos ombros.
    hx, hy = tx + 5, hip - 9
    cv.ellipse(hx, hy, 2.5, 2, GO['s'], GO['d'])
    if sleep >= 0.5:
        cv.line(hx, hy, hx + 1.5, hy, GO['k'])
    else:
        cv.put(hx + 1, hy - 0.5, GO['w'])
        cv.put(hx + 1, hy + 0.5, GO['k'])
    # Braço de trás e da frente, com o punho de cristal.
    for dx, col, ext in ((-5, GO['d'], 0), (3, GO['s'], 1)):
        sx, sy = tx + dx, hip - 7
        ex = sx + 3 + (punch if ext else -punch * 0.3) + wave(t) * (stride * 0.4)
        ey = hip - 1 + (sleep * 4) - (abs(punch) * 0.2 if ext else 0)
        cv.line(sx, sy, ex, ey, col)
        cv.line(sx + 1, sy, ex + 1, ey, col)
        cv.ellipse(ex + 0.5, ey + 0.5, 2.0, 2.0, GO['c'], GO['b'], GO['w'] if glow else None)
    if anim == 'ataque' and 0.35 < t < 0.75:
        # Pedrinhas do chão tremendo.
        for i in range(5):
            cv.put(8 + i * 3, -1 - (i % 2) * 2 - (t - 0.35) * 6, GO['l'])
    if anim == 'parado':
        zt = (t * 1.0) % 1
        for dx, dy in ((0, 0), (1, 0), (2, 0), (1, 1), (0, 2), (1, 2), (2, 2)):
            cv.put(hx + 3 + zt * 3 + dx, hy - 6 - zt * 6 + dy, GO['w'])


MONSTROS = [
    ('Morcego', morcego),
    ('Esqueleto', esqueleto),
    ('Aranha', aranha),
    ('Golem de cristal', golem),
]
