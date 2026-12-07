# Prévia: lê o TMX como o casa_build faz (alfa >= 128) e desenha.
# Uso: python render.py rivera.tmx saida.png [escala] [x0,y0,x1,y1] [--solido]
import sys, os, xml.etree.ElementTree as ET
from PIL import Image
import numpy as np
path = sys.argv[1]; outp = sys.argv[2]; scale = float(sys.argv[3]) if len(sys.argv) > 3 else 0.25
d = os.path.dirname(path)
m = ET.parse(path).getroot()
MW, MH, TW = int(m.get('width')), int(m.get('height')), int(m.get('tilewidth'))
SUBST = {}
imgs = {}
def load(p):
    if p not in imgs:
        q = SUBST.get(os.path.relpath(p, d).replace('\\', '/'), p)
        im = Image.open(q).convert('RGBA'); a = np.array(im); a[:, :, 3] = np.where(a[:, :, 3] >= 128, 255, 0)
        imgs[p] = Image.fromarray(a)
    return imgs[p]
tiles = {}
solid = set()
for ts in m.findall('tileset'):
    first = int(ts.get('firstgid')); tp = os.path.join(d, ts.get('source')); t = ET.parse(tp).getroot()
    tw, th = int(t.get('tilewidth')), int(t.get('tileheight'))
    imel = t.find('image')
    if imel is not None:
        src = load(os.path.join(os.path.dirname(tp), imel.get('source'))); cols = int(t.get('columns'))
        n = int(t.get('tilecount'))
        for i in range(n):
            tiles[first+i] = (src, (i % cols)*tw, (i//cols)*th, tw, th)
    for tl in t.findall('tile'):
        i = int(tl.get('id')); ie = tl.find('image')
        if ie is not None:
            src = load(os.path.join(os.path.dirname(tp), ie.get('source')))
            tiles[first+i] = (src, int(tl.get('x', 0)), int(tl.get('y', 0)), int(tl.get('width', ie.get('width'))), int(tl.get('height', ie.get('height'))))
        for p in tl.iter('property'):
            if p.get('name') == 'solido' and p.get('value') == 'true': solid.add(first+i)
W, H = MW*TW, MH*TW
canvas = Image.new('RGBA', (W, H), (0, 0, 0, 255))
def piece(g):
    src, x, y, w, h = tiles[g]; return src.crop((x, y, x+w, y+h))
sol = np.zeros((MH, MW), bool)
objs = []
for el in m:
    if el.tag == 'layer':
        vals = [int(v) for v in el.find('data').text.replace('\n', '').split(',')]
        for i, g in enumerate(vals):
            if g == 0: continue
            if g in solid: sol[i//MW, i % MW] = True
            p = piece(g); canvas.alpha_composite(p, ((i % MW)*TW, (i//MW)*TW + TW - p.size[1]))
    elif el.tag == 'objectgroup':
        for o in el.findall('object'):
            if o.get('gid') is None: objs.append(('ponto', o)); continue
            g = int(o.get('gid')); p = piece(g); x = round(float(o.get('x'))); y = round(float(o.get('y'))) - p.size[1]
            if o.get('type') in ('parede', 'tapete'): canvas.alpha_composite(p, (x, y))
            else: objs.append((y + p.size[1], (p, x, y, o)))
pts = [o for o in objs if o[0] == 'ponto']; objs = sorted([o for o in objs if o[0] != 'ponto'], key=lambda t: t[0])
for _, (p, x, y, o) in objs:
    canvas.alpha_composite(p, (x, y))
if '--solido' in sys.argv:
    ov = np.zeros((H, W, 4), np.uint8)
    for ty, tx in zip(*np.nonzero(sol)): ov[ty*TW:(ty+1)*TW, tx*TW:(tx+1)*TW] = (255, 0, 0, 70)
    for _, (p, x, y, o) in objs:
        pe = [int(q.get('value')) for q in o.iter('property') if q.get('name') == 'pe']
        f = pe[0] if pe else max(6, round(p.size[1]*0.42))
        ov[max(0, y+p.size[1]-f):y+p.size[1], max(0, x+1):x+p.size[0]-1] = (0, 0, 255, 110)
    canvas.alpha_composite(Image.fromarray(ov))
for _, o in pts:
    x, y = round(float(o.get('x'))), round(float(o.get('y')))
    for dx in range(-4, 5): 
        for dy in range(-4, 5): 
            if 0 <= x+dx < W and 0 <= y+dy < H: canvas.putpixel((x+dx, y+dy), (255, 0, 255, 255))
if len(sys.argv) > 4 and sys.argv[4].count(',') == 3:
    x0, y0, x1, y1 = map(int, sys.argv[4].split(',')); canvas = canvas.crop((x0, y0, x1, y1)); W, H = canvas.size
canvas = canvas.resize((int(W*scale), int(H*scale)), Image.NEAREST if scale >= 1 else Image.BOX)
canvas.convert('RGB').save(outp)
