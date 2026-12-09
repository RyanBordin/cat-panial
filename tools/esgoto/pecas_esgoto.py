# Peças do esgoto de Rivera (todas desenhadas aqui, nada do pixelartpack):
# lixo, barris, caixotes, canos, a escada de mão que sobe pra rua, os
# barracos e a fogueira da Vila do Cano, as máquinas e as caminhas do
# esconderijo da gangue dos gatos. As de caverna vêm da masmorra.
import math, os, random, sys
from PIL import Image, ImageDraw

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(AQUI, '..', 'mundo'))
from terreno import shade  # noqa: E402
import importlib.util  # noqa: E402
_spec = importlib.util.spec_from_file_location('pecas_masmorra', os.path.join(AQUI, '..', 'masmorra', 'pecas.py'))
cav = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(cav)
canvas, contorno = cav.canvas, cav.contorno

OUT = (30, 26, 34, 255)


def rgba(c, a=255):
    return tuple(int(v) for v in c) + (a,)


def escada_mao():
    """Escada de ferro chumbada no chão, subindo para a tampa do bueiro."""
    w, h = 18, 44
    im, d = canvas(w, h)
    F, Fd, Fl = (96, 92, 100), (54, 50, 58), (150, 146, 156)
    for x in (2, 14):
        d.rectangle([x, 0, x + 1, h - 1], fill=rgba(F))
        d.point([(x, y) for y in range(0, h, 3)], fill=rgba(Fl))
    for y in range(4, h - 2, 6):
        d.rectangle([3, y, 14, y + 1], fill=rgba(F))
        d.line([3, y, 14, y], fill=rgba(Fl))
    # facho de luz descendo pela escada
    return contorno(im, (20, 18, 24, 255))


def barril(seed=0, cor=(120, 76, 46)):
    w, h = 16, 20
    im, d = canvas(w, h)
    rr = random.Random(seed)
    d.rectangle([1, 3, w - 2, h - 2], fill=rgba(cor))
    d.ellipse([1, 0, w - 2, 6], fill=rgba(shade(cor, 0.7)))
    d.ellipse([3, 1, w - 4, 5], fill=rgba(shade(cor, 0.5)))
    for y in (6, h - 6):
        d.line([1, y, w - 2, y], fill=rgba((70, 66, 70)))
    d.line([3, 7, 3, h - 4], fill=rgba(shade(cor, 1.3)))
    if rr.random() < 0.5:   # ferrugem / musgo
        d.point([(rr.randrange(4, 12), rr.randrange(8, 16)) for _ in range(4)], fill=rgba((80, 100, 60)))
    return contorno(im)


def tambor(seed=0):
    """Tambor de metal enferrujado (esconderijo / indústria)."""
    w, h = 16, 22
    im, d = canvas(w, h)
    rr = random.Random(seed)
    c = rr.choice([(80, 110, 120), (150, 70, 50), (170, 140, 60)])
    d.rectangle([1, 3, w - 2, h - 2], fill=rgba(c))
    d.ellipse([1, 0, w - 2, 6], fill=rgba(shade(c, 0.6)))
    for y in (7, 14):
        d.line([1, y, w - 2, y], fill=rgba(shade(c, 0.55)))
    d.line([3, 7, 3, h - 4], fill=rgba(shade(c, 1.35)))
    for _ in range(6):
        d.point([(rr.randrange(2, 14), rr.randrange(5, 20))], fill=rgba((130, 80, 50)))
    return contorno(im)


def caixote(w=20, h=18, seed=0):
    im, d = canvas(w, h)
    c = (150, 110, 70)
    d.rectangle([0, 4, w - 1, h - 1], fill=rgba(c))
    d.rectangle([0, 0, w - 1, 4], fill=rgba(shade(c, 1.2)))
    for x in (0, w - 1):
        d.line([x, 4, x, h - 1], fill=rgba(shade(c, 0.6)))
    d.line([0, 4, w - 1, h - 1], fill=rgba(shade(c, 0.7)))
    d.line([0, 10, w - 1, 10], fill=rgba(shade(c, 0.75)))
    return contorno(im)


def saco_lixo(seed=0):
    w, h = 16, 14
    im, d = canvas(w, h)
    rr = random.Random(seed)
    c = rr.choice([(46, 50, 56), (60, 66, 50), (70, 60, 50)])
    d.ellipse([1, 3, w - 2, h - 1], fill=rgba(c))
    d.polygon([(6, 4), (10, 4), (9, 0), (7, 0)], fill=rgba(c))
    d.point([(4, 6), (5, 7), (10, 6)], fill=rgba(shade(c, 1.8)))
    return contorno(im)


def lixo(seed=0):
    """Montinho de lixo no chão (deita no chão)."""
    w, h = 26, 12
    im, d = canvas(w, h)
    rr = random.Random(seed)
    for _ in range(14):
        x, y = rr.randrange(1, w - 4), rr.randrange(2, h - 2)
        c = rr.choice([(90, 80, 60), (120, 110, 90), (60, 90, 60), (170, 160, 130), (140, 60, 50), (70, 70, 90)])
        if rr.random() < 0.5:
            d.rectangle([x, y, x + rr.randrange(1, 4), y + 1], fill=rgba(c))
        else:
            d.point([(x, y), (x + 1, y)], fill=rgba(c))
            d.point([(x, y + 1)], fill=rgba(shade(c, 0.5)))
    return im


def poca(seed=0, cor=(60, 80, 60)):
    w, h = 24, 10
    im, d = canvas(w, h)
    d.ellipse([0, 1, w - 1, h - 1], fill=rgba(cor, 220))
    d.line([5, 3, 12, 3], fill=rgba(shade(cor, 1.6), 220))
    return im


def cano(w=40, seed=0):
    """Cano velho largado no chão."""
    h = 12
    im, d = canvas(w, h)
    c = (110, 104, 96)
    d.rectangle([0, 3, w - 5, 9], fill=rgba(c))
    d.line([0, 4, w - 5, 4], fill=rgba(shade(c, 1.3)))
    d.line([0, 8, w - 5, 8], fill=rgba(shade(c, 0.6)))
    d.rectangle([w - 6, 1, w - 1, 11], fill=rgba(shade(c, 0.85)))
    d.ellipse([w - 5, 3, w - 2, 9], fill=rgba((26, 24, 28)))
    return contorno(im)


def fogueira():
    w, h = 22, 22
    im, d = canvas(w, h)
    for i, c in enumerate([(110, 70, 40), (90, 56, 34)]):
        d.line([2, 19 - i, 19, 15 + i], fill=rgba(c), width=3)
        d.line([2, 15 + i, 19, 19 - i], fill=rgba(c), width=3)
    for (x, y, r, c) in [(11, 12, 6, (230, 90, 40)), (11, 10, 4, (250, 170, 60)), (11, 9, 2, (255, 240, 170))]:
        d.polygon([(x - r, y + 4), (x + r, y + 4), (x + 1, y - r - 4), (x - 1, y - r - 2)], fill=rgba(c))
    for i in range(7):
        a = i / 7 * math.tau
        d.ellipse([11 + math.cos(a) * 9 - 2, 18 + math.sin(a) * 3 - 2, 11 + math.cos(a) * 9 + 2, 18 + math.sin(a) * 3 + 1],
                  fill=rgba((90, 86, 92)), outline=OUT)
    return im


def barraco(seed=0):
    """Barraco de tábuas e lona da Vila do Cano."""
    rr = random.Random(seed)
    w, h = 56, 46
    im, d = canvas(w, h)
    madeira = rr.choice([(130, 92, 60), (112, 84, 62), (140, 110, 74)])
    lona = rr.choice([(70, 100, 140), (150, 70, 60), (90, 120, 70), (170, 140, 80)])
    # paredes de tábua
    for x in range(2, w - 2, 6):
        c = shade(madeira, rr.uniform(0.8, 1.15))
        d.rectangle([x, 16 + rr.randrange(0, 3), x + 5, h - 1], fill=rgba(c))
        d.line([x, 18, x, h - 1], fill=rgba(shade(madeira, 0.6)))
    # porta (pano)
    d.rectangle([22, 26, 34, h - 1], fill=rgba((34, 28, 30)))
    d.rectangle([22, 26, 34, 32], fill=rgba(shade(lona, 0.9)))
    # telhado de lona torto
    d.polygon([(0, 18), (w - 1, 14), (w - 4, 4), (6, 8)], fill=rgba(lona))
    d.line([(6, 8), (w - 4, 4)], fill=rgba(shade(lona, 1.3)))
    for x in range(8, w - 6, 9):
        d.line([(x, 8 - (x * 4) // w), (x - 2, 17 - (x * 4) // w)], fill=rgba(shade(lona, 0.75)))
    # remendo
    d.rectangle([40, 30, 48, 36], fill=rgba(shade(lona, 0.8)))
    return contorno(im)


def colchao(seed=0):
    w, h = 30, 14
    im, d = canvas(w, h)
    c = random.Random(seed).choice([(150, 140, 110), (120, 120, 140), (160, 120, 100)])
    d.rectangle([0, 2, w - 1, h - 1], fill=rgba(c))
    d.rectangle([1, 3, 8, 8], fill=rgba(shade(c, 1.2)))
    d.line([0, h - 2, w - 1, h - 2], fill=rgba(shade(c, 0.6)))
    d.point([(14, 6), (20, 9), (24, 5)], fill=rgba(shade(c, 0.7)))
    return contorno(im)


def panela():
    w, h = 12, 10
    im, d = canvas(w, h)
    d.rectangle([1, 3, 10, 9], fill=rgba((80, 80, 86)))
    d.ellipse([1, 1, 10, 5], fill=rgba((40, 40, 44)))
    d.line([0, 4, 11, 4], fill=rgba((130, 130, 136)))
    return contorno(im)


def maquina(seed=0):
    """Máquina velha da fábrica (prensa / caldeira), grande."""
    rr = random.Random(seed)
    w, h = 54, 50
    im, d = canvas(w, h)
    c = rr.choice([(92, 104, 96), (110, 96, 80), (96, 96, 110)])
    d.rectangle([2, 14, w - 3, h - 1], fill=rgba(c))
    d.rectangle([2, 14, w - 3, 18], fill=rgba(shade(c, 1.25)))
    d.rectangle([8, 0, 18, 14], fill=rgba(shade(c, 0.85)))           # chaminé
    d.rectangle([8, 0, 18, 2], fill=rgba(shade(c, 0.6)))
    d.ellipse([28, 22, 46, 40], fill=rgba((70, 66, 64)), outline=OUT)  # roda
    for i in range(6):
        a = i / 6 * math.tau
        d.line([37, 31, 37 + math.cos(a) * 8, 31 + math.sin(a) * 8], fill=rgba((120, 116, 110)))
    d.rectangle([7, 24, 20, 34], fill=rgba((40, 40, 44)))             # painel
    d.point([(10, 27), (14, 27), (17, 30)], fill=rgba((200, 80, 60)))
    for x in range(4, w - 4, 8):
        d.point([(x, 20), (x, h - 4)], fill=rgba(shade(c, 1.5)))      # rebites
    for _ in range(18):
        d.point([(rr.randrange(3, w - 3), rr.randrange(16, h - 1))], fill=rgba((130, 80, 50)))
    return contorno(im)


def engrenagem(seed=0):
    w = h = 18
    im, d = canvas(w, h)
    c = (110, 100, 90)
    for i in range(8):
        a = i / 8 * math.tau
        d.rectangle([9 + math.cos(a) * 7 - 1, 9 + math.sin(a) * 5 - 1, 9 + math.cos(a) * 7 + 1, 9 + math.sin(a) * 5 + 1], fill=rgba(c))
    d.ellipse([3, 4, 15, 14], fill=rgba(c), outline=rgba(shade(c, 0.6)))
    d.ellipse([7, 7, 11, 11], fill=rgba((40, 36, 40)))
    return im


def caminha(seed=0):
    """Caixa de papelão com paninho: cama de gato da gangue."""
    rr = random.Random(seed)
    w, h = 26, 18
    im, d = canvas(w, h)
    c = (170, 130, 80)
    pano = rr.choice([(200, 80, 80), (80, 130, 200), (220, 190, 90), (120, 180, 120), (190, 120, 190)])
    d.rectangle([0, 5, w - 1, h - 1], fill=rgba(c))
    d.rectangle([2, 4, w - 3, 10], fill=rgba(shade(c, 0.55)))
    d.ellipse([3, 4, w - 4, 11], fill=rgba(pano))
    d.line([5, 6, 12, 6], fill=rgba(shade(pano, 1.3)))
    d.polygon([(0, 5), (4, 0), (6, 5)], fill=rgba(shade(c, 1.15)))       # aba
    d.polygon([(w - 1, 5), (w - 5, 0), (w - 7, 5)], fill=rgba(shade(c, 1.15)))
    return contorno(im)


def tigela(seed=0):
    w, h = 12, 7
    im, d = canvas(w, h)
    c = random.Random(seed).choice([(200, 70, 70), (70, 120, 200), (230, 200, 90)])
    d.ellipse([0, 1, w - 1, h - 1], fill=rgba(c), outline=OUT)
    d.ellipse([2, 1, w - 3, 3], fill=rgba((150, 110, 80) if seed % 2 else (140, 170, 200)))
    return im


def espinha():
    """Espinha de peixe (o lanche da gangue)."""
    w, h = 16, 7
    im, d = canvas(w, h)
    B = (220, 214, 196, 255)
    d.line([2, 3, 12, 3], fill=B)
    for x in range(4, 12, 2):
        d.line([x, 1, x, 5], fill=B)
    d.polygon([(12, 3), (15, 0), (15, 6)], fill=B)
    d.ellipse([0, 2, 3, 4], fill=B)
    return im


def pilar(h=46):
    w = 18
    im, d = canvas(w, h)
    c = (96, 90, 92)
    d.rectangle([2, 0, w - 3, h - 1], fill=rgba(c))
    d.line([3, 0, 3, h - 1], fill=rgba(shade(c, 1.3)))
    d.line([w - 4, 0, w - 4, h - 1], fill=rgba(shade(c, 0.65)))
    for y in range(6, h, 8):
        d.line([2, y, w - 3, y], fill=rgba(shade(c, 0.8)))
    d.rectangle([0, h - 5, w - 1, h - 1], fill=rgba(shade(c, 0.85)))
    return contorno(im)


def lampiao():
    w, h = 10, 16
    im, d = canvas(w, h)
    d.rectangle([2, 4, 7, 13], fill=rgba((250, 210, 120)))
    d.rectangle([1, 2, 8, 3], fill=rgba((60, 56, 50)))
    d.rectangle([1, 14, 8, 15], fill=rgba((60, 56, 50)))
    d.line([4, 0, 5, 0], fill=rgba((60, 56, 50)))
    d.point([(4, 7)], fill=rgba((255, 250, 220)))
    return contorno(im)


def grade_canal():
    """Grade de ferro atravessando o canal (enfeite, deita no chão)."""
    w, h = 32, 32
    im, d = canvas(w, h)
    for x in range(1, w, 5):
        d.line([x, 0, x, h - 1], fill=rgba((70, 70, 78)))
        d.point([(x, y) for y in range(0, h, 4)], fill=rgba((120, 120, 128)))
    return im


def placa_prefeitura():
    w, h = 26, 22
    im, d = canvas(w, h)
    d.rectangle([0, 0, w - 1, 13], fill=rgba((180, 150, 80)))
    d.rectangle([2, 2, w - 3, 11], fill=rgba((120, 90, 50)))
    for x in range(5, w - 5, 4):
        d.line([x, 6, x + 2, 6], fill=rgba((220, 200, 140)))
    d.rectangle([11, 14, 14, h - 1], fill=rgba((80, 70, 60)))
    return contorno(im)


def arquivo():
    """Arquivo de gavetas do esgoto da prefeitura."""
    w, h = 22, 34
    im, d = canvas(w, h)
    c = (110, 120, 110)
    d.rectangle([0, 0, w - 1, h - 1], fill=rgba(c))
    for y in range(3, h - 2, 8):
        d.rectangle([2, y, w - 3, y + 6], fill=rgba(shade(c, 0.85)))
        d.line([8, y + 3, 13, y + 3], fill=rgba((200, 190, 150)))
    d.line([1, 0, 1, h - 1], fill=rgba(shade(c, 1.3)))
    return contorno(im)


def papeis(seed=0):
    w, h = 24, 12
    im, d = canvas(w, h)
    rr = random.Random(seed)
    for _ in range(6):
        x, y = rr.randrange(0, w - 7), rr.randrange(0, h - 5)
        d.rectangle([x, y, x + 6, y + 4], fill=rgba((230, 224, 200)), outline=rgba((150, 140, 120)))
        d.line([x + 1, y + 2, x + 5, y + 2], fill=rgba((120, 120, 140)))
    return im


def osso_rato():
    w, h = 10, 6
    im, d = canvas(w, h)
    d.line([1, 3, 8, 3], fill=(220, 214, 196, 255))
    d.point([(0, 2), (0, 4), (9, 2), (9, 4)], fill=(220, 214, 196, 255))
    return im


def tampa_bueiro():
    """Tampa de ferro do bueiro, na rua de Rivera (deita no chão)."""
    w, h = 24, 14
    im, d = canvas(w, h)
    d.ellipse([0, 0, w - 1, h - 1], fill=rgba((40, 40, 46)))
    d.ellipse([1, 0, w - 2, h - 2], fill=rgba((92, 92, 100)))
    for y in range(3, h - 3, 3):
        d.line([4, y, w - 5, y], fill=rgba((62, 62, 70)))
    d.line([6, 2, w - 7, 2], fill=rgba((140, 140, 150)))
    d.rectangle([10, 5, 13, 7], fill=rgba((40, 40, 46)))
    return im


def grade_bueiro():
    """Grade quadrada de escoamento (deita no chão)."""
    w, h = 22, 16
    im, d = canvas(w, h)
    d.rectangle([0, 0, w - 1, h - 1], fill=rgba((30, 30, 34)))
    d.rectangle([1, 1, w - 2, h - 2], fill=rgba((14, 14, 18)))
    for x in range(3, w - 2, 4):
        d.line([x, 1, x, h - 2], fill=rgba((96, 96, 104)))
    d.line([1, 1, w - 2, 1], fill=rgba((130, 130, 140)))
    return im


def janela_porao():
    """Janelinha quebrada do porão do galpão: só um gato passa."""
    w, h = 24, 14
    im, d = canvas(w, h)
    d.rectangle([0, 0, w - 1, h - 1], fill=rgba((70, 60, 50)))
    d.rectangle([2, 2, w - 3, h - 3], fill=rgba((12, 12, 16)))
    d.polygon([(2, 2), (9, 2), (4, 7)], fill=rgba((150, 180, 190)))
    d.polygon([(w - 3, h - 3), (w - 9, h - 3), (w - 3, 6)], fill=rgba((130, 160, 170)))
    return contorno(im)


# Nome, imagem, pé (-1 deita no chão, 0 livre), luz, onde vai, peso
# (onde: g = galeria, c = caverna, v = Vila do Cano, f = fábrica/gangue,
#        p = prefeitura, - = só posto à mão)
PECAS = []


def peca(nome, im, pe, luz=0, onde='g', peso=1.0):
    PECAS.append((nome, im, pe, luz, onde, peso))


def todas():
    if PECAS:
        return PECAS
    peca('escada_mao', escada_mao(), 0, onde='-')
    peca('tampa_bueiro', tampa_bueiro(), -1, onde='-')
    peca('grade_bueiro', grade_bueiro(), -1, onde='-')
    peca('janela_porao', janela_porao(), -1, onde='-')
    for i in range(3):
        peca(f'barril{i}', barril(i, [(120, 76, 46), (100, 80, 60), (130, 90, 56)][i]), 6, onde='gvf', peso=0.7)
        peca(f'saco_lixo{i}', saco_lixo(i), 6, onde='gv', peso=1.2)
        peca(f'lixo{i}', lixo(i), -1, onde='gvc', peso=2.0)
        peca(f'tambor{i}', tambor(i), 6, onde='f', peso=1.0)
    peca('caixote', caixote(), 8, onde='gvf', peso=0.8)
    peca('caixote2', caixote(16, 14, 1), 7, onde='gvf', peso=0.8)
    peca('poca', poca(0), -1, onde='gc', peso=1.2)
    peca('poca2', poca(1, (70, 70, 60)), -1, onde='gc', peso=1.0)
    peca('cano', cano(40), 6, onde='gf', peso=0.6)
    peca('cano2', cano(26, 1), 6, onde='gf', peso=0.6)
    peca('fogueira', fogueira(), 8, luz=48, onde='-')
    for i in range(4):
        peca(f'barraco{i}', barraco(i), 14, onde='-')
    peca('colchao', colchao(0), -1, onde='v', peso=1.0)
    peca('colchao2', colchao(1), -1, onde='v', peso=0.8)
    peca('panela', panela(), 4, onde='v', peso=0.8)
    for i in range(3):
        peca(f'maquina{i}', maquina(i), 18, onde='-')
    peca('engrenagem', engrenagem(), -1, onde='f', peso=1.0)
    for i in range(5):
        peca(f'caminha{i}', caminha(i), 6, onde='-')
    peca('tigela', tigela(0), 0, onde='-')
    peca('tigela2', tigela(1), 0, onde='-')
    peca('espinha', espinha(), -1, onde='f', peso=1.2)
    peca('pilar', pilar(), 8, onde='-')
    peca('lampiao', lampiao(), 4, luz=36, onde='-')
    peca('grade_canal', grade_canal(), -1, onde='-')
    peca('placa_prefeitura', placa_prefeitura(), 4, onde='-')
    peca('arquivo', arquivo(), 8, onde='p', peso=1.0)
    peca('papeis', papeis(0), -1, onde='p', peso=1.4)
    peca('papeis2', papeis(1), -1, onde='pg', peso=0.5)
    peca('osso_rato', osso_rato(), -1, onde='cg', peso=0.8)
    # da caverna (masmorra)
    peca('estalagmite', cav.estalagmite(12, 22, 1), 6, onde='c', peso=1.4)
    peca('estalagmite2', cav.estalagmite(8, 14, 2), 5, onde='c', peso=1.4)
    peca('rocha', cav.rocha(22, 16, 1), 8, onde='c', peso=1.0)
    peca('rocha2', cav.rocha(14, 10, 2), 6, onde='cg', peso=1.2)
    peca('cristais', cav.cristais((96, 140, 230), 1), 4, luz=28, onde='c', peso=0.5)
    peca('cogumelos_luz', cav.cogumelos(), 0, luz=22, onde='cg', peso=0.7)
    peca('ossos', cav.ossos(0), 0, onde='c', peso=0.8)
    peca('teia', cav.teia(0), -1, onde='cg', peso=0.6)
    peca('cascalho', cav.cascalho(0), -1, onde='cgf', peso=1.4)
    return PECAS
