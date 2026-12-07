# Paleta por região: cada canto do mapa tem a sua lógica de pele, cabelo
# e roupa. Cores chapadas e foscas, no tom do print de referência.

def h(s):
    s = s.lstrip('#')
    return tuple(int(s[i:i + 2], 16) for i in (0, 2, 4))


def dark(c, f=0.78):
    return tuple(int(v * f) for v in c)


# Cores do print (base da cidade)
AREIA, CREME = h('d4ba83'), h('d9d5bb')
ROXO, ROXO_E, ROSADO = h('825384'), h('674276'), h('af7c8c')
MARINHO, AZUL, PETROLEO = h('2a3573'), h('7093b8'), h('375375')

REGIOES = {
    'Rivera': dict(
        resumo='cidade: pardos a loiros, roupa de cidade',
        chao=AREIA, calcada=CREME,
        pele=[h('b07c5c'), h('c4926c'), h('d6a880'), h('9a6a4e')],
        cabelo=[h('4a3328'), h('6e4a32'), h('94683e'), h('bd955a'), h('dcbd7c')],
        roupa=[AZUL, MARINHO, PETROLEO, ROSADO, ROXO, ROXO_E, CREME],
        calca=[MARINHO, ROXO_E, PETROLEO, ROXO, h('5a4a62')],
        sapato=[MARINHO, ROXO_E, h('3a2c30')],
        acc=[MARINHO, AZUL, ROSADO, PETROLEO, CREME],
        camisa={'lisa': 3, 'jaqueta': 3, 'regata': 1, 'colete': 2, 'vestido': 2},
        pernas={'calça': 4, 'bermuda': 1, 'saia': 2},
        acess={'nada': 4, 'boné': 1, 'chapéu': 1, 'bolsa': 2, 'cachecol': 2, 'óculos': 2, 'bengala': 1},
        cabelo_tipo={'espetado': 2, 'curto': 3, 'comprido': 2, 'coque': 2, 'franja': 2, 'careca': 1},
    ),
    'Praia': dict(
        resumo='mais pardos, pele de sol, roupa leve e clara',
        chao=h('e3cf9c'), calcada=h('ecdfb8'),
        pele=[h('8e5a3c'), h('a26a46'), h('b37a52'), h('7a4c34')],
        cabelo=[h('2e2424'), h('4a3328'), h('6e4a32'), h('c9a466')],
        roupa=[h('d4786a'), h('6fb0b0'), h('ecdfb8'), AZUL, h('e0be66'), ROSADO],
        calca=[h('4f7fa8'), h('d4786a'), h('6fb0b0'), PETROLEO, h('e0be66')],
        sapato=[h('c79a6a'), h('8e5a3c'), PETROLEO],
        acc=[h('e0be66'), h('ecdfb8'), h('d4786a'), AZUL],
        camisa={'lisa': 2, 'jaqueta': 0, 'regata': 5, 'colete': 1, 'vestido': 2},
        pernas={'calça': 0, 'bermuda': 5, 'saia': 1},
        acess={'nada': 3, 'boné': 3, 'chapéu': 3, 'bolsa': 1, 'cachecol': 0, 'óculos': 3, 'bengala': 0},
        cabelo_tipo={'espetado': 3, 'curto': 3, 'comprido': 3, 'coque': 1, 'franja': 1, 'careca': 2},
    ),
    'Pântano': dict(
        resumo='pele clara e acinzentada, roupa musgo e terra, botas',
        chao=h('7f8a5e'), calcada=h('a3a47a'),
        pele=[h('cbb09c'), h('b59c88'), h('d9c3ae'), h('a08a7a')],
        cabelo=[h('2e2a2a'), h('7a3e2c'), h('8a8a80'), h('4a3a30')],
        roupa=[h('4f5e3c'), h('6e6a44'), h('5e4636'), h('586470'), h('8a7a5a')],
        calca=[h('3e3428'), h('4f5e3c'), h('4a4e56'), h('5e4636')],
        sapato=[h('2e2620'), h('3e3428')],
        acc=[h('8a7a5a'), h('3e3428'), h('6e6a44'), h('a3a47a')],
        camisa={'lisa': 2, 'jaqueta': 4, 'regata': 1, 'colete': 3, 'vestido': 1},
        pernas={'calça': 5, 'bermuda': 1, 'saia': 1},
        acess={'nada': 2, 'boné': 0, 'chapéu': 4, 'bolsa': 2, 'cachecol': 1, 'óculos': 0, 'bengala': 2},
        cabelo_tipo={'espetado': 1, 'curto': 2, 'comprido': 3, 'coque': 1, 'franja': 2, 'careca': 2},
    ),
    'Deserto': dict(
        resumo='pele escura, cabelo preto, túnica e lenço cor de areia',
        chao=h('dcb478'), calcada=h('e8cc98'),
        pele=[h('6e4430'), h('5a3626'), h('7e5038'), h('8e5c40')],
        cabelo=[h('241c1c'), h('2e2424'), h('3a2c26')],
        roupa=[h('eadcb8'), h('b0603e'), h('c89646'), MARINHO, h('d8c08e')],
        calca=[h('8a5a3a'), MARINHO, h('b0603e'), h('6a4a36')],
        sapato=[h('6a4a36'), h('3a2c26')],
        acc=[h('eadcb8'), h('b0603e'), MARINHO, h('c89646')],
        camisa={'lisa': 1, 'jaqueta': 1, 'regata': 1, 'colete': 2, 'vestido': 5},
        pernas={'calça': 3, 'bermuda': 0, 'saia': 2},
        acess={'nada': 2, 'boné': 0, 'chapéu': 1, 'bolsa': 2, 'cachecol': 1, 'óculos': 0, 'bengala': 1, 'lenço': 5},
        cabelo_tipo={'espetado': 1, 'curto': 3, 'comprido': 2, 'coque': 1, 'franja': 1, 'careca': 1},
    ),
}


def pick(r, weights):
    ks = [k for k, w in weights.items() for _ in range(w)]
    return r.choice(ks)


def other(r, opts, *avoid):
    c = [o for o in opts if o not in avoid]
    return r.choice(c or opts)
