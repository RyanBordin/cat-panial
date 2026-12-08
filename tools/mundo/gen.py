# Gera o caminho de casa até a floresta (mapas do Tiled):
#   corredor.tmx  corredor das molduras (sai do quarto pela esquerda)
#   jardim.tmx    jardim cercado, com flores e laguinho
#   floresta.tmx  floresta com monstros e a bifurcação (Rivera, praia,
#                 pântano e deserto)
#
# O chão de cada mapa (grama, trilhas, laguinho, a parede de árvores) é
# desenhado aqui inteiro e cortado em blocos de 16 px (os repetidos vão uma
# vez só, em <mapa>-chao.png). O que fica em pé (árvores soltas, cerca,
# bancos, placas) vira objeto, para o gato passar atrás, e dá para mexer no
# Tiled. As peças vêm das folhas compradas em pixelartpack (fora do Git).
#
# Uso: python gen.py [pasta de saída]   (padrão: pixelartpack/mapas)
# Prévia: python ../rivera/render.py <saida>/floresta.tmx prévia.png 0.5
import math, os, random, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image, ImageDraw
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
PACK = os.environ.get('PIXELARTPACK', os.path.join(HERE, '..', '..', 'pixelartpack'))
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(PACK, 'mapas')
os.makedirs(OUT, exist_ok=True)
T = 16
# Importado (pelo fundos.py), só lê as peças: não regrava os arquivos daqui.
WRITE = __name__ == '__main__'

SUN = 'Raven Fantasy - 2D PixelArt Tileset and Sprites - Sun City/All Tileset/32x32.png'
GARDEN = 'pack2 (2).png'
DESERT = 'pack2 (1).png'
ROCKS = 'IMG_6232.png'
TILES = 'tiles.png'

_sheets = {}
def sheet(name):
    if name not in _sheets:
        im = Image.open(os.path.join(PACK, name)).convert('RGBA')
        a = np.array(im)
        a[:, :, 3] = np.where(a[:, :, 3] >= 128, 255, a[:, :, 3])
        _sheets[name] = Image.fromarray(a)
    return _sheets[name]

def tight(name, x, y, w, h):
    """Recorte justo (alfa >= 128) dentro do retângulo."""
    a = np.array(sheet(name).crop((x, y, x + w, y + h)))[:, :, 3] >= 128
    ys, xs = np.nonzero(a)
    return (name, x + int(xs.min()), y + int(ys.min()), int(xs.max() - xs.min() + 1), int(ys.max() - ys.min() + 1))

def cell(name, c, r, size=32):
    return tight(name, c * size, r * size, size, size)

# --- Peças (objetos) ---------------------------------------------------------
P = {}
G = {  # pack2 (2): jardim, células de 32
    'poco': (0, 0), 'cerca': (1, 0), 'mudas': (2, 0), 'laguinho': (3, 0), 'flores_verm': (4, 0),
    'saco': (5, 0), 'muro_pedra': (6, 0), 'flores_brancas': (8, 0), 'ferramentas': (9, 0),
    'arvore': (0, 1), 'betula': (1, 1), 'arco_flores': (2, 1), 'roseira': (3, 1), 'flores_azuis': (4, 1),
    'aboboras': (5, 1), 'flores_amarelas': (6, 1), 'arvore_outono': (7, 1), 'cipreste': (8, 1), 'rabanetes': (9, 1),
    'macieira': (0, 2), 'banco': (1, 2), 'grade': (2, 2), 'topiaria_vaso': (3, 2), 'cerejeira': (4, 2),
    'banco_pedra': (5, 2), 'casinha_passaro': (6, 2), 'espantalho': (7, 2), 'lajotas': (8, 2), 'vaso_flor': (9, 2),
    'morangos': (0, 3), 'cadeira': (1, 3), 'cerca_viva': (2, 3), 'caixote': (3, 3), 'tomates': (4, 3),
    'portao': (5, 3), 'arco_trelica': (6, 3), 'bebedouro': (7, 3), 'cenouras': (8, 3), 'pedrinhas': (9, 3),
    'arbusto': (0, 4), 'topiaria': (1, 4), 'arbusto_flor': (2, 4), 'arvore_seca': (3, 4), 'girassol': (4, 4),
    'poste': (5, 4), 'anao': (6, 4), 'trelica': (7, 4), 'jardineira': (8, 4), 'repolhos': (9, 4),
    'chafariz': (0, 5),
}
for k, (c, r) in G.items():
    P[k] = cell(GARDEN, c, r)
R_ = {'pedra': (1, 0), 'pedra2': (2, 0), 'pedra3': (4, 0), 'pedra_lisa': (0, 2), 'pedra_musgo': (1, 4),
      'pedregulho': (2, 4), 'menir': (3, 4), 'pedra_pequena': (4, 1)}
for k, (c, r) in R_.items():
    P[k] = cell(ROCKS, c, r)
P['tronco'] = tight(DESERT, 14, 188, 54, 22)
P['placa'] = tight(DESERT, 36, 248, 26, 54)
P['arvore_grande'] = tight(SUN, 19 * 32, 12 * 32, 96, 128)
P['arvore_fruta'] = tight(SUN, 19 * 32, 16 * 32, 96, 120)
P['arbusto_flores'] = tight(SUN, 16 * 32, 12 * 32, 32, 32)
for k, (c, r) in {'janela': (0, 8), 'janela2': (2, 8), 'porta_casa': (7, 7)}.items():
    P[k] = tight(SUN, c * 32, r * 32, 32 if k != 'porta_casa' else 96, 32 if k != 'porta_casa' else 96)

# Peças de cenário nossas (tools/cenario): as refeitas em cima das compradas
# (mesmos nomes) e as novas, com o quadro parado em cenario-pecas.png. O jogo
# anima as que mexem pelo nome.
sys.path.insert(0, os.path.join(HERE, '..', 'cenario'))
import exporta as _cen  # noqa: E402
_cen_img, _cen_pos = _cen.folha()
_sheets['mapas/cenario-pecas.png'] = _cen_img
CEN_KIND = {}
_de_rivera = _cen.de_rivera()
for _n, (_x, _y, _w, _h, _k) in _cen_pos.items():
    if _n in _de_rivera:
        continue
    P[_n] = ('mapas/cenario-pecas.png', _x, _y, _w, _h)
    CEN_KIND[_n] = _k
_cen_img.save(os.path.join(OUT, 'cenario-pecas.png'))
if WRITE:
    _cen.rust()

# Peças desenhadas aqui (cerca de lado, molduras, capacho): vão em
# mundo-pecas.png.
EXTRA = {}
def extra_piece(name, img):
    EXTRA[name] = img

def make_vertical_fence():
    src = sheet(GARDEN).crop((32, 0, 64, 32))
    post = src.crop((0, 10, 7, 32))          # poste da esquerda
    w, h = 9, 36
    im = Image.new('RGBA', (w, h))
    d = ImageDraw.Draw(im)
    dark, rail, hi = (6, 6, 8, 255), (113, 65, 59, 255), (160, 134, 98, 255)
    # dois trilhos verticais
    for x in (2, 5):
        d.rectangle([x - 1, 0, x + 1, h - 1], fill=dark)
    for x in (2, 5):
        d.line([x, 0, x, h - 1], fill=rail)
    d.line([2, 0, 2, h - 1], fill=hi)
    im.alpha_composite(post, (1, h - post.size[1]))
    return im
extra_piece('cerca_lado', make_vertical_fence())

def make_frame(w, h, wood, light, dark_wood, inner):
    im = Image.new('RGBA', (w, h))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, w - 1, h - 1], fill=(40, 26, 22, 255))
    d.rectangle([1, 1, w - 2, h - 2], fill=wood)
    d.line([1, 1, w - 2, 1], fill=light)
    d.line([1, 1, 1, h - 2], fill=light)
    d.line([1, h - 2, w - 2, h - 2], fill=dark_wood)
    d.line([w - 2, 1, w - 2, h - 2], fill=dark_wood)
    d.rectangle([3, 3, w - 4, h - 4], fill=(40, 26, 22, 255))
    d.rectangle([4, 4, w - 5, h - 5], fill=inner)
    # sombra do quadro de dentro (vazio, esperando a conquista)
    d.line([4, 4, w - 5, 4], fill=tuple(max(0, c - 18) for c in inner[:3]) + (255,))
    return im
GOLD = ((196, 150, 64, 255), (236, 204, 120, 255), (140, 96, 40, 255))
WOOD = ((120, 74, 48, 255), (164, 112, 72, 255), (84, 50, 34, 255))
INNER = (226, 214, 188, 255)
for i, (w, h, kind) in enumerate([(22, 26, GOLD), (26, 20, WOOD), (20, 24, WOOD), (24, 28, GOLD), (18, 18, GOLD)]):
    extra_piece(f'moldura{i}', make_frame(w, h, *kind, INNER))

def make_mat():
    im = Image.new('RGBA', (28, 14))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 27, 13], fill=(92, 58, 44, 255))
    d.rectangle([2, 2, 25, 11], fill=(150, 104, 64, 255))
    for x in range(3, 25, 3):
        d.line([x, 3, x, 10], fill=(128, 86, 54, 255))
    return im
extra_piece('capacho', make_mat())

def write_extra():
    W = sum(i.size[0] + 1 for i in EXTRA.values())
    H = max(i.size[1] for i in EXTRA.values())
    im = Image.new('RGBA', (W, H)); x = 0
    for n, p in EXTRA.items():
        im.alpha_composite(p, (x, 0))
        P[n] = ('mapas/mundo-pecas.png', x, 0, p.size[0], p.size[1])
        x += p.size[0] + 1
    if WRITE:
        im.save(os.path.join(OUT, 'mundo-pecas.png'))
    _sheets['mapas/mundo-pecas.png'] = im
write_extra()

def piece_img(n):
    s, x, y, w, h = P[n]
    return sheet(s).crop((x, y, x + w, y + h))

OBJ_NAMES = sorted(P)
OBJ_FIRST = 100001
def og(n):
    return OBJ_FIRST + OBJ_NAMES.index(n)

def write_objs():
    s = ['<?xml version="1.0" encoding="UTF-8"?>',
         f'<tileset version="1.10" tiledversion="1.11.0" name="mundo-objetos" tilewidth="96" tileheight="128" tilecount="{len(OBJ_NAMES)}" columns="0">',
         ' <grid orientation="orthogonal" width="1" height="1"/>']
    for i, n in enumerate(OBJ_NAMES):
        src, x, y, w, h = P[n]
        im = sheet(src)
        rel = src[len('mapas/'):] if src.startswith('mapas/') else '../' + src
        s.append(f' <tile id="{i}" x="{x}" y="{y}" width="{w}" height="{h}">\n  <properties>\n   <property name="nome" value="{n}"/>\n  </properties>\n  <image source="{rel}" width="{im.size[0]}" height="{im.size[1]}"/>\n </tile>')
    s.append('</tileset>')
    open(os.path.join(OUT, 'mundo-objetos.tsx'), 'w').write('\n'.join(s) + '\n')
if WRITE:
    write_objs()

# --- Um mapa -----------------------------------------------------------------
class Map:
    def __init__(self, name, cols, rows, camera=0):
        self.name, self.cols, self.rows, self.camera = name, cols, rows, camera
        self.W, self.H = cols * T, rows * T
        self.ground = Image.new('RGBA', (self.W, self.H), (0, 0, 0, 255))
        self.solid = np.zeros((rows, cols), bool)
        # Água onde o gato entra nadando (blocos com a propriedade `agua`).
        self.agua = np.zeros((rows, cols), bool)
        self.objs = []      # (nome, peça, x, y_base, tipo, pe)
        self.points = []    # (nome, x, y)
        self.doors = []     # (destino, chegada, x, y, w, h)
        self.props = {}     # propriedades extras do mapa
        # A folha de objetos (fundos.py usa a sua).
        self.objs_file, self.obj_first, self.og, self.pieces = 'mundo-objetos.tsx', OBJ_FIRST, og, P

    def stamp(self, img, x, y):
        self.ground.alpha_composite(img, (int(x), int(y)))

    def block(self, x0, y0, x1, y1):
        """Bloqueia os blocos de 16 que cobrem o retângulo (pixels)."""
        c0, r0 = max(0, int(x0) // T), max(0, int(y0) // T)
        c1, r1 = min(self.cols, -(-int(x1) // T)), min(self.rows, -(-int(y1) // T))
        self.solid[r0:r1, c0:c1] = True

    def free(self, x0, y0, x1, y1):
        c0, r0 = max(0, int(x0) // T), max(0, int(y0) // T)
        c1, r1 = min(self.cols, -(-int(x1) // T)), min(self.rows, -(-int(y1) // T))
        self.solid[r0:r1, c0:c1] = False

    def thing(self, n, x, yb, pe=None, name=None, kind='chao'):
        """x = esquerda, yb = linha de baixo (pixels)."""
        if kind == 'chao' and CEN_KIND.get(n, 'chao') != 'chao':
            kind = CEN_KIND[n]
        self.objs.append((name or n, n, int(x), int(yb), kind, pe))

    def thing_c(self, n, cx, yb, pe=None, name=None, kind='chao'):
        self.thing(n, cx - self.pieces[n][3] // 2, yb, pe, name, kind)

    def write(self):
        # Corta o chão em blocos; os iguais viram o mesmo bloco.
        a = np.array(self.ground)
        uniq, index = [], {}
        grid = np.zeros((self.rows, self.cols), int)
        for r in range(self.rows):
            for c in range(self.cols):
                b = a[r * T:(r + 1) * T, c * T:(c + 1) * T]
                k = b.tobytes()
                if k not in index:
                    index[k] = len(uniq)
                    uniq.append(b)
                grid[r, c] = index[k]
        cols = 32
        # Água de nadar: mais um bloco especial depois do de bloqueio.
        wat = len(uniq) + 1 if self.agua.any() else None
        n = len(uniq) + (2 if wat is not None else 1)
        rows = -(-n // cols)
        ts = np.zeros((rows * T, cols * T, 4), np.uint8)
        for i, b in enumerate(uniq):
            ts[(i // cols) * T:(i // cols + 1) * T, (i % cols) * T:(i % cols + 1) * T] = b
        # último bloco: o de bloqueio (vermelho bem transparente: o jogo não
        # desenha, o Tiled mostra).
        blk = len(uniq)
        ts[(blk // cols) * T:(blk // cols + 1) * T, (blk % cols) * T:(blk % cols + 1) * T] = (255, 0, 0, 90)
        if wat is not None:
            ts[(wat // cols) * T:(wat // cols + 1) * T, (wat % cols) * T:(wat % cols + 1) * T] = (0, 90, 255, 90)
        Image.fromarray(ts).save(os.path.join(OUT, f'{self.name}-chao.png'))
        tsx = ['<?xml version="1.0" encoding="UTF-8"?>',
               f'<tileset version="1.10" tiledversion="1.11.0" name="{self.name}-chao" tilewidth="{T}" tileheight="{T}" tilecount="{rows * cols}" columns="{cols}">',
               f' <image source="{self.name}-chao.png" width="{cols * T}" height="{rows * T}"/>',
               f' <tile id="{blk}">\n  <properties>\n   <property name="solido" type="bool" value="true"/>\n  </properties>\n </tile>']
        if wat is not None:
            tsx.append(f' <tile id="{wat}">\n  <properties>\n   <property name="agua" type="bool" value="true"/>\n  </properties>\n </tile>')
        tsx.append('</tileset>')
        open(os.path.join(OUT, f'{self.name}-chao.tsx'), 'w').write('\n'.join(tsx) + '\n')

        def csv(g):
            return ',\n'.join(','.join(str(v) for v in row) for row in g)
        oid = [1]
        def nid():
            oid[0] += 1
            return oid[0] - 1
        s = ['<?xml version="1.0" encoding="UTF-8"?>',
             f'<map version="1.10" tiledversion="1.11.0" orientation="orthogonal" renderorder="right-down" width="{self.cols}" height="{self.rows}" tilewidth="{T}" tileheight="{T}" infinite="0" nextlayerid="7" nextobjectid="NEXTOBJ">']
        props = dict(self.props)
        if self.camera:
            props['camera'] = self.camera
        if props:
            s.append(' <properties>')
            for k, v in props.items():
                kind = ' type="int"' if isinstance(v, int) else ''
                s.append(f'  <property name="{k}"{kind} value="{v}"/>')
            s.append(' </properties>')
        s += [f' <tileset firstgid="1" source="{self.name}-chao.tsx"/>',
              f' <tileset firstgid="{self.obj_first}" source="{self.objs_file}"/>']
        s.append(f' <layer id="1" name="chao" width="{self.cols}" height="{self.rows}">\n  <data encoding="csv">\n{csv(grid + 1)}\n</data>\n </layer>')
        col = np.where(self.solid, blk + 1, 0)
        if wat is not None:
            col = np.where(self.agua & ~self.solid, wat + 1, col)
        s.append(f' <layer id="2" name="bloqueio" width="{self.cols}" height="{self.rows}" opacity="0.6">\n  <data encoding="csv">\n{csv(col)}\n</data>\n </layer>')
        for lid, (gname, kinds) in enumerate([('no_chao', ('tapete', 'parede')), ('coisas', ('chao', 'livre'))], start=3):
            out = [f' <objectgroup id="{lid}" name="{gname}">']
            for nm, n, x, yb, kind, pe in sorted(self.objs, key=lambda o: o[3]):
                if kind not in kinds:
                    continue
                w, h = self.pieces[n][3], self.pieces[n][4]
                if pe is not None:
                    out.append(f'  <object id="{nid()}" name="{nm}" type="{kind}" gid="{self.og(n)}" x="{x}" y="{yb}" width="{w}" height="{h}">\n   <properties>\n    <property name="pe" type="int" value="{pe}"/>\n   </properties>\n  </object>')
                else:
                    out.append(f'  <object id="{nid()}" name="{nm}" type="{kind}" gid="{self.og(n)}" x="{x}" y="{yb}" width="{w}" height="{h}"/>')
            out.append(' </objectgroup>')
            s.append('\n'.join(out))
        out = [' <objectgroup id="5" name="gato">']
        for dest, arr, x, y, w, h in self.doors:
            out.append(f'  <object id="{nid()}" name="{dest}" type="porta" x="{x}" y="{y}" width="{w}" height="{h}">\n   <properties>\n    <property name="chegada" value="{arr}"/>\n   </properties>\n  </object>')
        for n, x, y in self.points:
            out.append(f'  <object id="{nid()}" name="{n}" type="ponto" x="{x}" y="{y}">\n   <point/>\n  </object>')
        out.append(' </objectgroup>')
        s.append('\n'.join(out))
        # Árvores altas desenhadas no chão: o gato sobe nelas.
        out = [f' <objectgroup id="6" name="alto" opacity="0.35">']
        for x, y, w, h in getattr(self, 'highs', []):
            out.append(f'  <object id="{nid()}" name="arvore" type="alto" x="{x}" y="{y}" width="{w}" height="{h}"/>')
        out.append(' </objectgroup>')
        s.append('\n'.join(out))
        s.append('</map>')
        text = '\n'.join(s) + '\n'
        open(os.path.join(OUT, f'{self.name}.tmx'), 'w').write(text.replace('NEXTOBJ', str(oid[0])))
        print(f'{self.name}: {self.cols}x{self.rows} blocos, {len(uniq)} diferentes, {len(self.objs)} objetos')

# --- Terreno de fora ----------------------------------------------------------
from terreno import Terrain, smooth_mask, noise, CLIFF, note_highs
from scipy import ndimage

GRASS = (115, 151, 104)        # a mesma grama de Rivera
PAL_GARDEN = {0: ((96, 136, 98), (82, 120, 88), (110, 150, 106)),
              1: (GRASS, (101, 138, 94), (132, 166, 112)),
              2: ((128, 162, 106), (112, 148, 98), (150, 180, 118))}
PAL_FOREST = {0: ((72, 108, 82), (62, 96, 74), (84, 122, 88)),
              1: ((92, 128, 88), (80, 114, 80), (108, 144, 96)),
              2: ((112, 146, 96), (98, 132, 88), (130, 162, 106))}
DIRT = ((176, 144, 104), (154, 122, 88), (196, 168, 124))
EARTH = (150, 108, 80)

def recolor(img, k):
    a = np.array(img).astype(float)
    a[:, :, :3] *= np.array(k[:3])
    return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8))

_variants = {}
def tree_img(n, var):
    key = (n, var)
    if key not in _variants:
        im = piece_img(n)
        if var == 1:
            im = recolor(im, (0.86, 0.92, 0.9, 1))
        elif var == 2:
            im = recolor(im, (1.04, 1.02, 0.9, 1))
        elif var == 3:
            im = im.transpose(Image.FLIP_LEFT_RIGHT)
        _variants[key] = im
    return _variants[key]

# Mata baked no chão: (peça, peso, raio mínimo)
WOODS = [('arvore_grande', 9, 30), ('arvore', 3, 16), ('betula', 2, 14), ('arvore_outono', 2, 16),
         ('cipreste', 2, 12), ('arbusto', 3, 12), ('arbusto_flor', 2, 12), ('arvore_seca', 1, 14),
         ('macieira', 1, 16)]

def plant_woods(t, allowed, keep_out, seed, r=26, big_only_far=True):
    """Mata densa e variada onde `allowed`, sem a copa encostar em
    keep_out. Desenha no chão e bloqueia o que cobre."""
    pts = t.poisson(allowed, r, tries=60000, seed=seed)
    rr = random.Random(seed)
    names = [w[0] for w in WOODS]
    weights = [w[1] for w in WOODS]
    pad = np.pad(keep_out, 220)
    items = []
    for x, y in pts:
        n = rr.choices(names, weights)[0]
        im = tree_img(n, rr.randrange(4))
        w, h = im.size
        x0, y0 = x - w // 2, y - h + 4
        if pad[y0 + 4 + 220:y + 2 + 220, x0 + 6 + 220:x0 + w - 6 + 220].any():
            # grande demais aqui: tenta um arbusto
            n = rr.choice(['arbusto', 'arbusto_flor', 'cipreste'])
            im = tree_img(n, rr.randrange(4))
            w, h = im.size
            x0, y0 = x - w // 2, y - h + 4
            if pad[y0 + 2 + 220:y + 2 + 220, x0 + 2 + 220:x0 + w - 2 + 220].any():
                continue
        items.append((y, im, x0, y0))
    items.sort(key=lambda i: i[0])
    t.stamp_many([(im, x0, y0) for _, im, x0, y0 in items])
    note_highs(t, items)
    for _, im, x0, y0 in items:
        a = np.array(im)[:, :, 3] >= 128
        a = ndimage.binary_erosion(a, iterations=2)
        h, w = a.shape
        ys, xs = np.nonzero(a)
        ys = ys + y0
        xs = xs + x0
        ok = (ys >= 0) & (ys < t.H) & (xs >= 0) & (xs < t.W)
        t.blocked[ys[ok], xs[ok]] = True

def terrain_solid(t, m):
    """Blocos de 16 que o gato não atravessa."""
    antes = m.solid.copy()      # bordas e bloqueios feitos à mão continuam
    hard = t.blocked | (t.water & ~t.bridge) | (t.face & ~t.stairs)
    hard &= ~t.bridge
    rows, cols = m.rows, m.cols
    H, W = t.H, t.W
    hb = hard[:rows * T, :cols * T].reshape(rows, T, cols, T).mean(axis=(1, 3))
    eb = t.edge[:rows * T, :cols * T].reshape(rows, T, cols, T).sum(axis=(1, 3))
    walk = (t.path | t.bridge)[:rows * T, :cols * T].reshape(rows, T, cols, T).mean(axis=(1, 3))
    m.solid |= (hb > 0.38) | ((eb >= 10) & (walk < 0.3))
    # Água de nadar: blocos quase todos de água (fora cascata, ponte e o que
    # tem coisa em cima). O gato entra nadando; o resto não passa.
    wet = t.water & ~t.bridge & ~t.face
    wf = wet[:rows * T, :cols * T].reshape(rows, T, cols, T).mean(axis=(1, 3))
    bl = t.blocked[:rows * T, :cols * T].reshape(rows, T, cols, T).mean(axis=(1, 3))
    agua = (wf > 0.55) & (bl < 0.38) & ~antes
    m.agua |= agua
    m.solid &= ~m.agua

def big_pond(t, cx, cy, rx, ry, seed):
    """Laguinho de borda irregular, com pedras na margem e vitórias-régias."""
    outer = t.blob(cx, cy, rx + 3, ry + 3, 0.18, seed)
    rim = t.blob(cx, cy, rx + 1, ry + 1, 0.18, seed)
    water = t.blob(cx, cy, rx, ry, 0.18, seed)
    t.img[outer & ~rim, :3] = (51, 57, 65)
    t.img[rim & ~water, :3] = (199, 176, 139)
    t.img[water, :3] = (88, 141, 190)
    deep = ndimage.binary_erosion(water, iterations=int(min(rx, ry) * 0.45))
    t.img[deep, :3] = (72, 124, 176)
    top = water & ~np.roll(water, 4, 0)
    t.img[top, :3] = (71, 125, 133)
    t.water |= rim
    im = Image.fromarray(t.img)
    d = ImageDraw.Draw(im)
    rr = random.Random(seed)
    for i in range(int(rx * ry / 240)):
        a = rr.random() * math.tau
        rad = rr.random() ** 0.5 * 0.75
        x, y = cx + math.cos(a) * rx * rad, cy + math.sin(a) * ry * rad
        k = rr.random()
        if k < 0.45:
            d.line([x, y, x + rr.randrange(3, 6), y], fill=(150, 196, 220))
        elif k < 0.85:
            d.ellipse([x, y, x + 7, y + 4], fill=(93, 175, 141), outline=(51, 57, 65))
            d.point([(x + 3, y + 2)], fill=(51, 57, 65))
        else:
            d.ellipse([x, y, x + 7, y + 4], fill=(93, 175, 141), outline=(51, 57, 65))
            d.point([(x + 3, y + 1), (x + 4, y + 1)], fill=(244, 170, 200))
    # pedras na margem
    ys, xs = np.nonzero(rim & ~water)
    for i in rr.sample(range(len(xs)), len(xs) // 30):
        x, y = xs[i], ys[i]
        d.ellipse([x - 3, y - 2, x + 3, y + 2], fill=(150, 146, 140), outline=(70, 68, 66))
    t.img = np.array(im)

def scatter(m, t, where, names, r, seed, pe=7, keep=None):
    """Objetos soltos (o gato passa atrás) dentro de where."""
    pts = t.poisson(where, r, tries=8000, seed=seed)
    rr = random.Random(seed)
    for x, y in pts:
        n = rr.choice(names)
        w = P[n][3]
        if keep is not None and keep[max(0, y - 6):y + 2, max(0, x - w // 2):x + w // 2].any():
            continue
        m.thing_c(n, x, y + 2, pe=pe if 'pedra' not in n else 10)
# Enfeites nossos (tools/cenario): flores do campo, capim, samambaias,
# cogumelos, galhos, pedrinhas, tocos e troncos. O gato passa por dentro das
# plantas (e elas sacodem).
FLORES_CAMPO = [n for n in CEN_KIND if n.startswith('flor_')]
MATO = ['capim0', 'capim1', 'capim2', 'capim3', 'capim_seco', 'samambaia0', 'samambaia1', 'samambaia2']
MIUDO = ['galho0', 'galho1', 'galho2', 'galho3', 'pedrinhas0', 'pedrinhas1', 'pedrinhas2',
         'cogumelo_vermelho', 'cogumelo_marrom', 'cogumelo_roxo']
TRONCOS = ['tronco', 'tronco_30', 'tronco_55', 'tronco_80', 'tronco_100', 'tronco_125', 'tronco_150', 'tronco_172',
           'tronco_musgo', 'tronco_fino', 'tronco_fino_v', 'toco', 'toco_pequeno', 'toco_grande']

def occupied(m, t):
    """Onde já tem objeto (o pé de cada um, com folga)."""
    occ = t.blocked.copy()
    for _, n, x, yb, kind, pe in m.objs:
        if kind in ('parede',):
            continue
        w = m.pieces[n][3]
        occ[max(0, yb - 10):yb + 4, max(0, x - 2):x + w + 2] = True
    return occ

def enfeitar(m, t, where, seed, r=28, mix=(0.35, 0.35, 0.2, 0.1), tries=12000):
    """Espalha enfeites onde `where` (flores, mato, miúdos, troncos)."""
    rr = random.Random(seed)
    occ = occupied(m, t)
    pts = t.poisson(where & ~occ, r, tries=tries, seed=seed)
    pools = [FLORES_CAMPO, MATO, MIUDO, TRONCOS]
    n_ok = 0
    for x, y in pts:
        pool = rr.choices(pools, mix)[0]
        n = rr.choice(pool)
        w = m.pieces[n][3]
        if occ[max(0, y - 8):y + 3, max(0, x - w // 2):x + w // 2].any():
            continue
        if pool is TRONCOS:
            if not where[max(0, y - 14):y + 2, max(0, x - w // 2):min(t.W, x + w // 2)].all():
                continue
            m.thing_c(n, x, y + 2, pe=8 if 'toco' in n else 6)
            occ[max(0, y - 16):y + 6, max(0, x - w // 2 - 4):x + w // 2 + 4] = True
        else:
            # tufos em grupinho às vezes (2 a 3 juntos)
            m.thing_c(n, x, y + 2)
            occ[max(0, y - 6):y + 4, max(0, x - w // 2):x + w // 2] = True
            if pool is not MIUDO and rr.random() < 0.35:
                x2, y2 = x + rr.choice([-1, 1]) * rr.randrange(8, 14), y + rr.randrange(-4, 5)
                if 0 < x2 < t.W and 0 < y2 < t.H and where[y2, x2] and not occ[y2, x2]:
                    m.thing_c(rr.choice(pool), x2, y2 + 2)
                    occ[max(0, y2 - 6):y2 + 4, max(0, x2 - 6):x2 + 6] = True
        n_ok += 1
    return n_ok

def ponte_nova(t, x0, y0, x1, y1, seed=0):
    """Ponte de tábuas nossa por cima do retângulo da ponte."""
    img = _cen.C.ponte(x1 - x0 - 6, y1 - y0 - 2, seed).img()
    t.stamp(img, (x0 + x1) // 2 - img.size[0] // 2, y0 + (y1 - y0) // 2 - img.size[1] // 2 - 1)

# --- Corredor das molduras --------------------------------------------------
def corredor():
    m = Map('corredor', 60, 11)
    tiles = sheet(TILES)
    def t(i):
        return tiles.crop(((i % 7) * 16, (i // 7) * 16, (i % 7) * 16 + 16, (i // 7) * 16 + 16))
    wall = [[7, 8], [14, 15], [21, 22], [28, 29]]
    for r in range(11):
        for c in range(60):
            m.stamp(t(wall[r][c % 2] if r < 4 else 43), c * T, r * T)
    m.block(0, 0, m.W, 4 * T)
    # Tapete comprido no meio (corredor de casa antiga).
    d = ImageDraw.Draw(m.ground)
    d.rectangle([40, 92, m.W - 41, 139], fill=(92, 48, 52, 255))
    d.rectangle([43, 95, m.W - 44, 136], fill=(150, 62, 60, 255))
    for x in range(48, m.W - 48, 12):
        d.rectangle([x, 112, x + 5, 117], fill=(206, 166, 98, 255))
    d.line([43, 99, m.W - 44, 99], fill=(206, 166, 98, 255))
    d.line([43, 132, m.W - 44, 132], fill=(206, 166, 98, 255))
    # Molduras vazias (as conquistas secretas): 12, em alturas diferentes.
    rnd = random.Random(7)
    x = 52
    k = 0
    while x < m.W - 70 and k < 12:
        n = f'moldura{rnd.randrange(5)}'
        w, h = P[n][3], P[n][4]
        y = rnd.choice([40, 44, 48])
        m.thing(n, x, y, name=f'moldura_{k + 1}', kind='parede')
        x += w + rnd.randrange(34, 52)
        k += 1
    # Saída para o quarto (direita) e para o jardim (esquerda).
    m.doors.append(('sala', 'de_corredor', m.W - 8, 64, 8, m.H - 64))
    m.doors.append(('jardim', 'de_corredor', 0, 64, 8, m.H - 64))
    m.points.append(('de_sala', m.W - 24, 120))
    m.points.append(('de_jardim', 24, 120))
    m.points.append(('entrada', m.W - 24, 120))
    m.thing('capacho', 6, 128, kind='tapete')
    m.write()

# --- Jardim -------------------------------------------------------------------
def jardim():
    m = Map('jardim', 64, 50, camera=288)
    W, H = m.W, m.H
    t = Terrain(W, H, 77)
    rr = random.Random(77)
    # O contorno do jardim: uma volta torta (nada de quadrado).
    cx, cy = 520, 440
    def radius(a):
        return (1 + 0.10 * math.sin(3 * a + 0.7) + 0.06 * math.sin(5 * a + 2.1) + 0.04 * math.sin(7 * a + 4.0))
    RX, RY = 400, 290
    ring = []
    for i in range(720):
        a = i / 720 * math.tau
        k = radius(a)
        ring.append((cx + math.cos(a) * RX * k, cy + math.sin(a) * RY * k))
    yy, xx = np.mgrid[0:H, 0:W]
    ang = np.arctan2((yy - cy) / RY, (xx - cx) / RX)
    rk = 1 + 0.10 * np.sin(3 * ang + 0.7) + 0.06 * np.sin(5 * ang + 2.1) + 0.04 * np.sin(7 * ang + 4.0)
    inside = ((xx - cx) / (RX * rk)) ** 2 + ((yy - cy) / (RY * rk)) ** 2 <= 1
    # A casa (chalé) em cima, um pouco à direita, encaixada no contorno.
    hx0, hx1 = 520, 840
    house_base = 196
    # Alturas: um terraço de flores (alto, com muro de pedra) à esquerda e
    # uma baixada no laguinho.
    terr = t.blob(300, 300, 150, 92, 0.25, 3) & inside
    t.height[terr] = 2
    t.stone |= ndimage.binary_dilation(terr, iterations=CLIFF + 2)
    low = t.blob(560, 520, 150, 90, 0.2, 4) & inside
    t.height[low] = 0
    t.grass(PAL_GARDEN)
    # Fora da cerca, grama de mata.
    outside = ~inside
    fg = np.array(t.img)
    # Trilhas (curvas): porta → laguinho → portão; ramo ao terraço; ramo à horta.
    door = (720, house_base + 4)
    gate = (230, int(cy + RY * 0.86))
    main = t.curve([door, (700, 270), (640, 330), (470, 430), (380, 520), (300, 600), gate, (gate[0] - 10, H + 10)])
    terrace = t.curve([(470, 430), (420, 380), (340, 330), (300, 300)])
    horta = t.curve([(640, 330), (780, 420), (820, 520)])
    path = t.route(main, 30) | t.route(terrace, 24) | t.route(horta, 22)
    t.paint_path(path, *DIRT)
    t.stairs = path.copy()
    big_pond(t, 600, 545, 96, 52, 11)
    t.cliffs(EARTH, (150, 184, 124))
    # Casa: telhado laranja e parede (folha Sun City), com floreiras.
    sun = sheet(SUN)
    def sc(c, r):
        return sun.crop((c * 32, r * 32, c * 32 + 32, r * 32 + 32))
    im = Image.fromarray(t.img)
    for x in range(hx0, hx1, 32):
        for r in range(4):
            im.alpha_composite(sc(3, r), (x, 40 + r * 24))
        im.alpha_composite(sc(6, 5), (x, house_base - 48))
        im.alpha_composite(sc(6, 6), (x, house_base - 32))
    t.img = np.array(im)
    t.blocked[:house_base - 2, hx0:hx1] = True
    for wx in (hx0 + 24, hx0 + 100, hx1 - 70):
        m.thing('janela', wx, house_base - 16, kind='parede')
    m.thing_c('porta_casa', door[0], house_base + 2, kind='parede')
    # Mata em volta (fora da cerca e atrás da casa).
    keep = ndimage.binary_dilation(inside, iterations=14)
    keep[:house_base + 4, hx0 - 6:hx1 + 6] = True
    exit_p = t.route([gate, (gate[0] - 10, H + 10)], 40)
    keep |= exit_p
    plant_woods(t, ~keep, keep, 5, r=24)
    # Detalhes miúdos: flores por todo canto do jardim.
    t.details(inside & ~path & ~t.water & ~t.face, density=2.2)
    t.details(outside & ~t.blocked, density=1.0)
    # Cerca seguindo a volta (pulando a casa e o portão).
    fence = np.zeros((H, W), bool)
    last = None
    for i in range(0, len(ring), 2):
        x, y = ring[i]
        if hx0 - 20 < x < hx1 + 20 and y < house_base + 30:
            last = None
            continue
        if math.hypot(x - gate[0], y - gate[1]) < 34:
            last = None
            continue
        if last is not None and math.hypot(x - last[0], y - last[1]) < 26:
            continue
        nx, ny = ring[(i + 4) % len(ring)]
        px, py = ring[(i - 4) % len(ring)]
        horiz = abs(nx - px) > abs(ny - py) * 0.9
        if horiz:
            m.thing_c('cerca', int(x), int(y) + 8, pe=6)
        else:
            m.thing_c('cerca_lado', int(x), int(y) + 18, pe=30)
        last = (x, y)
    for i in range(len(ring)):
        x, y = ring[i]
        if hx0 - 20 < x < hx1 + 20 and y < house_base + 30:
            continue
        if math.hypot(x - gate[0], y - gate[1]) < 22:
            continue
        fence[max(0, int(y) - 4):int(y) + 6, max(0, int(x) - 4):int(x) + 5] = True
    t.blocked |= fence
    m.thing_c('arco_flores', gate[0], gate[1] + 2)
    m.thing('portao', gate[0] - 48, gate[1] + 8, pe=6)
    # Canteiros orgânicos: montinhos de flores em volta de pontos.
    def bed(cx, cy, names, n, rx, ry, seed):
        r2 = random.Random(seed)
        pts = []
        for _ in range(n * 8):
            a, rad = r2.random() * math.tau, r2.random() ** 0.5
            x, y = int(cx + math.cos(a) * rx * rad), int(cy + math.sin(a) * ry * rad)
            if any(abs(x - px) < 22 and abs(y - py) < 16 for px, py in pts):
                continue
            if path[max(0, y - 8):y + 4, max(0, x - 12):x + 12].any() or t.water[y, x] or t.face[y, x]:
                continue
            pts.append((x, y))
            m.thing_c(r2.choice(names), x, y + 4, pe=8)
            if len(pts) >= n:
                break
    bed(300, 290, ['flores_verm', 'flores_amarelas', 'flores_azuis', 'flores_brancas', 'roseira', 'girassol'], 14, 120, 66, 1)
    bed(820, 260, ['flores_verm', 'roseira', 'flores_brancas'], 6, 60, 30, 2)
    bed(170, 450, ['flores_azuis', 'flores_brancas', 'arbusto_flor'], 6, 50, 60, 3)
    bed(470, 650, ['girassol', 'flores_amarelas'], 6, 70, 30, 4)
    bed(560, 250, ['flores_verm', 'flores_amarelas'], 5, 50, 26, 5)
    # Horta com espantalho (fileirinhas meio tortas).
    for j, n in enumerate(['cenouras', 'repolhos', 'tomates', 'morangos', 'aboboras']):
        for i in range(4):
            m.thing(n, 790 + i * 28 + (j % 2) * 6, 540 + j * 24, pe=8)
    m.thing('espantalho', 916, 600, pe=6)
    m.thing('ferramentas', 760, 560, pe=6)
    m.thing('saco', 764, 600, pe=6)
    m.thing('caixote', 760, 630, pe=6)
    # Árvores, bancos e enfeites.
    for n, x, y in [('macieira', 150, 360), ('cerejeira', 420, 210), ('arvore', 900, 380), ('cerejeira', 700, 470),
                    ('betula', 460, 560), ('macieira', 320, 690), ('cipreste', 770, 230), ('cipreste', 660, 230),
                    ('arvore_outono', 880, 680), ('cerejeira', 230, 250), ('arvore', 560, 720)]:
        m.thing_c(n, x, y, pe=7)
    m.thing_c('banco', 560, 470, pe=8)
    m.thing_c('banco_pedra', 300, 232, pe=8)
    m.thing_c('bebedouro', 720, 560, pe=6)
    m.thing_c('anao', 500, 520, pe=6)
    m.thing_c('anao', 850, 640, pe=6)
    m.thing_c('casinha_passaro', 380, 260, pe=5)
    m.thing_c('poco', 880, 300, pe=10)
    m.thing_c('chafariz', 300, 300, pe=10)
    m.thing_c('trelica', 600, 280, pe=6)
    for x, y in [(690, 250), (520, 400), (330, 560), (260, 640)]:
        m.thing_c('poste', x, y, pe=5)
    for x, y in [(240, 380), (440, 690), (860, 470), (190, 560), (620, 650), (900, 560)]:
        m.thing_c(rr.choice(['arbusto', 'topiaria', 'arbusto_flor', 'arbusto_v', 'arbusto_flor_v', 'roseira_v']), x, y, pe=8)
    # Flores do campo e capim pelo gramado (perto da cerca e das árvores).
    lawn = inside & ~path & ~t.water & ~t.face & ~ndimage.binary_dilation(path | t.water, iterations=4)
    lawn[:house_base + 30, hx0 - 10:hx1 + 10] = False
    enfeitar(m, t, lawn, 41, r=34, mix=(0.6, 0.3, 0.1, 0.0))
    # Fora da cerca: mato e flores na beira da mata.
    out_rim = outside & ~t.blocked & ~exit_p & ndimage.binary_dilation(t.blocked, iterations=6)
    enfeitar(m, t, out_rim & ~ndimage.binary_dilation(inside, iterations=10), 42, r=30, mix=(0.3, 0.5, 0.2, 0.0))
    m.thing_c('topiaria_vaso', door[0] + 30, house_base + 22, pe=6)
    m.thing_c('topiaria_vaso', door[0] - 30, house_base + 22, pe=6)
    m.thing_c('vaso_flor', hx0 + 60, house_base + 20, pe=6)
    m.thing_c('jardineira', hx0 + 140, house_base + 20, pe=6)
    m.thing_c('vaso_flor', hx1 - 40, house_base + 20, pe=6)
    m.ground = Image.fromarray(t.img)
    terrain_solid(t, m)
    # Portas e pontos.
    m.doors.append(('corredor', 'de_jardim', door[0] - 14, house_base - 6, 28, 10))
    m.doors.append(('floresta', 'de_jardim', gate[0] - 40, H - 10, 60, 10))
    m.points.append(('de_corredor', door[0], house_base + 24))
    m.points.append(('de_floresta', gate[0] - 10, H - 40))
    m.points.append(('entrada', door[0], house_base + 24))
    m.highs = getattr(t, 'highs', [])
    m.write()

# --- Floresta -----------------------------------------------------------------
def floresta():
    m = Map('floresta', 120, 90, camera=288)
    W, H = m.W, m.H
    t = Terrain(W, H, 4242)
    E = (W - 340, 0)
    A = (W - 460, 330)
    B = (1060, 560)
    F = (860, 830)
    RIV = (300, 0)
    PRAIA = (0, 760)
    PANTANO = (840, H)
    DESERTO = (W, 1040)
    routes = [
        [E, (E[0] + 10, 120), (A[0] + 60, A[1] - 90), A, (A[0] - 180, A[1] + 80), B, (B[0] - 110, B[1] + 150), F],
        [F, (F[0] - 150, F[1] - 190), (560, 450), (380, 230), RIV],
        [F, (F[0] - 260, F[1] + 20), (260, 720), PRAIA],
        [F, (F[0] + 40, F[1] + 220), (800, 1260), PANTANO],
        [F, (F[0] + 330, F[1] + 140), (1560, 1100), DESERTO],
    ]
    curves = [t.curve(r) for r in routes]
    path = np.zeros((H, W), bool)
    for c in curves:
        path |= t.route(c, 44, wobble=5)
    clear = np.zeros((H, W), bool)
    for (x, y), rx, ry in [(A, 210, 150), (B, 230, 160), (F, 240, 180), ((470, 300), 160, 120),
                           ((1320, 1060), 170, 120), ((620, 1100), 140, 100), ((1500, 640), 150, 110)]:
        clear |= t.blob(x, y, rx, ry, 0.28, int(x))
    walk = path | clear
    # Alturas: morros (2) e baixadas (0) pelo ruído; o riacho corre numa
    # baixada que atravessa a floresta.
    n = noise(W, H, 300, 7, 3)
    hi = smooth_mask(n > 0.64, 8)
    lo = smooth_mask(n < 0.26, 8)
    t.height[hi] = 2
    t.height[lo] = 0
    river = t.curve([(-10, 640), (300, 600), (620, 700), (980, 690), (1300, 780), (1640, 760), (W + 10, 860)])
    valley = t.route(river, 120, wobble=10)
    t.height[valley] = 0
    # clareiras inteiras numa altura só (o nível do centro), para lutar
    for (x, y), rx, ry in [(A, 210, 150), (B, 230, 160), (F, 240, 180)]:
        b = t.blob(x, y, rx * 0.7, ry * 0.7, 0.2, int(y))
        t.height[b] = t.height[int(y), int(x)]
    # sem ilhas pequenas
    for lvl in (0, 2):
        lab, k = ndimage.label(t.height == lvl)
        sizes = ndimage.sum(np.ones_like(lab), lab, range(1, k + 1))
        for i, sz in enumerate(sizes, 1):
            if sz < 9000:
                t.height[lab == i] = 1
    t.grass(PAL_FOREST)
    a = t.img.copy()
    # clareiras mais claras (sol entrando)
    lit = clear & ~ndimage.binary_erosion(clear, iterations=10)
    t.img[clear, :3] = np.clip(t.img[clear, :3].astype(int) + (14, 16, 8), 0, 255).astype(np.uint8)
    t.img[lit & ((np.indices((H, W)).sum(0) % 2) == 0), :3] = a[lit & ((np.indices((H, W)).sum(0) % 2) == 0), :3]
    t.paint_path(path, *DIRT)
    t.stream(river, 34)
    # pontes onde a trilha cruza o riacho
    lab, k = ndimage.label(path & t.water)
    for i in range(1, k + 1):
        ys, xs = np.nonzero(lab == i)
        x0, x1 = xs.min() - 2, xs.max() + 3
        cxm = (x0 + x1) // 2
        x0, x1 = cxm - 18, cxm + 18
        y0, y1 = ys.min() - 6, ys.max() + 6
        t.bridge_at(x0, y0, x1, y1)
        ponte_nova(t, x0, y0, x1, y1, i)
    t.stairs = path.copy()
    t.cliffs(EARTH, (134, 168, 112))
    # Mata em volta de tudo que não é trilha nem clareira nem água.
    keep = ndimage.binary_dilation(walk | t.water, iterations=6)
    allowed = ~keep & ~t.face
    plant_woods(t, allowed, keep, 9, r=22)
    # Matinho nas beiradas das clareiras (não bloqueia).
    t.details(walk & ~path & ~t.face, density=2.0)
    t.details(path, density=0.25)
    # Árvores, pedras e troncos soltos nas clareiras (objetos).
    inner = ndimage.binary_erosion(clear & ~path, iterations=18) & ~t.face & ~t.water
    far_path = ~ndimage.binary_dilation(path, iterations=18)
    scatter(m, t, inner & far_path, ['arvore', 'betula', 'arvore_outono', 'arvore_seca', 'arbusto', 'arbusto_flor',
                                     'pedra', 'pedra2', 'pedra_musgo', 'pedregulho', 'tronco', 'pedra_pequena',
                                     'cipreste', 'menir', 'arvore_v', 'arvore_outono_v', 'betula_v', 'arvore_seca_v',
                                     'arbusto_v', 'arbusto_escuro', 'arbusto_escuro_v', 'arbusto_outono',
                                     'arbusto_flor_v', 'pedra_v', 'pedra_musgo_v', 'pedregulho_v', 'menir_v',
                                     'pedra_media', 'pedra_musgo_grande', 'pedregulho_pequeno', 'pedra_azul',
                                     'pedra_azul_pequena', 'tronco_30', 'tronco_125', 'tronco_musgo', 'toco_grande'], 58, 12)
    # Moitas na beira da mata (o gato passa raspando e elas sacodem).
    rim = walk & ~path & ndimage.binary_dilation(~keep, iterations=3) & ~t.face & ~t.water
    scatter(m, t, rim, ['arbusto', 'arbusto_v', 'arbusto_escuro', 'arbusto_escuro_v', 'arbusto_flor',
                        'arbusto_flor_v', 'arbusto_outono', 'samambaia0', 'samambaia2'], 46, 21, keep=occupied(m, t))
    # Enfeites miúdos: nas clareiras, na beira das trilhas e da mata.
    edge_path = ndimage.binary_dilation(path, iterations=12) & ~ndimage.binary_dilation(path, iterations=3)
    soft = walk & ~path & ~t.face & ~t.water & ~ndimage.binary_dilation(t.stairs & ~path, iterations=2)
    enfeitar(m, t, soft & edge_path, 31, r=26, mix=(0.4, 0.4, 0.2, 0.0))
    enfeitar(m, t, soft & ~edge_path, 32, r=34, mix=(0.32, 0.32, 0.22, 0.14))
    # Bordas do mapa: bloqueadas (menos as saídas).
    m.ground = Image.fromarray(t.img)
    m.block(0, 0, W, 8); m.block(0, H - 8, W, H); m.block(0, 0, 8, H); m.block(W - 8, 0, W, H)
    terrain_solid(t, m)
    m.free(E[0] - 24, 0, E[0] + 24, 12)
    m.free(RIV[0] - 24, 0, RIV[0] + 24, 12)
    # Saídas fechadas: troncos, pedras, uma placa e a porta que avisa.
    def along(route, dist):
        c = t.curve(route)
        (ax, ay) = c[-1]
        acc = 0
        for p, q in zip(c[::-1], c[-2::-1]):
            acc += math.hypot(q[0] - p[0], q[1] - p[1])
            if acc >= dist:
                return q
        return c[0]
    def barrier(route, dest, horiz):
        x, y = along(route, 120)
        x, y = int(x), int(y)
        if horiz:
            m.thing_c('tronco', x, y + 6, pe=14)
            m.thing_c('pedra', x - 36, y + 4, pe=12)
            m.thing_c('pedra2', x + 38, y + 8, pe=12)
            m.block(x - 60, y - 12, x + 60, y + 12)
            m.thing_c('placa', x + 70, y - 22, pe=6)
            m.doors.append((dest, 'de_floresta', x - 60, y - 52, 120, 30))
            m.points.append((f'de_{dest}', x, y - 96))
        else:
            m.thing_c('tronco', x, y + 6, pe=14)
            m.thing_c('pedra_musgo', x, y - 26, pe=12)
            m.thing_c('pedregulho', x, y + 36, pe=12)
            m.block(x - 30, y - 52, x + 30, y + 50)
            m.thing_c('placa', x + (44 if x < W // 2 else -44), y - 36, pe=6)
            dx = 36 if x < W // 2 else -66
            m.doors.append((dest, 'de_floresta', x + dx, y - 60, 30, 120))
            m.points.append((f'de_{dest}', x + (110 if x < W // 2 else -120), y))
    barrier(routes[2], 'praia', False)
    barrier(routes[3], 'pantano', True)
    barrier(routes[4], 'deserto', False)
    m.thing_c('placa', F[0] + 50, F[1] - 46, pe=6)
    m.doors.append(('jardim', 'de_floresta', E[0] - 30, 0, 60, 8))
    m.doors.append(('rivera', 'portao', RIV[0] - 30, 0, 60, 8))
    m.points.append(('de_jardim', E[0], 34))
    m.points.append(('de_rivera', RIV[0], 34))
    m.points.append(('entrada', E[0], 34))
    # Monstros por lugar: gosmas logo na entrada (para aprender), goblins
    # no caminho, o ogro dormindo perto da bifurcação, esqueletos no rumo
    # de Rivera, zumbis e o encapuzado nos cantos mais fundos.
    spawns = [('m_gosma', A[0] - 70, A[1] + 10), ('m_gosma', A[0] + 60, A[1] + 40), ('m_gosma', A[0] + 10, A[1] - 50),
              ('m_gosma', 1260, 450),
              ('m_goblin', B[0] - 90, B[1] - 20), ('m_goblin', B[0] + 70, B[1] + 40), ('m_gosma', B[0] + 20, B[1] - 70),
              ('m_ogro', F[0] + 130, F[1] + 70),
              ('m_esqueleto', 440, 290), ('m_esqueleto', 520, 330),
              ('m_zumbi', 1290, 1040), ('m_zumbi', 1360, 1090),
              ('m_encapuzado', 600, 1090), ('m_zumbi', 660, 1120),
              ('m_encapuzado', 1520, 620), ('m_gosma', 1460, 670), ('m_gosma', 1550, 680),
              ('m_goblin', 420, 770)]
    for nm, x, y in spawns:
        m.points.append((nm, x, y))
    m.highs = getattr(t, 'highs', [])
    m.write()

def rivera_gate():
    """Rivera ganha o portão aberto (na muralha de cima) que leva à
    floresta: quem gera é tools/rivera/gen.py (porta 'floresta' e ponto
    'portao'). Aqui só confere."""
    p = os.path.join(OUT, 'rivera.tmx')
    if os.path.exists(p) and 'name="floresta"' not in open(p).read():
        print('aviso: rode tools/rivera/gen.py para o portão de Rivera levar à floresta')

if __name__ == '__main__':
    corredor()
    jardim()
    floresta()
    rivera_gate()
