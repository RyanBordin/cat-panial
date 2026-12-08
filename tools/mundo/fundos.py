# Gera os fundos de casa (mapas do Tiled):
#   hall.tmx      hall de entrada dos fundos (sai do quarto pela direita),
#                 no estilo do corredor das molduras: cabideiro, sapateira,
#                 banco, potinhos do gato, ganchinho de chave vazio e a porta
#                 dos fundos com vidro, que dá no quintal
#   quintal.tmx   o quintal dos fundos (sai do quarto pela direita): varal,
#                 lenha, horta, laguinho, mata em volta e um morro de pedra
#                 com a boca de uma caverna meio escondida no mato
#   caverna.tmx   o lado de dentro: pedra e escuro (o jogo só clareia em
#                 volta do gato e dos pontos `luz_<raio>`), dois salões e,
#                 no fundo, uma grade de ferro trancada (porta para
#                 `caverna_funda`, que ainda não existe: precisa da chave)
#
# Usa as mesmas peças e o mesmo terreno do gen.py (floresta e jardim) e
# desenha as peças novas aqui (grade, estalagmites, cristais, varal...),
# que vão em fundos-pecas.png com a folha fundos-objetos.tsx.
#
# Uso: python fundos.py [pasta de saída]   (padrão: pixelartpack/mapas)
import math, os, random, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image, ImageDraw
import numpy as np
from scipy import ndimage

import gen
from gen import (P, Map, T, OUT, SUN, sheet, plant_woods, terrain_solid, big_pond, scatter,
                 PAL_GARDEN, PAL_FOREST, DIRT, EARTH)
from terreno import Terrain, CLIFF, noise, shade

# --- Peças novas ---------------------------------------------------------------
NEW = {}

def canvas(w, h):
    im = Image.new('RGBA', (w, h))
    return im, ImageDraw.Draw(im)

IRON, IRON_D, IRON_L, RUST = (54, 56, 66, 255), (28, 28, 36, 255), (118, 122, 136, 255), (146, 84, 52, 255)

def make_grade():
    """Grade de ferro com fechadura, para fechar um corredor de pedra."""
    w, h = 60, 54
    im, d = canvas(w, h)
    # barras
    for x in range(3, w - 2, 7):
        d.rectangle([x - 1, 6, x + 2, h - 1], fill=IRON_D)
        d.rectangle([x, 4, x + 1, h - 1], fill=IRON)
        d.line([x, 4, x, h - 1], fill=IRON_L)
        # ponta de lança em cima
        d.polygon([(x - 1, 5), (x + 2, 5), (x + 0.5, 0)], fill=IRON)
        d.point([(x, 1)], fill=IRON_L)
    # travessas
    for y in (12, h - 14):
        d.rectangle([0, y - 2, w - 1, y + 2], fill=IRON_D)
        d.rectangle([0, y - 1, w - 1, y + 1], fill=IRON)
        d.line([0, y - 1, w - 1, y - 1], fill=IRON_L)
        for x in range(4, w - 2, 7):
            d.point([(x, y)], fill=IRON_L)
    # ferrugem escorrendo
    rr = random.Random(3)
    for _ in range(14):
        x, y = rr.randrange(2, w - 2), rr.randrange(8, h - 4)
        if im.getpixel((x, y))[3]:
            for j in range(rr.randrange(1, 5)):
                if y + j < h and im.getpixel((x, y + j))[3]:
                    d.point([(x, y + j)], fill=RUST)
    # fechadura no meio
    cx, cy = w // 2, h // 2 + 2
    d.rectangle([cx - 7, cy - 6, cx + 7, cy + 7], fill=IRON_D)
    d.rectangle([cx - 6, cy - 5, cx + 6, cy + 6], fill=(156, 122, 66, 255))
    d.line([cx - 6, cy - 5, cx + 6, cy - 5], fill=(214, 178, 104, 255))
    d.rectangle([cx - 1, cy - 2, cx, cy], fill=IRON_D)
    d.line([cx - 1, cy + 1, cx - 1, cy + 3], fill=IRON_D)
    d.line([cx, cy + 1, cx, cy + 3], fill=IRON_D)
    for p in [(cx - 5, cy - 4), (cx + 5, cy - 4), (cx - 5, cy + 5), (cx + 5, cy + 5)]:
        d.point([p], fill=IRON_D)
    # corrente com cadeado pendurado
    for i in range(5):
        d.ellipse([cx + 7 + i * 3, cy + 1 + i, cx + 10 + i * 3, cy + 3 + i], outline=IRON_L)
    d.rectangle([cx + 20, cy + 6, cx + 25, cy + 11], fill=(120, 96, 56, 255), outline=IRON_D)
    d.arc([cx + 20, cy + 2, cx + 25, cy + 8], 180, 360, fill=IRON_L)
    return im

def make_stalagmite(w, h, seed, base=(104, 96, 110)):
    im, d = canvas(w, h)
    rr = random.Random(seed)
    for y in range(h):
        t = y / (h - 1)
        half = max(0.6, (w / 2 - 1) * (t ** 0.8))
        wob = rr.uniform(-0.6, 0.6)
        x0, x1 = w / 2 - half + wob, w / 2 + half + wob
        for x in range(int(x0), int(math.ceil(x1))):
            k = (x - x0) / max(1, x1 - x0)
            f = 1.25 if k < 0.3 else (0.7 if k > 0.75 else 1.0)
            if y % 5 == 0 and 0.2 < k < 0.8:
                f *= 0.88
            d.point([(x, y)], fill=shade(base, f) + (255,))
    # contorno
    a = np.array(im)
    m = a[:, :, 3] > 0
    edge = ndimage.binary_dilation(m) & ~m
    a[edge] = (30, 26, 34, 255)
    # gota na ponta
    return Image.fromarray(a)

def make_crystals(col, seed):
    w, h = 20, 20
    im, d = canvas(w, h)
    rr = random.Random(seed)
    light = tuple(min(255, int(c * 1.45 + 40)) for c in col)
    dark = shade(col, 0.6)
    for i in range(5):
        cx = 3 + i * 3.5 + rr.uniform(-1, 1)
        hh = rr.randrange(6, 16)
        lean = rr.uniform(-2.5, 2.5)
        pts = [(cx - 2, h - 1), (cx + 2, h - 1), (cx + 2 + lean, h - hh + 2), (cx + lean, h - hh - 1), (cx - 2 + lean, h - hh + 2)]
        d.polygon(pts, fill=col + (255,), outline=(24, 20, 34, 255))
        d.line([(cx - 1 + lean * 0.3, h - 3), (cx - 1 + lean * 0.9, h - hh + 2)], fill=light + (255,))
        d.point([(cx + 1, h - 3)], fill=dark + (255,))
    return im

def make_mushrooms():
    w, h = 18, 12
    im, d = canvas(w, h)
    for x, y, r in [(3, 7, 3), (9, 5, 4), (14, 8, 2)]:
        d.rectangle([x, y, x + 1, h - 1], fill=(210, 230, 220, 255))
        d.ellipse([x - r, y - r + 1, x + r + 1, y + 1], fill=(80, 220, 200, 255), outline=(24, 70, 70, 255))
        d.point([(x, y - r + 2)], fill=(200, 255, 245, 255))
    return im

def make_bones():
    w, h = 22, 10
    im, d = canvas(w, h)
    B, Bd = (226, 218, 196, 255), (120, 110, 96, 255)
    d.line([2, 7, 14, 3], fill=Bd, width=3); d.line([2, 6, 14, 2], fill=B, width=1)
    for x, y in [(1, 6), (14, 2)]:
        d.ellipse([x - 1, y - 1, x + 2, y + 2], fill=B, outline=Bd)
    d.ellipse([13, 4, 21, 9], fill=B, outline=Bd)   # cranio pequeno
    d.point([(15, 6), (18, 6)], fill=(30, 26, 30, 255))
    return im

def make_lantern():
    w, h = 9, 13
    im, d = canvas(w, h)
    d.arc([1, 0, 7, 6], 180, 360, fill=IRON_D)
    d.rectangle([1, 3, 7, 4], fill=IRON_D)
    d.rectangle([1, 5, 7, 11], fill=IRON_D)
    d.rectangle([2, 5, 6, 10], fill=(84, 78, 70, 255))
    d.rectangle([3, 6, 5, 9], fill=(122, 104, 70, 255))
    d.rectangle([0, 11, 8, 12], fill=IRON)
    return im

def make_boulder(w, h, seed, base=(86, 80, 94)):
    im, d = canvas(w, h)
    rr = random.Random(seed)
    pts = []
    for i in range(10):
        a = i / 10 * math.tau
        rx, ry = w / 2 - 1, h / 2 - 1
        k = rr.uniform(0.8, 1.0)
        pts.append((w / 2 + math.cos(a) * rx * k, h / 2 + math.sin(a) * ry * k + (1 if math.sin(a) > 0 else 0)))
    d.polygon(pts, fill=base + (255,), outline=(28, 24, 32, 255))
    d.ellipse([w * 0.2, h * 0.15, w * 0.55, h * 0.45], fill=shade(base, 1.22) + (255,))
    d.line([w * 0.3, h * 0.75, w * 0.8, h * 0.7], fill=shade(base, 0.7) + (255,))
    return im

def make_glint():
    im, d = canvas(7, 7)
    c = (250, 226, 130, 255)
    d.line([3, 0, 3, 6], fill=c); d.line([0, 3, 6, 3], fill=c)
    d.point([(3, 3)], fill=(255, 255, 240, 255))
    return im

def make_varal():
    """Varal: dois postes e roupinhas penduradas."""
    w, h = 92, 40
    im, d = canvas(w, h)
    W_, Wd = (124, 82, 54, 255), (76, 48, 34, 255)
    for x in (2, w - 5):
        d.rectangle([x, 4, x + 3, h - 1], fill=Wd)
        d.line([x + 1, 4, x + 1, h - 1], fill=W_)
        d.rectangle([x - 2, 4, x + 5, 6], fill=Wd)
    for i in range(w - 8):
        x = 5 + i
        y = 6 + int(4 * math.sin(math.pi * i / (w - 9)))
        d.point([(x, y)], fill=(222, 214, 196, 255))
    clothes = [(12, (220, 92, 84)), (26, (240, 236, 222)), (42, (98, 140, 206)), (58, (246, 206, 98)), (72, (150, 196, 140))]
    for x, c in clothes:
        y = 6 + int(4 * math.sin(math.pi * (x - 5) / (w - 9)))
        if x in (12, 58):      # camiseta
            d.rectangle([x - 5, y, x + 5, y + 3], fill=c + (255,))
            d.rectangle([x - 3, y, x + 3, y + 14], fill=c + (255,))
            d.rectangle([x - 3, y + 14, x + 3, y + 14], fill=shade(c, 0.7) + (255,))
        elif x == 42:          # calça
            d.rectangle([x - 4, y, x + 4, y + 4], fill=c + (255,))
            d.rectangle([x - 4, y + 4, x - 1, y + 17], fill=c + (255,))
            d.rectangle([x + 1, y + 4, x + 4, y + 17], fill=c + (255,))
        else:                  # toalha / meia
            d.rectangle([x - 4, y, x + 4, y + 11], fill=c + (255,))
            d.line([x - 4, y + 9, x + 4, y + 9], fill=shade(c, 0.8) + (255,))
        d.point([(x - 2, y), (x + 2, y)], fill=(170, 120, 80, 255))
    return im

def make_lenha():
    w, h = 44, 26
    im, d = canvas(w, h)
    rr = random.Random(5)
    for row in range(4):
        y = h - 6 - row * 6
        n = 6 - row
        x0 = 2 + row * 3
        for i in range(n):
            cx = x0 + i * 7 + 3
            d.ellipse([cx - 3, y - 3, cx + 3, y + 3], fill=(150, 104, 64, 255), outline=(70, 44, 30, 255))
            d.ellipse([cx - 1, y - 1, cx + 1, y + 1], outline=(196, 150, 96, 255))
    d.rectangle([0, h - 2, w - 1, h - 1], fill=(70, 44, 30, 255))
    return im

def make_toco():
    w, h = 22, 16
    im, d = canvas(w, h)
    d.rectangle([3, 5, w - 4, h - 2], fill=(110, 72, 48, 255), outline=(56, 36, 28, 255))
    for x in range(6, w - 5, 4):
        d.line([x, 8, x, h - 3], fill=(86, 56, 40, 255))
    d.ellipse([2, 1, w - 3, 9], fill=(196, 152, 100, 255), outline=(56, 36, 28, 255))
    d.ellipse([7, 3, w - 8, 7], outline=(160, 116, 74, 255))
    d.line([w - 6, 2, w - 2, -3], fill=(150, 150, 160, 255), width=2)  # machado cravado
    d.rectangle([w - 4, 0, w - 1, 3], fill=(150, 150, 160, 255))
    return im

def make_regador():
    w, h = 16, 12
    im, d = canvas(w, h)
    d.rectangle([4, 3, 12, 11], fill=(96, 150, 140, 255), outline=(40, 64, 60, 255))
    d.line([12, 6, 15, 2], fill=(40, 64, 60, 255), width=2)
    d.arc([5, 0, 11, 6], 180, 360, fill=(40, 64, 60, 255))
    d.line([5, 4, 11, 4], fill=(150, 200, 190, 255))
    return im

def make_carrinho():
    w, h = 30, 18
    im, d = canvas(w, h)
    d.polygon([(2, 4), (22, 4), (19, 12), (6, 12)], fill=(150, 64, 56, 255), outline=(60, 28, 28, 255))
    d.line([3, 5, 21, 5], fill=(206, 110, 96, 255))
    d.line([20, 9, 29, 4], fill=(96, 64, 44, 255), width=2)
    d.ellipse([9, 11, 15, 17], fill=(40, 36, 40, 255))
    d.point([(12, 14)], fill=(150, 150, 150, 255))
    return im

# --- Peças do hall (mesma madeira e mesmo tapete do corredor) ---
WD, WM, WL = (84, 50, 34, 255), (120, 74, 48, 255), (164, 112, 72, 255)
OUTL = (40, 26, 22, 255)

def make_porta_fundos():
    """Porta dos fundos de madeira com quatro vidrinhos e batente."""
    w, h = 30, 46
    im, d = canvas(w, h)
    d.rectangle([0, 0, w - 1, h - 1], fill=OUTL)
    d.rectangle([1, 1, w - 2, h - 1], fill=WM)          # batente
    d.rectangle([4, 4, w - 5, h - 1], fill=OUTL)
    d.rectangle([5, 5, w - 6, h - 1], fill=WL)           # folha
    d.line([5, 5, 5, h - 1], fill=(190, 136, 90, 255))
    for i in range(2):
        for j in range(2):
            x0, y0 = 8 + i * 7, 8 + j * 8
            d.rectangle([x0, y0, x0 + 5, y0 + 6], fill=OUTL)
            d.rectangle([x0 + 1, y0 + 1, x0 + 4, y0 + 5], fill=(150, 200, 214, 255))
            d.point([(x0 + 1, y0 + 1), (x0 + 2, y0 + 1)], fill=(226, 244, 248, 255))
    d.rectangle([8, 27, w - 9, 40], outline=WD)          # almofada de baixo
    d.rectangle([w - 9, 25, w - 8, 27], fill=(236, 204, 120, 255))  # maçaneta
    return im

def make_cabideiro():
    w, h = 22, 46
    im, d = canvas(w, h)
    d.rectangle([10, 4, 11, h - 4], fill=WD)
    d.line([10, 4, 10, h - 4], fill=WL)
    d.rectangle([4, h - 4, 17, h - 2], fill=WD)
    d.ellipse([8, 0, 13, 5], fill=WM, outline=OUTL)
    # casaco, cachecol e chapéu pendurados
    d.polygon([(3, 8), (9, 7), (10, 28), (2, 30)], fill=(96, 120, 150, 255), outline=(44, 54, 70, 255))
    d.line([6, 10, 6, 27], fill=(70, 90, 118, 255))
    d.rectangle([12, 8, 15, 26], fill=(214, 80, 72, 255))
    for y in range(10, 26, 4):
        d.line([12, y, 15, y], fill=(246, 214, 92, 255))
    d.ellipse([12, 3, 21, 8], fill=(150, 112, 72, 255), outline=OUTL)
    d.rectangle([14, 1, 19, 5], fill=(150, 112, 72, 255), outline=OUTL)
    return im

def make_sapateira():
    w, h = 34, 22
    im, d = canvas(w, h)
    d.rectangle([0, 0, w - 1, h - 1], fill=OUTL)
    d.rectangle([1, 1, w - 2, h - 2], fill=WM)
    d.line([1, 1, w - 2, 1], fill=WL)
    d.rectangle([3, 9, w - 4, 10], fill=WD)
    shoes = [((70, 52, 40), 4), ((214, 80, 72), 13), ((240, 236, 222), 22)]
    for c, x in shoes:
        d.rectangle([x, 5, x + 6, 8], fill=c + (255,), outline=OUTL)
    for c, x in [((96, 120, 150), 6), ((120, 90, 60), 17)]:
        d.rectangle([x, 14, x + 8, 18], fill=c + (255,), outline=OUTL)
    return im

def make_banco_hall():
    w, h = 40, 18
    im, d = canvas(w, h)
    d.rectangle([2, 4, w - 3, 8], fill=OUTL)
    d.rectangle([3, 4, w - 4, 7], fill=WL)
    d.rectangle([4, 8, 6, h - 1], fill=WD)
    d.rectangle([w - 7, 8, w - 5, h - 1], fill=WD)
    d.rectangle([12, 0, 26, 4], fill=(150, 62, 60, 255), outline=(92, 48, 52, 255))   # almofadinha
    d.line([14, 2, 24, 2], fill=(206, 166, 98, 255))
    return im

def make_potinhos():
    """Pote de ração e de água do gato num tapetinho."""
    w, h = 26, 10
    im, d = canvas(w, h)
    d.rectangle([0, 3, w - 1, h - 1], fill=(206, 166, 98, 255), outline=(150, 104, 64, 255))
    d.ellipse([2, 1, 11, 7], fill=(214, 80, 72, 255), outline=OUTL)
    d.ellipse([4, 2, 9, 4], fill=(150, 96, 56, 255))
    d.ellipse([14, 1, 23, 7], fill=(96, 140, 206, 255), outline=OUTL)
    d.ellipse([16, 2, 21, 4], fill=(170, 210, 236, 255))
    return im

def make_ganchos():
    """Plaquinha de ganchos de chave na parede: um vazio, à espera."""
    w, h = 22, 14
    im, d = canvas(w, h)
    d.rectangle([0, 0, w - 1, 6], fill=OUTL)
    d.rectangle([1, 1, w - 2, 5], fill=WL)
    for x in (4, 10, 16):
        d.line([x, 6, x, 8], fill=(150, 150, 160, 255))
    # uma chavinha de casa no primeiro gancho; os outros vazios
    d.ellipse([2, 8, 6, 11], outline=(236, 204, 120, 255))
    d.line([4, 11, 4, 13], fill=(236, 204, 120, 255))
    return im

def make_guarda_chuva():
    w, h = 12, 26
    im, d = canvas(w, h)
    d.line([4, 0, 4, 14], fill=(70, 52, 40, 255))
    d.arc([2, -2, 6, 3], 180, 360, fill=(70, 52, 40, 255))
    d.polygon([(6, 2), (9, 2), (10, 14), (5, 14)], fill=(96, 140, 206, 255), outline=(44, 54, 70, 255))
    d.rectangle([1, 12, 10, h - 1], fill=(160, 150, 140, 255), outline=(70, 66, 64, 255))
    d.line([2, 15, 9, 15], fill=(200, 192, 182, 255))
    return im

def make_relogio():
    w, h = 14, 14
    im, d = canvas(w, h)
    d.ellipse([0, 0, 13, 13], fill=WM, outline=OUTL)
    d.ellipse([2, 2, 11, 11], fill=(236, 226, 206, 255))
    d.line([6, 6, 6, 3], fill=OUTL); d.line([6, 6, 9, 7], fill=OUTL)
    return im

def make_janelinha():
    w, h = 24, 22
    im, d = canvas(w, h)
    d.rectangle([0, 0, w - 1, h - 1], fill=OUTL)
    d.rectangle([1, 1, w - 2, h - 2], fill=WM)
    d.rectangle([3, 3, w - 4, h - 5], fill=(150, 200, 214, 255))
    d.rectangle([3, 12, w - 4, h - 5], fill=(110, 160, 110, 255))   # o quintal lá fora
    d.line([w // 2, 3, w // 2, h - 5], fill=WM); d.line([3, 9, w - 4, 9], fill=WM)
    d.rectangle([0, h - 4, w - 1, h - 1], fill=WL, outline=OUTL)     # parapeito
    d.rectangle([4, h - 8, 8, h - 4], fill=(214, 80, 72, 255))        # vasinho
    return im

for n, im in [('porta_fundos', make_porta_fundos()), ('cabideiro', make_cabideiro()), ('sapateira', make_sapateira()),
              ('banco_hall', make_banco_hall()), ('potinhos', make_potinhos()), ('ganchos', make_ganchos()),
              ('guarda_chuva', make_guarda_chuva()), ('relogio', make_relogio()), ('janelinha', make_janelinha())]:
    NEW[n] = im

for n, im in [('grade_ferro', make_grade()),
              ('estalagmite', make_stalagmite(12, 22, 1)), ('estalagmite2', make_stalagmite(8, 14, 2)),
              ('estalagmite3', make_stalagmite(16, 30, 3)),
              ('cristais', make_crystals((96, 140, 230), 1)), ('cristais_roxos', make_crystals((170, 110, 220), 2)),
              ('cogumelos_luz', make_mushrooms()), ('ossos', make_bones()), ('lampiao', make_lantern()),
              ('rocha', make_boulder(22, 16, 1)), ('rocha2', make_boulder(14, 10, 2)), ('rocha3', make_boulder(30, 20, 3)),
              ('brilho', make_glint()),
              ('varal', make_varal()), ('lenha', make_lenha()), ('regador', make_regador()),
              ('carrinho', make_carrinho()), ('capacho', gen.make_mat())]:
    NEW[n] = im

# Peças do gen.py que os fundos usam (as compradas).
FROM_GEN = ['poco', 'cerca', 'mudas', 'flores_verm', 'saco', 'flores_brancas', 'ferramentas', 'arvore', 'betula',
            'roseira', 'flores_azuis', 'aboboras', 'flores_amarelas', 'arvore_outono', 'cipreste', 'rabanetes',
            'macieira', 'banco', 'cerejeira', 'vaso_flor', 'morangos', 'cadeira', 'caixote', 'tomates', 'cenouras',
            'arbusto', 'arbusto_flor', 'arvore_seca', 'girassol', 'anao', 'repolhos', 'pedra', 'pedra2', 'pedra3',
            'pedra_musgo', 'pedregulho', 'pedra_pequena', 'tronco', 'janela', 'porta_casa', 'arvore_grande']
FP = {n: P[n] for n in FROM_GEN}
# As nossas de cenário (tools/cenario): todas, com o toco novo.
FP.update({n: P[n] for n in gen.CEN_KIND})

def write_pieces():
    W = sum(i.size[0] + 1 for i in NEW.values())
    H = max(i.size[1] for i in NEW.values())
    im = Image.new('RGBA', (W, H)); x = 0
    for n, p in NEW.items():
        im.alpha_composite(p, (x, 0))
        FP[n] = ('mapas/fundos-pecas.png', x, 0, p.size[0], p.size[1])
        x += p.size[0] + 1
    im.save(os.path.join(OUT, 'fundos-pecas.png'))
    gen._sheets['mapas/fundos-pecas.png'] = im
write_pieces()

NAMES = sorted(FP)
FIRST = 200001
def fog(n):
    return FIRST + NAMES.index(n)

def write_objs():
    s = ['<?xml version="1.0" encoding="UTF-8"?>',
         f'<tileset version="1.10" tiledversion="1.11.0" name="fundos-objetos" tilewidth="96" tileheight="128" tilecount="{len(NAMES)}" columns="0">',
         ' <grid orientation="orthogonal" width="1" height="1"/>']
    for i, n in enumerate(NAMES):
        src, x, y, w, h = FP[n]
        im = sheet(src)
        rel = src[len('mapas/'):] if src.startswith('mapas/') else '../' + src
        s.append(f' <tile id="{i}" x="{x}" y="{y}" width="{w}" height="{h}">\n  <properties>\n   <property name="nome" value="{n}"/>\n  </properties>\n  <image source="{rel}" width="{im.size[0]}" height="{im.size[1]}"/>\n </tile>')
    s.append('</tileset>')
    open(os.path.join(OUT, 'fundos-objetos.tsx'), 'w').write('\n'.join(s) + '\n')
write_objs()

def new_map(name, cols, rows, camera):
    m = Map(name, cols, rows, camera)
    m.objs_file, m.obj_first, m.og, m.pieces = 'fundos-objetos.tsx', FIRST, fog, FP
    return m

# --- Hall de entrada dos fundos ---------------------------------------------------
def hall():
    """Entre o quarto (esquerda) e o quintal (porta dos fundos, em cima à
    direita): parede e assoalho do corredor, tapete comprido igual."""
    m = new_map('hall', 26, 12, 0)
    tiles = sheet(gen.TILES)
    def tl(i):
        return tiles.crop(((i % 7) * 16, (i // 7) * 16, (i % 7) * 16 + 16, (i // 7) * 16 + 16))
    wall = [[7, 8], [14, 15], [21, 22], [28, 29]]
    for r in range(m.rows):
        for c in range(m.cols):
            m.stamp(tl(wall[r][c % 2] if r < 4 else 43), c * T, r * T)
    m.block(0, 0, m.W, 4 * T)
    W, H = m.W, m.H
    d = ImageDraw.Draw(m.ground)
    # Tapete do corredor, do quarto até a porta, virando para cima no fim.
    dx = W - 72                     # meio da porta dos fundos
    # Primeiro a borda escura do L inteiro, depois o vermelho, depois o
    # dourado: a curva fica sem emenda.
    for x0, y0, x1, y1 in [(0, 104, dx + 22, 151), (dx - 22, 66, dx + 22, 151)]:
        d.rectangle([x0, y0, x1, y1], fill=(92, 48, 52, 255))
    for x0, y0, x1, y1 in [(0, 107, dx + 19, 148), (dx - 19, 69, dx + 19, 148)]:
        d.rectangle([x0, y0, x1, y1], fill=(150, 62, 60, 255))
    gold = (206, 166, 98, 255)
    d.line([0, 111, dx - 15, 111], fill=gold)       # filete de dentro
    d.line([dx - 15, 73, dx - 15, 111], fill=gold)
    d.line([dx - 15, 73, dx + 15, 73], fill=gold)
    d.line([dx + 15, 73, dx + 15, 144], fill=gold)
    d.line([0, 144, dx + 15, 144], fill=gold)
    # quadradinhos: pela linha do meio até a curva e subindo até a porta
    for x in range(6, dx - 6, 12):
        d.rectangle([x, 124, x + 5, 129], fill=gold)
    for y in range(124, 78, -12):
        d.rectangle([dx - 3, y, dx + 2, y + 5], fill=gold)
    # Rodapé escuro e sombra da parede no chão.
    d.rectangle([0, 62, W, 63], fill=(70, 44, 34, 255))
    for k in range(3):
        a = np.array(m.ground)
        a[64 + k, :, :3] = (a[64 + k, :, :3] * (0.72 + 0.1 * k)).astype(np.uint8)
        m.ground = Image.fromarray(a)
    # Na parede: janelinha, relógio, ganchos de chave e a porta dos fundos.
    m.thing('janelinha', 60, 50, kind='parede')
    m.thing('janelinha', 230, 50, kind='parede')
    m.thing('relogio', 150, 34, kind='parede')
    m.thing('ganchos', dx - 46, 40, kind='parede')
    m.thing_c('porta_fundos', dx, 64, kind='parede')
    # Coisas no chão: perto da porta, tudo que se usa para sair.
    m.thing_c('cabideiro', dx + 36, 74, pe=6)
    m.thing_c('guarda_chuva', dx + 56, 76, pe=5)
    m.thing_c('sapateira', dx - 46, 80, pe=8)
    m.thing_c('banco_hall', 150, 82, pe=6)
    m.thing_c('vaso_flor', 104, 80, pe=6)
    m.thing_c('vaso_flor', W - 16, 150, pe=6)
    m.thing_c('potinhos', 40, 176, kind='tapete')
    m.thing('capacho', dx - 14, 80, kind='tapete')
    # Saídas: quarto (borda da esquerda) e a porta dos fundos.
    m.doors.append(('sala', 'de_hall', 0, 64, 8, H - 64))
    m.doors.append(('quintal', 'de_hall', dx - 12, 54, 24, 14))
    m.points.append(('de_sala', 24, 128))
    m.points.append(('entrada', 24, 128))
    m.points.append(('de_quintal', dx, 92))
    m.write()
    return m

# --- Quintal -------------------------------------------------------------------
PAL_QUINTAL = {0: ((84, 126, 90), (72, 112, 82), (98, 140, 98)),
               1: ((104, 142, 96), (90, 128, 88), (124, 158, 106)),
               2: ((96, 128, 90), (84, 116, 84), (112, 144, 100))}
STONE = (138, 132, 128)

def quintal():
    m = new_map('quintal', 56, 42, 288)
    W, H = m.W, m.H
    t = Terrain(W, H, 31)
    rr = random.Random(31)
    house_base = 168
    hx0, hx1 = 0, 352
    door = (176, house_base + 4)
    # O morro de pedra no canto de cima, à direita (com a caverna).
    hill = (t.blob(720, 70, 250, 170, 0.22, 7) | t.blob(880, 260, 110, 200, 0.2, 8)) & (np.mgrid[0:H, 0:W][1] > 400)
    t.height[hill] = 2
    t.stone |= ndimage.binary_dilation(hill, iterations=CLIFF + 2)
    # Baixada com laguinho embaixo.
    low = t.blob(560, 520, 130, 70, 0.25, 4)
    t.height[low] = 0
    t.grass(PAL_QUINTAL)
    # Trilhas: porta → varal → lenha / horta → laguinho (nada até a caverna).
    main = t.curve([door, (190, 250), (230, 320), (300, 380), (420, 430), (520, 470)])
    lenha = t.curve([(230, 320), (330, 280), (420, 260)])
    horta = t.curve([(300, 380), (250, 450), (220, 520)])
    path = t.route(main, 24) | t.route(lenha, 18) | t.route(horta, 18)
    t.paint_path(path, *DIRT)
    t.stairs = path.copy()
    big_pond(t, 580, 540, 70, 34, 12)
    t.cliffs(EARTH, (150, 184, 124), stone_col=STONE)
    # A boca da caverna: na parede do morro, no ponto mais baixo perto de x=700.
    mx = 700
    col = np.nonzero(t.face[:, mx])[0]
    f0, f1 = int(col.min()), int(col.max())
    im = Image.fromarray(t.img)
    d = ImageDraw.Draw(im)
    top = f0 - 12
    d.ellipse([mx - 24, top - 2, mx + 24, f1 + 30], fill=(58, 54, 60))          # moldura de pedra
    d.ellipse([mx - 21, top, mx + 21, f1 + 26], fill=(92, 86, 90))
    d.ellipse([mx - 18, top + 3, mx + 18, f1 + 24], fill=(16, 14, 20))          # o escuro
    d.ellipse([mx - 12, top + 9, mx + 12, f1 + 24], fill=(6, 6, 10))
    im_a = np.array(im)
    # corta o que passou do chão (a boca acaba na linha de baixo da parede)
    im_a[f1 + 1:f1 + 32, mx - 26:mx + 27] = t.img[f1 + 1:f1 + 32, mx - 26:mx + 27]
    # chão de terra batida entrando
    d = ImageDraw.Draw(im := Image.fromarray(im_a))
    d.rectangle([mx - 16, f1 - 3, mx + 16, f1], fill=(70, 60, 56))
    # pedras na beirada e trepadeiras penduradas por cima
    for a in range(0, 181, 18):
        x = mx + math.cos(math.radians(180 + a)) * 22
        y = (top + 14) + math.sin(math.radians(180 + a)) * 15
        d.ellipse([x - 3, y - 2, x + 3, y + 2], fill=(150, 144, 138), outline=(50, 46, 50))
    for x in range(mx - 20, mx + 21, 3):
        L = rr.randrange(4, 15)
        for j in range(L):
            d.point([(x, top + 1 + j)], fill=(62, 110, 66) if j % 4 else (96, 150, 84))
    t.img = np.array(im)
    # Casa (a parede dos fundos): telhado e parede da folha Sun City.
    sun = sheet(SUN)
    def sc(c, r):
        return sun.crop((c * 32, r * 32, c * 32 + 32, r * 32 + 32))
    im = Image.fromarray(t.img)
    for x in range(hx0, hx1, 32):
        for r in range(4):
            im.alpha_composite(sc(3, r), (x, 24 + r * 24))
        im.alpha_composite(sc(6, 5), (x, house_base - 48))
        im.alpha_composite(sc(6, 6), (x, house_base - 32))
    t.img = np.array(im)
    t.blocked[:house_base - 2, hx0:hx1] = True
    for wx in (40, 260):
        m.thing('janela', wx, house_base - 16, kind='parede')
    m.thing_c('porta_casa', door[0], house_base + 2, kind='parede')
    m.thing('capacho', door[0] - 14, house_base + 12, kind='tapete')
    # Mata em volta: na beirada de baixo e dos lados, e em cima do morro.
    yy, xx = np.mgrid[0:H, 0:W]
    ring = (xx < 60) | (xx > W - 70) | (yy > H - 90) | ((yy < 40) & (xx > 360))
    keep = path.copy()
    keep[:house_base + 30, :hx1 + 20] = True
    keep[f0 - 30:f1 + 60, mx - 70:mx + 70] = True           # a frente da caverna fica livre
    keep |= ndimage.binary_dilation(t.water, iterations=10)
    keep |= ndimage.binary_dilation(t.face, iterations=6) & ~hill
    on_hill = ndimage.binary_erosion(hill, iterations=26)
    plant_woods(t, (ring | on_hill) & ~keep, keep, 9, r=22)
    # Detalhes miúdos por todo lado (denso como o jardim).
    free = ~path & ~t.water & ~t.face & ~t.blocked
    t.details(free & (t.height < 2), density=2.4)
    t.details(free & hill, density=1.2)
    # Varal, lenha, toco com machado, carrinho, regador.
    m.thing_c('varal', 250, 330, pe=4)
    m.thing_c('lenha', 312, house_base + 26, pe=10)
    m.thing_c('lenha', 360, house_base + 40, pe=10)
    m.thing_c('toco', 400, 290, pe=8)
    m.thing_c('carrinho', 150, 300, pe=8)
    m.thing_c('regador', 214, 430, pe=6)
    m.thing_c('ferramentas', 96, house_base + 24, pe=6)
    m.thing_c('saco', 70, house_base + 30, pe=6)
    m.thing_c('caixote', 120, house_base + 34, pe=6)
    m.thing_c('vaso_flor', 150, house_base + 20, pe=6)
    m.thing_c('vaso_flor', 206, house_base + 20, pe=6)
    m.thing_c('poco', 470, 370, pe=10)
    m.thing_c('cadeira', 520, 430, pe=6)
    m.thing_c('banco', 650, 470, pe=8)
    # Horta pequena, meio largada.
    for j, n in enumerate(['rabanetes', 'cenouras', 'repolhos', 'morangos']):
        for i in range(4):
            if rr.random() < 0.85:
                m.thing(n, 110 + i * 26 + (j % 2) * 6, 470 + j * 22, pe=8)
    m.thing_c('mudas', 230, 560, pe=6)
    # Árvores soltas (o gato passa atrás).
    for n, x, y in [('macieira', 90, 380), ('arvore_outono', 430, 560), ('cerejeira', 520, 300),
                    ('betula', 360, 480), ('arvore', 620, 380), ('cipreste', 300, 240)]:
        m.thing_c(n, x, y, pe=7)
    # A caverna meio escondida: moitas e pedras na frente, um anão de
    # jardim esquecido olhando para ela.
    for n, x, y in [('arbusto', mx - 46, f1 + 22), ('arbusto_flor', mx + 44, f1 + 18), ('arbusto', mx + 30, f1 + 40),
                    ('pedra_musgo', mx - 34, f1 + 44), ('pedra_pequena', mx + 8, f1 + 50)]:
        m.thing_c(n, x, y, pe=8 if 'pedra' not in n else 10)
    m.thing_c('anao', mx - 90, f1 + 70, pe=6)
    # Moitas, pedras e flores soltas pelo resto.
    loose = free & (t.height == 1) & ~ndimage.binary_dilation(path, iterations=6) & ~keep
    scatter(m, t, loose & ~ring, ['arbusto', 'arbusto_flor', 'flores_verm', 'flores_amarelas', 'flores_azuis',
                                   'flores_brancas', 'roseira', 'girassol', 'pedra_pequena', 'pedra3', 'arbusto_v',
                                   'arbusto_flor_v', 'roseira_v', 'pedra_media'], 46, 5,
            keep=t.blocked)
    # Flores do campo, capim e miudezas (o gato passa por dentro).
    gen.enfeitar(m, t, loose, 51, r=30, mix=(0.45, 0.35, 0.2, 0.0))
    m.ground = Image.fromarray(t.img)
    m.block(0, 0, W, 8); m.block(0, H - 8, W, H); m.block(0, 0, 8, H); m.block(W - 8, 0, W, H)
    terrain_solid(t, m)
    # A boca fica aberta até o fundo; a pedra em volta, não.
    m.free(mx - 12, top + 6, mx + 12, f1 + 4)
    # Portas e pontos.
    m.doors.append(('hall', 'de_quintal', door[0] - 14, house_base - 6, 28, 10))
    m.doors.append(('caverna', 'de_quintal', mx - 12, top + 4, 24, f1 - top - 10))
    m.points.append(('de_hall', door[0], house_base + 24))
    m.points.append(('entrada', door[0], house_base + 24))
    m.points.append(('de_caverna', mx, f1 + 16))
    m.highs = getattr(t, 'highs', [])
    m.write()
    return m

# --- Caverna -------------------------------------------------------------------
PAL_CAVE = {1: ((62, 58, 70), (52, 49, 60), (74, 70, 82)),
            2: ((34, 31, 40), (28, 26, 34), (42, 39, 48))}
ROCK = (88, 80, 96)

def cave_details(t, where, density=1.0):
    """Rachaduras, cascalho, poças e musgo no chão de pedra."""
    im = Image.fromarray(t.img)
    d = ImageDraw.Draw(im)
    rr = t.rnd
    ys, xs = np.nonzero(where)
    n = int(where.sum() / 700 * density)
    for _ in range(n):
        i = rr.randrange(len(xs))
        x, y = int(xs[i]), int(ys[i])
        k = rr.random()
        if k < 0.35:                # rachadura
            px, py = x, y
            for _ in range(rr.randrange(3, 8)):
                nx, ny = px + rr.randrange(-3, 4), py + rr.randrange(-2, 3)
                d.line([px, py, nx, ny], fill=(36, 33, 42))
                px, py = nx, ny
        elif k < 0.7:               # cascalho
            for _ in range(rr.randrange(2, 6)):
                fx, fy = x + rr.randrange(-6, 7), y + rr.randrange(-4, 5)
                d.rectangle([fx, fy, fx + 1, fy], fill=(96, 90, 104))
                d.point([(fx, fy + 1), (fx + 1, fy + 1)], fill=(34, 31, 40))
        elif k < 0.76:              # pocinha (poucas, de tamanhos diferentes)
            a, b = rr.randrange(2, 8), rr.randrange(1, 3)
            d.ellipse([x - a, y - b, x + a + rr.randrange(3), y + b], fill=(44, 52, 70))
            d.line([x - a + 1, y - b, x + a - 1, y - b], fill=(34, 31, 40))
            d.point([(x - a // 2, y)], fill=(110, 130, 160))
        else:                       # musgo
            for _ in range(rr.randrange(3, 7)):
                fx, fy = x + rr.randrange(-5, 6), y + rr.randrange(-3, 4)
                d.point([(fx, fy)], fill=rr.choice([(60, 86, 66), (72, 100, 72), (52, 74, 60)]))
    t.img = np.array(im)

def caverna():
    m = new_map('caverna', 50, 46, 288)
    W, H = m.W, m.H
    t = Terrain(W, H, 51)
    rr = random.Random(51)
    floor = np.zeros((H, W), bool)
    # Entrada embaixo → salão do lago → túnel torto → salão das colunas →
    # corredor estreito com a grade (e o escuro depois dela). Um recanto à
    # esquerda com cristais e ossos.
    entrance = (400, H + 20)
    halls = t.blob(370, 560, 160, 86, 0.28, 1) | t.blob(430, 250, 170, 74, 0.3, 2) | t.blob(160, 400, 90, 60, 0.3, 3)
    tunnels = t.route(t.curve([entrance, (392, 680), (380, 620)]), 84, wobble=6)
    tunnels |= t.route(t.curve([(440, 520), (520, 450), (566, 380), (530, 320), (480, 290)]), 84, wobble=6)
    tunnels |= t.route(t.curve([(290, 250), (210, 300), (170, 370)]), 76, wobble=5)
    tunnels |= t.route(t.curve([(430, 210), (434, 160), (432, 110)]), 80, wobble=3)
    tunnels |= t.route(t.curve([(432, 110), (436, 60), (430, -20)]), 50, wobble=3)
    floor |= halls | tunnels
    floor = ndimage.binary_opening(floor, iterations=2)
    t.height[:] = 2
    t.height[floor] = 1
    t.stone[:] = True
    t.grass(PAL_CAVE)
    # Lago escuro no primeiro salão.
    pond = t.blob(290, 590, 70, 30, 0.25, 9) & floor
    t.water |= pond
    t.img[pond, :3] = (30, 44, 66)
    t.img[ndimage.binary_erosion(pond, iterations=6), :3] = (24, 36, 56)
    edge = pond & ~ndimage.binary_erosion(pond)
    t.img[edge, :3] = (86, 80, 96)
    t.cliffs(ROCK, (70, 64, 78), outline=(16, 14, 20), stone_col=ROCK, natural=True)
    walk = floor & ~t.face & ~t.water
    cave_details(t, walk, 2.6)
    # Teto: a rocha de cima é só sombra (com pontinhos de mineral).
    top = t.height == 2
    ys, xs = np.nonzero(top)
    for i in rr.sample(range(len(xs)), len(xs) // 260):
        t.img[ys[i], xs[i], :3] = rr.choice([(60, 56, 70), (74, 70, 96), (90, 120, 150)])
    # A grade: no corredor estreito de cima. Atrás dela, o corredor some no escuro.
    gx, gy = 432, 132
    m.thing_c('grade_ferro', gx, gy, pe=4)
    m.block(gx - 36, gy - 12, gx + 36, gy + 2)
    t.img[:gy - 50, gx - 40:gx + 40][floor[:gy - 50, gx - 40:gx + 40], :3] = (22, 20, 28)
    m.thing_c('brilho', gx + 6, 58)
    m.thing_c('ossos', gx - 14, 84)
    # Estalagmites, rochas, cristais, cogumelos e ossos pelos salões.
    near_wall = walk & ndimage.binary_dilation(~floor | t.face, iterations=14) & ~ndimage.binary_dilation(~floor | t.face, iterations=3)
    near_wall &= halls & ~ndimage.binary_dilation(tunnels & ~halls, iterations=10)
    near_wall[:gy + 40, gx - 60:gx + 60] = False
    near_wall[H - 120:, :] &= False
    pts = t.poisson(near_wall, 22, tries=8000, seed=3)
    for x, y in pts:
        n = rr.choice(['estalagmite', 'estalagmite2', 'estalagmite3', 'rocha', 'rocha2', 'rocha3', 'estalagmite2'])
        m.thing_c(n, x, y + 2, pe=6 if 'esta' in n else 8)
        if 'esta' in n and rr.random() < 0.5:      # em touceiras
            m.thing_c('estalagmite2', x + rr.choice([-9, 9]), y + 5, pe=6)
    # No meio dos salões, só pedrinhas soltas (o caminho fica livre).
    mid = walk & ~ndimage.binary_dilation(~floor | t.face, iterations=24)
    mid &= halls
    mid[H - 120:, :] = False
    mid[:gy + 40, :] = False
    for x, y in t.poisson(mid, 58, tries=3000, seed=4):
        m.thing_c(rr.choice(['rocha2', 'rocha2', 'estalagmite2']), x, y + 2, pe=6)
    light = []
    for (x, y, n) in [(140, 380, 'cristais'), (176, 420, 'cristais_roxos'), (120, 418, 'cristais'),
                      (560, 240, 'cristais_roxos'), (300, 230, 'cogumelos_luz'), (520, 600, 'cogumelos_luz'),
                      (220, 560, 'cogumelos_luz'), (500, 330, 'cristais')]:
        if not walk[y, x]:
            c = np.argwhere(walk)
            j = np.argmin((c[:, 0] - y) ** 2 + (c[:, 1] - x) ** 2)
            y, x = int(c[j][0]), int(c[j][1])
        m.thing_c(n, x, y + 2, pe=4)
        light.append((x, y - 6, 28 if 'cristais' in n else 22))
    # Alguém já veio até aqui: lampião apagado e um caixote, no salão de cima.
    m.thing_c('lampiao', 352, 226, pe=4)
    m.thing_c('caixote', 520, 232, pe=6)
    m.thing_c('ossos', 190, 390, pe=3)
    m.thing_c('ossos', 470, 520, pe=3)
    m.ground = Image.fromarray(t.img)
    m.block(0, 0, W, 8); m.block(0, 0, 8, H); m.block(W - 8, 0, W, H)
    terrain_solid(t, m)
    fb = floor[:m.rows * T, :m.cols * T].reshape(m.rows, T, m.cols, T).mean(axis=(1, 3))
    m.solid |= fb < 0.5
    m.free(entrance[0] - 26, H - 40, entrance[0] + 26, H)
    m.block(gx - 36, 0, gx + 36, gy + 2)
    # Portas, chegada e luzes (`luz_<raio>`: o jogo clareia em volta).
    m.doors.append(('quintal', 'de_caverna', entrance[0] - 26, H - 8, 52, 8))
    m.doors.append(('caverna_funda', 'de_caverna', gx - 30, gy + 2, 60, 20))
    m.points.append(('de_quintal', entrance[0], H - 34))
    m.points.append(('entrada', entrance[0], H - 34))
    m.points.append(('luz_110', entrance[0], H + 30))
    m.points.append(('luz_12', gx + 9, 55))
    for x, y, r in light:
        m.points.append((f'luz_{r}', x, y))
    m.write()
    return m

if __name__ == '__main__':
    hall()
    quintal()
    caverna()
