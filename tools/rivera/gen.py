# Gera a cidade de Rivera (mapa do Tiled) a partir da folha Sun City 32x32.
# Saída em OUT: rivera.tmx, sun-city.tsx, rivera-extra.tsx/.png, rivera-objetos.tsx
import random, os, sys
from PIL import Image
import numpy as np
from pieces import PIECES, im as SHEET_IM

# Uso: python gen.py [pasta de saída]  (padrão: pixelartpack/mapas)
from pieces import PACK
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(PACK, 'mapas')
os.makedirs(OUT, exist_ok=True)
SHEET_REL = '../Raven Fantasy - 2D PixelArt Tileset and Sprites - Sun City/All Tileset/32x32.png'
T = 32
SC_COLS, SC_ROWS = 25, 40
MW, MH = 120, 90
R = random.Random(20261207)

# Peças com recorte corrigido.
PIECES['porta_toldo_verde'] = None
PIECES['porta_toldo_azul'] = None
from pieces import tight_rect as tight
PIECES['porta_toldo_verde'] = tight(4, 7, 7, 10)
PIECES['porta_toldo_azul'] = tight(4, 10, 7, 13)
PIECES['porta_pequena'] = tight(0, 11, 3, 13)
PIECES = {k: tuple(int(v) for v in r) for k, r in PIECES.items() if k not in ('toldo',)}

# --- Tileset Sun City (grade) --------------------------------------------
def sc(c, r):
    return 1 + r*SC_COLS + c   # gid (firstgid 1)

SOLID_SC = set()
def solid_rect(c0, r0, c1, r1):
    for r in range(r0, r1+1):
        for c in range(c0, c1+1):
            SOLID_SC.add(r*SC_COLS + c)
solid_rect(2, 0, 4, 3)      # telhado
solid_rect(5, 0, 10, 3)     # grades e laje
solid_rect(11, 2, 13, 2)    # tijolo laranja
solid_rect(13, 3, 13, 3)
solid_rect(1, 4, 7, 6)      # pedra e reboco
solid_rect(10, 5, 12, 6)    # tijolo azul e verde
solid_rect(13, 4, 16, 9)    # galpão de madeira
solid_rect(2, 29, 5, 31)    # muralha e torre
solid_rect(5, 28, 5, 28)
solid_rect(2, 31, 8, 33)    # arcos

def write_sc_tsx():
    s = ['<?xml version="1.0" encoding="UTF-8"?>',
         f'<tileset version="1.10" tiledversion="1.11.0" name="sun-city" tilewidth="32" tileheight="32" tilecount="{SC_COLS*SC_ROWS}" columns="{SC_COLS}">',
         f' <image source="{SHEET_REL}" width="800" height="1280"/>']
    for i in sorted(SOLID_SC):
        s.append(f' <tile id="{i}">\n  <properties>\n   <property name="solido" type="bool" value="true"/>\n  </properties>\n </tile>')
    s.append('</tileset>')
    open(f'{OUT}/sun-city.tsx', 'w').write('\n'.join(s) + '\n')

# --- Tileset extra (derivado da folha) ------------------------------------
EX_COLS = 8
extra = Image.new('RGBA', (EX_COLS*T, 6*T), (0, 0, 0, 0))
EX = {}          # nome -> id local
EX_SOLID = set()
def ex_put(name, img, solid=False):
    i = len(EX)
    EX[name] = i
    extra.alpha_composite(img, ((i % EX_COLS)*T, (i // EX_COLS)*T))
    if solid:
        EX_SOLID.add(i)
def tile(c, r):
    return SHEET_IM.crop((c*T, r*T, c*T+T, r*T+T))
GRASS = (115, 151, 104, 255)
OUTLINE = (46, 34, 47, 255)
ex_put('grama', Image.new('RGBA', (T, T), GRASS))
ex_put('grama_borda', Image.new('RGBA', (T, T), GRASS), solid=True)
# Canteiro de pedra (9 partes) a partir do quadradinho de grama.
cx, cy = 526, 434
src = SHEET_IM.crop((cx, cy, cx+64, cy+64))
sp = src.load()
big = Image.new('RGBA', (96, 96))
bp = big.load()
def m(v):
    return v if v < 32 else (v - 32 if v >= 64 else 30)
for y in range(96):
    for x in range(96):
        bp[x, y] = sp[m(x), m(y)]
for j, n in enumerate(['cant_c', 'cant_m', 'cant_b']):
    for i, k in enumerate(['e', 'm', 'd']):
        ex_put(f'{n}{k}', big.crop((i*T, j*T, i*T+T, j*T+T)))
# Tijolos com contorno nos lados (laranja, azul, verde).
def outlined(img, left, right):
    img = img.copy(); p = img.load()
    for y in range(T):
        for x in ([0, 1] if left else []) + ([T-2, T-1] if right else []):
            if p[x, y][3] > 0:
                p[x, y] = OUTLINE
    return img
for name, (c, r) in {'tl': (12, 2), 'ta': (11, 5), 'tv': (11, 6)}.items():
    base = tile(c, r)
    ex_put(f'{name}_e', outlined(base, True, False), solid=True)
    ex_put(f'{name}_m', base, solid=True)
    ex_put(f'{name}_d', outlined(base, False, True), solid=True)
    ex_put(f'{name}_u', outlined(base, True, True), solid=True)
# Arbustos/floreiras como bloco sólido (cerca do parque).
ex_put('arbusto_solido', Image.alpha_composite(Image.new('RGBA', (T, T), GRASS), tile(16, 12)), solid=True)
# Meio do arco aberto da muralha, sem ser sólido: o portão que leva à
# floresta (tools/mundo).
ex_put('arco_meio1', tile(3, 32))
ex_put('arco_meio2', tile(3, 33))

def exg(name):
    return EX_FIRST + EX[name]
EX_FIRST = 1001

def write_extra():
    extra.save(f'{OUT}/rivera-extra.png')
    rows = (len(EX) + EX_COLS - 1) // EX_COLS
    s = ['<?xml version="1.0" encoding="UTF-8"?>',
         f'<tileset version="1.10" tiledversion="1.11.0" name="rivera-extra" tilewidth="32" tileheight="32" tilecount="{EX_COLS*6}" columns="{EX_COLS}">',
         f' <image source="rivera-extra.png" width="{EX_COLS*T}" height="{6*T}"/>']
    for i in sorted(EX_SOLID):
        s.append(f' <tile id="{i}">\n  <properties>\n   <property name="solido" type="bool" value="true"/>\n  </properties>\n </tile>')
    s.append('</tileset>')
    open(f'{OUT}/rivera-extra.tsx', 'w').write('\n'.join(s) + '\n')

# Peças que precisam de limpeza (a árvore com fruta encosta no canteiro em
# cruz na folha): vão para rivera-pecas.png.
from scipy import ndimage
CLEAN = {}
def clean_piece(name):
    x, y, w, h = PIECES[name]
    a = np.array(SHEET_IM.crop((x, y, x+w, y+h)))
    lab, n = ndimage.label(a[:, :, 3] > 0, structure=np.ones((3, 3)))
    sizes = ndimage.sum(np.ones_like(lab), lab, range(1, n+1))
    keep = np.zeros(lab.shape, bool)
    big = int(np.argmax(sizes)) + 1
    for k in range(1, n+1):
        ys, xs = np.nonzero(lab == k)
        # fica o que não encosta na borda esquerda (o canteiro vem de lá)
        if k == big or xs.min() > 3:
            keep |= lab == k
    a[~keep] = 0
    CLEAN[name] = Image.fromarray(a)
clean_piece('arvore_fruta')
CLEAN_POS = {}
def write_clean():
    W = sum(im.size[0] for im in CLEAN.values()); H = max(im.size[1] for im in CLEAN.values())
    out = Image.new('RGBA', (W, H)); x = 0
    for n, im in CLEAN.items():
        out.alpha_composite(im, (x, 0)); CLEAN_POS[n] = (x, 0, im.size[0], im.size[1], W, H); x += im.size[0]
    out.save(f'{OUT}/rivera-pecas.png')
write_clean()

# --- Objetos (coleção de recortes) ----------------------------------------
OBJ_FIRST = 2001
OBJ_NAMES = list(PIECES.keys())
def og(name):
    return OBJ_FIRST + OBJ_NAMES.index(name)

def write_objs():
    s = ['<?xml version="1.0" encoding="UTF-8"?>',
         f'<tileset version="1.10" tiledversion="1.11.0" name="rivera-objetos" tilewidth="160" tileheight="192" tilecount="{len(OBJ_NAMES)}" columns="0">',
         ' <grid orientation="orthogonal" width="1" height="1"/>']
    for i, n in enumerate(OBJ_NAMES):
        x, y, w, h = PIECES[n]
        src, iw, ih = SHEET_REL, 800, 1280
        if n in CLEAN_POS:
            x, y, w, h, iw, ih = CLEAN_POS[n]
            src = 'rivera-pecas.png'
        s.append(f' <tile id="{i}" x="{x}" y="{y}" width="{w}" height="{h}">\n  <properties>\n   <property name="nome" value="{n}"/>\n  </properties>\n  <image source="{src}" width="{iw}" height="{ih}"/>\n </tile>')
    s.append('</tileset>')
    open(f'{OUT}/rivera-objetos.tsx', 'w').write('\n'.join(s) + '\n')

# --- O mapa ----------------------------------------------------------------
ground = [[sc(15, 15)]*MW for _ in range(MH)]
over = [[0]*MW for _ in range(MH)]       # grama/canteiros por cima do chão
build = [[0]*MW for _ in range(MH)]      # prédios (sólidos)
used = [[False]*MW for _ in range(MH)]   # já tem algo (para não sobrepor)
flat = []      # (nome, x, y) tapete: chão desenhado
wall = []      # (nome, x, y) parede: fachada
things = []    # (nome, x, y, pe) coisas no chão
points = []

def obj_wh(n):
    return PIECES[n][2], PIECES[n][3]

def put_thing(n, x, y_bottom, pe=None, name=None):
    """x = esquerda, y_bottom = linha dos pés (pixels)."""
    w, h = obj_wh(n)
    things.append((name or n, n, int(x), int(y_bottom), pe))

def put_thing_c(n, cx, y_bottom, pe=None):
    w, h = obj_wh(n)
    put_thing(n, cx - w//2, y_bottom, pe)

def put_wall(n, x, y_bottom):
    wall.append((n, int(x), int(y_bottom)))

def put_flat(n, x, y_bottom):
    flat.append((n, int(x), int(y_bottom)))

def mark(x0, y0, x1, y1):
    for y in range(max(0, y0), min(MH, y1)):
        for x in range(max(0, x0), min(MW, x1)):
            used[y][x] = True

def free(x0, y0, x1, y1):
    return all(not used[y][x] for y in range(y0, y1) for x in range(x0, x1)) \
        and 0 <= x0 and x1 <= MW and 0 <= y0 and y1 <= MH

def grass(x0, y0, x1, y1, solid=False):
    for y in range(y0, y1):
        for x in range(x0, x1):
            over[y][x] = exg('grama_borda' if solid else 'grama')

def planter(x0, y0, x1, y1):
    """Canteiro de pedra com grama (x1, y1 exclusivos), mínimo 2x2."""
    for y in range(y0, y1):
        for x in range(x0, x1):
            r = 'cant_c' if y == y0 else ('cant_b' if y == y1-1 else 'cant_m')
            k = 'e' if x == x0 else ('d' if x == x1-1 else 'm')
            over[y][x] = exg(r + k)

# Paredes: (colunas esquerda, meio(s), direita, linhas de cima, meio, baixo)
WALLS = {
    'creme':   ((5,), (6,), (7,), 4, 5, 6),
    'pedra':   ((1,), (2, 3), (4,), 4, 5, 6),
    'madeira': ((13,), (14, 15), (16,), 4, 5, 6),
}
BRICKS = {'tijolo_l': 'tl', 'tijolo_a': 'ta', 'tijolo_v': 'tv'}

def roof_rows(n):
    return [0, 1] + [2]*(n-3) + [3]

def put_roof(bx, top, w, roof, flat=None):
    if flat:
        c0 = 5 if flat == 'verde' else 8
        for j in range(roof):
            for i in range(w):
                build[top+j][bx+i] = sc(c0 + (i % 3), 3)
        for i in range(0, w, 3):
            put_wall('grade_' + flat, (bx+i)*T, (top+3)*T) if i + 3 <= w else None
        return
    for j, rr in enumerate(roof_rows(roof)):
        for i in range(w):
            c = 2 if i == 0 else (4 if i == w-1 else 3)
            build[top+j][bx+i] = sc(c, rr)

def building(bx, base, w, kind, roof=4, wall_h=3, door='verde', shop=None, deco=True, flat=None, door_at=None):
    """Prédio de w blocos com a fachada terminando na linha `base` (exclusiva).
    Devolve a coluna da porta."""
    top = base - roof - wall_h
    put_roof(bx, top, w, roof, flat)
    wy = top + roof
    for j in range(wall_h):
        for i in range(w):
            if kind in WALLS:
                L, M, Rr, r0, r1, r2 = WALLS[kind]
                c = L[0] if i == 0 else (Rr[0] if i == w-1 else M[i % len(M)])
                r = r0 if j == 0 else (r2 if j == wall_h-1 else r1)
                build[wy+j][bx+i] = sc(c, r)
            else:
                p = BRICKS[kind]
                k = 'u' if w == 1 else ('e' if i == 0 else ('d' if i == w-1 else 'm'))
                build[wy+j][bx+i] = exg(f'{p}_{k}')
    mark(bx, top, bx+w, base)
    by = base*T  # pixel da base da fachada
    # Porta
    dk = door_at if door_at is not None else (R.randrange(1, w-1) if w > 2 else 0)
    dcx = (bx + dk)*T + T//2
    if shop == 'loja':
        n = 'porta_toldo_' + door
    else:
        n = R.choice(['porta_', 'porta_vidro_']) + door
    dw, dh = obj_wh(n)
    put_wall(n, dcx - dw//2 + (6 if n.startswith('porta_toldo') else 0), by)
    # Janelas
    cor = door
    rows_win = [wy + 1] if wall_h == 3 else [wy + 1, wy + wall_h - 2]
    for i in range(w):
        if abs(i - dk) <= 1:
            # Em cima da porta, só se a parede é alta.
            if wall_h >= 4 and i == dk:
                put_wall(f'janela_{cor}', (bx+i)*T + 2, (wy+1)*T + 31)
            continue
        if shop == 'loja' and i < w-1 and abs(i + 1 - dk) > 1 and R.random() < 0.6 and i + 3 <= w and all(abs(i+q-dk) > 1 for q in range(3)):
            pass
        if wall_h == 3:
            n = R.choice([f'janela_{cor}', f'janela_alta_{cor}', f'janela_alta_clara_{cor}', f'janelinha_{cor}'])
            ww, wh = obj_wh(n)
            y = (wy+1)*T + 31 if wh < 40 else (wy+2)*T + 26
            put_wall(n, (bx+i)*T + (T-ww)//2, y)
        else:
            for ry in rows_win:
                n = R.choice([f'janela_{cor}', f'janelinha_{cor}', f'janela_esc_{cor}'])
                ww, wh = obj_wh(n)
                put_wall(n, (bx+i)*T + (T-ww)//2, ry*T + 31)
    # Enfeites na frente
    if deco:
        for i in range(w):
            if abs(i - dk) <= 1:
                continue
            r = R.random()
            x = (bx+i)*T
            if r < 0.10:
                put_thing('barril', x, by + 18, pe=12)
            elif r < 0.18:
                put_thing(R.choice(['lixeira', 'lixeira2']), x + 4, by + 16, pe=10)
            elif r < 0.24 and i + 3 <= w and all(abs(i+q-dk) > 1 for q in range(3)):
                put_thing('jardineira', x, by + 14, pe=10)
    return bx + dk

def shop(bx, base, w, cor='verde', bakery=False):
    """Loja de pedra: vitrine, placa, toldo na porta, cardápio na calçada."""
    roof = 4
    top = base - roof - 3
    for j, rr in enumerate(roof_rows(roof)):
        for i in range(w):
            c = 2 if i == 0 else (4 if i == w-1 else 3)
            build[top+j][bx+i] = sc(c, rr)
    wy = top + roof
    L, M, Rr, r0, r1, r2 = WALLS['pedra']
    for j in range(3):
        for i in range(w):
            c = L[0] if i == 0 else (Rr[0] if i == w-1 else M[i % 2])
            build[wy+j][bx+i] = sc(c, r0 if j == 0 else (r2 if j == 2 else r1))
    mark(bx, top, bx+w, base)
    by = base*T
    # porta com toldo à direita, vitrine à esquerda
    dk = w - 2
    put_wall('porta_toldo_' + cor, (bx+dk)*T + T//2 - 23 + 6, by)
    vit = 'vitrine' if R.random() < 0.6 else 'vitrine_arco'
    vw, vh = obj_wh(vit)
    if w >= 5:
        put_wall(vit, (bx+1)*T + (2*T - vw)//2 + 16 - 16, by - 2)
    else:
        put_wall(f'janela_alta_clara_{cor}', (bx+1)*T + 2, by - 6)
    if bakery:
        pw, ph = obj_wh('placa_padaria')
        put_wall('placa_padaria', (bx+1)*T + 4, (wy+1)*T - 2)
    else:
        put_wall(R.choice(['bandeira_azul', 'bandeira_verde', 'bandeira_sol_azul', 'bandeira_sol_verde']), (bx+w-1)*T, (wy+2)*T + 4)
    put_thing('cardapio', (bx+dk-1)*T + 4, by + 20, pe=8)
    return bx + dk

def market_hall(bx, base, w):
    """Galpão do mercado: colunas de madeira e caixotes na frente."""
    top = base - 4 - 3
    for j, rr in enumerate(roof_rows(4)):
        for i in range(w):
            c = 2 if i == 0 else (4 if i == w-1 else 3)
            build[top+j][bx+i] = sc(c, rr)
    wy = top + 4
    for j in range(3):
        for i in range(w):
            c = 13 if i == 0 else (16 if i == w-1 else (14 if i % 2 else 15))
            build[wy+j][bx+i] = sc(c, 4 + j)
    mark(bx, top, bx+w, base)
    by = base*T
    goods = ['caixa_vazia', 'caixa_bonecos', 'caixa_potes', 'caixa_pao', 'caixa_cenoura', 'caixa_mirtilo',
             'caixa_flores', 'caixa_frutas', 'caixa_tomate', 'caixa_uva', 'caixa_couve', 'caixa_grao', 'caixa_batata']
    for i in range(1, w-1):
        put_thing(R.choice(goods), (bx+i)*T, by + 22, pe=14)

# --- Desenho da cidade ----------------------------------------------------
# Borda: muralha em cima, árvores nos outros lados.
for y in range(0, 2):
    grass(0, y, MW, y+1, solid=True)
for x in range(MW):
    c = 2 if x == 0 else (4 if x == MW-1 else 3)
    build[2][x] = sc(c, 29)
    build[3][x] = sc(c, 30)
gates = [MW//2 - 1]
for gx in gates:
    for i in range(3):
        for j in range(3):
            build[1+j][gx-1+i] = sc(2+i, 31+j)
for tx in range(4, MW-3, 12):
    if any(abs(tx - g) < 4 for g in gates):
        continue
    for j in range(4):
        build[j][tx] = sc(5, 28+j)
mark(0, 0, MW, 4)

# Laterais e fundo: faixa de grama sólida com árvores.
BORDER = 3
grass(0, 4, BORDER, MH, solid=True)
grass(MW-BORDER, 4, MW, MH, solid=True)
grass(0, MH-BORDER, MW, MH, solid=True)
mark(0, 0, BORDER, MH); mark(MW-BORDER, 0, MW, MH); mark(0, MH-BORDER, MW, MH)
def tree_line():
    for y in range(6*T, MH*T, 70):
        for x in (6, MW*T - 98):
            put_thing(R.choice(['arvore', 'arvore', 'arvore_fruta']), x + R.randrange(-4, 5), y + R.randrange(0, 12), pe=14)
    for x in range(-10, MW*T, 84):
        put_thing(R.choice(['arvore', 'arvore', 'arvore_fruta']), x + R.randrange(-6, 7), MH*T - 4 - R.randrange(0, 8), pe=14)
tree_line()

# Ruas e quarteirões.
VSTREETS = [(3, 7), (31, 35), (57, 62), (85, 89), (113, 117)]   # [x0, x1)
HSTREETS = [(4, 8), (22, 26), (40, 45), (59, 63), (77, 81)]     # [y0, y1)
blocks = []
for j in range(len(HSTREETS) - 1):
    for i in range(len(VSTREETS) - 1):
        blocks.append((i, j, VSTREETS[i][1], HSTREETS[j][1], VSTREETS[i+1][0], HSTREETS[j+1][0]))
# Último pedaço de baixo: jardins até a borda.
BOTTOM = (HSTREETS[-1][1], MH - BORDER)

PLAZA = (47, 31, 73, 54)   # praça central [x0,y0,x1,y1)
def in_plaza(x0, y0, x1, y1):
    px0, py0, px1, py1 = PLAZA
    return x0 < px1 and x1 > px0 and y0 < py1 and y1 > py0

houses_done = {'prismo': False}

def backyard(x0, y0, x1, y1):
    """Quintais: grama com cerca-viva, árvores e flores."""
    if y1 - y0 < 2:
        return
    grass(x0, y0, x1, y1)
    for x in range(x0*T, x1*T - 95, 96):
        if R.random() < 0.75:
            put_thing('cerca_viva', x, y0*T + 26, pe=12)
    x = x0*T + R.randrange(8, 40)
    while x < x1*T - 100:
        r = R.random()
        if y1 - y0 >= 4 and r < 0.35:
            put_thing(R.choice(['arvore', 'arvore_fruta']), x, y1*T - 4, pe=14)
            x += 110
        elif r < 0.6:
            for k in range(R.randrange(1, 3)):
                fx, fy = x//T + k, y1 - 1
                if x0 <= fx < x1:
                    over[fy][fx] = sc(R.choice([15, 16, 17]), 11)
            x += 70
        else:
            x += 50

def street_lamps():
    """Postes na calçada, de um lado de cada rua."""
    for (y0, y1) in HSTREETS:
        for x in range(BORDER + 6, MW - BORDER - 4, 9):
            if any(a - 1 <= x <= b for a, b in VSTREETS):
                continue
            if in_plaza(x, y0, x+1, y1):
                continue
            put_thing_c('poste', x*T, (y1-1)*T + 30, pe=8)
    for (x0, x1) in VSTREETS[1:-1]:
        for y in range(HSTREETS[0][1] + 4, MH - BORDER - 2, 9):
            if any(a - 1 <= y <= b + 1 for a, b in HSTREETS):
                continue
            if in_plaza(x0, y, x1, y+1):
                continue
            put_thing_c('poste', x0*T + 4, y*T, pe=8)

def residential(x0, y0, x1, y1, style=None, special=None):
    """Fila de prédios encostada na rua de baixo, quintal atrás."""
    base = y1
    x = x0
    tallest = 0
    while x < x1 - 2:
        w = R.choice([4, 5, 5, 6, 7])
        if x + w > x1:
            w = x1 - x
        if w < 3:
            break
        if in_plaza(x, y0, x + w, y1):
            x += 1
            continue
        roof = R.choice([4, 4, 5])
        wall_h = R.choice([3, 3, 4]) if w >= 4 else 3
        kind = style or R.choice(['creme', 'creme', 'tijolo_l', 'tijolo_a', 'tijolo_v', 'pedra'])
        door = R.choice(['verde', 'azul'])
        if special == 'prismo' and not houses_done['prismo'] and x > x0 + 3:
            w = 7
            if x + w > x1:
                x += w
                continue
            dc = building(x, base, w, 'creme', roof=5, wall_h=3, door='verde', deco=False, door_at=3)
            houses_done['prismo'] = True
            points.append(('casa', dc*T + T//2, base*T + 6))
            points.append(('entrada', dc*T + T//2, base*T + 20))
            # flores na frente
            put_thing('jardineira', x*T, base*T + 14, pe=10)
            put_thing('jardineira', (x+4)*T, base*T + 14, pe=10)
            tallest = max(tallest, 7)
        else:
            flat = None
            if w % 3 == 0 and R.random() < 0.45:
                flat = R.choice(['verde', 'azul'])
                roof = 4
            building(x, base, w, kind, roof=roof, wall_h=wall_h, door=door, flat=flat)
            tallest = max(tallest, roof + wall_h)
        x += w
        if R.random() < 0.22 and x < x1 - 7:
            # jardinzinho entre as casas
            grass(x, base - 5, x + 3, base)
            mark(x, base - 5, x + 3, base)
            put_thing(R.choice(['arvore', 'arvore_fruta']), x*T + 2, (base - 2)*T, pe=14)
            put_thing('banco', x*T + 6, base*T - 4, pe=14)
            over[base - 5][x + 2] = sc(R.choice([15, 16, 17]), 11)
            x += 3
            continue
        if R.random() < 0.35 and x < x1 - 4:
            # beco
            for yy in range(base - 3, base):
                over[yy][x] = 0
            if R.random() < 0.5:
                put_thing('barril', x*T, base*T - 4, pe=12)
            x += 1
    # quintal atrás da fila
    backyard(x0, y0, x1, base - 9)

def shops_block(x0, y0, x1, y1, bakery=False):
    base = y1
    x = x0
    first = True
    while x < x1 - 3:
        w = R.choice([5, 6])
        if x + w > x1:
            w = x1 - x
        if w < 4:
            break
        if in_plaza(x, y0, x + w, y1):
            x += 1
            continue
        shop(x, base, w, cor=R.choice(['verde', 'azul']), bakery=bakery and first)
        first = False
        x += w
    backyard(x0, y0, x1, base - 8)

def market(x0, y0, x1, y1):
    """Mercado: galpão no fundo e barracas na frente, sobre pedra."""
    # galpões encostados no fundo (de frente para baixo)
    base = y0 + 8 if R.random() < 0.6 else y0
    x = x0
    while base > y0 and x < x1 - 5:
        w = min(R.choice([6, 7]), x1 - x)
        if in_plaza(x, y0, x + w, base):
            x += 1
            continue
        market_hall(x, base, w)
        x += w + 1
    # barracas em fileiras
    for yb in range((base + 5)*T + 10, y1*T - 8, 176):
        for x in range(x0*T + 8, x1*T - 100, 118):
            if in_plaza(x//T, yb//T - 4, x//T + 3, yb//T + 1):
                continue
            n = R.choice(['barraca_vermelha', 'barraca_azul'])
            put_thing(n, x, yb, pe=10)
            goods = ['caixa_pao', 'caixa_cenoura', 'caixa_mirtilo', 'caixa_frutas', 'caixa_tomate', 'caixa_uva', 'caixa_couve', 'caixa_flores']
            for k in range(3):
                put_thing(R.choice(goods), x + k*32, yb - 12, pe=12)
            if R.random() < 0.5:
                put_thing(R.choice(['sacos', 'saco', 'barril', 'caixotes']), x + 98, yb - 4, pe=12)

def park(x0, y0, x1, y1, pond=True):
    """Parque: canteiro grande de grama com árvores, lago, bancos e flores."""
    planter(x0, y0, x1, y1)
    # caminhos de pedra em cruz
    mx, my = (x0 + x1)//2, (y0 + y1)//2
    for x in range(x0, x1):
        over[my][x] = 0
        over[my-1][x] = 0
    for y in range(y0, y1):
        over[y][mx] = 0
        over[y][mx-1] = 0
    mark(x0, y0, x1, y1)
    # lago num quarto, árvores nos outros
    quads = [(x0+1, y0+1, mx-1, my-1), (mx+1, y0+1, x1-1, my-1), (x0+1, my+1, mx-1, y1-1), (mx+1, my+1, x1-1, y1-1)]
    pq = R.randrange(4) if pond else -1
    for qi, (qx0, qy0, qx1, qy1) in enumerate(quads):
        if qi == pq:
            pw, ph = obj_wh('piscina')
            cx = (qx0 + qx1)*T//2
            put_thing_c('piscina', cx, (qy1)*T - 6, pe=ph - 30)
            continue
        for ty in range(qy0*T + 100, qy1*T + 10, 76):
            for tx in range(qx0*T + 4, qx1*T - 90, 100):
                if R.random() < 0.8:
                    put_thing(R.choice(['arvore', 'arvore', 'arvore_fruta']), tx + R.randrange(-6, 7), ty + R.randrange(-4, 5), pe=14)
                else:
                    for k in range(2):
                        fx, fy = tx//T + k, ty//T - 1
                        if qx0 <= fx < qx1 and qy0 <= fy < qy1:
                            over[fy][fx] = sc(R.choice([15, 16, 17]), 11)
    # bancos ao longo do caminho
    for x in range(x0 + 2, x1 - 3, 6):
        if abs(x - mx) > 2:
            put_thing('banco', x*T, (my-1)*T - 2, pe=14)
    put_thing_c(R.choice(['estatua1', 'estatua2']), mx*T, (my+1)*T + 20, pe=14) if False else None
    put_thing_c('poste', mx*T - 40, (my-1)*T - 2, pe=8)
    put_thing_c('poste', mx*T + 40, (my+1)*T + 30, pe=8)

def plaza():
    x0, y0, x1, y1 = PLAZA
    mark(x0, y0, x1, y1)
    cx, cy = (x0 + x1)*T//2, (y0 + y1)*T//2
    # Piso decorado: cruzes de pedra em volta do centro
    pw, ph = obj_wh('praca')
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            if dx == 0 and dy == 0:
                continue
            if dx != 0 and dy != 0:
                cw, ch = obj_wh('canteiro_cruz')
                put_flat('canteiro_cruz', cx + dx*230 - cw//2, cy + dy*200 + ch//2)
                put_thing_c('arvore_fruta' if dy > 0 else 'arvore', cx + dx*230, cy + dy*200 + 40, pe=14)
            else:
                put_flat('praca', cx + dx*230 - pw//2, cy + dy*200 + ph//2)
    # Chafariz no meio, com canteiros e árvores nos cantos
    fw, fh = obj_wh('chafariz')
    put_thing_c('chafariz', cx, cy + fh//2, pe=fh - 20)
    for dx, dy in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
        put_thing_c('chafariz', cx + dx*230, cy + dy*200 + fh//2, pe=fh - 20) if False else None
    # canteiros com árvore nas quinas
    for (tx, ty) in ((x0 + 1, y0 + 1), (x1 - 4, y0 + 1), (x0 + 1, y1 - 4), (x1 - 4, y1 - 4)):
        planter(tx, ty, tx + 3, ty + 3)
        put_thing_c('arvore', (tx*T + T*3//2), (ty + 3)*T - 10, pe=14)
    # estátuas e bancos em volta do chafariz
    for dx in (-1, 1):
        put_thing_c('estatua1' if dx < 0 else 'estatua2', cx + dx*110, cy + 26, pe=14)
        put_thing_c('banco', cx + dx*120, cy - 70, pe=14)
        put_thing_c('banco', cx + dx*120, cy + 130, pe=14)
    for dx in (-2, -1, 1, 2):
        put_thing_c('poste', cx + dx*150, cy - 170, pe=8)
        put_thing_c('poste', cx + dx*150, cy + 250, pe=8)
    # chafarizes menores nos lados
    put_thing_c('chafariz_seco', cx - 330, cy + 40, pe=60)
    put_thing_c('chafariz', cx + 330, cy + 40, pe=60)

# Zonas: (i, j) -> tipo
ZONES = {
    (0, 0): 'res', (1, 0): 'res', (2, 0): 'res', (3, 0): 'res',
    (0, 1): 'market', (1, 1): 'res', (2, 1): 'shops', (3, 1): 'shops_bakery',
    (0, 2): 'park', (1, 2): 'shops', (2, 2): 'res_prismo', (3, 2): 'res',
    (0, 3): 'res', (1, 3): 'market', (2, 3): 'park', (3, 3): 'res',
}
plaza()
for (i, j, x0, y0, x1, y1) in blocks:
    z = ZONES.get((i, j), 'res')
    if z == 'res':
        residential(x0, y0, x1, y1)
    elif z == 'res_prismo':
        residential(x0, y0, x1, y1, special='prismo')
    elif z == 'shops':
        shops_block(x0, y0, x1, y1)
    elif z == 'shops_bakery':
        shops_block(x0, y0, x1, y1, bakery=True)
    elif z == 'market':
        market(x0, y0, x1, y1)
    elif z == 'park':
        park(x0 + 1, y0 + 1, x1 - 1, y1 - 1)
# Faixa de baixo: jardins com árvores e um lago.
by0, by1 = BOTTOM
for (a, b) in [(VSTREETS[i][1], VSTREETS[i+1][0]) for i in range(len(VSTREETS)-1)]:
    planter(a + 1, by0 + 1, b - 1, by1)
    for tx in range((a + 2)*T, (b - 4)*T, 110):
        put_thing(R.choice(['arvore', 'arvore_fruta']), tx, by1*T - 12, pe=14)
street_lamps()

# Árvores em canteirinhos ao longo das avenidas principais.
AV_X, AV_Y = VSTREETS[2], HSTREETS[2]
cw, chh = obj_wh('canteiro')
for y in range(HSTREETS[0][1]*T + 40, (MH - BORDER)*T - 80, 7*T):
    if in_plaza(AV_X[0], y//T - 3, AV_X[1], y//T + 1) or any(a*T - 90 < y < b*T + 40 for a, b in HSTREETS):
        continue
    for x in (AV_X[0]*T + 2, AV_X[1]*T - cw - 2):
        put_flat('canteiro', x, y)
        put_thing_c('arvore', x + cw//2, y - 12, pe=14)
for x in range(VSTREETS[0][1]*T + 60, (MW - BORDER)*T - 100, 7*T):
    if in_plaza(x//T, AV_Y[0], x//T + 3, AV_Y[1]) or any(a*T - 90 < x < b*T + 20 for a, b in VSTREETS):
        continue
    put_flat('canteiro', x, AV_Y[1]*T - 2)
    put_thing_c('arvore', x + cw//2, AV_Y[1]*T - 14, pe=14)

# Detalhes no chão das ruas: bueiros e grama entre as pedras.
for y in range(4, MH - BORDER):
    for x in range(BORDER, MW - BORDER):
        if build[y][x] or over[y][x]:
            continue
        r = R.random()
        if r < 0.012:
            ground[y][x] = sc(15, 14)
        elif r < 0.02:
            ground[y][x] = sc(15, R.choice([16, 17]))

# Remove coisas que caíram dentro de prédios.
def inside_building(x, yb, w):
    tx0, tx1 = max(0, x//T), min(MW - 1, (x + w - 1)//T)
    ty = min(MH - 1, max(0, (yb - 2)//T))
    return any(build[ty][tx] for tx in range(tx0, tx1 + 1))
things = [t for t in things if not inside_building(t[2], t[3], obj_wh(t[1])[0])]

# O portão aberto: o meio do arco (blocos extras, não sólidos), a porta para
# a floresta e onde o gato chega vindo de lá.
for gx in gates:
    build[2][gx] = exg('arco_meio1')
    build[3][gx] = exg('arco_meio2')
    points.append(('portao', gx*T + T//2, 4*T + 26))
DOORS = [('floresta', 'de_rivera', gates[0]*T + 4, 2*T + 4, T - 8, 14)]

# --- Escrever o TMX ------------------------------------------------------
def csv(grid):
    return ',\n'.join(','.join(str(v) for v in row) for row in grid)

def write_tmx():
    oid = [1]
    def nid():
        oid[0] += 1
        return oid[0] - 1
    s = ['<?xml version="1.0" encoding="UTF-8"?>',
         f'<map version="1.10" tiledversion="1.11.0" orientation="orthogonal" renderorder="right-down" width="{MW}" height="{MH}" tilewidth="32" tileheight="32" infinite="0" nextlayerid="9" nextobjectid="NEXTOBJ">',
         ' <properties>',
         '  <property name="camera" type="int" value="288"/>',
         ' </properties>',
         ' <tileset firstgid="1" source="sun-city.tsx"/>',
         f' <tileset firstgid="{EX_FIRST}" source="rivera-extra.tsx"/>',
         f' <tileset firstgid="{OBJ_FIRST}" source="rivera-objetos.tsx"/>']
    s.append(f' <layer id="1" name="chao" width="{MW}" height="{MH}">\n  <data encoding="csv">\n{csv(ground)}\n</data>\n </layer>')
    s.append(f' <layer id="2" name="grama_e_canteiros" width="{MW}" height="{MH}">\n  <data encoding="csv">\n{csv(over)}\n</data>\n </layer>')
    def objgroup(lid, name, items, kind):
        out = [f' <objectgroup id="{lid}" name="{name}">']
        for it in items:
            if kind == 'chao':
                nm, n, x, yb, pe = it
            else:
                n, x, yb = it; nm = n; pe = None
            w, h = obj_wh(n)
            props = ''
            if pe is not None:
                props = f'\n   <properties>\n    <property name="pe" type="int" value="{pe}"/>\n   </properties>\n  '
                out.append(f'  <object id="{nid()}" name="{nm}" type="{kind}" gid="{og(n)}" x="{x}" y="{yb}" width="{w}" height="{h}">{props}</object>')
            else:
                out.append(f'  <object id="{nid()}" name="{nm}" type="{kind}" gid="{og(n)}" x="{x}" y="{yb}" width="{w}" height="{h}"/>')
        out.append(' </objectgroup>')
        return '\n'.join(out)
    s.append(objgroup(3, 'piso_da_praca', flat, 'tapete'))
    s.append(f' <layer id="4" name="predios" width="{MW}" height="{MH}">\n  <data encoding="csv">\n{csv(build)}\n</data>\n </layer>')
    s.append(objgroup(5, 'fachadas', wall, 'parede'))
    s.append(objgroup(6, 'coisas', things, 'chao'))
    pts = [' <objectgroup id="7" name="gato">']
    for n, x, y in points:
        pts.append(f'  <object id="{nid()}" name="{n}" type="ponto" x="{x}" y="{y}">\n   <point/>\n  </object>')
    for dest, arr, x, y, w, h in DOORS:
        pts.append(f'  <object id="{nid()}" name="{dest}" type="porta" x="{x}" y="{y}" width="{w}" height="{h}">\n   <properties>\n    <property name="chegada" value="{arr}"/>\n   </properties>\n  </object>')
    pts.append(' </objectgroup>')
    s.append('\n'.join(pts))
    s.append('</map>')
    text = '\n'.join(s) + '\n'
    text = text.replace('NEXTOBJ', str(oid[0]))
    open(f'{OUT}/rivera.tmx', 'w').write(text)

write_sc_tsx(); write_extra(); write_objs(); write_tmx()
print('objetos:', len(things), 'fachadas:', len(wall), 'piso:', len(flat), 'pontos:', points)
