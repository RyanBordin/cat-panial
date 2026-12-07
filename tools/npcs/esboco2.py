# Esboço 2: "tipos de corpo". Em vez de muitas peças, poucos corpos
# (adulto, alto, largo, criança, idoso, vestido) pintados em 3 zonas
# (cabeça, corpo, pernas) com a paleta da região. Só 2 quadros por
# animação: perninha pra lá, perninha pra cá.
from npcs import *
from regioes import *

CORPOS = {
    # cabeça w,h | corpo w,h | perna h
    'adulto': (4, 4, 4, 5, 3),
    'alto': (4, 4, 4, 6, 5),
    'largo': (4, 4, 6, 5, 3),
    'criança': (4, 3, 4, 3, 2),
    'idoso': (4, 4, 4, 5, 3),
    'vestido': (4, 4, 4, 6, 2),
}
PESO_CORPO = {'adulto': 5, 'alto': 3, 'largo': 2, 'criança': 2, 'idoso': 1, 'vestido': 3}
W = 10


def rand_npc(r, reg):
    R = REGIOES[reg]
    n = {'corpo': pick(r, PESO_CORPO)}
    n['pele'] = r.choice(R['pele'])
    n['cab_c'] = r.choice(R['cabelo'])
    n['cabelo'] = r.choice(['topo', 'topo', 'longo', 'nenhum'] + (['chapéu'] * 2 if R['acess'].get('chapéu', 0) + R['acess'].get('boné', 0) > 3 else []) + (['lenço'] * 3 if 'lenço' in R['acess'] else []))
    n['roupa'] = other(r, R['roupa'], n['pele'])
    n['perna'] = other(r, R['calca'], n['roupa'])
    if R['pernas'].get('bermuda', 0) >= 4 and r.random() < .7:
        n['perna'] = n['pele']  # perna de fora na praia
    n['acc_c'] = other(r, R['acc'], n['roupa'])
    n['contorno'] = r.random() < .2 and n['roupa'] != R['calcada']  # roupa clara com contorno, como no print
    n['claro'] = R['calcada']
    return n


def frame(n, f, andando):
    """f = 0 ou 1. Parado: só os bracinhos sobem e descem."""
    hw, hh, bw, bh, lh = CORPOS[n['corpo']]
    s = Spr()
    H = 1 + hh + bh + lh            # 1 = linha de cabelo
    top = 16 - H
    hx = (W - hw) // 2
    bx = (W - bw) // 2
    if n['corpo'] == 'idoso':
        hx += 1                      # curvado pra frente
    k, c = n['pele'], n['roupa']
    # cabeça
    y0 = top + 1
    s.rect(hx, y0, hx + hw - 1, y0 + hh - 1, k)
    st, hc = n['cabelo'], n['cab_c']
    if st in ('topo', 'longo'):
        s.rect(hx, y0 - 1, hx + hw - 1, y0 - 1, hc); s.put(hx, y0, hc)
        if st == 'longo':
            s.rect(hx - 1, y0, hx, y0 + hh, hc)
    elif st == 'chapéu':
        s.rect(hx, y0 - 2, hx + hw - 1, y0 - 2, n['acc_c']); s.rect(hx - 1, y0 - 1, hx + hw, y0 - 1, n['acc_c'])
    elif st == 'lenço':
        s.rect(hx, y0 - 1, hx + hw - 1, y0, n['acc_c']); s.rect(hx - 1, y0, hx, y0 + hh, n['acc_c'])
    # corpo
    b0 = y0 + hh
    if n['corpo'] == 'vestido':
        for i in range(bh):
            grow = i // 2
            s.rect(bx - grow, b0 + i, bx + bw - 1 + grow, b0 + i, c)
    else:
        s.rect(bx, b0, bx + bw - 1, b0 + bh - 1, c)
        if n['contorno'] and bw >= 4:
            s.rect(bx + 1, b0 + 1, bx + bw - 2, b0 + bh - 1, n['claro'])
    # braços (1 px de cada lado); um sobe 1 px a cada quadro
    up_l, up_r = (1, 0) if f == 0 else (0, 1)
    if not andando:
        up_l = up_r = f
    al = max(2, bh - 1)
    for x, up in ((bx - 1, up_l), (bx + bw, up_r)):
        if n['corpo'] == 'vestido':
            continue
        s.rect(x, b0 + 1 - up, x, b0 + al - up, k)
    # pernas
    l0 = b0 + bh
    lx, rx = bx + (1 if bw > 4 else 0), bx + bw - 1 - (1 if bw > 4 else 0)
    pc = n['perna']
    if andando:
        a, b = (lx - 1, rx) if f == 0 else (lx, rx + 1)
        for y in range(l0, 16):
            s.put(lx if y == l0 else a, y, pc)
            s.put(rx if y == l0 else b, y, pc)
    else:
        s.rect(lx, l0, lx, 15, pc); s.rect(rx, l0, rx, 15, pc)
    if n['corpo'] == 'idoso':
        s.rect(bx + bw + 1, b0 + 2, bx + bw + 1, 15, h('5e4636'))
    return to_feet(s)
