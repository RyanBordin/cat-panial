# Prévia do bestiário: uma folha por região (quadros parados) e um gif com
# todos andando e atacando. Uso: python3 previa.py <pasta de saída>
import os, sys
from PIL import Image, ImageDraw

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'npcs'))
from npcs import cat_frames, font, PAL  # noqa: E402
from bestiario import REGIOES  # noqa: E402

S = 8
INK = (42, 40, 60)
CAT = cat_frames()


def grid_px(grid, pal):
    h = len(grid)
    out = {}
    for y, row in enumerate(grid):
        for x, ch in enumerate(row):
            if ch != '.' and ch in pal:
                out[(x, y - (h - 1))] = pal[ch]
    return out


def draw(img, px, ox, feet, s=S):
    d = ImageDraw.Draw(img)
    for (x, y), c in px.items():
        c = PAL[c] if isinstance(c, str) else c
        d.rectangle([ox + x * s, feet + y * s, ox + x * s + s - 1, feet + y * s + s - 1], fill=c)


def width(px):
    return max(x for x, _ in px) + 1


def darken(c, k=0.8):
    return tuple(int(v * k) for v in c)


def hearts(n):
    return ('♥' * (n // 2)) + ('½' if n % 2 else '')


def sheet(reg, out):
    R = REGIOES[reg]
    W = 1500
    rows = len(R['mobs'])
    H = 200 + rows * 210 + 90
    img = Image.new('RGB', (W, H), R['fundo'])
    d = ImageDraw.Draw(img)
    light = reg == 'Caverna'
    tc = (236, 230, 214) if light else INK
    d.text((40, 30), reg, font=font(40), fill=tc)
    d.text((40, 88), R['texto'], font=font(20, False), fill=tc)
    d.text((40, 120), 'vida em golpes de espada  ·  dano em setas (½ = meia)  ·  o gato do jogo na mesma escala',
           font=font(16, False), fill=tc)
    y = 200
    for m in R['mobs']:
        feet = y + 160
        d.rectangle([30, feet + 1, W - 30, feet + 18], fill=R['chao'])
        draw(img, CAT['walk1'], 30, feet)
        x = 200
        for g in m['anda'] + [m['ataque']]:
            px = grid_px(g, m['pal'])
            draw(img, px, x, feet)
            x += width(px) * S + 24
        tx = 860
        d.text((tx, y + 10), m['nome'], font=font(26), fill=tc)
        d.text((tx, y + 48), f"vida {m['vida']}   dano {hearts(m['dano'])}", font=font(20), fill=tc)
        words, line, ly = m['jeito'].split(), '', y + 82
        for w in words:
            if len(line) + len(w) > 62:
                d.text((tx, ly), line, font=font(18, False), fill=tc)
                line, ly = '', ly + 24
            line = (line + ' ' + w).strip()
        d.text((tx, ly), line, font=font(18, False), fill=tc)
        y += 210
    d.text((40, y + 10), 'Chefe: ' + R['chefe'], font=font(20), fill=tc)
    img.save(os.path.join(out, f"{reg.lower().replace('â', 'a')}.png"))
    return img


def gif(out):
    # Uma faixa por região, cada monstro andando no lugar e atacando de vez em quando.
    regs = list(REGIOES)
    BW, BH, s = 960, 110, 4
    frames = []
    for t in range(24):
        img = Image.new('RGB', (BW, BH * len(regs)), (0, 0, 0))
        d = ImageDraw.Draw(img)
        for i, reg in enumerate(regs):
            R = REGIOES[reg]
            y0 = i * BH
            d.rectangle([0, y0, BW, y0 + BH], fill=R['fundo'])
            feet = y0 + BH - 24
            d.rectangle([0, feet + 1, BW, y0 + BH], fill=R['chao'])
            tc = (236, 230, 214) if reg == 'Caverna' else INK
            d.text((10, y0 + 6), reg, font=font(16), fill=tc)
            cf = ['walk1', 'walk2', 'walk3', 'walk4'][(t // 2) % 4]
            draw(img, CAT[cf], 14, feet, s)
            x = 110
            for j, m in enumerate(R['mobs']):
                atk = (t + j * 6) % 24 >= 20
                g = m['ataque'] if atk else m['anda'][(t // 3) % 2]
                px = grid_px(g, m['pal'])
                draw(img, px, x, feet, s)
                x += 210
        frames.append(img)
    frames[0].save(os.path.join(out, 'bestiario.gif'), save_all=True, append_images=frames[1:],
                   duration=120, loop=0)


if __name__ == '__main__':
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for reg in REGIOES:
        sheet(reg, out)
    gif(out)
