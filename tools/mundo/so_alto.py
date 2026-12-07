"""Põe só a camada `alto` (árvores da mata desenhadas no chão, onde o gato
sobe) nos mapas que já existem, sem regravar o resto (nada do que foi
mexido no Tiled se perde).

Uso: gere os mapas numa pasta temporária e rode
    python3 so_alto.py <pasta temporária> <pasta dos mapas>
Os geradores são fixos (mesma semente), então as árvores costumam cair no
mesmo lugar. Mesmo assim, cada árvore é conferida: o chão desenhado do
mapa de agora, no retângulo dela, tem que ser igual ao do mapa novo. A que
não bate (mudou ou foi mexida) fica de fora.
"""
import os, re, sys
import numpy as np
from PIL import Image

GROUP = re.compile(r' <objectgroup id="\d+" name="alto"[^>]*>.*?</objectgroup>\n', re.S)
OBJ = re.compile(r'<object id="\d+" name="[^"]*" type="alto" x="(\d+)" y="(\d+)" width="(\d+)" height="(\d+)"/>')


def ground(tmx):
    """O chão inteiro do mapa (camada `chao` + folha -chao.png)."""
    text = open(tmx).read()
    m = re.search(r'<layer id="\d+" name="chao" width="(\d+)" height="(\d+)">\s*<data encoding="csv">(.*?)</data>', text, re.S)
    if not m:
        return None
    cols, rows = int(m.group(1)), int(m.group(2))
    grid = np.array([int(v) for v in m.group(3).replace('\n', '').split(',') if v.strip()]).reshape(rows, cols)
    tsx = re.search(r'<tileset firstgid="1" source="([^"]+)"', text).group(1)
    tsx_path = os.path.join(os.path.dirname(tmx), tsx)
    t = open(tsx_path).read()
    T = int(re.search(r'tilewidth="(\d+)"', t).group(1))
    tc = int(re.search(r'columns="(\d+)"', t).group(1))
    img = re.search(r'<image source="([^"]+)"', t).group(1)
    sheet = np.array(Image.open(os.path.join(os.path.dirname(tsx_path), img)).convert('RGBA'))
    out = np.zeros((rows * T, cols * T, 4), np.uint8)
    for r in range(rows):
        for c in range(cols):
            g = grid[r, c] - 1
            if g < 0:
                continue
            sr, sc = divmod(g, tc)
            out[r * T:(r + 1) * T, c * T:(c + 1) * T] = sheet[sr * T:(sr + 1) * T, sc * T:(sc + 1) * T]
    return out


def main(tmp, dst):
    for f in sorted(os.listdir(tmp)):
        if not f.endswith('.tmx'):
            continue
        new, old = os.path.join(tmp, f), os.path.join(dst, f)
        if not os.path.exists(old):
            continue
        g = GROUP.search(open(new).read())
        trees = OBJ.findall(g.group(0)) if g else []
        if not trees:
            continue
        a, b = ground(old), ground(new)
        if a is None or b is None or a.shape != b.shape:
            print(f'{f}: tamanho do mapa mudou, pulei')
            continue
        keep = []
        for x, y, w, h in trees:
            x, y, w, h = int(x), int(y), int(w), int(h)
            pa, pb = a[y:y + h, x:x + w, :3], b[y:y + h, x:x + w, :3]
            if pa.size and (np.abs(pa.astype(int) - pb.astype(int)).sum(2) <= 6).mean() >= 0.9:
                keep.append((x, y, w, h))
        text = GROUP.sub('', open(old).read())
        nxt = int(re.search(r'nextobjectid="(\d+)"', text).group(1))
        lid = int(re.search(r'nextlayerid="(\d+)"', text).group(1))
        out = [f' <objectgroup id="{lid}" name="alto" opacity="0.35">']
        for k, (x, y, w, h) in enumerate(keep):
            out.append(f'  <object id="{nxt + k}" name="arvore" type="alto" x="{x}" y="{y}" width="{w}" height="{h}"/>')
        out.append(' </objectgroup>\n')
        if keep:
            text = text.replace('</map>', '\n'.join(out) + '</map>')
            text = re.sub(r'nextobjectid="\d+"', f'nextobjectid="{nxt + len(keep)}"', text, count=1)
            text = re.sub(r'nextlayerid="\d+"', f'nextlayerid="{lid + 1}"', text, count=1)
        open(old, 'w').write(text)
        print(f'{f}: {len(keep)} de {len(trees)} árvores altas batem com o chão de agora')


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2])
