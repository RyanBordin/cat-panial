# Espalha as moitas de esconder (tools/cenario/moitas_bioma.py) por Rivera,
# sem gerar a cidade de novo. Regras (aprovadas pelo Ryan em 09/12/2026):
#   - só na grama do lado das casas (até 2 tiles de uma casa), nunca em rua,
#     praça de pedra, calçada, água ou na frente de porta; na Baixada (terra)
#     vale também a terra do lado das casas;
#   - escolhe os pontos um a um, sempre o que deixa mais chão andável com um
#     esconderijo a até 15 tiles; NPCs, gatos, cavernas e segredos valem mais;
#   - pelo menos 8 tiles entre dois pontos; perto de lugar importante vão 2
#     moitas juntas;
#   - o estilo vem do bairro da casa mais perto, sorteado pelo lugar (rodar de
#     novo dá o mesmo resultado).
# Rodar de novo tira as moitas que este script pôs antes e põe de novo.
#
# Uso: PIXELARTPACK=<pack> python3 moitas.py <pasta com rivera.tmx> [prévia.png]
#      grava por cima de rivera.tmx, rivera-objetos.tsx e cenario-pecas.png:
#      faça cópia antes.
import math, os, re, sys, zlib
import xml.etree.ElementTree as ET
import numpy as np
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'cenario'))
import exporta  # noqa: E402
import moitas_bioma as MB  # noqa: E402

T = 16
RAIO = 15          # tiles: um esconderijo cobre o chão até aqui
LONGE = 8          # tiles entre dois pontos
PERTO_CASA = 2     # tiles da parede da casa
MAX_PONTOS = 130

ESTILO = {
    'baixada': ['mato_seco', 'mato_baldio', 'mato_seco'],
    'cais': ['moita_restinga', 'arbusto_podado'],
    'arrabalde': ['arbusto_podado', 'mato_seco', 'arbusto_hortensia'],
    'centro': ['arbusto_hortensia', 'arbusto_podado', 'arbusto_podado_largo'],
    'flores': ['arbusto_hortensia', 'arbusto_podado', 'arbusto_hortensia'],
    'lirios': ['arbusto_podado_largo', 'arbusto_hortensia', 'arbusto_podado'],
    'colina': ['arbusto_podado_largo', 'arbusto_hortensia'],
    'oficinas': ['mato_baldio', 'arbusto_podado'],
    'encosta': ['mato_seco', 'arbusto_podado'],
}
TERRA_VALE = {'baixada'}


def hsh(*a):
    return zlib.crc32(repr(a).encode())


def camada(tmx, nome, W, H):
    m = re.search(rf'<layer [^>]*name="{nome}"[^>]*>\s*<data encoding="csv">(.*?)</data>', tmx, re.S)
    return np.array([int(v) for v in m.group(1).replace('\n', '').split(',')]).reshape(H, W)


def main(pasta, previa=None):
    tmx_p = os.path.join(pasta, 'rivera.tmx')
    tsx_p = os.path.join(pasta, 'rivera-objetos.tsx')
    tmx = open(tmx_p, encoding='utf-8').read()
    W = int(re.search(r"<map [^>]* width=\"(\d+)\"", tmx).group(1))
    H = int(re.search(r"<map [^>]* height=\"(\d+)\"", tmx).group(1))
    first = int(re.search(r'<tileset firstgid="(\d+)" source="rivera-objetos.tsx"', tmx).group(1))
    chao = camada(tmx, 'chao', W, H)
    bloq = camada(tmx, 'bloqueio', W, H) != 0

    # grama: o bloco do chão é verde
    sheet = Image.open(os.path.join(pasta, 'rivera-chao.png')).convert('RGB')
    cols = sheet.size[0] // T
    sa = np.asarray(sheet).astype(int)
    verde_de = {}
    grama = np.zeros((H, W), bool)
    for y in range(H):
        for x in range(W):
            g = chao[y, x]
            if g <= 0:
                continue
            t = g - 1
            if t not in verde_de:
                b = sa[(t // cols) * T:(t // cols + 1) * T, (t % cols) * T:(t % cols + 1) * T]
                r_, g_, b_ = b[:, :, 0], b[:, :, 1], b[:, :, 2]
                verde_de[t] = ((g_ > r_ + 12) & (g_ > b_ + 8)).mean() > 0.55
            grama[y, x] = verde_de[t]

    # tira as moitas que este script pôs antes
    tmx = re.sub(r'\n?\s*<object [^>]*name="(%s)"[^>]*/>' % '|'.join(MB.MOITAS), '', tmx)

    # objetos que ficaram (ocupam o chão) e casas
    grp = re.search(r'(<objectgroup [^>]*name="coisas"[^>]*>)(.*?)(</objectgroup>)', tmx, re.S)
    ocup = np.zeros((H, W), bool)
    casas = []
    outros = ''.join(g for g in re.findall(r'<objectgroup [^>]*name="no_chao"[^>]*>(.*?)</objectgroup>', tmx, re.S))
    for a in re.findall(r'<object ([^>]*?)/?>', grp.group(2) + outros):
        d = dict(re.findall(r'(\w+)="([^"]*)"', a))
        if 'width' not in d:
            continue
        x, y, w, h = (float(d[k]) for k in ('x', 'y', 'width', 'height'))
        if 'gid' in d:
            y -= h
        nome = d.get('name', '')
        grande = w >= 60 and h >= 60
        y0 = y if grande or d.get('type') in ('parede', 'tapete') else y + h * 0.55
        ocup[max(0, int(y0 // T)):min(H, int((y + h - 1) // T) + 1),
             max(0, int(x // T)):min(W, int((x + w - 1) // T) + 1)] = True
        m = re.match(r'casa_([a-z]+)_\d+', nome)
        if m or grande:
            casas.append((m.group(1) if m else None, x, y, w, h))
    perto = np.zeros((H, W), bool)
    porta = np.zeros((H, W), bool)
    for _b, x, y, w, h in casas:
        perto[max(0, int(y // T) - 1):min(H, int((y + h) // T) + PERTO_CASA + 1),
              max(0, int(x // T) - PERTO_CASA):min(W, int((x + w) // T) + PERTO_CASA)] = True
        cx, by = int((x + w / 2) // T), int((y + h) // T)
        porta[max(0, by - 1):min(H, by + 3), max(0, cx - 2):min(W, cx + 3)] = True
    bairros = [(b, (x + w / 2) / T, (y + h / 2) / T) for b, x, y, w, h in casas if b]

    def bairro(tx, ty):
        return min(bairros, key=lambda c: (c[1] - tx) ** 2 + (c[2] - ty) ** 2)[0] if bairros else 'centro'

    livre = ~bloq & ~ocup & ~porta
    cand = []
    for y in range(H - 1):
        for x in range(W - 1):
            if not (perto[y, x] and livre[y:y + 2, x:x + 2].all()):
                continue
            if grama[y:y + 2, x:x + 2].all() or bairro(x, y) in TERRA_VALE:
                cand.append((x, y))

    # pontos importantes da camada "povoar"
    poi = []
    pg = re.search(r'<objectgroup [^>]*name="povoar"[^>]*>(.*?)</objectgroup>', tmx, re.S)
    if pg:
        for a in re.findall(r'<object ([^>]*?)/?>', pg.group(1)):
            d = dict(re.findall(r'(\w+)="([^"]*)"', a))
            if d.get('name', '').startswith(('npc_', 'gato_', 'caverna_', 'segredo_')):
                poi.append((float(d['x']) / T, float(d['y']) / T))
    poi = np.array(poi) if poi else np.zeros((0, 2))

    ay, ax = np.nonzero(~bloq[::2, ::2])
    andavel = np.stack([ax * 2, ay * 2], 1)
    coberto = np.zeros(len(andavel), bool)
    C = np.array(cand)
    escolhas = []
    usado = np.zeros(len(C), bool)
    while len(escolhas) < MAX_PONTOS:
        melhor = None
        resto = andavel[~coberto]
        for i in np.nonzero(~usado)[0]:
            cx, cy = C[i]
            n = int((((resto[:, 0] - cx) ** 2 + (resto[:, 1] - cy) ** 2) <= RAIO * RAIO).sum())
            b = int((((poi[:, 0] - cx) ** 2 + (poi[:, 1] - cy) ** 2) <= 100).sum()) if len(poi) else 0
            sc = n + b * 6
            if melhor is None or sc > melhor[0]:
                melhor = (sc, i, b)
        if melhor is None or melhor[0] < 12:
            break
        _sc, i, b = melhor
        cx, cy = C[i]
        escolhas.append((int(cx), int(cy), b > 0))
        coberto |= ((andavel[:, 0] - cx) ** 2 + (andavel[:, 1] - cy) ** 2) <= RAIO * RAIO
        usado |= ((C[:, 0] - cx) ** 2 + (C[:, 1] - cy) ** 2) < LONGE * LONGE

    # peças na folha (cenario-pecas.png) e no tsx
    img, pos = exporta.folha()
    img.save(os.path.join(pasta, 'cenario-pecas.png'))
    tsx = ET.parse(tsx_p)
    root = tsx.getroot()
    tid = {}
    for t in root.findall('tile'):
        tid[t.find('properties/property[@name="nome"]').get('value')] = int(t.get('id'))
    prox = max(tid.values(), default=-1) + 1
    for nome in MB.MOITAS:
        px, py, w, h, _k = pos[nome]
        if nome in tid:
            t = root.find(f'tile[@id="{tid[nome]}"]')
            t.set('x', str(px)); t.set('y', str(py)); t.set('width', str(w)); t.set('height', str(h))
            im = t.find('image')
        else:
            t = ET.SubElement(root, 'tile', id=str(prox), x=str(px), y=str(py), width=str(w), height=str(h))
            pr = ET.SubElement(ET.SubElement(t, 'properties'), 'property', name='nome', value=nome)
            im = ET.SubElement(t, 'image')
            tid[nome] = prox
            prox += 1
        im.set('source', 'cenario-pecas.png'); im.set('width', str(img.size[0])); im.set('height', str(img.size[1]))
    root.set('tilecount', str(prox))
    ET.indent(tsx, ' ')
    tsx.write(tsx_p, encoding='UTF-8', xml_declaration=True)

    def cabe(x, yb, w, h, b):
        """Todo o pé da moita (a metade de baixo) cai em chão livre e permitido."""
        x0, x1 = int(x // T), int((x + w - 1) // T)
        y0, y1 = int((yb - h * 0.5) // T), int((yb - 1) // T)
        if x0 < 0 or y0 < 0 or x1 >= W or y1 >= H:
            return False
        if not livre[y0:y1 + 1, x0:x1 + 1].all() or ocup[y0:y1 + 1, x0:x1 + 1].any():
            return False
        return b in TERRA_VALE or grama[y0:y1 + 1, x0:x1 + 1].all()

    # objetos novos
    nid = int(re.search(r'nextobjectid="(\d+)"', tmx).group(1))
    novos, marcas = [], []
    for cx, cy, importante in escolhas:
        b = bairro(cx, cy)
        estilos = ESTILO.get(b, ESTILO['centro'])
        n_moitas = 2 if importante else 1
        for k in range(n_moitas):
            nome = estilos[hsh(cx, cy, k) % len(estilos)]
            _px, _py, w, h, _k = pos[nome]
            x = cx * T + (hsh(cx, cy, 'x', k) % 9) - 4 + k * (w - 4)
            yb = (cy + 2) * T - (hsh(cx, cy, 'y', k) % 5) + k * 3
            if not cabe(x, yb, w, h, bairro(cx, cy)):
                # tenta um pouco em volta; se não couber, essa fica de fora
                for dx, dy in ((-8, 0), (8, 0), (0, -8), (-16, 0), (16, 0), (0, 8), (-8, -8), (8, -8)):
                    if cabe(x + dx, yb + dy, w, h, bairro(cx, cy)):
                        x, yb = x + dx, yb + dy
                        break
                else:
                    continue
            ocup[int((yb - h * 0.5) // T):int((yb - 1) // T) + 1, int(x // T):int((x + w - 1) // T) + 1] = True
            novos.append(f'  <object id="{nid}" name="{nome}" type="livre" gid="{first + tid[nome]}" '
                         f'x="{x}" y="{yb}" width="{w}" height="{h}"/>')
            marcas.append((nome, x, yb - h, w, h))
            nid += 1
    corpo = grp.group(2).rstrip() + '\n' + '\n'.join(novos) + '\n '
    tmx = tmx[:grp.start(2)] + corpo + tmx[grp.end(2):]
    tmx = re.sub(r'nextobjectid="\d+"', f'nextobjectid="{nid}"', tmx, count=1)
    open(tmx_p, 'w', encoding='utf-8').write(tmx)
    print(f'{len(escolhas)} esconderijos, {len(novos)} moitas, cobertura {coberto.mean() * 100:.0f}% do chão andável')

    if previa:
        base = os.path.join(pasta, 'rivera.png')
        if not os.path.exists(base):
            print('sem rivera.png na pasta: prévia não gerada')
            return
        fundo = Image.open(base).convert('RGB')
        S = 4
        out = fundo.resize((fundo.size[0] // S, fundo.size[1] // S), Image.BILINEAR)
        d = ImageDraw.Draw(out)
        for nome, x, y, w, h in marcas:
            cx, cy = (x + w / 2) / S, (y + h / 2) / S
            d.ellipse((cx - 5, cy - 5, cx + 5, cy + 5), fill=(30, 140, 60), outline=(255, 255, 255), width=2)
        out.save(previa)


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else None)
