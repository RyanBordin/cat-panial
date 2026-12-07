# Monstros da floresta, desenhados por partes (ver rig.py).
import math
from rig import P, leg, wave, ease, poly

# ------------------------------------------------------------- gosma-musgo
G = dict(a=P('#86b25a'), b=P('#6a9446'), c=P('#4f7536'), f=P('#c9d98a'), k=P('#2b3a22'),
         m=P('#a7c96e'))


def gosma(cv, anim, t):
    w, h, z, lean = 6.5, 4.0, 0.0, 0.0
    if anim == 'parado':
        s = wave(t)
        w, h = 6.5 + 0.5 * s, 4.0 - 0.5 * s
    elif anim == 'anda':
        # Pulo: agacha, estica no ar, cai e amassa.
        if t < 0.2:
            k = t / 0.2
            w, h = 6.5 + 1.5 * k, 4.0 - 1.4 * k
        elif t < 0.75:
            k = (t - 0.2) / 0.55
            z = math.sin(k * math.pi) * 6
            w, h = 5.0 + 0.6 * (1 - math.sin(k * math.pi)), 5.0 + 0.8 * math.sin(k * math.pi)
            lean = 1.0 * math.cos(k * math.pi)
        else:
            k = (t - 0.75) / 0.25
            w, h = 8.0 - 1.5 * k, 2.6 + 1.4 * k
    elif anim == 'prepara':
        k = ease(t)
        w, h = 6.5 + 2.0 * k, 4.0 - 1.8 * k
        lean = -1.0 * k + (0.6 if int(t * 12) % 2 else -0.6)
    elif anim == 'ataque':
        k = math.sin(t * math.pi)
        z = k * 8
        w, h = 5.0 + 3 * (1 - k) * 0.4, 5.5 + 1.5 * k
        lean = 2.5 * k
    elif anim == 'dano':
        w, h = 7.5, 3.2
    elif anim == 'morre':
        k = ease(t)
        w, h = 6.5 + 4 * k, max(0.6, 4.0 - 3.4 * k)
    cy = -h - z + 0.5
    cv.ellipse(lean, cy, w, h, G['a'], G['c'], G['m'], shade=0.3, hi=0.3)
    if anim != 'morre' or t < 0.6:
        # Brilho e olho na frente.
        cv.put(lean - w * 0.35, cy - h * 0.45, G['f'])
        cv.put(lean + w * 0.45, cy - h * 0.15, G['k'])
        cv.put(lean + w * 0.45, cy - h * 0.15 + 1, G['k'])
        # Folhinha de musgo em cima.
        tip = (lean - 1 + wave(t) * 0.6, cy - h - 1)
        cv.put(*tip, G['b'])
        cv.put(tip[0] + 1, tip[1] - 1, G['b'])
    if anim == 'morre':
        for i in range(3):
            bx = -6 + i * 6 + wave(t, 1, i * 0.3)
            by = -1 - t * 6 - i
            if t > 0.3 + i * 0.15:
                cv.put(bx, by, G['m'])


# ---------------------------------------------------------- cogumelo-bufão
C = dict(r=P('#c0503e'), d=P('#8a3a32'), l=P('#d8705a'), w=P('#efe2c4'), c=P('#e4d2a8'),
         s=P('#b9a77f'), k=P('#3a2a22'), e=P('#d7cfa6'))


def cogumelo(cv, anim, t):
    bob, tilt, squash, step, legs = 0.0, 0.0, 0.0, 0.0, True
    puff = None
    if anim == 'parado':
        bob = 0.5 + 0.5 * wave(t)
        legs = False
    elif anim == 'anda':
        step = t
        bob = abs(wave(t, 2)) * 1.2
        tilt = wave(t) * 0.8
    elif anim == 'prepara':
        k = ease(t)
        squash = 2.5 * k
        tilt = (0.7 if int(t * 14) % 2 else -0.7) * k
    elif anim == 'ataque':
        squash = 2.5 * (1 - min(1, t * 3))
        bob = -2 * math.sin(min(1, t * 3) * math.pi / 2) if t < 0.33 else -2 + (t - 0.33) * 3
        puff = t
    elif anim == 'dano':
        tilt, squash = -1.5, 1.0
    elif anim == 'morre':
        squash = 4 * ease(t)
        tilt = -3 * ease(t)
    # Patinhas.
    stem_h = 5 - squash * 0.6
    if legs and anim != 'morre':
        leg(cv, -1.5, -1, step, 1, C['s'], stride=1.5, lift=1.2)
        leg(cv, 1.5, -1, step + 0.5, 1, C['s'], stride=1.5, lift=1.2)
    else:
        cv.put(-2, 0, C['s'])
        cv.put(2, 0, C['s'])
    # Pé do cogumelo (tronquinho) com o rosto.
    y1 = -1 - bob * 0.3
    y0 = y1 - stem_h
    cv.rect(-3, y0, 3, y1, C['c'])
    cv.rect(-3, y1, 3, y1, C['s'])
    cv.put(2, y0 + 2, C['k'])
    if anim in ('prepara', 'ataque'):
        cv.put(0, y0 + 3, C['k'])  # boca aberta
    # Chapéu.
    capy = y0 - 2.5 - bob * 0.7
    cv.ellipse(tilt, capy, 6.2 + squash * 0.3, 3.2 - squash * 0.25, C['r'], C['d'], C['l'], shade=0.28)
    for dx, dy in ((-3, -1), (1, -2), (3, 0), (-1, 0.6)):
        cv.put(tilt + dx, capy + dy, C['w'])
    if puff is not None:
        # Nuvem de esporos se abrindo em volta.
        r = 3 + puff * 12
        for i in range(10):
            a = i / 10 * 2 * math.pi + puff * 0.8
            x, y = math.cos(a) * r, capy + math.sin(a) * r * 0.6
            if (i + int(puff * 6)) % 3:
                cv.put(x, y, C['e'])
                cv.put(x + 1, y, C['e'])


# ----------------------------------------------------------- javali-espinho
J = dict(b=P('#8a5a3c'), d=P('#6b4330'), l=P('#a06e4c'), m=P('#4e3226'), s=P('#d39a86'),
         w=P('#efe2c4'), k=P('#241812'), f=P('#5a3a2a'))


def javali(cv, anim, t):
    run = anim == 'ataque'
    stride, lift, bob, head, tilt = 2.2, 1.6, 0.0, 0.0, 0.0
    phase = t
    legs_on = True
    if anim == 'parado':
        stride, lift = 0, 0
        bob = 0.5 + 0.5 * wave(t)
        head = 0.5 * wave(t, 1, 0.25)
    elif anim == 'anda':
        bob = abs(wave(t, 2)) * 0.8
    elif anim == 'ataque':
        stride, lift = 3.5, 2.5
        phase = (t * 2) % 1
        bob = abs(wave(t, 4)) * 1.2
        head = 1.5
    elif anim == 'prepara':
        # Abaixa a cabeça e cava com a pata da frente.
        stride, lift = 0, 0
        head = 1.5 * ease(min(1, t * 2))
        tilt = 0.5 if int(t * 12) % 2 else -0.5
    elif anim == 'dano':
        stride, lift = 0, 0
        head, bob = -1, 1
    elif anim == 'morre':
        legs_on = False
    by = -5.5 - bob * 0.6 + (2.5 * ease(t) if anim == 'morre' else 0)
    if legs_on:
        hipy = by + 2
        # Patas: de trás e da frente, cada par fora de fase (trote).
        back, front = -4.5, 4.5
        dark = J['f']
        leg(cv, back - 1, hipy, phase + 0.5, 3, dark, stride, lift)
        leg(cv, front - 1, hipy, phase, 3, dark, stride, lift)
        if anim == 'prepara':
            # Pata cavando.
            k = (t * 3) % 1
            cv.line(front + 1, hipy, front + 1 + math.cos(k * 6.28) * 2.5, -max(0, math.sin(k * 6.28)) * 1.5, J['d'])
            cv.line(back + 1, hipy, back + 1, 0, J['d'])
            for i in range(2):
                if k > 0.5:
                    cv.put(front - 2 - i * 2 - k * 3, -1 - i, P('#9a8a6a'))
        else:
            leg(cv, back + 1, hipy, phase, 3, J['d'], stride, lift)
            leg(cv, front + 1, hipy, phase + 0.5, 3, J['d'], stride, lift)
    else:
        for x in (-5, -3, 3, 5):
            cv.line(x, by - 3, x + 1, by - 5 - t * 1, J['f'])
    # Corpo.
    cv.ellipse(tilt, by, 7.5 + (1 if run else 0), 3.6, J['b'], J['d'], J['l'], shade=0.3, hi=0.2)
    # Crina de espinhos (balança).
    for i, x in enumerate(range(-5, 4, 2)):
        h = 2 + (i % 2) + (0.8 * wave(t, 2, i * 0.15) if anim in ('anda', 'ataque') else 0)
        if anim == 'prepara':
            h += 1.5 * ease(t)
        cv.line(x + tilt, by - 3, x - 1 + tilt, by - 3 - h, J['m'])
    # Cabeça e focinho.
    hx, hy = 7 + tilt + (1 if run else 0), by - 1 + head
    cv.ellipse(hx, hy, 2.6, 2.4, J['b'], J['d'])
    cv.rect(hx + 2, hy, hx + 3, hy + 1, J['s'])
    cv.put(hx + 1, hy + 2, J['w'])
    cv.put(hx + 1, hy + 3, J['w'])
    cv.put(hx + 0, hy - 1, J['k'])
    cv.put(hx - 1, hy - 3, J['m'])  # orelha
    # Rabinho.
    cv.put(-8 + tilt, by - 1 + wave(t, 2), J['m'])


# --------------------------------------------------------------- gralha
K = dict(g=P('#3e3d52'), h=P('#57566e'), d=P('#2c2b3c'), w=P('#d8d4c0'), y=P('#d9a441'))


def ave(K):
  def gralha(cv, anim, t):
      fly = anim in ('anda', 'ataque', 'prepara')
      z = 0.0
      flap = 0.0
      dive = 0.0
      if anim == 'parado':
          # No chão: pulinho e bicada.
          z = max(0, math.sin(t * 2 * math.pi)) * 1.5 if t < 0.5 else 0
          peck = max(0, math.sin((t - 0.5) * 2 * math.pi)) if t >= 0.5 else 0
      else:
          peck = 0
      if anim == 'anda':
          flap = t
          z = 10 + wave(t) * 1.5
      elif anim == 'prepara':
          flap = (t * 2) % 1
          z = 10 + 3 * ease(t)
      elif anim == 'ataque':
          dive = math.sin(t * math.pi)
          z = 12 - 11 * dive
      elif anim == 'dano':
          z = 4
          flap = 0.25
      elif anim == 'morre':
          z = max(0, 6 * (1 - t * 1.6))
      by = -4 - z
      if z < 1.5 and anim != 'dano':
          for lx in (-1, 1):
              cv.line(lx, by + 2, lx, min(0, by + 4), K['y'])
      # Asa de trás (mais escura), atrás do corpo.
      a = wave(flap) if (fly or anim == 'dano') and dive < 0.2 else None
      if a is not None:
          poly(cv, [(-3, by - 1), (2, by - 1), (-2 - a * 1.5, by - 1 - a * 6.5)], K['d'])
      # Corpo.
      cv.ellipse(0, by, 4.5 + dive * 1.5, 2.6 - dive * 0.6, K['g'], K['d'], K['h'], shade=0.3)
      # Rabo em leque.
      tx = -4 - dive
      poly(cv, [(tx + 1, by - 1), (tx + 1, by + 1), (tx - 3 - dive, by + 1 + wave(t) * 0.5), (tx - 3 - dive, by - 1)], K['d'])
      # Cabeça e bico.
      hx, hy = 4 + dive * 2, by - 2 + peck * 2.5
      cv.ellipse(hx, hy, 2.0, 1.8, K['g'])
      cv.put(hx + 1, hy - 1, K['w'])
      cv.rect(hx + 2, hy, hx + 3 + dive, hy, K['y'])
      # Asa da frente.
      if anim == 'morre':
          poly(cv, [(-3, by), (2, by), (-1, by - 2 - t * 3)], K['h'])
      elif a is not None:
          poly(cv, [(-2, by - 1), (3, by - 1), (-1 - a * 1.5, by - 1 - a * 7)], K['h'])
      elif dive >= 0.2:
          poly(cv, [(-4, by - 2), (3, by - 1), (-5, by)], K['h'])
      else:
          poly(cv, [(-3, by - 1), (3, by - 1), (2, by + 1), (-3, by + 1)], K['h'])
  return gralha


gralha = ave(K)


MONSTROS = [
    ('Gosma-musgo', gosma),
    ('Cogumelo-bufão', cogumelo),
    ('Javali-espinho', javali),
    ('Gralha', gralha),
]
