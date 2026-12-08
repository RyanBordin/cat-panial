# Seixo: bichinho de corpo mole que carrega uma pedra lisa nas costas.
# Fica afundado na água (ou na terra) só com a pedra e os olhinhos de fora,
# sobe de repente, enche as bochechas e cospe uma pedrinha no gato. Mesmo
# desenho e jeito em todo lugar; só muda a cor de cada região.
#
# A origem é a linha da água/terra (y = 0): o que fica abaixo dela não
# aparece. `fundo` (0..1) diz quanto do corpo está de fora.
import math
from rig import P, Canvas, wave, ease

ALTURA = 11  # do pé da barriga ao topo da pedra


def _cores(pedra, pedra2, pedra3, corpo, corpo2, barriga, olho='#f4f0de', pupila='#1c1a24',
           boca='#5a2a36', detalhe=None, brilho=False):
    return dict(s=P(pedra), s2=P(pedra2), s3=P(pedra3), b=P(corpo), b2=P(corpo2), v=P(barriga),
                w=P(olho), k=P(pupila), m=P(boca), x=P(detalhe) if detalhe else None, brilho=brilho)


VARIANTES = [
    # nome, região, cores, onde se esconde
    ('seixo_riacho', 'Floresta', _cores('#8a96a6', '#6a7486', '#aeb8c6', '#4f9a8a', '#3a7668', '#8cc8a8'),
     'água'),
    ('seixo_praia', 'Praia', _cores('#d8c6a0', '#b49c76', '#eee2c4', '#e07a5a', '#b45a44', '#f2b48a',
                                    detalhe='#f6f0e0'), 'água'),
    ('seixo_lodo', 'Pântano', _cores('#5e6a48', '#454f36', '#7a8a5a', '#8a7a52', '#665a3c', '#b0a070',
                                     detalhe='#7fa04a', pupila='#2a2014'), 'água'),
    ('seixo_oasis', 'Deserto', _cores('#c47a4a', '#9a5a36', '#dc9a66', '#5fb0a6', '#438a84', '#a6dccc',
                                      detalhe='#e8c890'), 'terra'),
    ('seixo_gruta', 'Caverna', _cores('#4a4a5c', '#363646', '#64647a', '#a89ac8', '#7e72a0', '#cfc6e4',
                                      olho='#d8f6ff', pupila='#3ad0e6', detalhe='#7ae6f0', brilho=True),
     'água'),
    ('seixo_rivera', 'Rivera', _cores('#b0aabc', '#8a8498', '#cac6d4', '#6a7ac8', '#4e5aa0', '#a8b4e8',
                                      detalhe='#8a8498'), 'água'),
    ('seixo_lago', 'Jardim', _cores('#e4e2da', '#bcbab0', '#f6f4ee', '#f08a3a', '#c46a2a', '#fae6cc',
                                    detalhe='#fae6cc'), 'água'),
]


def _bicho(cv, c, t, fora=1.0, bochecha=0.0, boca=0.0, frente=0.0, olho='aberto', racha=0.0,
           inclina=0.0, tremor=0.0):
    """Desenha o bicho com `fora` do corpo acima da linha y=0."""
    tmp = Canvas()
    dx = frente + tremor
    # Corpo mole (as bochechas incham pra frente e pros lados).
    by = -4.4
    tmp.ellipse(dx, by, 4.6 + bochecha * 0.6, 4.4 + bochecha * 0.3, c['b'], c['b2'], shade=0.25)
    tmp.ellipse(dx + 1.0, by + 2.0, 2.8 + bochecha * 0.4, 1.8, c['v'])
    if bochecha > 0.3:
        tmp.ellipse(dx + 2.6, by + 0.6, 1.4 + bochecha * 0.7, 1.3 + bochecha * 0.5, c['v'])
    # Boca redonda na frente: fechadinha, ou aberta no cuspe.
    mx, my = dx + 4.4 + bochecha * 0.6, by + 0.8
    if boca > 0.5:
        r = 0.9 + boca * 0.5
        tmp.ellipse(mx, my, r + 0.3, r + 0.3, c['b2'])
        tmp.ellipse(mx + 0.2, my, r - 0.3, r - 0.3, c['m'])
    else:
        tmp.put(mx, my, c['b2'])
        tmp.put(mx + 1, my, c['b2'])
        tmp.put(mx + 1, my - 1, c['b2'])
        tmp.put(mx + 1, my + 1, c['b2'])
    # Olhos grandes (o da frente 2x2, o de trás meio escondido).
    ex, ey = dx + 2.0, by - 2.0
    if olho == 'aberto':
        tmp.rect(ex, ey - 1, ex + 1, ey, c['w'])
        tmp.put(ex - 2, ey - 1, c['w'])
        tmp.put(ex - 2, ey, c['w'])
        tmp.put(ex + 1, ey, c['k'])
        tmp.put(ex - 2, ey, c['k'])
        if c['brilho']:
            tmp.put(ex + 1, ey - 1, c['k'])
    elif olho == 'fechado':
        tmp.rect(ex, ey, ex + 1, ey, c['b2'])
        tmp.put(ex - 2, ey, c['b2'])
    else:  # morto: xis
        tmp.put(ex, ey - 1, c['k'])
        tmp.put(ex + 1, ey, c['k'])
        tmp.put(ex + 1, ey - 1, c['k'])
        tmp.put(ex, ey, c['k'])
        tmp.put(ex - 2, ey, c['k'])
    # Pedra nas costas, inclinada pra trás.
    sx, sy = dx - 1.6 + inclina, by - 4.2
    tmp.ellipse(sx, sy, 4.6, 2.4, c['s'], c['s2'], c['s3'], shade=0.35, hi=0.3)
    tmp.put(sx - 2, sy - 1, c['s3'])
    if c['x'] is not None:
        # Detalhe da região: musgo, cracas, areia, cristal...
        for px, py in ((sx + 2, sy - 1), (sx - 3, sy), (sx + 0.5, sy - 2)):
            tmp.put(px, py, c['x'])
    if racha > 0:
        tmp.line(sx, sy - 2, sx + 0.8, sy, c['s2'])
        tmp.line(sx + 0.8, sy, sx - 0.4, sy + 2, c['s2'])
    # Só aparece o que está acima da linha.
    desce = round((1 - fora) * ALTURA)
    for (x, y), col in tmp.px.items():
        yy = y + desce
        if yy <= 0:
            cv.put(x, yy, col)


def faz(cores):
    def seixo(cv, anim, t):
        if anim == 'parado':
            # Escondido: só a pedra e os olhinhos de fora, boiando.
            _bicho(cv, cores, t, fora=0.5 + 0.03 * wave(t), olho='aberto' if t < 0.7 else 'fechado'
                   if t < 0.84 else 'aberto')
        elif anim == 'anda':
            # Afundado, só a pedra deslizando.
            _bicho(cv, cores, t, fora=0.3 + 0.03 * wave(t, 2), inclina=0.5 * wave(t))
        elif anim == 'prepara':
            # Pula pra fora e enche as bochechas.
            k = min(1.0, t / 0.5)
            fora = 0.5 + 0.5 * math.sin(k * math.pi / 2) + (0.08 * math.sin(k * math.pi) if k < 1 else 0)
            b = ease(max(0.0, (t - 0.35) / 0.65)) * 1.6
            _bicho(cv, cores, t, fora=fora, bochecha=b, frente=-0.8 * b / 1.6,
                   tremor=(0.5 if t > 0.6 and int(t * 12) % 2 else 0))
        elif anim == 'ataque':
            # Cospe: estica pra frente, boca aberta, a pedra sai (o jogo a solta).
            k = math.sin(min(1.0, t * 3) * math.pi / 2)
            volta = max(0.0, (t - 0.4) / 0.6)
            _bicho(cv, cores, t, bochecha=1.6 * (1 - k), boca=2 * k * (1 - volta) if t < 0.85 else 0,
                   frente=-0.8 + 2.2 * k * (1 - ease(volta)))
            if t < 0.34:
                # Baforada de água/poeira na boca.
                for i in range(3):
                    cv.put(7 + i + t * 6, -4 + (i - 1) * (1 + t * 3), cores['v'])
        elif anim == 'dano':
            _bicho(cv, cores, t, frente=-1.5, olho='fechado', inclina=-1, bochecha=-0.3)
        elif anim == 'morre':
            k = ease(t)
            fora = 1.0 if t < 0.3 else 1 - (t - 0.3) / 0.7
            _bicho(cv, cores, t, fora=fora, olho='morto', racha=1, inclina=-1.5 * k,
                   tremor=(0.6 if t < 0.3 and int(t * 16) % 2 else 0))
            # Bolhas subindo.
            for i in range(3):
                bt = (t * 1.4 + i * 0.33) % 1
                if t > 0.35:
                    cv.put(-2 + i * 2.5, -1 - bt * 8, cores['s3'])
    return seixo


MONSTROS = [(nome, faz(c)) for nome, _, c, _ in VARIANTES]
