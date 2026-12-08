# NPCs minimalistas (estilo aprovado pelo Ryan em 07/12/2026)

Esta pasta é a referência dos NPCs do Prismo. Quando os NPCs forem pro jogo,
o código em Rust deve reproduzir exatamente estas regras.

## O estilo (do print de referência)
- Uns 16 px de altura, desenhados na mesma escala de pixel do gato (escala 2 no mapa).
- Cabeça 4x4 sem olhos, pescoço de 1 linha, tronco 4 de largura,
  bracinhos e perninhas de 1 px. Cores chapadas e foscas, sem contorno preto.
- Animação: andar em 4 quadros (perna de trás em diagonal, junto, a outra, junto;
  o braço do lado sobe 1 px) e parado em 2 (respira: o corpo desce 1 px).

## O gerador (esboco1.py, o escolhido)
Corpo único de 8x16. Sorteia por pesos: cabelo (espetado, curto, comprido,
coque, franja, careca), camisa (lisa, jaqueta, regata, colete, vestido),
pernas (calça, bermuda, saia), acessório (boné, chapéu, bolsa, cachecol,
óculos, bengala, lenço). `esboco2.py` (tipos de corpo, 2 quadros) fica como
alternativa guardada.

## Cor por região (regioes.py)
Cada canto do mapa tem a sua lógica de pele, cabelo e roupa, e pesos
próprios de roupa e acessório:
- **Rivera** (a primeira a fazer): pardos a loiros, roupa de cidade nas cores do print.
- Praia: mais pardos, pele de sol, regata, bermuda, boné e chapéu.
- Pântano: pele clara acinzentada, roupa musgo e terra, chapéu, bengala.
- Deserto: pele escura, cabelo preto, túnica e lenço cor de areia.

## Gerar as prévias
    cd tools/npcs
    python3 render.py esboco1 previas/esboco1   # .png (folha) e .gif (multidão)
    python3 render.py esboco2 previas/esboco2

## No jogo (native/src/povo.rs)
O gerador foi portado pro Rust com as mesmas peças, poses e pesos de Rivera.
Cada ponto `npc_<papel>` do mapa vira um NPC (o papel escolhe a roupa, o jeito
de andar e a fala) e mais 40 passantes andam pela cidade. Os pontos
`gato_<nome>` viram gatos com o desenho do gato simples em outras pelagens
(o gato secreto ainda não aparece).
Fora de Rivera, as vilas da praia, do pântano e do deserto sorteiam com a
paleta e os pesos da própria região (`paleta_do` em povo.rs), e os papéis
de lá (pescadora, erveira, aguadeiro...) só usam cores dessa paleta. O visual de cada um é sorteado a partir
do nome do ponto, então é sempre o mesmo. Prévias: `POVO_FILME=pasta cargo
test --release --test povo filme_povo -- --ignored`.
