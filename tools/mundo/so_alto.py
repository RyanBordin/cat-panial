"""Põe só a camada `alto` (árvores da mata desenhadas no chão, onde o gato
sobe) nos mapas que já existem, sem regravar o resto (nada do que foi
mexido no Tiled se perde).

Uso: gere os mapas numa pasta temporária e rode
    python3 so_alto.py <pasta temporária> <pasta dos mapas>
Os geradores são fixos (mesma semente), então as árvores caem no mesmo
lugar dos mapas gerados antes. Se o chão desenhado não bater com o novo,
o mapa é pulado (alguém mexeu nele).
"""
import hashlib, os, re, sys

GROUP = re.compile(r' <objectgroup id="\d+" name="alto"[^>]*>.*?</objectgroup>\n', re.S)


def digest(p):
    return hashlib.sha1(open(p, 'rb').read()).hexdigest() if os.path.exists(p) else None


def main(tmp, dst):
    for f in sorted(os.listdir(tmp)):
        if not f.endswith('.tmx'):
            continue
        new, old = os.path.join(tmp, f), os.path.join(dst, f)
        if not os.path.exists(old):
            continue
        stem = f[:-4]
        if digest(os.path.join(tmp, stem + '-chao.png')) != digest(os.path.join(dst, stem + '-chao.png')):
            print(f'{f}: o chão mudou desde a última geração, pulei')
            continue
        g = GROUP.search(open(new).read())
        if not g:
            continue
        text = open(old).read()
        text = GROUP.sub('', text)
        nxt = int(re.search(r'nextobjectid="(\d+)"', text).group(1))
        lid = int(re.search(r'nextlayerid="(\d+)"', text).group(1))
        ids = iter(range(nxt, 10 ** 9))
        group = re.sub(r'<object id="\d+"', lambda m: f'<object id="{next(ids)}"', g.group(0))
        group = re.sub(r'<objectgroup id="\d+"', f'<objectgroup id="{lid}"', group, count=1)
        used = next(ids)
        text = text.replace('</map>', group + '</map>')
        text = re.sub(r'nextobjectid="\d+"', f'nextobjectid="{used}"', text, count=1)
        text = re.sub(r'nextlayerid="\d+"', f'nextlayerid="{lid + 1}"', text, count=1)
        open(old, 'w').write(text)
        print(f'{f}: {group.count("<object ")} árvores altas')


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2])
