import sys, random, importlib
from npcs import *
from regioes import *

mod = sys.argv[1]
M = importlib.import_module(mod)
OUT = sys.argv[2]
W = getattr(M, 'W', 8)
CAT = cat_frames()
INK = (42, 53, 115)
BG = (236, 230, 212)

if mod == 'esboco1':
    TIT = 'Esboço 1: peças trocáveis'
    SUB = ('Um corpo só (8x16 px). O gerador sorteia cabelo, pele, camisa, calça/saia e acessório '
           'com as cores da região. Andar em 4 quadros, parado em 2 (respira).')
    WALK, IDLE = M.WALK, ['parado1', 'parado2']
    walkf = lambda n, i: M.frame(n, WALK[i % 4])
    idlef = lambda n, i: M.frame(n, IDLE[(i // 2) % 2])
    NW = 4
else:
    TIT = 'Esboço 2: tipos de corpo'
    SUB = ('Poucos corpos (adulto, alto, largo, criança, idoso, vestido) pintados em 3 zonas: '
           'cabeça, roupa, pernas. Só 2 quadros: perninha pra lá, perninha pra cá.')
    walkf = lambda n, i: M.frame(n, i % 2, True)
    idlef = lambda n, i: M.frame(n, (i // 2) % 2, False)
    NW = 2

S = 6
REGS = list(REGIOES)


def strip(img, x0, y0, w, h, reg):
    R = REGIOES[reg]
    d = ImageDraw.Draw(img)
    d.rectangle([x0, y0, x0 + w - 1, y0 + h - 1], fill=R['chao'])
    d.rectangle([x0, y0 + h - 3 * S, x0 + w - 1, y0 + h - 1], fill=R['calcada'])


def sheet():
    r = random.Random(7)
    img = Image.new('RGB', (1500, 1500), BG)
    label(img, (40, 28), TIT, 40)
    # quebra o subtítulo em 2 linhas
    words, line, lines = SUB.split(), '', []
    for w_ in words:
        if len(line) + len(w_) > 105:
            lines.append(line); line = ''
        line += w_ + ' '
    lines.append(line)
    for i, l in enumerate(lines):
        label(img, (40, 82 + i * 26), l, 19, bold=False)
    y = 150
    # --- peças / corpos
    label(img, (40, y), 'As peças' if mod == 'esboco1' else 'Os corpos', 24)
    y += 40
    base = M.rand_npc(random.Random(1), 'Rivera')
    items = []
    if mod == 'esboco1':
        base.update(cabelo='curto', acc='nada', camisa='lisa', pernas='calça')
        for k, vals in (('cabelo', M.HAIR), ('camisa', M.SHIRT), ('pernas', M.LEGS),
                        ('acc', ['boné', 'chapéu', 'bolsa', 'cachecol', 'óculos', 'bengala', 'lenço'])):
            for v in vals:
                n = dict(base); n[k] = v
                if v == 'vestido': n['pernas'] = 'saia'
                if k == 'acc': n['acc_c'] = MARINHO
                items.append((v, n))
    else:
        for v in M.CORPOS:
            n = dict(base); n['corpo'] = v; n['cabelo'] = 'topo'
            items.append((v, n))
        n = dict(base); n['contorno'] = True; n['corpo'] = 'adulto'; n['cabelo'] = 'topo'; n['roupa'] = MARINHO
        items.append(('contorno', n))
        for v in ('longo', 'chapéu', 'lenço', 'nenhum'):
            n = dict(base); n['cabelo'] = v; n['corpo'] = 'adulto'; n['acc_c'] = MARINHO
            items.append((v, n))
    cw = 92
    per_row = 15
    for i, (name, n) in enumerate(items):
        cx = 40 + (i % per_row) * cw
        cy = y + (i // per_row) * 150
        strip(img, cx, cy, cw - 8, 18 * S, 'Rivera')
        px = idlef(n, 0)
        blit(img, px, cx + (cw - 8 - W * S) // 2, cy + 17 * S, S, w=W)
        label(img, (cx, cy + 18 * S + 4), name, 15, bold=False)
    y += ((len(items) - 1) // per_row + 1) * 150 + 10
    # --- regiões
    label(img, (40, y), 'Cada região tem a sua lógica de cor (o gato à esquerda, mesma escala)', 24)
    y += 40
    for reg in REGS:
        R = REGIOES[reg]
        label(img, (40, y), reg, 22)
        label(img, (40 + 140, y + 3), R['resumo'], 17, bold=False)
        # amostras de cor
        sx = 1500 - 40 - 3 * 170
        for j, (nm, key) in enumerate((('pele', 'pele'), ('cabelo', 'cabelo'), ('roupa', 'roupa'))):
            label(img, (sx + j * 170, y + 3), nm, 14, bold=False)
            for q, c in enumerate(R[key][:6]):
                ImageDraw.Draw(img).rectangle([sx + j * 170 + 52 + q * 18, y + 4, sx + j * 170 + 52 + q * 18 + 14, y + 18], fill=c)
        y += 30
        strip(img, 40, y, 1420, 19 * S, reg)
        blit(img, CAT['sit_a'], 40 + 3 * S, y + 18 * S, S, w=11)
        for j in range(13):
            n = M.rand_npc(r, reg)
            px = idlef(n, 0)
            blit(img, px, 40 + 16 * S + j * 104, y + 18 * S, S, flip=(j % 3 == 2), w=W)
        y += 19 * S + 24
    # --- animação
    label(img, (40, y), 'Animação (quadro a quadro)', 24)
    y += 40
    n = M.rand_npc(random.Random(11), 'Rivera')
    if mod == 'esboco1':
        n.update(pernas='calça', camisa='jaqueta', acc='nada', cabelo='espetado', per_c=MARINHO, cam_c=AZUL)
    else:
        n.update(corpo='adulto', cabelo='topo', contorno=False, roupa=AZUL, perna=MARINHO)
    x = 40
    label(img, (x, y), 'andando', 16, bold=False)
    for i in range(NW):
        strip(img, x, y + 24, 10 * S + 8, 18 * S, 'Rivera')
        blit(img, walkf(n, i), x + 4, y + 24 + 17 * S, S, w=W)
        x += 10 * S + 16
    x += 30
    label(img, (x, y), 'parado', 16, bold=False)
    for i in range(2):
        strip(img, x, y + 24, 10 * S + 8, 18 * S, 'Rivera')
        blit(img, idlef(n, i * 2), x + 4, y + 24 + 17 * S, S, w=W)
        x += 10 * S + 16
    x += 30
    label(img, (x, y), 'gato andando (já no jogo)', 16, bold=False)
    for nm in ('walk1', 'walk2', 'walk3', 'walk4'):
        strip(img, x, y + 24, 15 * S + 8, 18 * S, 'Rivera')
        blit(img, CAT[nm], x + 4, y + 24 + 17 * S, S, w=14)
        x += 15 * S + 16
    y += 24 + 18 * S + 30
    img = img.crop((0, 0, 1500, y))
    img.save(OUT + '.png')


def gif():
    r = random.Random(3)
    S2 = 4
    BW, BH = 360, 34       # pixels nativos por faixa
    bands = []
    for reg in REGS:
        ppl = []
        for j in range(9):
            n = M.rand_npc(r, reg)
            ppl.append(dict(n=n, x=r.uniform(0, BW), y=r.randint(18, BH - 1), v=r.choice([-1, 1]) * r.uniform(.35, .6),
                            idle=r.random() < .3, ph=r.randint(0, 7)))
        bands.append((reg, ppl))
    frames = []
    T = 96
    for t in range(T):
        img = Image.new('RGB', (BW * S2, (BH + 6) * S2 * len(REGS)), BG)
        for b, (reg, ppl) in enumerate(bands):
            oy = b * (BH + 6) * S2
            R = REGIOES[reg]
            d = ImageDraw.Draw(img)
            d.rectangle([0, oy + 6 * S2, BW * S2, oy + (BH + 6) * S2], fill=R['chao'])
            d.rectangle([0, oy + 26 * S2, BW * S2, oy + (BH + 2) * S2], fill=R['calcada'])
            label(img, (8, oy + 2), reg + ': ' + R['resumo'], 16)
            items = []
            for p in ppl:
                if not p['idle']:
                    span = BW + 20
                    x = (p['x'] + p['v'] * t * 3.75) % span - 10
                else:
                    x = p['x']
                items.append((p['y'], x, p))
            if reg == 'Rivera':
                items.append((30, (t * 1.9) % (BW + 20) - 10, 'gato'))
            for yy, x, p in sorted(items, key=lambda q: q[0]):
                if p == 'gato':
                    blit(img, CAT['walk%d' % (t % 4 + 1)], int(x) * S2, oy + (6 + yy) * S2, S2, w=14)
                    continue
                k = (t + p['ph'])
                px = idlef(p['n'], k // 2) if p['idle'] else walkf(p['n'], k // (1 if NW == 4 else 2))
                blit(img, px, int(x) * S2, oy + (6 + yy) * S2, S2, flip=p['v'] < 0, w=W)
        frames.append(img)
    frames[0].save(OUT + '.gif', save_all=True, append_images=frames[1:], duration=125, loop=0, optimize=True)


sheet()
gif()
