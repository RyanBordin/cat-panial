# Moitas de esconder de cada bioma (Rivera, Baixada, praia, pântano, deserto),
# desenhadas a partir do arbusto da floresta: mesmas três cores por peça, sem
# contorno preto, 20x15 (o largo 28-30x15). Os PNG em moitas_bioma/ são a arte
# aprovada pelo Ryan (09/12/2026); aqui só se anima: o vento verga o alto da
# moita e a sacudida (o gato passando) empurra pros lados.
import math, os
import numpy as np
from PIL import Image
import remaster as RM

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'moitas_bioma')

# nome -> bioma (só para documentar; quem escolhe onde vai é o espalhador)
MOITAS = {
    'arbusto_podado': 'rivera', 'arbusto_hortensia': 'rivera', 'arbusto_podado_largo': 'rivera',
    'mato_seco': 'baixada', 'mato_baldio': 'baixada',
    'moita_restinga': 'praia', 'moita_capim_duna': 'praia',
    'moita_junco': 'pantano', 'moita_brejo_alta': 'pantano',
    'moita_seca': 'deserto', 'moita_capim_seco': 'deserto',
}
PAD = 3


def _quadros(nome, vento_n, sacode_n, push):
    img = np.array(Image.open(os.path.join(HERE, nome + '.png')).convert('RGBA'))
    img = np.pad(img, ((PAD, 0), (PAD, PAD), (0, 0)))
    mat = np.where(img[:, :, 3] > 0, 0, -1)
    h = img.shape[0]
    top = int(np.nonzero(mat >= 0)[0].min())
    alto = max(1, h - 2 - top)

    def verga(A):
        dxs = [int(round(A * np.clip((h - 2 - y) / alto, 0, 1) ** 1.4)) for y in range(h)]
        return RM.shear(img, mat, [0], dxs)
    vento = [verga(math.sin(math.tau * i / vento_n) * 0.7) for i in range(vento_n)]
    sd = [verga(push(i, 1) * 2.6) for i in range(sacode_n)]
    se = [verga(push(i, -1) * 2.6) for i in range(sacode_n)]
    return vento, sd, se


def todas(Item, vento_n, sacode_n, push):
    out = []
    for nome in MOITAS:
        v, d, e = _quadros(nome, vento_n, sacode_n, push)
        out.append(Item(nome, v, d, e, kind='livre'))
    return out
