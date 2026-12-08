# Troca as peças de Rivera pelas redesenhadas (tools/cenario), sem gerar a
# cidade de novo: o traçado, as casas, os pontos e tudo o que foi mexido no
# Tiled ficam como estão; só a imagem de cada peça muda (centro e pé no
# mesmo lugar). Peças que têm versão virada (_v) ganham uma ou outra pelo
# lugar onde estão.
#
# Uso: PIXELARTPACK=<pack> python3 trocar_pecas.py <pasta com rivera.tmx> [saída]
#      (sem saída: grava por cima, na mesma pasta; faça cópia antes)
# Precisa de cenario-pecas.png na pasta (o gerador do mundo grava; este
# script grava também).
import os, re, sys, zlib
import xml.etree.ElementTree as ET
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'cenario'))
import exporta  # noqa: E402
import rivera as RV  # noqa: E402

# Faixas e roupas no varal eram "tapete" (pintadas no chão): agora mexem no
# vento, então viram objeto por onde o gato passa por baixo.
LIVRE = {'bandeirinhas', 'bandeirinhas3', 'varal', 'varal_b', 'varal_b2'}


def alias(n):
    return RV.JA_FEITAS.get(n, RV.RENOME.get(n, n))


def main(src, dst):
    img, pos = exporta.folha()
    img.save(os.path.join(dst, 'cenario-pecas.png'))
    tsx = ET.parse(os.path.join(src, 'rivera-objetos.tsx')).getroot()
    old = {}
    for t in tsx.findall('tile'):
        nome = t.find('properties/property[@name="nome"]').get('value')
        im = t.find('image')
        old[int(t.get('id'))] = dict(nome=nome, x=int(t.get('x')), y=int(t.get('y')), w=int(t.get('width')),
                                     h=int(t.get('height')), src=im.get('source'), iw=int(im.get('width')),
                                     ih=int(im.get('height')))
    tmx = open(os.path.join(src, 'rivera.tmx'), encoding='utf-8').read()
    first = int(re.search(r'<tileset firstgid="(\d+)" source="rivera-objetos.tsx"', tmx).group(1))

    tiles = []           # (nome, dict)
    tid = {}

    def tile_of(nome, d):
        if nome not in tid:
            tid[nome] = len(tiles)
            tiles.append((nome, d))
        return tid[nome]

    iw, ih = img.size
    troca = {}
    n_obj = [0, 0]

    def sub(mo):
        o = mo.group(0)
        g = int(re.search(r' gid="(\d+)"', o).group(1))
        flags, g0 = g & 0xf0000000, g & 0x0fffffff
        t = old.get(g0 - first)
        if t is None:
            return o
        n_obj[0] += 1
        novo = alias(t['nome'])
        x = int(float(re.search(r' x="([-\d.]+)"', o).group(1)))
        y = int(float(re.search(r' y="([-\d.]+)"', o).group(1)))
        if novo in pos:
            if novo + '_v' in pos and zlib.crc32(f'{x},{y}'.encode()) & 1:
                novo = novo + '_v'
            px, py, w, h, _k = pos[novo]
            k = tile_of(novo, dict(nome=novo, x=px, y=py, w=w, h=h, src='cenario-pecas.png', iw=iw, ih=ih))
            ow = int(re.search(r' width="(\d+)"', o).group(1))
            nx = x + (ow - w) // 2
            o = re.sub(r' gid="\d+"', f' gid="{flags | (first + k)}"', o)
            o = re.sub(r' x="[-\d.]+"', f' x="{nx}"', o, count=1)
            o = re.sub(r' width="\d+"', f' width="{w}"', o)
            o = re.sub(r' height="\d+"', f' height="{h}"', o)
            nm = re.search(r' name="([^"]*)"', o).group(1)
            if nm == t['nome']:
                o = o.replace(f' name="{nm}"', f' name="{novo}"', 1)
            if t['nome'] in LIVRE:
                o = re.sub(r' type="[^"]*"', ' type="livre"', o)
            troca[t['nome']] = troca.get(t['nome'], 0) + 1
            n_obj[1] += 1
        else:
            k = tile_of(t['nome'], t)
            o = re.sub(r' gid="\d+"', f' gid="{flags | (first + k)}"', o)
        return o

    tmx = re.sub(r'<object [^>]*gid="\d+"[^>]*>', sub, tmx)

    # pé (propriedade pe) maior que a peça nova: corta
    def fix_pe(mo):
        h = int(mo.group(2))
        pe = int(mo.group(4))
        return mo.group(0).replace(f'value="{pe}"', f'value="{min(pe, h)}"') if pe > h else mo.group(0)
    tmx = re.sub(r'(<object [^>]* height="(\d+)">)(\s*<properties>\s*<property name="pe" type="int" value="(\d+)"/>)',
                 fix_pe, tmx)

    tw = max(d['w'] for _, d in tiles)
    th = max(d['h'] for _, d in tiles)
    s = ['<?xml version="1.0" encoding="UTF-8"?>',
         f'<tileset version="1.10" tiledversion="1.11.0" name="rivera-objetos" tilewidth="{tw}" tileheight="{th}" '
         f'tilecount="{len(tiles)}" columns="0">',
         ' <grid orientation="orthogonal" width="1" height="1"/>']
    for i, (nome, d) in enumerate(tiles):
        s.append(f' <tile id="{i}" x="{d["x"]}" y="{d["y"]}" width="{d["w"]}" height="{d["h"]}">\n  <properties>\n'
                 f'   <property name="nome" value="{nome}"/>\n  </properties>\n'
                 f'  <image source="{d["src"]}" width="{d["iw"]}" height="{d["ih"]}"/>\n </tile>')
    s.append('</tileset>')
    open(os.path.join(dst, 'rivera-objetos.tsx'), 'w', encoding='utf-8').write('\n'.join(s) + '\n')
    open(os.path.join(dst, 'rivera.tmx'), 'w', encoding='utf-8').write(tmx)
    print(f'rivera: {n_obj[1]} de {n_obj[0]} objetos trocados ({len(troca)} peças diferentes), '
          f'{len(tiles)} peças no tileset')
    return troca


if __name__ == '__main__':
    src = sys.argv[1]
    dst = sys.argv[2] if len(sys.argv) > 2 else src
    os.makedirs(dst, exist_ok=True)
    main(src, dst)
