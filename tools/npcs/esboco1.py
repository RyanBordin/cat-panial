# Esboço 1: "peças trocáveis". Corpo fixo de 8x16; o gerador sorteia
# cabelo, pele, camisa, calça/saia e acessório com a paleta da região.
# Andar em 4 quadros, parado em 2.
from npcs import *
from regioes import *

HAIR = ['espetado', 'curto', 'comprido', 'coque', 'franja', 'careca']
SHIRT = ['lisa', 'jaqueta', 'regata', 'colete', 'vestido']
LEGS = ['calça', 'bermuda', 'saia']

def rand_npc(r, reg):
    R = REGIOES[reg]
    n = {}
    n['pele'] = r.choice(R['pele'])
    n['cabelo'] = pick(r, R['cabelo_tipo'])
    n['cab_c'] = r.choice(R['cabelo'])
    n['camisa'] = pick(r, R['camisa'])
    n['cam_c'] = other(r, R['roupa'], n['pele'])
    n['pernas'] = 'saia' if n['camisa'] == 'vestido' else pick(r, R['pernas'])
    n['per_c'] = other(r, R['calca'], n['cam_c'])
    n['sapato'] = r.choice(R['sapato'])
    n['acc'] = pick(r, R['acess'])
    n['acc_c'] = other(r, R['acc'], n['cam_c'], n['cab_c'])
    n['claro'] = R['calcada']
    return n


def head(s, n, dy):
    k, h = n['pele'], n['cab_c']
    s.rect(2, 2 + dy, 5, 5 + dy, k)          # rosto 4x4
    st = n['cabelo']
    if st == 'espetado':
        for x in (2, 4, 5): s.put(x, 0 + dy, h)
        s.rect(2, 1 + dy, 5, 1 + dy, h); s.put(2, 2 + dy, h); s.put(2, 3 + dy, h); s.put(5, 2 + dy, h)
    elif st == 'curto':
        s.rect(2, 1 + dy, 5, 1 + dy, h); s.put(2, 2 + dy, h)
    elif st == 'comprido':
        s.rect(2, 1 + dy, 5, 1 + dy, h); s.rect(1, 2 + dy, 2, 6 + dy, h); s.put(5, 2 + dy, h)
    elif st == 'coque':
        s.rect(1, 0 + dy, 2, 0 + dy, h); s.rect(2, 1 + dy, 5, 1 + dy, h); s.put(2, 2 + dy, h)
    elif st == 'franja':
        s.rect(2, 1 + dy, 5, 1 + dy, h); s.put(2, 2 + dy, h); s.put(4, 2 + dy, h); s.put(5, 2 + dy, h)
    a, c = n['acc'], n['acc_c']
    if a == 'boné':
        s.rect(2, 1 + dy, 5, 1 + dy, c); s.put(3, 0 + dy, c); s.put(4, 0 + dy, c); s.put(6, 1 + dy, c)
    elif a == 'chapéu':
        s.rect(2, -1 + dy, 5, 0 + dy, c); s.rect(1, 1 + dy, 6, 1 + dy, c)
    elif a == 'óculos':
        s.put(4, 3 + dy, MARINHO); s.put(5, 3 + dy, MARINHO)
    elif a == 'lenço':
        s.rect(2, 0 + dy, 5, 1 + dy, c); s.rect(1, 1 + dy, 2, 5 + dy, c); s.put(1, 6 + dy, c)
    s.rect(3, 6 + dy, 4, 6 + dy, dark(k))   # pescoço


def torso(s, n, dy, arm_l, arm_r):
    """arm_l/arm_r: deslocamento do braço (0 parado, -1 pra cima/frente)."""
    k, c = n['pele'], n['cam_c']
    st = n['camisa']
    body_c = c
    s.rect(2, 7 + dy, 5, 11 + dy, body_c)
    if st == 'jaqueta':
        s.rect(4, 8 + dy, 4, 11 + dy, CREME if c != CREME else AZUL)
    elif st == 'colete':
        s.rect(3, 8 + dy, 4, 11 + dy, CREME if c != CREME else AZUL)
    for x, off in ((1, arm_l), (6, arm_r)):
        top, bot = 8 + dy + off, 11 + dy + off
        if st in ('regata', 'colete'):
            s.rect(x, top, x, bot, k)
        elif st == 'lisa':
            s.rect(x, top, x, top + 1, c); s.rect(x, top + 2, x, bot, k)
        else:  # jaqueta, vestido: manga comprida
            s.rect(x, top, x, bot - 1, c); s.put(x, bot, k)
    if n['acc'] == 'cachecol':
        s.rect(2, 7 + dy, 5, 7 + dy, n['acc_c']); s.put(2, 8 + dy, n['acc_c'])
    if n['acc'] == 'bolsa':
        a = n['acc_c']
        s.put(5, 7 + dy, a); s.put(4, 8 + dy, a); s.put(3, 9 + dy, a); s.rect(1, 10 + dy, 2, 11 + dy, a)


def legs(s, n, top, kind):
    """kind: 'parado', 'abre_a', 'abre_b', 'junto'."""
    st, c, k, sh = n['pernas'], n['per_c'], n['pele'], n['sapato']
    if st == 'saia' or n['camisa'] == 'vestido':
        sc = n['cam_c'] if n['camisa'] == 'vestido' else c
        s.rect(2, top, 5, top, sc); s.rect(1, top + 1, 6, top + 1, sc)
        leg = k
        first = top + 2
    else:
        s.rect(2, top, 5, top, c)
        leg = k if st == 'bermuda' else c
        first = top + 1
        if st == 'bermuda':
            # a bermuda desce um pouco
            pass
    if kind == 'parado':
        cols = [[(2, y) for y in range(first, 15)] + [(2, 15)], [(5, y) for y in range(first, 15)] + [(5, 15)]]
    elif kind == 'junto':
        cols = [[(3, y) for y in range(first, 16)], [(4, y) for y in range(first, 16)]]
    elif kind == 'abre_a':   # perna de trás em diagonal, da frente reta
        cols = [[(2, first)] + [(1, y) for y in range(first + 1, 16)], [(5, y) for y in range(first, 16)]]
    else:                    # abre_b: o contrário
        cols = [[(2, y) for y in range(first, 16)], [(5, first)] + [(6, y) for y in range(first + 1, 16)]]
    for leg_px in cols:
        for i, (x, y) in enumerate(leg_px):
            if y == 15:
                s.put(x, y, sh)
            elif st == 'bermuda' and y == first and leg != c:
                s.put(x, y, c)
            else:
                s.put(x, y, leg)
    if n['acc'] == 'bengala':
        s.rect(7, 10, 7, 15, h('5e4636')); s.put(6, 10, h('5e4636'))


POSES = {
    # nome: (dy do corpo, braço esq, braço dir, pernas)
    'parado1': (0, 0, 0, 'parado'),
    'parado2': (1, 0, 0, 'parado'),   # respira: o corpo desce 1 px
    'anda1': (0, -1, 0, 'abre_a'),
    'anda2': (-1, 0, 0, 'junto'),
    'anda3': (0, 0, -1, 'abre_b'),
    'anda4': (-1, 0, 0, 'junto'),
}


def frame(n, pose):
    dy, al, ar, lk = POSES[pose]
    s = Spr()
    legs(s, n, 12 + dy, lk)
    torso(s, n, dy, al, ar)
    head(s, n, dy)
    return to_feet(s)


WALK = ['anda1', 'anda2', 'anda3', 'anda4']
IDLE = ['parado1', 'parado1', 'parado2', 'parado2']
