# Corpo de gente morta-viva (afogado, múmia, esqueleto): mesmo esqueleto de
# animação, cada um com as suas cores e detalhes. ~16 px de altura, como os
# NPCs, só que curvado e de braços pra frente.
import math
from rig import leg, wave, ease


def morto(cv, anim, t, c, magro=False, faixas=None, cabelo=None, olho=None, desmonta=False):
    """c: dict com pele, pele2 (sombra), roupa, roupa2, olho."""
    phase, stride, lift, bob, lean, arm, slump = t, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0
    if anim == 'parado':
        bob = 0.5 + 0.5 * wave(t)
        arm = 0.5 * wave(t, 1, 0.3)
        lean = 0.5
    elif anim == 'anda':
        stride, lift = 2.0, 1.2
        bob = abs(wave(t, 2)) * 0.8
        lean = 1 + 0.5 * wave(t)  # cambaleia
        arm = 0.6 * wave(t)
    elif anim == 'prepara':
        k = ease(t)
        lean = -1.5 * k
        arm = -3 * k
        bob = 0.5 if int(t * 12) % 2 else 0
    elif anim == 'ataque':
        k = math.sin(min(1, t * 2.2) * math.pi / 2)
        lean = -1.5 + 4 * k
        arm = -3 + 6 * k
    elif anim == 'dano':
        lean, arm, bob = -2, -1, 0.5
    elif anim == 'morre':
        slump = ease(t)
    if anim == 'morre' and desmonta:
        # Esqueleto: os ossos caem e viram montinho.
        k = slump
        pieces = [(-2, -14, 3, 2, c['pele']), (-2, -9, 4, 4, c['pele']), (-2, -4, 1, 3, c['pele']),
                  (1, -4, 1, 3, c['pele']), (3, -10, 1, 3, c['pele']), (-4, -10, 1, 3, c['pele'])]
        for i, (x, y, w, h, col) in enumerate(pieces):
            fy = y + (-1 - y - h + 1) * k
            fx = x + (i - 2.5) * 1.6 * k
            for yy in range(h if k < 0.8 else 1):
                for xx in range(w if k < 0.8 else max(w, 2)):
                    cv.put(fx + xx, fy + yy + (h - 1 if k >= 0.8 else 0), col)
        return
    sink = slump * 6
    hip = -6 + bob * 0.5 + sink
    # Pernas.
    if anim != 'morre' or slump < 0.5:
        leg(cv, -1, hip, phase + 0.5, 6, c['roupa2'] if not magro else c['pele2'], stride, lift)
        leg(cv, 1, hip, phase, 6, c['roupa2'] if not magro else c['pele2'], stride, lift)
        if not magro:
            leg(cv, -2, hip, phase + 0.5, 6, c['roupa2'], stride, lift)
            leg(cv, 2, hip, phase, 6, c['roupa2'], stride, lift)
    # Tronco (curvado pra frente com `lean`).
    top = hip - 6
    tx = lean * 0.6 + slump * 2
    for y in range(int(top), int(hip) + 1):
        k = (y - top) / 6
        x0 = -2 + tx * (1 - k)
        cv.rect(x0, y, x0 + (2 if magro else 3), y, c['roupa'] if not magro else c['pele'])
        if magro and y % 2 == 0:
            cv.put(x0 + 1, y, c['pele2'])
    if faixas:
        for i, y in enumerate(range(int(top), int(hip) + 1, 2)):
            cv.put(-2 + tx + (i % 3), y, faixas)
    # Braço de trás e da frente, esticados pra frente.
    sh = (tx + 1, top + 1)
    for dx, col in ((-1, c['pele2']), (0, c['pele'])):
        ax = sh[0] + 4 + arm * 0.6 + dx
        ay = sh[1] + 2 - arm * 0.5 + (dx * -1)
        cv.line(sh[0] + dx, sh[1], ax, ay, col)
    # Cabeça.
    hx, hy = tx + 1 + lean * 0.5, top - 2.5
    if slump > 0:
        hx += slump * 3
        hy += slump * 2
    cv.ellipse(hx, hy, 2.4, 2.4, c['pele'], c['pele2'], shade=0.25)
    cv.put(hx + 1, hy - 0.5, olho or c['olho'])
    if magro:
        cv.put(hx - 0.2, hy - 0.5, c['olho'])
        cv.put(hx + 1, hy + 1.5, c['olho'])
    if cabelo:
        cv.rect(hx - 2, hy - 2.5, hx + 1, hy - 2.5, cabelo)
        cv.put(hx - 2, hy - 1.5, cabelo)
        cv.line(hx - 2, hy - 1, hx - 3, hy + 2 + wave(t), cabelo)
    if faixas:
        cv.put(hx - 1, hy - 1, faixas)
        cv.put(hx, hy + 1, faixas)
