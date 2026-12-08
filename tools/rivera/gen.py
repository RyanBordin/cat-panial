# Gera a cidade de Rivera (mapa do Tiled), no mesmo espírito da floresta:
# terreno orgânico com 5 níveis de altura (muros de arrimo de pedra), rio
# com cascata, ruas tortas de pedra, escadarias, a Praça Grande com os
# comércios em volta, a Prefeitura no alto, bairro rico e bairro pobre,
# muito detalhe no chão e pontos marcados para NPCs, gatos, bichos,
# cavernas e segredos (a povoar depois).
#
# Saída (pasta de mapas):
#   rivera.tmx            o mapa (300 x 210 blocos de 16 px)
#   rivera-chao.png/.tsx  o chão desenhado, cortado em blocos (repetidos 1 vez)
#   rivera-objetos.tsx    os objetos (prédios, árvores, enfeites)
#   rivera-pecas.png      peças montadas aqui (prédios inteiros, barcos...)
#
# Esboço: pixelartpack/rivera-esboco/rivera-esboco.md
# Uso: python gen.py [pasta de saída]     (padrão: pixelartpack/mapas)
# Prévia: python render.py <saida>/rivera.tmx previa.png 0.25
import math, os, random, sys, zlib
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', 'mundo'))
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage
import terreno
from terreno import Terrain, noise, smooth_mask, shade, note_highs

terreno.CLIFF = 30          # muros de arrimo mais altos que os barrancos da mata
CLIFF = terreno.CLIFF

PACK = os.environ.get('PIXELARTPACK', os.path.join(HERE, '..', '..', 'pixelartpack'))
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(PACK, 'mapas')
os.makedirs(OUT, exist_ok=True)
T = 16
MW, MH = 300, 210                 # 63 000 blocos: cabe no índice de 16 bits do motor
W, H = MW * T, MH * T
SEED = 20261207

SUN = 'Raven Fantasy - 2D PixelArt Tileset and Sprites - Sun City/All Tileset/32x32.png'
GARDEN = 'pack2 (2).png'
DESERT = 'pack2 (1).png'
ROCKS = 'IMG_6232.png'
AUTUMN = 'pack6001.png'
VILLAGE = 'pack3 (1).png'
TEMPLE = 'pack03.png'
LIBRARY = 'Library.png'
GOTHIC = 'packk.png'
DECO = 'decorations.png'
JUNK = 'dpack02.png'
CAMP = 'pack6.png'
HAUNT = 'pack1.png'
TOOLS = 'tool sprites/tool sprites/tools.png'

# --- Folhas e peças ----------------------------------------------------------
def fixed_hash(s):
    """hash() do Python muda a cada execução (PYTHONHASHSEED): este não,
    então o mesmo gerador sempre dá a mesma Rivera."""
    return zlib.crc32(str(s).encode())

_sheets = {}
def sheet(name):
    if name not in _sheets:
        im = Image.open(os.path.join(PACK, name)).convert('RGBA')
        a = np.array(im)
        a[:, :, 3] = np.where(a[:, :, 3] >= 128, 255, 0)
        _sheets[name] = Image.fromarray(a)
    return _sheets[name]

def tight(name, x, y, w, h):
    a = np.array(sheet(name).crop((x, y, x + w, y + h)))[:, :, 3] >= 128
    ys, xs = np.nonzero(a)
    return (name, x + int(xs.min()), y + int(ys.min()), int(xs.max() - xs.min() + 1), int(ys.max() - ys.min() + 1))

def cell(name, c, r, size=32, cw=1, ch=1):
    return tight(name, c * size, r * size, size * cw, size * ch)

_comps = {}
def comp(name, i):
    """i-ésimo recorte solto da folha (componentes ligados, em ordem de
    leitura): serve para folhas sem grade fixa."""
    if name not in _comps:
        a = np.array(sheet(name))[:, :, 3] >= 128
        d = ndimage.binary_dilation(a, iterations=1)
        lab, n = ndimage.label(d, structure=np.ones((3, 3)))
        boxes = []
        for s in ndimage.find_objects(lab):
            y0, y1, x0, x1 = s[0].start, s[0].stop, s[1].start, s[1].stop
            if (y1 - y0) * (x1 - x0) < 20:
                continue
            boxes.append((x0, y0, x1 - x0, y1 - y0))
        boxes.sort(key=lambda b: (b[1] // 16, b[0]))
        _comps[name] = boxes
    x, y, w, h = _comps[name][i]
    return tight(name, x, y, w, h)

P = {}          # nome -> (folha, x, y, w, h)
EXTRA = {}      # nome -> imagem montada aqui (vai em rivera-pecas.png)

# Sun City (as regiões em blocos de 32 ficam em pieces.py)
from pieces import REG, tight_rect
SUN_FIX = {'porta_toldo_verde': (4, 7, 7, 10), 'porta_toldo_azul': (4, 10, 7, 13), 'porta_pequena': (0, 11, 3, 13)}
for k in REG:
    if k == 'toldo':
        continue
    r = SUN_FIX.get(k, REG[k])
    x, y, w, h = tight_rect(*r, solo=k in ('praca', 'canteiro_cruz', 'piscina', 'chafariz', 'chafariz_seco', 'canteiro'))
    P[k] = (SUN, int(x), int(y), int(w), int(h))
P['arvore_grande'] = tight(SUN, 19 * 32, 12 * 32, 96, 128)
P['arvore_fruta'] = tight(SUN, 19 * 32, 16 * 32, 96, 120)

G = {'cerca': (1, 0), 'mudas': (2, 0), 'laguinho': (3, 0), 'flores_verm_j': (4, 0), 'saco_j': (5, 0),
     'flores_brancas': (8, 0), 'ferramentas': (9, 0), 'arvore_j': (0, 1), 'betula': (1, 1), 'arco_flores': (2, 1),
     'roseira': (3, 1), 'flores_azuis': (4, 1), 'aboboras_j': (5, 1), 'flores_amarelas_j': (6, 1),
     'arvore_outono': (7, 1), 'cipreste': (8, 1), 'macieira': (0, 2), 'banco_j': (1, 2), 'cerejeira': (4, 2),
     'banco_pedra': (5, 2), 'casinha_passaro': (6, 2), 'espantalho': (7, 2), 'vaso_flor': (9, 2),
     'caixote': (3, 3), 'arco_trelica': (6, 3), 'bebedouro': (7, 3), 'arbusto_j': (0, 4), 'topiaria': (1, 4),
     'arbusto_flor': (2, 4), 'arvore_seca': (3, 4), 'girassol': (4, 4), 'poste_j': (5, 4), 'anao': (6, 4),
     'jardineira_j': (8, 4), 'topiaria_vaso': (3, 2), 'poco_j': (0, 0)}
for k, (c, r) in G.items():
    P[k] = cell(GARDEN, c, r)
for k, (c, r) in {'pedra': (1, 0), 'pedra2': (2, 0), 'pedra3': (4, 0), 'pedra_lisa': (0, 2), 'pedra_musgo': (1, 4),
                  'pedregulho': (2, 4), 'menir': (3, 4), 'pedra_pequena': (4, 1), 'cristal_roxo': (2, 1),
                  'cristal_rosa': (5, 4)}.items():
    P[k] = cell(ROCKS, c, r)

def comps(name, table):
    for k, i in table.items():
        P[k] = comp(name, i)
comps(AUTUMN, {'poste_outono': 7, 'poco_outono': 9, 'chafariz_outono': 10, 'chafariz_outono2': 11,
               'barraca_outono': 25, 'banco_outono': 23, 'banco_outono2': 24, 'placa_outono': 26,
               'seta_outono': 27, 'seta_outono2': 28, 'quadro_outono': 31, 'caixa_correio': 32, 'gazebo_poco': 33,
               'moita_outono': 34, 'barril_o': 43, 'barril_o2': 35, 'barril_grande': 36, 'arvore_laranja': 37,
               'betula_outono': 47, 'aboboras': 50, 'abobora': 51, 'folhas': 52, 'lenha_o': 53, 'saco_o': 48,
               'sacos_o': 49, 'toalha_piquenique': 57, 'bandeirinhas': 58, 'bandeirinhas2': 63,
               'bandeirinhas3': 70, 'espantalho_o': 64, 'pedras_o': 62, 'flores_o1': 39, 'flores_o2': 40,
               'flores_o3': 41, 'flores_o4': 42, 'cesto_frutas': 45, 'caixote_o': 44, 'cerca_outono': 55,
               'cerca_outono2': 56, 'casinha_o1': 0, 'casinha_o2': 2, 'casinha_o3': 12, 'casinha_o4': 14})
# pack3 (1): vila (grade de 32)
for k, (c, r, ch) in {'celeiro': (1, 0, 2), 'tenda_circo': (2, 0, 1), 'fogueira': (4, 0, 1), 'chafariz_vila': (5, 0, 1),
                      'escada_mao': (7, 0, 1), 'lenha_v': (8, 0, 1), 'quiosque': (0, 1, 1), 'relogio': (1, 1, 1),
                      'capela': (2, 1, 1), 'bau': (3, 1, 1), 'moinho': (5, 1, 2), 'lareira_pedra': (6, 1, 1),
                      'barril_mesa': (7, 1, 1), 'placa_v': (8, 1, 1), 'forno': (1, 2, 1), 'chamine': (2, 2, 1),
                      'bigorna': (3, 2, 1), 'casa_v': (4, 2, 1), 'guindaste': (6, 2, 1), 'vaso_v': (7, 2, 1),
                      'estante_v': (0, 3, 1), 'casa_palha': (1, 3, 1), 'casa_pedra_v': (2, 3, 1), 'feno': (3, 3, 1),
                      'cerca_v': (4, 3, 1), 'chafariz_v2': (5, 3, 1), 'ponte_v': (6, 3, 1), 'armadura': (7, 3, 1),
                      'alvo': (8, 3, 1), 'moita_v': (1, 4, 1), 'barril_v': (2, 4, 1), 'trepadeira': (3, 4, 1),
                      'mural': (4, 4, 1), 'poco_v': (5, 4, 1), 'banco_v': (7, 4, 1), 'tapete_v': (0, 5, 1),
                      'saco_grao': (1, 5, 1), 'carroca': (2, 5, 1), 'caldeirao': (3, 5, 1), 'barraca_v': (5, 5, 1),
                      'casinha_cao': (6, 5, 1), 'lapide_v': (7, 5, 1), 'balde_v': (8, 5, 1)}.items():
    P[k] = cell(VILLAGE, c, r, 32, 1, ch)
comps(DESERT, {'poco_deserto': 8, 'bigorna_d': 12, 'pedra_d': 16, 'rocha_d': 23, 'rocha_d2': 24, 'pedrinhas_d': 26,
               'poco_coberto': 34, 'tronco_d': 37, 'tora': 37, 'arvore_d': 33, 'arvore_d2': 39, 'cranio': 38,
               'fossil': 40, 'anfora': 42, 'barraca_d': 43, 'lampiao_d': 44, 'vaso_d': 45, 'palmeira': 46,
               'palmeira2': 47, 'santuario': 48, 'tapete_d': 49, 'placa_d': 51, 'capim': 52, 'capim2': 53,
               'tenda': 54, 'forno_d': 45})
comps(TEMPLE, {'pilar_torcido': 1, 'pilar_torcido2': 2, 'altar': 3, 'arvore_verm': 4, 'arvore_verm2': 5,
               'estatua_t': 8, 'rocha_verm': 9, 'pedestal_cristal': 10, 'cristais': 11, 'mascara': 14,
               'escombros': 17, 'bau_t': 23, 'estatua_t2': 26, 'estatua_t3': 27, 'ruinas': 30, 'pilar_quebrado': 41})
comps(LIBRARY, {'vaso_roxo': 5, 'vaso_bonsai': 8, 'vaso_cogumelo': 10, 'vaso_folhas': 18, 'vaso_samambaia': 19,
                'vaso_flor_rosa': 21, 'vaso_flor_amarela': 22, 'vaso_trevo': 23, 'vaso_flor_amarela2': 24,
                'vaso_flor_azul': 25, 'estatua_ouro': 14, 'coluna': 40, 'coluna_alta': 38, 'arco_branco': 39,
                'arco_branco2': 41, 'cervo': 42, 'cervo2': 43})
comps(GOTHIC, {'lapide_cruz': 6, 'poco_g': 7, 'vaso_g': 9, 'lapide_g': 10, 'braseiro': 12, 'pia': 13,
               'pedras_g': 24, 'caveiras': 25, 'pilar_g': 30, 'cruz_g': 31, 'tumulo': 37, 'estandarte_g': 36,
               'escadaria_g': 37, 'arco_cripta': 41, 'gargula': 19, 'lapides': 45, 'portao_cripta': 50})
comps(HAUNT, {'lapide_caveira': 0, 'lapide_rachada': 10, 'caixao': 11, 'lapide_h': 22, 'obelisco': 7,
              'cova': 8, 'aboboras_h': 9, 'abobora_h': 30, 'gargula_h': 33, 'gargula_h2': 35, 'fantasmas': 32,
              'cruz_madeira': 47, 'espantalho_h': 46, 'placa_h': 36, 'lampiao_h': 24, 'velas': 27})
comps(DECO, {'leiteira': 0, 'lampiao': 2, 'lanterna': 3, 'lenha_d': 11, 'cesto': 23, 'cesto2': 24, 'cesto_lenha': 39,
             'cesto_frutas_d': 41, 'novelos': 42, 'sacos_d': 46, 'cesto_batata': 52, 'tapete_d1': 27,
             'tapete_d2': 31, 'tapete_d3': 35})
comps(JUNK, {'mato': 14, 'sacos_lixo': 26, 'lata_lixo': 28, 'cacos': 29, 'sofa_velho': 31, 'pilha_tabuas': 42,
             'caixas_quebradas': 44, 'lenha_j': 58, 'colchao': 35, 'tapete_velho': 32})
comps(CAMP, {'caixas_c': 16, 'cerca_quebrada': 19, 'placa_c': 21, 'barril_c': 22, 'arvore_morta': 27,
             'escada_c': 29, 'barril_fogo': 31, 'tijolos': 35, 'entulho': 44, 'barris': 55, 'cerca_c': 57,
             'sacos_areia': 58, 'galho_seco': 59, 'lixo': 66, 'entulho2': 69, 'moita_c': 61, 'moita_c2': 62,
             'moita_c3': 71, 'cerca_tabuas': 73, 'torre_c': 74, 'torre_c2': 75, 'galpao_lenha': 80,
             'banco_c': 81, 'cabana': 82, 'cabana_ruina': 83, 'barraco': 84, 'caixotes_c': 49})
_tools = sheet(TOOLS)
def _tool_boxes():
    a = np.array(_tools)[:, :, 3] >= 128
    lab, n = ndimage.label(ndimage.binary_dilation(a, iterations=2), structure=np.ones((3, 3)))
    bx = []
    for s in ndimage.find_objects(lab):
        bx.append((s[1].start, s[0].start, s[1].stop - s[1].start, s[0].stop - s[0].start))
    bx.sort(key=lambda b: (b[1] // 20, b[0]))
    return bx
for k, b in zip(['machado', 'picareta', 'martelo', 'pa', 'foice', 'marreta', 'regador', 'tesoura', 'balde'], _tool_boxes()):
    P[k] = tight(TOOLS, *b)

def piece_img(n):
    n = NOVO.get(n, n) if 'NOVO' in globals() else n
    if n in EXTRA:
        return EXTRA[n]
    s, x, y, w, h = P[n]
    return sheet(s).crop((x, y, x + w, y + h))

def scaled(n, k, new=None):
    """Peça ampliada k vezes (pixel inteiro), vira peça montada."""
    im = piece_img(n)
    im = im.resize((im.size[0] * k, im.size[1] * k), Image.NEAREST)
    nm = new or f'{n}_x{k}'
    EXTRA[nm] = im
    return nm

def recolor(img, k):
    a = np.array(img).astype(float)
    a[:, :, :3] *= np.array(k[:3])
    return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8))

def size_raw(n):
    im = EXTRA.get(n)
    if im is not None:
        return im.size
    return P[n][3], P[n][4]

def size(n):
    """Tamanho da peça que vai pro mapa com esse nome (o nome antigo de uma
    peça redesenhada dá o tamanho da nova)."""
    return size_raw(NOVO.get(n, n) if 'NOVO' in globals() else n)

# --- Prédios montados com a Sun City ----------------------------------------
SUN_IM = sheet(SUN)
def tile(c, r):
    return SUN_IM.crop((c * 32, r * 32, c * 32 + 32, r * 32 + 32))
OUTLINE = (46, 34, 47, 255)
def outlined(img, left, right):
    img = img.copy(); p = img.load()
    for y in range(32):
        for x in ([0, 1] if left else []) + ([30, 31] if right else []):
            if p[x, y][3] > 0:
                p[x, y] = OUTLINE
    return img
WALLS = {'creme': ((5,), (6,), (7,), 4, 5, 6), 'pedra': ((1,), (2, 3), (4,), 4, 5, 6),
         'galpao': ((13,), (14, 15), (16,), 4, 5, 6)}
BRICK = {'tijolo': (12, 2), 'azul': (11, 5), 'verde': (11, 6)}
ROOF_TINT = {'laranja': None, 'vermelho': (1.0, 0.62, 0.62), 'marrom': (0.62, 0.55, 0.5),
             'azul': 'perm', 'musgo': (0.62, 0.8, 0.55), 'escuro': (0.5, 0.45, 0.45)}

def roof_img(w, n, tint, rng, patched=False):
    rows = [0, 1] + [2] * max(0, n - 3) + [3]
    im = Image.new('RGBA', (w * 32, len(rows) * 32))
    for j, rr in enumerate(rows):
        for i in range(w):
            c = 2 if i == 0 else (4 if i == w - 1 else 3)
            im.alpha_composite(tile(c, rr), (i * 32, j * 32))
    t = ROOF_TINT[tint]
    if t == 'perm':
        a = np.array(im); a[:, :, :3] = a[:, :, [2, 1, 0]]
        a[:, :, :3] = (a[:, :, :3] * 0.85).astype(np.uint8)
        im = Image.fromarray(a)
    elif t:
        im = recolor(im, t)
    if patched:
        d = ImageDraw.Draw(im)
        for _ in range(w * n // 2 + 1):
            x, y = rng.randrange(4, w * 32 - 14), rng.randrange(12, len(rows) * 32 - 24)
            c = rng.choice([(110, 84, 60, 255), (96, 96, 104, 255), (140, 100, 64, 255)])
            d.rectangle([x, y, x + rng.randrange(6, 14), y + rng.randrange(5, 10)], fill=c, outline=(50, 38, 40, 255))
    return im

def wall_img(w, h, kind):
    im = Image.new('RGBA', (w * 32, h * 32))
    for j in range(h):
        for i in range(w):
            if kind in WALLS:
                L, M, R, r0, r1, r2 = WALLS[kind]
                c = L[0] if i == 0 else (R[0] if i == w - 1 else M[i % len(M)])
                r = r0 if j == 0 else (r2 if j == h - 1 else r1)
                im.alpha_composite(tile(c, r), (i * 32, j * 32))
            else:
                b = tile(*BRICK[kind])
                im.alpha_composite(outlined(b, i == 0, i == w - 1), (i * 32, j * 32))
    return im

def sun(n):
    s, x, y, w, h = P[n]
    return SUN_IM.crop((x, y, x + w, y + h))

def building(name, w, roof, wall_h, kind, cor, rng, tint='laranja', shop=False, sign=None, patched=False,
             flags=False, porch=False, grand=False):
    """Prédio inteiro numa imagem (telhado + fachada + porta + janelas).
    Devolve o nome da peça e o x do meio da porta."""
    r = roof_img(w, roof, tint, rng, patched)
    wl = wall_img(w, wall_h, kind)
    Wp, Hp = w * 32, r.size[1] + wl.size[1]
    im = Image.new('RGBA', (Wp, Hp))
    im.alpha_composite(r, (0, 0))
    wy = r.size[1]
    im.alpha_composite(wl, (0, wy))
    if patched:
        im.alpha_composite(recolor(wl, (0.82, 0.78, 0.76)), (0, wy))
    # porta
    if grand:
        dk = w // 2
        door = 'portao'
    elif shop:
        dk = w - 2
        door = 'porta_toldo_' + cor
    else:
        dk = rng.randrange(1, w - 1) if w > 2 else 0
        door = rng.choice(['porta_', 'porta_vidro_']) + cor
        if patched:
            door = 'porta_' + cor
    d = sun(door)
    if grand:
        dcx = Wp // 2
    else:
        dcx = dk * 32 + 16
    im.alpha_composite(d, (dcx - d.size[0] // 2 + (6 if door.startswith('porta_toldo') else 0), Hp - d.size[1]))
    # janelas
    for i in range(w):
        if abs(i - dk) <= (2 if grand else 1):
            continue
        if shop and i in (1, 2) and w >= 5:
            if i == 1:
                v = sun('vitrine' if rng.random() < 0.6 else 'vitrine_arco')
                im.alpha_composite(v, (32 + (64 - v.size[0]) // 2, Hp - v.size[1] - 2))
            continue
        rows = [wy + 32] if wall_h <= 3 else [wy + 32 + k * 64 for k in range((wall_h - 1) // 2)]
        for ry in rows:
            n = rng.choice([f'janela_{cor}', f'janela_alta_{cor}', f'janela_alta_clara_{cor}', f'janelinha_{cor}']
                           if wall_h <= 3 else [f'janela_{cor}', f'janelinha_{cor}', f'janela_esc_{cor}'])
            jw = sun(n)
            yb = ry + 31 if jw.size[1] < 40 else ry + 58
            im.alpha_composite(jw, (i * 32 + (32 - jw.size[0]) // 2, yb - jw.size[1]))
    if sign == 'padaria':
        s = sun('placa_padaria')
        im.alpha_composite(s, (36, wy + 2))
    elif flags:
        for x in (4, Wp - 36):
            f = sun(rng.choice(['bandeira_sol_azul', 'bandeira_sol_verde']))
            im.alpha_composite(f, (x, wy + 6))
    elif shop:
        f = sun(rng.choice(['bandeira_azul', 'bandeira_verde', 'bandeira_sol_azul', 'bandeira_sol_verde']))
        im.alpha_composite(f, (Wp - 32, wy + 8))
    if patched:
        dd = ImageDraw.Draw(im)
        for _ in range(w):
            x, y = rng.randrange(4, Wp - 12), rng.randrange(wy + 4, Hp - 12)
            dd.rectangle([x, y, x + rng.randrange(5, 12), y + rng.randrange(4, 9)], fill=(120, 92, 66, 255),
                         outline=(60, 44, 40, 255))
            dd.line([x + 1, y + 2, x + 6, y + 2], fill=(150, 116, 80, 255))
    EXTRA[name] = im
    return name, dcx

def prefeitura(rng):
    """A Prefeitura: o prédio mais largo, de reboco claro, colunas, portão em
    arco, torre no meio e estandartes do sol e da lua."""
    w = 17
    body_roof = roof_img(w, 6, 'vermelho', rng)
    body = wall_img(w, 5, 'creme')
    tw = 7
    tower_roof = roof_img(tw, 5, 'vermelho', rng)
    tower = wall_img(tw, 4, 'creme')
    Wp = w * 32
    th = tower_roof.size[1] + tower.size[1]
    Hp = th - 64 + body_roof.size[1] + body.size[1]
    im = Image.new('RGBA', (Wp, Hp))
    by = Hp - body.size[1] - body_roof.size[1]
    im.alpha_composite(body_roof, (0, by))
    im.alpha_composite(body, (0, by + body_roof.size[1]))
    tx = (Wp - tw * 32) // 2
    im.alpha_composite(tower_roof, (tx, 0))
    im.alpha_composite(tower, (tx, tower_roof.size[1]))
    # janelas da torre (relógio: janela redonda grande no meio)
    for i in range(tw):
        if i in (0, tw - 1):
            continue
        jw = sun('janela_alta_clara_azul')
        im.alpha_composite(jw, (tx + i * 32 + (32 - jw.size[0]) // 2, tower_roof.size[1] + 70 - jw.size[1] + 20))
    d = ImageDraw.Draw(im)
    cx, cy = Wp // 2, tower_roof.size[1] + 24
    d.ellipse([cx - 18, cy - 18, cx + 18, cy + 18], fill=(240, 232, 210, 255), outline=(70, 50, 44, 255), width=3)
    for k in range(12):
        a = k / 12 * math.tau
        d.point([(cx + math.cos(a) * 14, cy + math.sin(a) * 14)], fill=(70, 50, 44, 255))
    d.line([cx, cy, cx, cy - 12], fill=(40, 30, 30, 255), width=2)
    d.line([cx, cy, cx + 8, cy + 4], fill=(40, 30, 30, 255), width=2)
    # fachada
    wy = by + body_roof.size[1]
    p = sun('portao')
    im.alpha_composite(p, (Wp // 2 - p.size[0] // 2, Hp - p.size[1]))
    for i in range(w):
        if abs(i - w // 2) <= 2:
            continue
        for ry in (wy + 32, wy + 96):
            jw = sun('janela_alta_clara_azul' if ry == wy + 96 else 'janela_azul')
            yb = ry + 58 if jw.size[1] > 40 else ry + 31
            im.alpha_composite(jw, (i * 32 + (32 - jw.size[0]) // 2, yb - jw.size[1]))
    pil = sun('pilar')
    for i in (1, 4, w - 5, w - 2):
        im.alpha_composite(pil, (i * 32 + 16 - pil.size[0] // 2, Hp - pil.size[1]))
    for x, n in ((Wp // 2 - 96, 'bandeira_sol_azul'), (Wp // 2 + 66, 'bandeira_sol_verde'),
                 (40, 'bandeira_azul'), (Wp - 70, 'bandeira_verde')):
        f = sun(n)
        im.alpha_composite(f, (x, wy + 8))
    EXTRA['prefeitura'] = im
    return 'prefeitura', Wp // 2

def templo(rng):
    """Templo: base de pedra, arco branco e colunas."""
    w = 9
    r = roof_img(w, 5, 'azul', rng)
    wl = wall_img(w, 4, 'pedra')
    im = Image.new('RGBA', (w * 32, r.size[1] + wl.size[1]))
    im.alpha_composite(r, (0, 0)); im.alpha_composite(wl, (0, r.size[1]))
    a = piece_img('arco_branco2')
    im.alpha_composite(a, ((im.size[0] - a.size[0]) // 2, im.size[1] - a.size[1]))
    ar = sun('arco')
    im.alpha_composite(ar, ((im.size[0] - ar.size[0]) // 2, im.size[1] - ar.size[1]))
    for x in (6, im.size[0] - 34):
        c = piece_img('coluna')
        im.alpha_composite(c, (x, im.size[1] - c.size[1]))
    EXTRA['templo'] = im
    return 'templo', im.size[0] // 2

def biblioteca(rng):
    nm, dx = building('biblioteca', 10, 5, 4, 'creme', 'azul', rng, tint='azul')
    im = EXTRA[nm]
    a = piece_img('arco_branco')
    im.alpha_composite(a, ((im.size[0] - a.size[0]) // 2 + 2, im.size[1] - a.size[1]))
    d = ImageDraw.Draw(im)
    # placa com um livro
    x0, y0 = im.size[0] // 2 - 22, im.size[1] - 4 * 32 + 4
    d.rectangle([x0, y0, x0 + 44, y0 + 16], fill=(120, 74, 48, 255), outline=(40, 26, 22, 255))
    d.rectangle([x0 + 12, y0 + 3, x0 + 32, y0 + 13], fill=(236, 226, 200, 255), outline=(60, 40, 30, 255))
    d.line([x0 + 22, y0 + 3, x0 + 22, y0 + 13], fill=(60, 40, 30, 255))
    return nm, im.size[0] // 2

# --- Peças desenhadas -------------------------------------------------------
def draw_boat(color):
    im = Image.new('RGBA', (52, 22)); d = ImageDraw.Draw(im)
    d.polygon([(2, 6), (49, 6), (42, 19), (9, 19)], fill=color, outline=(40, 26, 22, 255))
    d.line([4, 8, 47, 8], fill=tuple(min(255, c + 40) for c in color[:3]) + (255,))
    d.rectangle([14, 9, 36, 15], fill=(80, 52, 36, 255))
    d.line([25, 9, 25, 15], fill=(120, 80, 56, 255))
    return im
EXTRA['barco'] = draw_boat((150, 96, 60, 255))
EXTRA['barco2'] = draw_boat((80, 110, 150, 255))

def draw_net():
    im = Image.new('RGBA', (30, 14)); d = ImageDraw.Draw(im)
    d.ellipse([0, 2, 29, 13], fill=(120, 110, 90, 255), outline=(60, 50, 40, 255))
    for x in range(3, 28, 4):
        d.line([x, 3, x - 2, 12], fill=(80, 70, 56, 255))
    return im
EXTRA['rede'] = draw_net()

def draw_cave(kind):
    """Boca de caverna: arco de pedra no meio de rochas, aberta ou fechada
    (tábuas ou grade)."""
    ar = sun('arco') if kind != 'mina' else sun('arco')
    rocks = [piece_img(n) for n in ('pedra', 'pedra2', 'pedra_musgo', 'pedregulho', 'pedra3')]
    Wc, Hc = ar.size[0] + 64, ar.size[1] + 14
    im = Image.new('RGBA', (Wc, Hc))
    rr = random.Random(fixed_hash(kind) & 0xffff)
    for i in range(7):
        r = rr.choice(rocks)
        x = rr.choice([0, 8, Wc - r.size[0], Wc - r.size[0] - 8, rr.randrange(0, Wc - r.size[0])])
        y = rr.randrange(0, Hc - r.size[1])
        im.alpha_composite(r, (x, y))
    im.alpha_composite(ar, (32, Hc - ar.size[1]))
    d = ImageDraw.Draw(im)
    if kind == 'tabuas':
        for k, y in enumerate(range(Hc - 80, Hc - 8, 16)):
            d.polygon([(38, y + k % 2 * 3), (Wc - 38, y + 4 - k % 2 * 3), (Wc - 38, y + 13), (38, y + 9)],
                      fill=(132, 92, 60, 255), outline=(60, 40, 30, 255))
    elif kind == 'grade':
        for x in range(42, Wc - 40, 9):
            d.line([x, Hc - 84, x, Hc - 4], fill=(90, 90, 100, 255), width=3)
        d.line([40, Hc - 60, Wc - 40, Hc - 60], fill=(90, 90, 100, 255), width=3)
    for _ in range(14):  # trepadeiras
        x = rr.randrange(4, Wc - 4); L = rr.randrange(6, 26)
        d.line([x, 2, x + rr.randrange(-3, 4), 2 + L], fill=(74, 116, 70, 255))
    return im
for k in ('aberta', 'tabuas', 'grade'):
    EXTRA['caverna_' + k] = draw_cave(k)

def draw_hatch():
    im = Image.new('RGBA', (34, 26)); d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 33, 25], fill=(96, 64, 44, 255), outline=(40, 26, 22, 255))
    for y in range(4, 24, 7):
        d.line([2, y, 31, y], fill=(70, 46, 32, 255))
    d.ellipse([24, 10, 29, 15], outline=(160, 150, 120, 255), width=2)
    return im
EXTRA['alcapao'] = draw_hatch()

def draw_telescope():
    im = Image.new('RGBA', (22, 30)); d = ImageDraw.Draw(im)
    d.line([11, 14, 4, 29], fill=(80, 56, 40, 255), width=2); d.line([11, 14, 18, 29], fill=(80, 56, 40, 255), width=2)
    d.line([11, 14, 11, 29], fill=(80, 56, 40, 255), width=2)
    d.polygon([(2, 10), (20, 2), (21, 6), (3, 14)], fill=(196, 150, 64, 255), outline=(60, 40, 20, 255))
    return im
EXTRA['luneta'] = draw_telescope()

def draw_varal(w):
    im = Image.new('RGBA', (w, 34)); d = ImageDraw.Draw(im)
    d.line([1, 4, 1, 33], fill=(90, 60, 40, 255), width=2); d.line([w - 2, 4, w - 2, 33], fill=(90, 60, 40, 255), width=2)
    d.line([1, 6, w - 2, 6], fill=(220, 220, 220, 255))
    rr = random.Random(w)
    x = 6
    while x < w - 14:
        c = rr.choice([(220, 90, 80), (90, 130, 200), (240, 230, 200), (120, 170, 90), (230, 190, 80)])
        ww = rr.randrange(7, 13)
        d.rectangle([x, 7, x + ww, 7 + rr.randrange(8, 15)], fill=c + (255,), outline=(60, 50, 50, 255))
        x += ww + rr.randrange(3, 7)
    return im
EXTRA['varal_b'] = draw_varal(70)
EXTRA['varal_b2'] = draw_varal(52)

# --- Peças redesenhadas (tools/cenario): tudo que não é casa, prédio ou
# terreno. Ficam em cenario-pecas.png; as que mexem (plantas, roupas, fogo,
# água) o jogo anima pelo nome. Nomes antigos viram os novos em Map.thing.
sys.path.insert(0, os.path.join(HERE, '..', 'cenario'))
import exporta as _cen  # noqa: E402
import rivera as _rv  # noqa: E402
_cen_img, _cen_pos = _cen.folha()
_sheets['mapas/cenario-pecas.png'] = _cen_img
for _n, (_x, _y, _w, _h, _k) in _cen_pos.items():
    P[_n] = ('mapas/cenario-pecas.png', _x, _y, _w, _h)
    EXTRA.pop(_n, None)
NOVO = dict(_rv.JA_FEITAS)
NOVO.update(_rv.RENOME)
# faixas e roupas no varal mexem no vento: objeto por onde o gato passa
LIVRE = {'bandeirinhas', 'bandeirinhas3', 'varal', 'varal_b', 'varal_b2'}


def novo(n, x=0, y=0):
    """O nome da peça redesenhada (e a virada, pelo lugar, quando tem)."""
    n = NOVO.get(n, n)
    if n + '_v' in _cen_pos and x is not None and fixed_hash(f'{x},{y}') & 1:
        n += '_v'
    return n


def write_pecas():
    """Junta as peças montadas numa folha só (prateleiras)."""
    items = sorted(EXTRA.items(), key=lambda kv: -kv[1].size[1])
    SW = 2048
    x = y = rowh = 0
    pos = {}
    for n, im in items:
        w, h = im.size
        if x + w > SW:
            x, y, rowh = 0, y + rowh + 1, 0
        pos[n] = (x, y)
        x += w + 1
        rowh = max(rowh, h)
    SH = y + rowh + 1
    out = Image.new('RGBA', (SW, SH))
    for n, im in items:
        out.alpha_composite(im, pos[n])
        P[n] = ('mapas/rivera-pecas.png', pos[n][0], pos[n][1], im.size[0], im.size[1])
    out.save(os.path.join(OUT, 'rivera-pecas.png'))
    _sheets['mapas/rivera-pecas.png'] = out
    _cen_img.save(os.path.join(OUT, 'cenario-pecas.png'))

# --- O mapa ------------------------------------------------------------------
class Map:
    def __init__(self):
        self.solid = np.zeros((MH, MW), bool)
        self.agua = np.zeros((MH, MW), bool)    # o gato entra nadando
        self.objs = []          # (nome, peça, x, y_base, tipo, pe)
        self.points = []
        self.doors = []
    def thing(self, n, x, yb, pe=None, name=None, kind='chao'):
        w0 = size(n)[0]
        old = n
        n = novo(n, int(x), int(yb))
        if n in _cen_pos:
            x = int(x) + (w0 - size_raw(n)[0]) // 2
            if kind == 'tapete' and NOVO.get(old, old) in LIVRE:
                kind = 'livre'
            if pe is not None:
                pe = min(pe, size_raw(n)[1])
        self.objs.append((name or n, n, int(x), int(yb), kind, pe))
    def thing_c(self, n, cx, yb, pe=None, name=None, kind='chao'):
        self.thing(n, cx - size(n)[0] // 2, yb, pe, name, kind)
    def block(self, x0, y0, x1, y1):
        c0, r0 = max(0, int(x0) // T), max(0, int(y0) // T)
        c1, r1 = min(MW, -(-int(x1) // T)), min(MH, -(-int(y1) // T))
        self.solid[r0:r1, c0:c1] = True
    def free(self, x0, y0, x1, y1):
        c0, r0 = max(0, int(x0) // T), max(0, int(y0) // T)
        c1, r1 = min(MW, -(-int(x1) // T)), min(MH, -(-int(y1) // T))
        self.solid[r0:r1, c0:c1] = False

    def write(self, ground):
        a = np.array(ground)
        uniq, index = [], {}
        grid = np.zeros((MH, MW), int)
        for r in range(MH):
            for c in range(MW):
                b = a[r * T:(r + 1) * T, c * T:(c + 1) * T]
                k = b.tobytes()
                if k not in index:
                    index[k] = len(uniq)
                    uniq.append(b)
                grid[r, c] = index[k]
        cols = 64
        wat = len(uniq) + 1 if self.agua.any() else None
        n = len(uniq) + (2 if wat is not None else 1)
        rows = -(-n // cols)
        ts = np.zeros((rows * T, cols * T, 4), np.uint8)
        for i, b in enumerate(uniq):
            ts[(i // cols) * T:(i // cols + 1) * T, (i % cols) * T:(i % cols + 1) * T] = b
        blk = len(uniq)
        ts[(blk // cols) * T:(blk // cols + 1) * T, (blk % cols) * T:(blk % cols + 1) * T] = (255, 0, 0, 90)
        if wat is not None:
            ts[(wat // cols) * T:(wat // cols + 1) * T, (wat % cols) * T:(wat % cols + 1) * T] = (0, 90, 255, 90)
        Image.fromarray(ts).save(os.path.join(OUT, 'rivera-chao.png'), optimize=True)
        tsx = ['<?xml version="1.0" encoding="UTF-8"?>',
               f'<tileset version="1.10" tiledversion="1.11.0" name="rivera-chao" tilewidth="{T}" tileheight="{T}" tilecount="{rows * cols}" columns="{cols}">',
               f' <image source="rivera-chao.png" width="{cols * T}" height="{rows * T}"/>',
               f' <tile id="{blk}">\n  <properties>\n   <property name="solido" type="bool" value="true"/>\n  </properties>\n </tile>',
               '</tileset>']
        if wat is not None:
            tsx.insert(-1, f' <tile id="{wat}">\n  <properties>\n   <property name="agua" type="bool" value="true"/>\n  </properties>\n </tile>')
        open(os.path.join(OUT, 'rivera-chao.tsx'), 'w').write('\n'.join(tsx) + '\n')
        # objetos usados
        used = sorted({o[1] for o in self.objs})
        first = rows * cols + 1
        first = (first // 1000 + 1) * 1000 + 1
        gid = {n: first + i for i, n in enumerate(used)}
        tw = max(size_raw(n)[0] for n in used); th = max(size_raw(n)[1] for n in used)
        s = ['<?xml version="1.0" encoding="UTF-8"?>',
             f'<tileset version="1.10" tiledversion="1.11.0" name="rivera-objetos" tilewidth="{tw}" tileheight="{th}" tilecount="{len(used)}" columns="0">',
             ' <grid orientation="orthogonal" width="1" height="1"/>']
        for i, nm in enumerate(used):
            src, x, y, w, h = P[nm]
            im = sheet(src)
            rel = src[len('mapas/'):] if src.startswith('mapas/') else '../' + src
            s.append(f' <tile id="{i}" x="{x}" y="{y}" width="{w}" height="{h}">\n  <properties>\n   <property name="nome" value="{nm}"/>\n  </properties>\n  <image source="{rel}" width="{im.size[0]}" height="{im.size[1]}"/>\n </tile>')
        s.append('</tileset>')
        open(os.path.join(OUT, 'rivera-objetos.tsx'), 'w').write('\n'.join(s) + '\n')

        def csv(g):
            return ',\n'.join(','.join(str(v) for v in row) for row in g)
        oid = [1]
        def nid():
            oid[0] += 1
            return oid[0] - 1
        s = ['<?xml version="1.0" encoding="UTF-8"?>',
             f'<map version="1.10" tiledversion="1.11.0" orientation="orthogonal" renderorder="right-down" width="{MW}" height="{MH}" tilewidth="{T}" tileheight="{T}" infinite="0" nextlayerid="8" nextobjectid="NEXTOBJ">',
             ' <properties>', '  <property name="camera" type="int" value="288"/>', ' </properties>',
             ' <tileset firstgid="1" source="rivera-chao.tsx"/>',
             f' <tileset firstgid="{first}" source="rivera-objetos.tsx"/>']
        s.append(f' <layer id="1" name="chao" width="{MW}" height="{MH}">\n  <data encoding="csv">\n{csv(grid + 1)}\n</data>\n </layer>')
        col = np.where(self.solid, blk + 1, 0)
        if wat is not None:
            col = np.where(self.agua & ~self.solid, wat + 1, col)
        s.append(f' <layer id="2" name="bloqueio" width="{MW}" height="{MH}" opacity="0.6">\n  <data encoding="csv">\n{csv(col)}\n</data>\n </layer>')
        for lid, (gname, kinds) in enumerate([('no_chao', ('tapete', 'parede')), ('coisas', ('chao', 'livre'))], start=3):
            out = [f' <objectgroup id="{lid}" name="{gname}">']
            for nm, n, x, yb, kind, pe in sorted(self.objs, key=lambda o: o[3]):
                if kind not in kinds:
                    continue
                w, h = size_raw(n)
                if pe is not None:
                    out.append(f'  <object id="{nid()}" name="{nm}" type="{kind}" gid="{gid[n]}" x="{x}" y="{yb}" width="{w}" height="{h}">\n   <properties>\n    <property name="pe" type="int" value="{pe}"/>\n   </properties>\n  </object>')
                else:
                    out.append(f'  <object id="{nid()}" name="{nm}" type="{kind}" gid="{gid[n]}" x="{x}" y="{yb}" width="{w}" height="{h}"/>')
            out.append(' </objectgroup>')
            s.append('\n'.join(out))
        out = [' <objectgroup id="5" name="gato">']
        for dest, arr, x, y, w, h in self.doors:
            out.append(f'  <object id="{nid()}" name="{dest}" type="porta" x="{x}" y="{y}" width="{w}" height="{h}">\n   <properties>\n    <property name="chegada" value="{arr}"/>\n   </properties>\n  </object>')
        for n, x, y in self.points:
            if n.startswith(('npc_', 'gato_', 'bicho_', 'caverna_', 'segredo_')):
                continue
            out.append(f'  <object id="{nid()}" name="{n}" type="ponto" x="{x}" y="{y}">\n   <point/>\n  </object>')
        out.append(' </objectgroup>')
        s.append('\n'.join(out))
        # Lugares para povoar depois (o jogo ainda ignora: são só pontos).
        out = [' <objectgroup id="6" name="povoar">']
        for n, x, y in self.points:
            if n.startswith(('npc_', 'gato_', 'bicho_', 'caverna_', 'segredo_')):
                out.append(f'  <object id="{nid()}" name="{n}" type="ponto" x="{x}" y="{y}">\n   <point/>\n  </object>')
        out.append(' </objectgroup>')
        s.append('\n'.join(out))
        # Árvores altas desenhadas no chão: o gato sobe nelas.
        out = [' <objectgroup id="7" name="alto" opacity="0.35">']
        for x, y, w, h in getattr(self, 'highs', []):
            out.append(f'  <object id="{nid()}" name="arvore" type="alto" x="{x}" y="{y}" width="{w}" height="{h}"/>')
        out.append(' </objectgroup>')
        s.append('\n'.join(out))
        s.append('</map>')
        text = '\n'.join(s) + '\n'
        open(os.path.join(OUT, 'rivera.tmx'), 'w').write(text.replace('NEXTOBJ', str(oid[0])))
        print(f'rivera: {MW}x{MH} blocos, {len(uniq)} diferentes, {len(self.objs)} objetos, {len(self.points)} pontos')

# --- Ferramentas de desenho rápidas (só olham a caixa de cada coisa) ----------
def blob(cx, cy, rx, ry, rough=0.2, seed=0):
    m = np.zeros((H, W), bool)
    R = 1 + rough * 1.1
    x0, x1 = max(0, int(cx - rx * R)), min(W, int(cx + rx * R) + 1)
    y0, y1 = max(0, int(cy - ry * R)), min(H, int(cy + ry * R) + 1)
    yy, xx = np.mgrid[y0:y1, x0:x1]
    r = random.Random(seed)
    ang = np.arctan2(yy - cy, xx - cx)
    k = 1 + rough * (np.sin(ang * 2 + r.uniform(0, 6)) * 0.5 + np.sin(ang * 3 + r.uniform(0, 6)) * 0.35
                     + np.sin(ang * 5 + r.uniform(0, 6)) * 0.25 + np.sin(ang * 9 + r.uniform(0, 6)) * 0.1)
    m[y0:y1, x0:x1] = ((xx - cx) / (rx * k)) ** 2 + ((yy - cy) / (ry * k)) ** 2 <= 1
    return m

def route(pts, width, wobble=4.0, seed=0, steps=12):
    """Rua curvinha (Catmull-Rom) de largura variável."""
    c = curve(pts, steps)
    im = Image.new('L', (W, H), 0)
    d = ImageDraw.Draw(im)
    rr = random.Random(seed)
    for (ax, ay), (bx, by) in zip(c, c[1:]):
        n = int(math.hypot(bx - ax, by - ay) / 4) + 1
        for i in range(n + 1):
            t = i / n
            x, y = ax + (bx - ax) * t, ay + (by - ay) * t
            r = width / 2 + wobble * math.sin(x * 0.03 + y * 0.045) + rr.uniform(-0.8, 0.8)
            d.ellipse([x - r, y - r, x + r, y + r], fill=255)
    return np.array(im) > 0

def curve(pts, steps=12):
    out = []
    Pp = [pts[0]] + list(pts) + [pts[-1]]
    for i in range(1, len(Pp) - 2):
        p0, p1, p2, p3 = Pp[i - 1], Pp[i], Pp[i + 1], Pp[i + 2]
        for s in range(steps):
            t = s / steps
            t2, t3 = t * t, t * t * t
            out.append(tuple(0.5 * ((2 * p1[k]) + (-p0[k] + p2[k]) * t + (2 * p0[k] - 5 * p1[k] + 4 * p2[k] - p3[k]) * t2
                                    + (-p0[k] + 3 * p1[k] - 3 * p2[k] + p3[k]) * t3) for k in (0, 1)))
    out.append(pts[-1])
    return out

def cobbles(t, mask, pal, cell_px=7, seed=0, mortar=(70, 64, 62)):
    """Calçamento de pedras irregulares (Voronoi) pintado onde mask."""
    ys, xs = np.nonzero(mask)
    if len(xs) == 0:
        return
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    sub = mask[y0:y1, x0:x1]
    h, w = sub.shape
    rng = np.random.default_rng(seed)
    nseed = max(1, int(h * w / (cell_px * cell_px)))
    seeds = np.zeros((h, w), bool)
    sy = rng.integers(0, h, nseed); sx = rng.integers(0, w, nseed)
    seeds[sy, sx] = True
    lab, n = ndimage.label(seeds)
    _, (iy, ix) = ndimage.distance_transform_edt(~seeds, return_indices=True)
    cid = lab[iy, ix]
    pal = np.array(pal, np.uint8)
    choice = rng.integers(0, len(pal), n + 1)
    col = pal[choice[cid]]
    edge = np.zeros((h, w), bool)
    edge[:, :-1] |= cid[:, :-1] != cid[:, 1:]
    edge[:-1, :] |= cid[:-1, :] != cid[1:, :]
    col[edge] = mortar
    # luz em cima de cada pedra
    top = np.zeros((h, w), bool)
    top[1:, :] = edge[:-1, :] & ~edge[1:, :]
    col[top] = np.clip(col[top].astype(int) + 22, 0, 255).astype(np.uint8)
    reg = t.img[y0:y1, x0:x1, :3]
    reg[sub] = col[sub]
    # borda: meio-fio escuro
    er = sub & ~ndimage.binary_erosion(sub, iterations=2)
    reg[er] = np.clip(reg[er].astype(int) * 0.7, 0, 255).astype(np.uint8)

def texture(t, mask, tex, tint=None):
    """Repete um bloco de 32 da folha onde mask."""
    a = np.array(tex.convert('RGBA'))[:, :, :3]
    if tint:
        a = np.clip(a * np.array(tint), 0, 255).astype(np.uint8)
    th, tw = a.shape[:2]
    big = np.tile(a, (H // th + 1, W // tw + 1, 1))[:H, :W]
    t.img[mask, :3] = big[mask]
    er = mask & ~ndimage.binary_erosion(mask, iterations=2)
    t.img[er, :3] = (t.img[er, :3].astype(int) * 0.72).astype(np.uint8)

# --- Plano da cidade (em pixels) -------------------------------------------------
def S(x, y):
    """Coordenadas do esboço (320 x 240) para pixels do mapa."""
    return (x * 15, y * 14)

CITY = (2400, 1680, 2240, 1500)
DIST = {   # nome: (centro, raios, nível)
    'baixada': (S(62, 160), (56 * 15, 62 * 14), 0),
    'arrabalde': (S(175, 199), (64 * 15, 24 * 14), 1),
    'cais': (S(268, 187), (44 * 15, 22 * 14), 1),
    'flores': (S(262, 128), (44 * 15, 34 * 14), 2),
    'centro': (S(162, 128), (72 * 15, 46 * 14), 2),
    'oficinas': (S(66, 52), (50 * 15, 40 * 14), 3),
    'lirios': (S(258, 56), (50 * 15, 36 * 14), 3),
    'encosta': (S(162, 64), (52 * 15, 32 * 14), 3),
    'colina': (S(162, 34), (36 * 15, 22 * 14), 4),
}
PRACA = (2430, 1790, 470, 300)
GATE_X = 2400

STREETS = [  # (pontos, largura, estilo)
    ([(GATE_X, H + 20), (GATE_X, 3120), (2390, 2960), (2410, 2800), (2440, 2620), (2430, 2380), (2430, 2100)], 64, 'pedra'),
    ([(2430, 1500), (2420, 1330), (2450, 1160), (2430, 960), (2440, 800), (2430, 640)], 60, 'claro'),
    ([(2000, 1860), (1700, 1930), (1420, 2000), (1150, 2080), (900, 2180), (720, 2420), (560, 2700), (380, 2980)], 48, 'pedra'),
    ([(2860, 1820), (3200, 1760), (3550, 1760), (3900, 1820), (4250, 1900), (4520, 1960)], 48, 'pedra'),
    ([(2800, 1560), (3080, 1330), (3380, 1120), (3700, 920), (4000, 780), (4350, 680)], 50, 'claro'),
    ([(2060, 1560), (1760, 1300), (1460, 1040), (1160, 860), (860, 680), (560, 520)], 48, 'pedra'),
    ([(1350, 2780), (1800, 2830), (2410, 2800), (2900, 2730), (3400, 2690), (3900, 2620), (4300, 2600), (4600, 2640)], 44, 'pedra'),
    ([(3900, 1820), (3980, 2100), (3960, 2380), (3900, 2620)], 40, 'pedra'),
    ([(2440, 800), (2100, 860), (1780, 980), (1460, 1040)], 40, 'claro'),
    ([(2440, 800), (2780, 860), (3100, 960), (3380, 1120)], 40, 'claro'),
    ([(3380, 1120), (3600, 1300), (3700, 1520), (3550, 1760)], 36, 'pedra'),
    ([(3700, 920), (3780, 660), (3700, 440), (3450, 330)], 36, 'claro'),
    ([(4000, 780), (4250, 1000), (4380, 1240), (4300, 1500), (4250, 1900)], 36, 'claro'),
    ([(1160, 860), (1100, 600), (900, 420), (620, 360)], 34, 'pedra'),
    ([(860, 680), (700, 900), (520, 1060)], 30, 'pedra'),
    ([(1420, 2000), (1460, 2300), (1500, 2560), (1350, 2780)], 32, 'terra'),
    ([(900, 2180), (620, 1980), (420, 1760), (360, 1500)], 30, 'terra'),
    ([(720, 2420), (1000, 2560), (1200, 2700), (1350, 2780)], 28, 'terra'),
    ([(560, 2700), (820, 2860), (1100, 2980)], 26, 'terra'),
    ([(1150, 2080), (1180, 2380), (1000, 2560)], 26, 'terra'),
    ([(2060, 1560), (1860, 1700), (2000, 1860)], 40, 'pedra'),
    ([(2800, 1560), (3000, 1700), (2860, 1820)], 40, 'pedra'),
    ([(2430, 2100), (2140, 2200), (1880, 2380), (1700, 2600), (1800, 2830)], 34, 'pedra'),
    ([(2430, 2100), (2760, 2220), (3050, 2380), (3250, 2560), (3400, 2690)], 34, 'pedra'),
    ([(3550, 1760), (3500, 2050), (3250, 2300), (3050, 2380)], 30, 'pedra'),
    ([(2150, 700), (2430, 660), (2710, 700)], 44, 'claro'),
]

RIVER = [(S(28, -5)[0], -20), S(36, 20), S(58, 58), S(50, 96), S(44, 132), S(66, 180), S(108, 198),
         S(150, 213), S(230, 210), S(272, 214), (W + 30, S(0, 216)[1])]

# cores
PAL = {0: ((104, 132, 92), (90, 118, 82), (118, 146, 100)),
       1: ((115, 151, 104), (101, 138, 94), (132, 166, 112)),
       2: ((120, 156, 104), (106, 142, 96), (138, 170, 114)),
       3: ((128, 162, 106), (112, 148, 98), (150, 180, 118)),
       4: ((136, 170, 112), (120, 154, 102), (156, 186, 124))}
PAL_FOREST = {0: ((72, 108, 82), (62, 96, 74), (84, 122, 88)),
              1: ((92, 128, 88), (80, 114, 80), (108, 144, 96)),
              2: ((112, 146, 96), (98, 132, 88), (130, 162, 106)),
              3: ((120, 154, 100), (104, 140, 92), (136, 168, 110)),
              4: ((128, 162, 106), (112, 148, 98), (150, 180, 118))}
COB = {'pedra': [(150, 144, 136), (138, 130, 124), (162, 154, 142), (128, 122, 118), (170, 160, 146)],
       'claro': [(196, 188, 172), (184, 176, 160), (206, 198, 182), (176, 168, 156), (214, 204, 186)],
       'escuro': [(120, 112, 106), (108, 102, 98), (132, 122, 112), (98, 92, 90)]}
DIRT = ((150, 120, 88), (128, 100, 74), (170, 140, 104))
MUD = ((112, 94, 72), (98, 82, 64), (126, 106, 82))

def main():
    rng = random.Random(SEED)
    t = Terrain(W, H, SEED)
    m = Map()
    t.stone[:] = False
    city = blob(*CITY, rough=0.07, seed=3)
    city |= blob(GATE_X, 3170, 330, 150, 0.2, seed=4)       # largo do portão, entre o rio e a muralha
    # --- alturas
    t.height[:] = 1
    dmask = {}
    for k, ((cx, cy), (rx, ry), lvl) in sorted(DIST.items(), key=lambda kv: kv[1][2]):
        b = blob(cx, cy, rx, ry, 0.22, seed=fixed_hash(k) & 0xfff) & city
        dmask[k] = b
        t.height[b] = lvl
    # a colina sobe até a borda de cima; as oficinas e os lírios também
    t.height[~city] = 1
    for lvl in (0, 2, 3, 4):
        lab, k = ndimage.label(t.height == lvl)
        if k:
            sizes = ndimage.sum(np.ones_like(lab), lab, range(1, k + 1))
            for i, sz in enumerate(sizes, 1):
                if sz < 40000:
                    t.height[lab == i] = 1
    # distrito de cada pixel (o mais perto do centro, ponderado)
    dist_id = np.full((H, W), -1, np.int8)
    names = list(DIST)
    best = np.full((H, W), 9.0)
    yy, xx = np.mgrid[0:H:8, 0:W:8]
    small = np.full(yy.shape, -1, np.int8); sb = np.full(yy.shape, 9.0)
    for i, k in enumerate(names):
        (cx, cy), (rx, ry), lvl = DIST[k]
        d = ((xx - cx) / rx) ** 2 + ((yy - cy) / ry) ** 2
        same = (t.height[::8, ::8] == lvl)
        d = np.where(same, d, d + 3)
        upd = d < sb
        sb[upd] = d[upd]; small[upd] = i
    dist_id = np.repeat(np.repeat(small, 8, 0), 8, 1)[:H, :W].copy()
    # onde o bairro de fato ficou (a mancha dele, no nível dele) manda
    for k, ((cx, cy), (rx, ry), lvl) in sorted(DIST.items(), key=lambda kv: kv[1][2]):
        dist_id[dmask[k] & (t.height == lvl)] = names.index(k)
    def D(k):
        return dist_id == names.index(k)

    # --- ruas
    street = np.zeros((H, W), bool)
    style = {}
    for i, (pts, wdt, sty) in enumerate(STREETS):
        msk = route(pts, wdt, wobble=4 if sty != 'terra' else 6, seed=i)
        style.setdefault(sty, np.zeros((H, W), bool))
        style[sty] |= msk
        street |= msk
    # vielas: ruas tortas de leste a oeste dentro de cada bairro, a cada
    # ~300 px, para as casas terem frente (a porta fica virada para baixo)
    LANE = {'baixada': ('terra', 24, 420)}
    near_praca = blob(PRACA[0], PRACA[1], PRACA[2] + 330, PRACA[3] + 300, 0.1, seed=12)
    for k, (sty, wdt, gap) in LANE.items():
        (cx, cy), (rx, ry), lvl = DIST[k]
        reg = ndimage.binary_erosion(D(k) & (t.height == lvl) & city, iterations=36) & ~near_praca
        if not reg.any():
            continue
        ys = np.nonzero(reg.any(1))[0]
        y = ys.min() + gap - 40
        j = 0
        while y < ys.max() - 40:
            xs = np.nonzero(reg[y])[0]
            if len(xs) > 200:
                x0, x1 = xs.min() - 40, xs.max() + 40
                n = max(3, int((x1 - x0) / 220))
                pts = [(x0 + (x1 - x0) * i / n, y + rng.randrange(-16, 17)) for i in range(n + 1)]
                msk = route(pts, wdt, wobble=5, seed=fixed_hash(k) % 97 + j) & reg
                lab, nl = ndimage.label(msk)
                if nl:
                    sizes = ndimage.sum(np.ones_like(lab), lab, range(1, nl + 1))
                    for i2, sz in enumerate(sizes, 1):
                        if sz < 6000:
                            msk[lab == i2] = False
                style.setdefault(sty, np.zeros((H, W), bool))
                style[sty] |= msk
                street |= msk
            y += gap + rng.randrange(-20, 21)
            j += 1
    street &= city | route([(GATE_X, H + 20), (GATE_X, 3000)], 64)
    for k in style:
        style[k] &= street
    praca = blob(*PRACA, 0.12, seed=11)
    plaza_ring = ndimage.binary_dilation(praca, iterations=10) & ~praca
    walk = street | praca
    t.walk = walk
    # nível único debaixo da praça
    t.height[ndimage.binary_dilation(praca, iterations=40)] = 2
    # --- rio
    river_c = curve(RIVER, 10)
    valley = route(RIVER, 150, 10, seed=5)
    # o rio corre na baixada: fora a cascata, tudo nível 0 em volta dele
    cascade_y = S(0, 70)[1]
    low = valley.copy(); low[:cascade_y, :] = False
    t.height[low & city] = 0
    t.height[low & ~city] = 0
    # --- grama por nível
    t.grass(PAL)
    forest = ~city
    fg = Terrain(W, H, SEED + 1); fg.height = t.height
    fg.grass(PAL_FOREST)
    t.img[forest] = fg.img[forest]
    # chão de cada distrito
    nz = noise(W, H, 60, SEED + 5, 2)
    bx = D('baixada') & city
    mudm = bx & (nz > 0.45)
    t.img[mudm, :3] = np.where((nz[mudm] > 0.7)[:, None], np.array(MUD[1], np.uint8), np.array(MUD[0], np.uint8))
    dith = (np.indices((H, W)).sum(0) % 2) == 0
    ofi = D('oficinas') & city & (nz > 0.55)
    t.img[ofi & dith, :3] = DIRT[1]
    # ruas
    for sty, msk in style.items():
        if sty == 'terra':
            t.paint_path(msk, *DIRT)
        else:
            cobbles(t, msk, COB[sty], 7 if sty != 'claro' else 8, seed=len(sty))
    t.path = walk.copy()
    # praça: losangos da Sun City e meio-fio
    texture(t, praca, tile(12, 16))
    t.img[plaza_ring & ~street, :3] = (120, 112, 106)
    # --- água
    t.stream(RIVER, 46)
    water = t.water.copy()
    # cais: tábuas na margem
    # pontes onde as ruas cruzam o rio
    lab, k = ndimage.label(walk & water)
    for i in range(1, k + 1):
        ys, xs = np.nonzero(lab == i)
        if len(xs) < 50:
            continue
        x0, x1, y0, y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
        if (y1 - y0) >= (x1 - x0) * 0.8:
            cx = (x0 + x1) // 2
            t.bridge_at(cx - 24, y0 - 8, cx + 24, y1 + 8)
        else:
            cy = (y0 + y1) // 2
            bridge_h(t, x0 - 8, cy - 22, x1 + 8, cy + 22)
    # --- muros de arrimo (pedra na cidade, terra na mata)
    t.stone = city.copy()
    t.stairs = walk.copy()
    t.cliffs((150, 108, 80), (150, 182, 120))
    # cascata: água descendo pelo muro
    fall = t.water & t.face
    cascata(t, fall)
    # --- mata em volta da cidade
    keep = ndimage.binary_dilation(city | walk | t.water, iterations=4)
    plant_woods(t, ~keep & ~t.face, keep, seed=9)
    # beirada da cidade: arbustos e cercas vivas (objetos) ficam depois
    m.block(0, 0, W, 10); m.block(0, H - 10, W, H); m.block(0, 0, 10, H); m.block(W - 10, 0, W, H)
    m.free(GATE_X - 40, H - 12, GATE_X + 40, H)

    # --- lotes para prédios
    lot = city & ~ndimage.binary_dilation(walk, iterations=4) & ~ndimage.binary_dilation(t.water, iterations=10) \
        & ~ndimage.binary_dilation(t.face, iterations=3) & ~ndimage.binary_dilation(praca, iterations=16)
    taken = np.zeros((H, W), bool)
    placed = []   # (x0, y0, x1, y1, distrito)

    def fits(x0, y0, x1, y1, lvl=None):
        if x0 < 16 or y0 < 16 or x1 > W - 16 or y1 > H - 16:
            return False
        sub = lot[y0:y1, x0:x1]
        if not sub.all() or taken[max(0, y0 - 6):y1 + 6, max(0, x0 - 6):x1 + 6].any():
            return False
        if lvl is not None and not (t.height[y0:y1, x0:x1] == lvl).all():
            return False
        return True

    def door_path(dx, dy, sty='pedra', maxd=140):
        """Caminho da porta (dx, dy) até a rua mais perto, sem cruzar muro."""
        for L in range(4, maxd, 4):
            for ang in (90, 70, 110, 50, 130, 30, 150, 0, 180):
                a = math.radians(ang)
                x, y = int(dx + math.cos(a) * L), int(dy + math.sin(a) * L)
                if 0 <= x < W and 0 <= y < H and walk[y, x]:
                    # linha reta da porta até lá
                    n = int(math.hypot(x - dx, y - dy)) + 1
                    pts = [(int(dx + (x - dx) * k / n), int(dy + (y - dy) * k / n)) for k in range(n + 1)]
                    lvl = t.height[min(H - 1, dy + 2), dx]
                    if any(t.height[py, px] != lvl or t.water[py, px] or t.face[py, px] for px, py in pts):
                        continue
                    msk = np.zeros((H, W), bool)
                    for px, py in pts:
                        msk[max(0, py - 7):py + 8, max(0, px - 9):px + 10] = True
                    return msk
        return None

    def path_ok(pts, lvl):
        return all(0 <= px < W and 0 <= py < H and t.height[py, px] == lvl and not t.water[py, px]
                   and not t.face[py, px] for px, py in pts)

    def door_around(x0, x1, y0, y1, dx):
        """Rua atrás da casa: o caminho sai da porta, contorna a casa por um
        lado e sobe até a rua."""
        lvl = t.height[min(H - 1, y1 + 4), dx]
        for side in ((x0 - 14, x1 + 14) if dx - x0 < x1 - dx else (x1 + 14, x0 - 14)):
            if not (0 <= side < W):
                continue
            leg1 = [(x, y1 + 12) for x in range(min(dx, side), max(dx, side) + 1, 3)]
            ytop = None
            for y in range(y1 + 12, max(0, y0 - 120), -3):
                if walk[y, side]:
                    ytop = y
                    break
            if ytop is None:
                continue
            leg2 = [(side, y) for y in range(ytop, y1 + 13, 3)]
            if not path_ok(leg1 + leg2, lvl):
                continue
            msk = np.zeros((H, W), bool)
            msk[y1 + 5:y1 + 20, min(dx, side) - 8:max(dx, side) + 9] = True
            msk[ytop:y1 + 20, side - 8:side + 9] = True
            msk[y1:y1 + 14, dx - 9:dx + 10] = True
            return msk
        return None

    def door_bfs(dx, dy, R=320, G=8):
        """Caminho torto da porta até a rua mais perto (busca em largura numa
        grade de 8 px), sem atravessar casas, água nem muros."""
        from collections import deque
        lvl = t.height[min(H - 1, dy + 4), dx]
        x0, y0 = max(0, dx - R), max(0, dy - R)
        x1, y1 = min(W, dx + R), min(H, dy + R)
        sub = lambda a: a[y0:y1:G, x0:x1:G]
        free = (sub(lot) | sub(walk)) & (sub(t.height) == lvl) & ~sub(taken) & ~sub(t.water) & ~sub(t.face)
        goal = sub(walk) & (sub(t.height) == lvl)
        gh, gw = free.shape
        sx, sy = (dx - x0) // G, (dy + 6 - y0) // G
        if not (0 <= sx < gw and 0 <= sy < gh):
            return None
        prev = {(sy, sx): None}
        q = deque([(sy, sx)])
        end = None
        while q:
            c = q.popleft()
            if goal[c]:
                end = c
                break
            for oy, ox in ((1, 0), (0, 1), (0, -1), (-1, 0)):
                n = (c[0] + oy, c[1] + ox)
                if 0 <= n[0] < gh and 0 <= n[1] < gw and n not in prev and free[n]:
                    prev[n] = c
                    q.append(n)
        if end is None:
            return None
        msk = np.zeros((H, W), bool)
        c = end
        while c is not None:
            py, px = y0 + c[0] * G, x0 + c[1] * G
            msk[max(0, py - 7):py + 9, max(0, px - 7):px + 9] = True
            c = prev[c]
        msk[dy:dy + 12, dx - 8:dx + 9] = True
        return msk

    def place_building(nm, dcx, x, yb, pe_top=26, path_sty='pedra', dist=None, force=False):
        w, h = size(nm)
        x0, y0, x1, y1 = int(x), int(yb - h), int(x + w), int(yb)
        if not force and not fits(x0, y0, x1, y1 + 10, t.height[min(H - 1, y1), min(W - 1, x0 + w // 2)]):
            return False
        msk = door_path(x0 + dcx, y1 + 2)
        if msk is None:
            msk = door_around(x0, x1, y0, y1, x0 + dcx)
        if msk is None:
            taken[y0:y1, x0:x1] = True       # a casa não pode ser atravessada pelo caminho
            msk = door_bfs(x0 + dcx, y1 + 2)
            taken[y0:y1, x0:x1] = False
        if msk is None:
            # sem caminho até a rua: só uma trilha curta na frente da porta
            dx, dy = x0 + dcx, y1
            msk = np.zeros((H, W), bool)
            yl = dy
            while yl < min(H - 1, dy + 40) and lot[yl, dx] and t.height[yl, dx] == t.height[dy + 2, dx]:
                yl += 1
            msk[dy:yl, dx - 8:dx + 9] = True
        if msk is not None:
            msk &= ~walk & ~taken
            if path_sty == 'terra':
                t.paint_path(msk & lot, *DIRT)
            else:
                cobbles(t, msk & lot, COB[path_sty], 6, seed=x0)
            walk_extra.append(msk)
        taken[y0:y1 + 4, x0:x1] = True
        m.thing(nm, x0, y1, pe=max(8, h - pe_top))
        placed.append((x0, y0, x1, y1, dist, nm, x0 + dcx))
        return True

    walk_extra = []

    def place_near(nm, dcx, near, dist=None, radius=500, path_sty='pedra', pe_top=26):
        w, h = size(nm)
        ys, xs = np.nonzero(lot[::12, ::12] & ~taken[::12, ::12])
        ys = ys * 12; xs = xs * 12
        d2 = (xs - near[0]) ** 2 + (ys - near[1]) ** 2
        order = np.argsort(d2)
        for i in order:
            if d2[i] > radius * radius:
                break
            x, y = int(xs[i]), int(ys[i])   # base da fachada
            if place_building(nm, dcx, x - w // 2, y, pe_top=pe_top, path_sty=path_sty, dist=dist):
                return True
        return False

    # --- A Prefeitura no topo, com escadaria e jardim
    nm, dcx = prefeitura(rng)
    pw, ph = size(nm)
    px0, pyb = 2430 - pw // 2, 590
    yy0 = pyb - ph
    place_building(nm, dcx, px0, pyb, pe_top=40, force=True)
    m.points.append(('prefeitura', px0 + dcx, pyb + 18))
    m.points.append(('npc_prefeito', px0 + dcx + 40, pyb + 30))
    m.points.append(('npc_secretaria', px0 + dcx - 60, pyb + 40))
    m.points.append(('npc_guarda_prefeitura', px0 + dcx - 40, pyb + 16))
    m.points.append(('npc_guarda_prefeitura2', px0 + dcx + 40, pyb + 16))
    m.points.append(('gato_do_prefeito', px0 + dcx + 120, pyb + 24))

    # --- Templo e biblioteca na encosta
    for fn, near, dname in ((templo, (1950, 1000), 'templo'), (biblioteca, (2900, 1000), 'biblioteca')):
        nm, dcx = fn(rng)
        ok = place_near(nm, dcx, near, 'encosta', 700, 'claro')
        print(dname, 'ok' if ok else 'NÃO COUBE')
        if ok:
            x0, y0, x1, y1, _, _, dx = placed[-1]
            m.points.append(('npc_' + ('sacerdotisa' if dname == 'templo' else 'bibliotecario'), dx + 20, y1 + 24))

    # --- Comércios em volta da praça
    lojas = [('padaria', 'verde', 'padaria'), ('mercearia', 'azul', None), ('taverna', 'verde', None),
             ('peixaria', 'azul', None), ('alfaiate', 'verde', None), ('boticario', 'azul', None),
             ('loja_moveis', 'verde', None), ('correio', 'azul', None), ('banco', 'azul', None),
             ('cartomante', 'verde', None)]
    cxp, cyp, rxp, ryp = PRACA
    slots = []
    for a in np.linspace(math.pi * 1.05, math.pi * 1.95, 7):        # norte
        slots.append((cxp + math.cos(a) * (rxp + 120), cyp + math.sin(a) * (ryp + 40)))
    for a in (math.pi * 0.95, math.pi * 0.8, math.pi * 0.05, math.pi * 0.2):   # lados
        slots.append((cxp + math.cos(a) * (rxp + 160), cyp + math.sin(a) * (ryp + 30)))
    shop_pts = []
    li = 0
    for sx, sy in slots:
        if li >= len(lojas):
            break
        nome, cor, sign = lojas[li]
        wdt = rng.choice([5, 6, 6, 7])
        kind = rng.choice(['pedra', 'creme', 'tijolo', 'pedra'])
        if nome == 'taverna':
            nm, dcx = building('loja_' + nome, 8, 5, 4, 'galpao', cor, rng, tint='marrom', shop=True)
        else:
            nm, dcx = building('loja_' + nome, wdt, 4, 3, kind, cor, rng, tint=rng.choice(['laranja', 'vermelho', 'laranja', 'azul']),
                               shop=True, sign=sign)
        done = place_near(nm, dcx, (sx, sy), 'centro', 420)
        if done:
            x0, y0, x1, y1, _, _, dx = placed[-1]
            shop_pts.append((nome, dx, y1))
            m.points.append(('npc_' + nome, dx + 14, y1 + 26))
            li += 1
            # coisas na calçada
            m.thing_c('cardapio', dx - 40, y1 + 22, pe=8)
            m.thing_c(rng.choice(['barril', 'caixotes', 'sacos', 'jardineira']), x1 - 20, y1 + 20, pe=10)
    print('lojas na praça:', li)

    # --- Casa do Prismo (Rua das Flores)
    nm, dcx = building('casa_prismo', 5, 4, 3, 'creme', 'verde', rng, tint='azul')
    casa_ok = place_near(nm, dcx, (3300, 1500), 'flores', 900)
    print('casa do Prismo', casa_ok)
    x0, y0, x1, y1, _, _, dx = placed[-1]
    m.points.append(('casa', dx, y1 + 6))
    m.thing_c('capacho', dx, y1 + 6, kind='tapete') if 'capacho' in P else None

    # --- Prédios comuns, por distrito
    STYLE = {
        'lirios': dict(w=(6, 8), roof=(4, 4), wall=(3, 4), kinds=['creme', 'creme', 'pedra'], tints=['azul', 'vermelho', 'laranja'],
                       cores=['azul'], path='claro', n=16, patched=False),
        'colina': dict(w=(5, 7), roof=(4, 4), wall=(3, 3), kinds=['creme'], tints=['vermelho'], cores=['azul'], path='claro', n=3, patched=False),
        'encosta': dict(w=(4, 6), roof=(3, 4), wall=(3, 3), kinds=['creme', 'pedra'], tints=['azul', 'laranja'], cores=['azul', 'verde'],
                        path='claro', n=12, patched=False),
        'centro': dict(w=(4, 6), roof=(3, 4), wall=(3, 3), kinds=['pedra', 'creme', 'tijolo', 'azul'], tints=['laranja', 'vermelho'],
                       cores=['verde', 'azul'], path='pedra', n=40, patched=False),
        'flores': dict(w=(3, 5), roof=(3, 4), wall=(3, 3), kinds=['creme', 'tijolo', 'verde'], tints=['laranja', 'vermelho', 'musgo'],
                       cores=['verde'], path='pedra', n=30, patched=False),
        'oficinas': dict(w=(4, 6), roof=(3, 4), wall=(3, 3), kinds=['galpao', 'tijolo', 'pedra'], tints=['marrom', 'laranja'],
                         cores=['verde'], path='pedra', n=18, patched=False),
        'arrabalde': dict(w=(3, 5), roof=(3, 4), wall=(3, 3), kinds=['pedra', 'creme', 'galpao'], tints=['laranja', 'marrom'],
                          cores=['verde', 'azul'], path='pedra', n=22, patched=False),
        'cais': dict(w=(3, 5), roof=(3, 3), wall=(3, 3), kinds=['galpao', 'azul', 'pedra'], tints=['marrom', 'azul'],
                     cores=['azul'], path='pedra', n=14, patched=False),
        'baixada': dict(w=(3, 4), roof=(3, 3), wall=(3, 3), kinds=['galpao', 'tijolo', 'pedra'], tints=['escuro', 'marrom', 'musgo'],
                        cores=['verde', 'azul'], path='terra', n=40, patched=True),
    }
    # Encaixe: todo lugar do lote onde o prédio cabe inteiro (tabela de
    # somas), preferindo os que ficam com a porta perto de uma rua.
    lot_sum = np.pad(lot.astype(np.int32), ((1, 0), (1, 0))).cumsum(0).cumsum(1)
    lvl_sum = {l: np.pad((t.height == l).astype(np.int32), ((1, 0), (1, 0))).cumsum(0).cumsum(1) for l in range(5)}
    # distância da porta até a rua, olhando só para baixo (a porta é na frente)
    w4 = walk[::4, ::4]
    walk_dist = np.full(w4.shape, 9999.0)
    walk_dist[-1] = np.where(w4[-1], 0, 9999)
    lv4 = t.height[::4, ::4]
    for r in range(w4.shape[0] - 2, -1, -1):
        same = lv4[r] == lv4[r + 1]
        walk_dist[r] = np.where(w4[r], 0, np.where(same, walk_dist[r + 1] + 4, 9999))
    walk_up = np.full(w4.shape, 9999.0)        # distância até a rua, olhando para cima
    walk_up[0] = np.where(w4[0], 0, 9999)
    for r in range(1, w4.shape[0]):
        same = lv4[r] == lv4[r - 1]
        walk_up[r] = np.where(w4[r], 0, np.where(same, walk_up[r - 1] + 4, 9999))
    walk_side = walk_up                        # pelo lado da casa: também subindo
    walk_eu = ndimage.distance_transform_edt(~w4) * 4
    G8 = 8
    gy, gx = np.mgrid[0:H:G8, 0:W:G8]
    def candidates(w, h, dname):
        y1 = gy + 10; y0 = gy - h; x0 = gx; x1 = gx + w
        ok = (y0 >= 16) & (x1 <= W - 16) & (y1 <= H - 16) & (x0 >= 16)
        y0c, y1c = np.clip(y0, 0, H), np.clip(y1, 0, H)
        x0c, x1c = np.clip(x0, 0, W), np.clip(x1, 0, W)
        tot = lot_sum[y1c, x1c] - lot_sum[y0c, x1c] - lot_sum[y1c, x0c] + lot_sum[y0c, x0c]
        ok &= tot == (y1 - y0) * (x1 - x0)
        hb = t.height[np.clip(gy + 2, 0, H - 1), np.clip(gx + w // 2, 0, W - 1)]
        same = np.zeros_like(ok)
        for l, lv in lvl_sum.items():
            same |= (hb == l) & ((lv[y1c, x1c] - lv[y0c, x1c] - lv[y1c, x0c] + lv[y0c, x0c]) == (y1 - y0) * (x1 - x0))
        ok &= same
        tk = np.pad(taken[::4, ::4].astype(np.int32), ((1, 0), (1, 0))).cumsum(0).cumsum(1)
        th4, tw4 = tk.shape[0] - 1, tk.shape[1] - 1
        ya, yb2 = np.clip((y0 - 8) // 4, 0, th4), np.clip((y1 + 11) // 4, 0, th4)
        xa, xb2 = np.clip((x0 - 8) // 4, 0, tw4), np.clip((x1 + 11) // 4, 0, tw4)
        ok &= (tk[yb2, xb2] - tk[ya, xb2] - tk[yb2, xa] + tk[ya, xa]) == 0
        cxs = np.clip(gx + dcx_now[0], 0, W - 1); cys = np.clip(gy + 4, 0, H - 1)
        if dname is not None:
            ok &= dist_id[cys, cxs] == names.index(dname)
        dd = walk_dist[np.clip(cys // 4, 0, walk_dist.shape[0] - 1), np.clip(cxs // 4, 0, walk_dist.shape[1] - 1)]
        top = np.clip(gy - h - 8, 0, H - 1)
        up = walk_up[np.clip(top // 4, 0, walk_up.shape[0] - 1), np.clip(cxs // 4, 0, walk_up.shape[1] - 1)]
        side = np.minimum(walk_side[np.clip(cys // 4, 0, walk_up.shape[0] - 1), np.clip((gx - 14) // 4, 0, walk_up.shape[1] - 1)],
                          walk_side[np.clip(cys // 4, 0, walk_up.shape[0] - 1), np.clip((gx + w + 14) // 4, 0, walk_up.shape[1] - 1)])
        eu = walk_eu[np.clip(cys // 4, 0, walk_eu.shape[0] - 1), np.clip(cxs // 4, 0, walk_eu.shape[1] - 1)]
        ok &= eu < 420
        dd = np.where(dd < 130, dd, np.where((up < 40) & (side < h + 120), 60 + up, 120 + eu))
        ys, xs = np.nonzero(ok)
        sc = dd[ys, xs] + np.random.default_rng(len(ys)).random(len(ys)) * 30
        order = np.argsort(sc)
        return [(int(gx[ys[i], xs[i]]), int(gy[ys[i], xs[i]])) for i in order]
    dcx_now = [0]
    count = {k: 0 for k in STYLE}
    bid = 0
    for dname, st in STYLE.items():
        fails = 0
        while count[dname] < st['n'] and fails < 10:
            w = rng.randint(*st['w']); roof = rng.randint(*st['roof']); wall = rng.randint(*st['wall'])
            ok = False
            for shrink in range(4):
                ww = max(3, w - shrink)
                rf = max(3, roof - (1 if shrink >= 2 else 0))
                wl = max(3, wall - (1 if shrink >= 1 else 0))
                bid += 1
                nm, dcx = building(f'casa_{dname}_{bid}', ww, rf, wl, rng.choice(st['kinds']), rng.choice(st['cores']), rng,
                                   tint=rng.choice(st['tints']), patched=st['patched'])
                bw, bh = size(nm)
                dcx_now[0] = dcx
                cl = candidates(bw, bh, dname)
                for k, (x, y) in enumerate(cl[:300]):
                    if place_building(nm, dcx, x, y, path_sty=st['path'], dist=dname):
                        ok = True
                        break
                if ok:
                    break
                del EXTRA[nm]
            if ok:
                count[dname] += 1
                fails = 0
            else:
                fails += 1
    # Enche o que sobrou: cada lugar livre ganha uma casa no estilo do bairro
    # em que caiu, até não caber mais nada.
    misses = 0
    while misses < 12:
        w = rng.choice([3, 4, 4, 5]); roof = rng.choice([3, 3, 4]); wall = 3
        bw, bh = w * 32, (roof + 1 + wall) * 32 if roof > 3 else (roof + wall) * 32
        bh = (len([0, 1] + [2] * max(0, roof - 3) + [3]) + wall) * 32
        dcx_now[0] = bw // 2
        cl = candidates(bw, bh, None)
        done = False
        for (x, y) in cl[:60]:
            dname = names[dist_id[min(H - 1, y + 4), min(W - 1, x + bw // 2)]]
            st = STYLE[dname]
            bid += 1
            nm, dcx = building(f'casa_{dname}_{bid}', w, roof, wall, rng.choice(st['kinds']), rng.choice(st['cores']), rng,
                               tint=rng.choice(st['tints']), patched=st['patched'])
            if place_building(nm, dcx, x, y, path_sty=st['path'], dist=dname):
                count[dname] += 1
                done = True
                break
            del EXTRA[nm]
        misses = 0 if done else misses + 1
        if sum(count.values()) > 260:
            break
    print('prédios por distrito:', count)

    # Casinhas, galpões e quiosques nos vãos que sobraram (peças pequenas
    # ampliadas 2x), no estilo de cada bairro.
    SMALL = {'baixada': ['cabana', 'cabana_ruina', 'barraco', 'torre_c', 'torre_c2', 'galpao_lenha'],
             'flores': ['galpao_lenha', 'gazebo_poco', 'cabana'],
             'oficinas': ['galpao_lenha', 'cabana', 'barraco'],
             'arrabalde': ['galpao_lenha', 'quiosque', 'cabana'],
             'cais': ['cabana', 'galpao_lenha', 'barraco'],
             'lirios': ['gazebo_poco'], 'encosta': ['gazebo_poco'],
             'centro': ['quiosque', 'gazebo_poco'], 'colina': ['gazebo_poco']}
    small_imgs = {}
    for lst in SMALL.values():
        for n in lst:
            if n not in small_imgs and n in P:
                small_imgs[n] = scaled(n, 2)
    nsmall = 0
    for _ in range(400):
        n0 = rng.choice(list(small_imgs))
        nm = small_imgs[n0]
        bw, bh = size(nm)
        dcx_now[0] = bw // 2
        cl = candidates(bw, bh, None)
        if not cl:
            continue
        x, y = cl[rng.randrange(min(len(cl), 40))]
        dname = names[dist_id[min(H - 1, y + 4), min(W - 1, x + bw // 2)]]
        if n0 not in SMALL.get(dname, []):
            continue
        if fits(x, y - bh, x + bw, y + 10, t.height[min(H - 1, y), min(W - 1, x + bw // 2)]):
            taken[y - bh:y + 4, x:x + bw] = True
            m.thing(nm, x, y, pe=max(8, bh - 20))
            nsmall += 1
    print('casinhas nos vãos:', nsmall)

    # Barracos e palafitas na baixada (peças de madeira ampliadas)
    shacks = [scaled('cabana', 2), scaled('cabana_ruina', 2), scaled('barraco', 2), scaled('torre_c', 2), scaled('torre_c2', 2),
              scaled('galpao_lenha', 2)]
    bxm = D('baixada') & lot
    pts = t.poisson(bxm & ~taken, 150, tries=3000, seed=21)
    nsh = 0
    for x, y in pts:
        nm = rng.choice(shacks)
        w, h = size(nm)
        if fits(x - w // 2, y - h, x + w // 2 + w % 2, y + 8):
            taken[y - h:y + 4, x - w // 2:x + w // 2 + 1] = True
            m.thing(nm, x - w // 2, y, pe=max(8, h // 2))
            nsh += 1
    print('barracos:', nsh)

    # --- Marcos especiais
    def put(nm, x, yb, pe=None, blockit=False):
        w, h = size(nm)
        if pe is None:
            pe = max(6, min(h // 3, 24))
        m.thing(nm, x - w // 2, yb, pe=pe)
        taken[max(0, yb - h):yb + 2, max(0, x - w // 2):x + w // 2] = True

    # Praça: chafariz grande (tanque em cruz + chafariz), estátuas gêmeas, feira
    put('piscina', cxp, cyp + 80, pe=60)
    put('chafariz', cxp, cyp + 40, pe=30)
    put('estatua1', cxp - 180, cyp - 60, pe=14)
    put('estatua2', cxp + 180, cyp - 60, pe=14)
    m.points.append(('segredo_estatuas_gemeas', cxp, cyp - 60))
    for i, (ox, oy) in enumerate([(-330, -40), (-330, 90), (-200, 150), (-420, 30)]):
        put(rng.choice(['barraca_vermelha', 'barraca_azul']), cxp + ox, cyp + oy, pe=20)
        m.points.append((f'npc_feirante{i + 1}', cxp + ox + 10, cyp + oy + 20))
        for j in range(3):
            m.thing_c(rng.choice(['caixa_frutas', 'caixa_tomate', 'caixa_uva', 'caixa_couve', 'caixa_pao', 'caixa_flores',
                                  'caixa_batata', 'caixa_mirtilo', 'sacos', 'cesto_frutas_d', 'cesto_batata']),
                      cxp + ox - 40 + j * 36, cyp + oy + 30, pe=10)
    put('barraca_outono', cxp + 300, cyp + 120, pe=12)
    put('barraca_d', cxp + 360, cyp + 40, pe=14)
    for a in np.linspace(0, math.tau, 18, endpoint=False):
        x, y = cxp + math.cos(a) * (rxp - 40), cyp + math.sin(a) * (ryp - 30)
        k = int(a * 10) % 3
        put(['poste', 'banco', 'arvore_grande'][k] if abs(math.sin(a)) > 0.3 else 'poste', int(x), int(y),
            pe=[8, 10, 22][k])
    for i in range(6):
        x = cxp - 300 + i * 120
        m.thing_c(rng.choice(['bandeirinhas', 'bandeirinhas2', 'bandeirinhas3', 'varal', 'varal2']), x, cyp - 140, kind='tapete')
    for i in range(10):
        m.points.append((f'bicho_pombo{i + 1}', cxp + rng.randrange(-300, 300), cyp + rng.randrange(-160, 200)))
    m.points.append(('gato_praca1', cxp - 120, cyp + 180))
    m.points.append(('gato_praca2', cxp + 220, cyp - 120))
    m.points.append(('gato_da_padaria', shop_pts[0][1] - 20 if shop_pts else cxp, (shop_pts[0][2] + 14) if shop_pts else cyp))

    # Jardim da prefeitura e mirante
    for dx in (-360, -240, 240, 360):
        put(rng.choice(['topiaria', 'topiaria_vaso', 'cipreste']), 2430 + dx, pyb + 70, pe=10)
    put('chafariz', 2430 - 420, pyb - 10, pe=30)
    put('poco_coberto', 2430 + 440, pyb - 20, pe=14)
    m.points.append(('caverna_c5_poco_do_prefeito', 2430 + 440, pyb - 10))
    put('cervo', 2430 - 150, pyb + 60, pe=14); put('cervo2', 2430 + 150, pyb + 60, pe=14)
    put('luneta', 2430 + 520, pyb + 150, pe=6)
    put('banco_pedra', 2430 + 470, pyb + 160, pe=8)
    m.points.append(('segredo_mirante', 2430 + 520, pyb + 160))
    m.points.append(('npc_jardineiro', 2430 - 300, pyb + 90))

    # --- Portão Sul (muro e arco) e a chegada da floresta
    gy = H - 70
    wall_piece = 'muro_bege'
    ww, wh = size(wall_piece)
    for side in (-1, 1):
        for k in range(1, 7):
            x = GATE_X + side * (60 + k * ww) - (ww if side < 0 else 0)
            m.thing(wall_piece, x, gy, pe=20)
            m.block(x, gy - 20, x + ww, gy)
        m.thing('pilar', GATE_X + side * 60 - (size('pilar')[0] if side < 0 else 0), gy, pe=16)
    m.thing_c('arco', GATE_X, gy - 2, kind='tapete')
    m.points.append(('portao', GATE_X, gy - 60))
    m.points.append(('entrada', 2410, 2800))   # "Passear em Rivera" chega no Arrabalde
    m.doors.append(('floresta', 'de_rivera', GATE_X - 30, H - 10, 60, 10))
    m.points.append(('npc_guarda_portao1', GATE_X - 80, gy - 40))
    m.points.append(('npc_guarda_portao2', GATE_X + 80, gy - 40))

    # --- Cavernas (fechadas por enquanto)
    def cave(kind, x, yb, name):
        nm = 'caverna_' + kind
        w, h = size(nm)
        m.thing(nm, x - w // 2, yb, pe=h - 20)
        taken[yb - h:yb + 4, x - w // 2:x + w // 2] = True
        m.points.append((name, x, yb + 14))
    # C1 atrás da cascata, C6 mina, C2 esgoto, C3 alçapão no chafariz seco, C4 catacumba
    fys, fxs = np.nonzero(fall) if fall.any() else (np.array([700]), np.array([800]))
    if len(fxs):
        i = int(np.argmax(fys))
        cave('aberta', int(fxs[i]) + 90, int(fys[i]) + 8, 'caverna_c1_atras_da_cascata')
    spot = find_spot(D('oficinas') & lot & ~taken, (500, 300), 160, 140)
    if spot:
        cave('tabuas', spot[0], spot[1], 'caverna_c6_mina_velha')
        for k, n in enumerate(['escada_mao', 'lenha_o', 'balde_v', 'carroca']):
            m.thing_c(n, spot[0] - 90 + k * 50, spot[1] + 30, pe=6)
        m.points.append(('npc_minerador', spot[0] + 100, spot[1] + 20))
    spot = find_spot(D('baixada') & lot & ~taken, (900, 2000), 150, 130)
    if spot:
        cave('grade', spot[0], spot[1], 'caverna_c2_esgoto')
    spot = find_spot(D('baixada') & lot & ~taken, (700, 2500), 130, 120)
    if spot:
        put('chafariz_seco', spot[0], spot[1], pe=30)
        m.thing_c('alcapao', spot[0] + 70, spot[1] + 10, kind='tapete')
        m.points.append(('caverna_c3_cisterna', spot[0] + 70, spot[1] + 10))
        m.points.append(('segredo_chafariz_seco', spot[0], spot[1] + 20))

    # Cemitério e capela no fim da Rua das Flores
    cem = find_spot(D('flores') & lot & ~taken, (4300, 1500), 420, 300)
    if cem:
        cx0, cy0 = cem
        put(scaled('capela', 3), cx0, cy0 - 120, pe=40)
        m.points.append(('npc_coveiro', cx0 - 60, cy0 - 80))
        stones = ['lapide_cruz', 'lapide_g', 'lapide_v', 'lapide_caveira', 'lapide_rachada', 'lapide_h', 'cruz_madeira',
                  'cruz_g', 'obelisco', 'lapides']
        for r in range(3):
            for c in range(6):
                x = cx0 - 170 + c * 64 + rng.randrange(-6, 7)
                y = cy0 - 20 + r * 50 + rng.randrange(-4, 5)
                if (r, c) == (1, 4):
                    m.thing_c('lapide_rachada', x, y, pe=8, name='lapide_fora_do_lugar')
                    m.points.append(('caverna_c4_catacumba', x, y + 10))
                else:
                    m.thing_c(rng.choice(stones), x, y, pe=8)
        put('gargula_h', cx0 - 210, cy0 + 20, pe=10); put('gargula_h2', cx0 + 230, cy0 + 20, pe=10)
        put('arvore_morta', cx0 + 200, cy0 - 60, pe=8)
        taken[cy0 - 60:cy0 + 140, cx0 - 220:cx0 + 240] = True

    # Circo e acampamento dos viajantes no Arrabalde
    camp = find_spot(D('arrabalde') & lot & ~taken, (1900, 2650), 380, 200)
    if camp:
        cx0, cy0 = camp
        put(scaled('tenda_circo', 3), cx0 - 100, cy0, pe=40)
        put('tenda', cx0 + 120, cy0 - 10, pe=30)
        put(scaled('carroca', 2), cx0 + 10, cy0 + 60, pe=20)
        for k, n in enumerate(['palmeira', 'anfora', 'tapete_d', 'barraca_d', 'lampiao_d', 'vaso_d', 'fogueira']):
            m.thing_c(n, cx0 - 160 + k * 55, cy0 + 100 + (k % 2) * 16, pe=8)
        m.points.append(('npc_mercador_deserto', cx0 + 120, cy0 + 30))
        m.points.append(('npc_palhaco', cx0 - 100, cy0 + 40))
        taken[cy0 - 120:cy0 + 130, cx0 - 200:cx0 + 200] = True
    well = find_spot(D('arrabalde') & lot & ~taken, (2700, 2700), 80, 80)
    if well:
        put('poco_deserto', *well)
        m.points.append(('segredo_poco_dos_desejos', well[0], well[1] + 14))

    # Oficinas: moinho na cascata, celeiro, ferraria
    for n, near in ((scaled('moinho', 3), (1000, 760)), (scaled('celeiro', 2), (600, 800)), (scaled('forno', 3), (1250, 1000))):
        w, h = size(n)
        sp = find_spot(D('oficinas') & lot & ~taken, near, w + 20, h // 2 + 30)
        if sp:
            put(n, sp[0], sp[1], pe=max(10, h // 3))
            for k in range(3):
                m.thing_c(rng.choice(['bigorna', 'lenha_v', 'feno', 'barril_v', 'tora',
                                      'lenha_o', 'caixote_o', 'saco_grao']), sp[0] - w // 2 + k * 30, sp[1] + 26, pe=6)
    m.points.append(('npc_ferreiro', 1250, 1040)); m.points.append(('npc_moleiro', 1000, 800))
    m.points.append(('npc_serralheiro', 640, 840)); m.points.append(('npc_inventor', 820, 540))
    m.points.append(('segredo_robozinho_perdido', 3700, 2470))

    # Cais: barcos, redes e caixotes na margem do rio
    edge_w = ndimage.binary_dilation(t.water, iterations=4) & ~t.water & D('cais') & ~walk
    pts = t.poisson(edge_w, 60, tries=4000, seed=31)
    for x, y in pts[:30]:
        m.thing_c(rng.choice(['rede', 'barril', 'caixotes', 'barris', 'caixas_c', 'saco_o']), x, y, pe=8)
    wpts = t.poisson(ndimage.binary_erosion(t.water, iterations=8) & (D('cais') | D('arrabalde')), 140, tries=3000, seed=32)
    for x, y in wpts[:10]:
        m.thing_c(rng.choice(['barco', 'barco2']), x, y, kind='tapete')
    for n in ('npc_pescador1', 'npc_pescador2', 'npc_barqueiro'):
        if pts:
            x, y = pts[rng.randrange(len(pts))]
            m.points.append((n, x, y - 10))
    m.points.append(('gato_do_cais', 4000, 2640))

    # --- Vegetação e enfeites por distrito (objetos onde sobrou lote)
    free_lot = lot & ~taken
    DECOR = {
        'lirios': (['topiaria', 'topiaria_vaso', 'cipreste', 'roseira', 'arbusto_flor', 'cerejeira', 'flores_azuis',
                    'flores_brancas', 'arco_flores', 'arco_trelica', 'estatua_t', 'estatua_t2', 'estatua_ouro', 'chafariz_outono',
                    'poste_j', 'banco_j', 'vaso_flor', 'arvore_grande', 'arvore_fruta', 'coluna', 'vaso_bonsai', 'casinha_passaro'], 56),
        'colina': (['topiaria', 'cipreste', 'roseira', 'flores_brancas', 'arbusto_flor', 'estatua_t3', 'pilar_torcido',
                    'pilar_torcido2', 'cristais', 'pedestal_cristal', 'vaso_flor_azul', 'arvore_verm'], 56),
        'encosta': (['arvore_grande', 'cipreste', 'arbusto_flor', 'estatua_t', 'pilar_torcido', 'banco_pedra', 'vaso_samambaia',
                     'vaso_flor_rosa', 'flores_azuis', 'betula', 'vaso_trevo'], 60),
        'centro': (['arvore_grande', 'arvore_fruta', 'jardineira', 'cerca_viva', 'arbusto', 'banco', 'poste', 'flores_verm',
                    'flores_rosa', 'flores_amarelas', 'barril', 'caixotes', 'sacos', 'vaso_flor', 'cesto'], 58),
        'flores': (['arvore_fruta', 'macieira', 'cerejeira', 'girassol', 'aboboras', 'abobora', 'flores_o1', 'flores_o2',
                    'flores_o3', 'flores_o4', 'cerca_outono', 'espantalho_o', 'casinha_cao', 'caixa_correio', 'mudas',
                    'banco_outono', 'arbusto_flor', 'casinha_passaro', 'cesto_frutas', 'roseira'], 52),
        'oficinas': (['tora', 'lenha_v', 'lenha_o', 'feno', 'barril_v', 'barril_o', 'caixote_o', 'bigorna', 'carroca',
                      'escada_mao', 'arvore_d', 'arvore_seca', 'pedra', 'pedra2', 'tijolos', 'galpao_lenha',
                      'balde_v', 'alvo', 'guindaste'], 54),
        'arrabalde': (['arvore_grande', 'feno', 'carroca', 'barril', 'caixotes', 'saco_grao', 'quadro_outono', 'placa_v',
                       'bebedouro', 'poste_outono', 'arbusto', 'caixa_correio', 'banco_outono2'], 60),
        'cais': (['barris', 'caixas_c', 'rede', 'barril', 'caixotes_c', 'sacos', 'banco_c', 'poste_outono'], 60),
        'baixada': (['sacos_lixo', 'lata_lixo', 'caixas_quebradas', 'pilha_tabuas', 'entulho', 'entulho2', 'lixo',
                     'sofa_velho', 'barril_fogo', 'cerca_quebrada', 'galho_seco', 'mato', 'moita_c', 'moita_c2',
                     'varal_b', 'varal_b2', 'lenha_j', 'colchao', 'sacos_areia', 'arvore_morta', 'barril_c', 'cacos',
                     'caixas_c', 'tapete_velho', 'fogueira'], 44),
    }
    nobj = 0
    for dname, (lst, r) in DECOR.items():
        miss = [n for n in lst if n not in P and n not in EXTRA]
        if miss:
            print('faltam peças:', miss)
        lst = [n for n in lst if n in P or n in EXTRA]
        where = D(dname) & free_lot
        pts = t.poisson(where, r, tries=20000, seed=fixed_hash(dname) & 0xffff)
        for x, y in pts:
            n = rng.choice(lst)
            w, h = size(n)
            if taken[max(0, y - h):y + 2, max(0, x - w // 2):x + w // 2].any():
                continue
            big = h > 60
            m.thing_c(n, x, y, pe=(20 if big else max(4, min(12, h // 3))))
            taken[max(0, y - min(h, 40)):y + 2, max(0, x - w // 2):x + w // 2] = True
            nobj += 1
    print('enfeites:', nobj)
    # árvores e arbustos na beirada da cidade (passagem para a mata)
    rim = city & ~ndimage.binary_erosion(city, iterations=60) & ~walk & ~ndimage.binary_dilation(walk, iterations=8) & ~t.water & ~taken & ~t.face
    for x, y in t.poisson(rim, 46, tries=20000, seed=41):
        n = rng.choice(['arvore_grande', 'arvore_j', 'betula', 'arbusto_j', 'cipreste', 'arvore_fruta', 'arvore_outono', 'moita_outono'])
        w, h = size(n)
        m.thing_c(n, x, y, pe=18 if h > 60 else 8)

    # --- Detalhe miúdo no chão
    grassy = city & ~walk & ~t.water & ~t.face
    t.details(grassy & ~D('baixada'), density=2.2)
    t.details(D('baixada') & grassy, density=0.8)
    litter(t, D('baixada') & city & ~t.water & ~t.face, 0.6, seed=51)
    litter(t, (style.get('terra', street) | (street & D('arrabalde'))) & city, 0.6, seed=52)
    litter(t, street & D('centro'), 0.12, seed=53)
    leaves(t, street & (D('flores') | D('encosta')), seed=54)
    puddles(t, D('baixada') & city & ~t.water & ~t.face & ~taken, seed=55)

    # --- NPCs, gatos e bichos (só pontos, a povoar depois)
    POP = {'lirios': ['npc_nobre1', 'npc_nobre2', 'npc_nobre3', 'npc_mordomo', 'npc_professora', 'npc_guarda_lirios',
                      'npc_crianca_rica', 'gato_de_mansao1', 'gato_de_mansao2', 'bicho_pato1', 'bicho_pato2', 'bicho_cachorro_rico'],
           'encosta': ['npc_sacerdotisa', 'npc_bibliotecario', 'npc_aprendiz', 'npc_velho_da_luneta', 'gato_da_biblioteca'],
           'flores': ['npc_dona_da_horta', 'npc_vizinho1', 'npc_vizinha2', 'bicho_galinha1', 'bicho_galinha2', 'bicho_galinha3',
                      'bicho_cachorro1', 'bicho_cachorro2', 'gato_do_telhado'],
           'arrabalde': ['npc_cocheiro', 'bicho_cavalo1', 'bicho_cavalo2', 'bicho_vaca1'],
           'baixada': ['npc_catador', 'npc_lavadeira', 'npc_menino_de_rua', 'npc_curandeira', 'npc_mendigo_sabe_tudo',
                       'npc_contrabandista', 'gato_de_rua1', 'gato_de_rua2', 'gato_de_rua3', 'gato_de_rua4', 'gato_de_rua5',
                       'bicho_rato1', 'bicho_rato2', 'bicho_rato3', 'bicho_rato4'],
           'oficinas': ['bicho_cavalo3'],
           'centro': ['npc_garcom', 'gato_secreto']}
    for dname, lst in POP.items():
        where = D(dname) & walk & city & ~t.water & ~t.face
        pts = t.poisson(where, 90, tries=6000, seed=fixed_hash(dname) & 0xff)
        rng.shuffle(pts)
        for n, (x, y) in zip(lst, pts):
            m.points.append((n, x, y))
    m.points.append(('segredo_x_no_telhado', 900, 2350))
    m.points.append(('segredo_relogio_parado', 2430, 200))
    m.points.append(('segredo_estandartes', 2430, pyb + 10))

    # --- colisão
    walk_all = walk.copy()
    for msk in walk_extra:
        walk_all |= msk
    t.path = walk_all
    hard = (t.water & ~t.bridge) | (t.face & ~t.stairs) | t.blocked
    hard &= ~t.bridge
    hb = hard.reshape(MH, T, MW, T).mean(axis=(1, 3))
    eb = t.edge.reshape(MH, T, MW, T).sum(axis=(1, 3))
    wb = (walk_all | t.bridge).reshape(MH, T, MW, T).mean(axis=(1, 3))
    antes = m.solid.copy()
    m.solid |= (hb > 0.38) | ((eb >= 10) & (wb < 0.3))
    # o rio: dá para nadar (fora a cascata e as pontes)
    wet = t.water & ~t.bridge & ~t.face
    wf = wet.reshape(MH, T, MW, T).mean(axis=(1, 3))
    bl = t.blocked.reshape(MH, T, MW, T).mean(axis=(1, 3))
    m.agua = (wf > 0.55) & (bl < 0.38) & ~antes
    m.solid &= ~m.agua
    m.free(GATE_X - 40, H - 140, GATE_X + 40, H)
    # o gato nasce livre no portão
    write_pecas()
    m.highs = getattr(t, 'highs', [])
    m.write(Image.fromarray(t.img))
    np.save('/tmp/rivera_walk.npy', walk_all)

def bridge_h(t, x0, y0, x1, y1):
    """Ponte de tábuas atravessando um rio que corre na vertical."""
    x0, x1 = max(0, x0), min(t.W, x1)
    t.bridge[y0:y1, x0:x1] = True
    for y in range(y0, y1):
        for x in range(x0, x1):
            if y in (y0, y0 + 1, y1 - 2, y1 - 1):
                c = (70, 44, 34)
            elif (x - x0) % 5 == 0:
                c = (92, 60, 42)
            else:
                c = (150, 104, 66) if (x // 5 + y // 9) % 2 else (138, 94, 60)
            t.img[y, x, :3] = c
    for x in range(x0, x1):
        if y1 < t.H and t.water[y1, x]:
            t.img[y1, x, :3] = (50, 84, 120)

def cascata(t, fall):
    ys, xs = np.nonzero(fall)
    rr = random.Random(7)
    for y, x in zip(ys, xs):
        k = (x * 7 + y * 3 + rr.randrange(3)) % 9
        c = (236, 244, 250) if k < 2 else ((150, 196, 230) if k < 5 else (100, 160, 210))
        t.img[y, x, :3] = c
    # espuma embaixo
    foam = ndimage.binary_dilation(fall, iterations=6) & ~fall & t.water
    ys, xs = np.nonzero(foam)
    for y, x in zip(ys, xs):
        if rr.random() < 0.5:
            t.img[y, x, :3] = (230, 240, 248)

def plant_woods(t, allowed, keep_out, seed):
    TREES = [('arvore_grande', 8), ('arvore_j', 3), ('betula', 2), ('arvore_outono', 2), ('cipreste', 2),
             ('arbusto_j', 3), ('arbusto_flor', 2), ('arvore_seca', 1), ('macieira', 1), ('arvore_fruta', 2)]
    names = [a for a, _ in TREES]; weights = [b for _, b in TREES]
    pts = t.poisson(allowed, 24, tries=90000, seed=seed)
    rr = random.Random(seed)
    pad = np.pad(keep_out, 220)
    items = []
    for x, y in pts:
        n = rr.choices(names, weights)[0]
        im = piece_img(n)
        if rr.random() < 0.5:
            im = im.transpose(Image.FLIP_LEFT_RIGHT)
        if rr.random() < 0.3:
            im = recolor(im, (0.86, 0.92, 0.9, 1))
        w, h = im.size
        x0, y0 = x - w // 2, y - h + 4
        if pad[y0 + 4 + 220:y + 2 + 220, x0 + 6 + 220:x0 + w - 6 + 220].any():
            continue
        items.append((y, im, x0, y0))
    items.sort(key=lambda i: i[0])
    t.stamp_many([(im, x0, y0) for _, im, x0, y0 in items])
    note_highs(t, items)
    for _, im, x0, y0 in items:
        a = ndimage.binary_erosion(np.array(im)[:, :, 3] >= 128, iterations=2)
        ys, xs = np.nonzero(a)
        ys = ys + y0; xs = xs + x0
        ok = (ys >= 0) & (ys < t.H) & (xs >= 0) & (xs < t.W)
        t.blocked[ys[ok], xs[ok]] = True
    # o que sobrou de chão na mata também é mata fechada
    t.blocked |= allowed & ~ndimage.binary_dilation(keep_out, iterations=30)

def find_spot(where, near, w, h):
    """Lugar livre (w x h, base no ponto) mais perto de `near`."""
    ys, xs = np.nonzero(where[::8, ::8])
    if len(xs) == 0:
        return None
    ys = ys * 8; xs = xs * 8
    order = np.argsort((xs - near[0]) ** 2 + (ys - near[1]) ** 2)
    for i in order[:4000]:
        x, y = int(xs[i]), int(ys[i])
        y0, y1, x0, x1 = y - h, y + 10, x - w // 2, x + w // 2
        if y0 < 0 or x0 < 0 or y1 > H or x1 > W:
            continue
        if where[y0:y1, x0:x1].all():
            return (x, y)
    return None

def litter(t, where, density, seed):
    """Lixo miúdo pintado no chão: papéis, garrafas, cacos, latas, restos."""
    im = Image.fromarray(t.img); d = ImageDraw.Draw(im)
    rr = random.Random(seed)
    ys, xs = np.nonzero(where)
    if len(xs) == 0:
        return
    n = int(len(xs) / 700 * density)
    for _ in range(n):
        i = rr.randrange(len(xs)); x, y = int(xs[i]), int(ys[i])
        k = rr.random()
        if k < 0.3:     # papel
            c = rr.choice([(196, 186, 160), (176, 166, 140), (206, 196, 170)])
            d.polygon([(x, y), (x + 3, y - 1), (x + 4, y + 2), (x + 1, y + 3)], fill=c, outline=(150, 140, 126))
        elif k < 0.45:  # garrafa
            c = rr.choice([(70, 130, 80), (120, 80, 40), (150, 190, 200)])
            d.line([x, y, x + 3, y + 1], fill=c, width=2); d.point([(x + 4, y + 1)], fill=(60, 60, 60))
        elif k < 0.6:   # cacos
            for _ in range(3):
                d.point([(x + rr.randrange(-3, 4), y + rr.randrange(-2, 3))], fill=rr.choice([(120, 150, 150), (120, 90, 60)]))
        elif k < 0.72:  # lata
            d.rectangle([x, y, x + 2, y + 3], fill=(150, 150, 160), outline=(80, 80, 90))
        elif k < 0.85:  # resto de comida / casca
            d.ellipse([x, y, x + 3, y + 2], fill=rr.choice([(220, 190, 80), (170, 110, 60), (120, 150, 60)]))
        else:           # mancha
            d.ellipse([x - 4, y - 2, x + 5, y + 3], fill=tuple(max(0, c - 22) for c in t.img[y, x, :3]))
    t.img = np.array(im)

def leaves(t, where, seed):
    im = Image.fromarray(t.img); d = ImageDraw.Draw(im)
    rr = random.Random(seed)
    ys, xs = np.nonzero(where)
    for _ in range(len(xs) // 500):
        i = rr.randrange(len(xs)); x, y = int(xs[i]), int(ys[i])
        d.line([x, y, x + 1, y], fill=rr.choice([(196, 120, 64), (214, 168, 80), (170, 90, 54), (232, 160, 170)]))
    t.img = np.array(im)

def puddles(t, where, seed):
    rr = random.Random(seed)
    pts = t.poisson(where, 90, tries=3000, seed=seed)
    im = Image.fromarray(t.img); d = ImageDraw.Draw(im)
    for x, y in pts:
        if rr.random() < 0.5:
            continue
        w, h = rr.randrange(10, 26), rr.randrange(5, 10)
        d.ellipse([x - w, y - h, x + w, y + h], fill=(84, 96, 104), outline=(70, 66, 60))
        d.line([x - w // 2, y - h // 2, x, y - h // 2], fill=(150, 170, 180))
    t.img = np.array(im)

if __name__ == '__main__':
    main()
