# Ponte de tábuas (para atravessar o riacho de cima pra baixo ou de lado).
import random
import numpy as np
from arte import Spr, WOOD, WOOD_GREY, hexc, ramp

ROPE = ramp('4a3a26', '8a7046', 'c2a46a', 'e2cc94')


def ponte(width=26, length=44, seed=0, ramp_=WOOD, vertical=True):
    """vertical=True: o gato anda de cima pra baixo (tábuas deitadas)."""
    rr = random.Random(seed)
    R = np.array(ramp_)
    W, H = width + 8, length + 10
    s = Spr(W, H, W // 2, H - 3)
    x0, x1 = 4, 4 + width - 1
    y = 4
    # vigas embaixo (aparecem nas pontas e entre tábuas)
    for yy in range(4, 4 + length):
        for xx in (x0 + 3, x0 + 4, x1 - 4, x1 - 3):
            s.put(xx, yy, R[1])
    # tábuas
    while y < 4 + length - 2:
        th = rr.choice([3, 3, 4])
        dx0 = rr.choice([0, 0, 1, -1])
        dx1 = rr.choice([0, 0, 1, -1])
        tone = rr.choice([3, 4, 4, 5])
        if rr.random() < 0.06:
            y += 2       # falta uma tábua: vê as vigas
            continue
        for k in range(th):
            for xx in range(x0 + dx0, x1 + 1 + dx1):
                c = R[tone]
                if k == 0:
                    c = R[min(6, tone + 1)]
                if k == th - 1:
                    c = R[tone - 2]
                # veios
                if 0 < k < th - 1 and (xx * 7 + y * 3) % 11 == 0:
                    c = R[tone - 1]
                s.put(xx, y + k, c)
            s.put(x0 + dx0, y + k, R[tone - 1])
            s.put(x1 + dx1, y + k, R[1])
        # pregos
        s.put(x0 + dx0 + 2, y + 1, R[1]); s.put(x1 + dx1 - 2, y + 1, R[1])
        y += th
    # sombra embaixo da ponte
    for xx in range(x0 + 1, x1 + 1):
        s.put(xx, y, (20, 30, 40), 120)
        s.put(xx, y + 1, (20, 30, 40), 70)
    # postes e corda dos lados
    for side, X in ((0, x0 - 2), (1, x1 + 2)):
        posts = [4, 4 + length // 2, 4 + length - 4]
        for py in posts:
            for k in range(6):
                s.put(X, py - k + 2, R[4] if side == 0 else R[3])
                s.put(X + 1, py - k + 2, R[2] if side == 0 else R[1])
            s.put(X, py - 4, R[5]); s.put(X + 1, py - 4, R[4])
        for a, b in zip(posts, posts[1:]):
            for yy in range(a - 2, b - 2):
                t = (yy - (a - 2)) / max(1, (b - a))
                sag = int(round(4 * t * (1 - t)))
                s.put(X + (1 if side == 0 else 0) + (sag // 2 if side else -(sag // 2)), yy + 0, ROPE[2] if yy % 3 else ROPE[1])
    return s.trim()
