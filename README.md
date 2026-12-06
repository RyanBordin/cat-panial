# 🐈 Cat Panial

Um gatinho em pixel art que mora na sua tela. Ele anda e corre pela barra de
tarefas, pula em cima das janelas abertas, brinca sozinho (e às vezes caça o
ponteiro do mouse), se espreguiça, deita e dorme. Você pode pegar ele com o
mouse: ele fica pendurado pelo cangote, ou pelo rabo se você pegar por trás,
e quando você solta ele cai de pé. Dá até para arremessar.

Ele não mexe em nada: não rouba o foco, não clica em nada e, no Windows, os
cliques passam direto pelo espaço vazio em volta dele.

## Baixar e usar

Vá em [Releases](../../releases) e baixe o instalador do seu sistema:

- **Windows**: `Cat.Panial.Setup.x.x.x.exe` (instalador) ou a versão
  `portable`.
- **Linux**: `Cat.Panial-x.x.x.AppImage` (dê permissão de execução:
  `chmod +x Cat*.AppImage`).
- **macOS**: `Cat.Panial-x.x.x.dmg` (lá o gato fica só no chão, por enquanto).

## O que ele faz

- Cai do topo da tela e pousa no que encontrar pelo caminho: uma janela ou a
  barra de tarefas.
- Anda, corre, freia, senta, deita, dorme como um montinho e se espreguiça
  quando acorda.
- Pula para cima das janelas que estiverem ao alcance e pula de volta para
  baixo pela beirada. Se você arrastar a janela, ele vai junto. Se a janela
  fechar ou minimizar, ele cai.
- Brinca: corre de um lado para o outro, rebola o bumbum e dá o bote. Às
  vezes o alvo é o ponteiro do mouse.
- **Clique rápido** nele: se estiver dormindo, acorda; se estiver acordado,
  leva um susto e dá um pulinho.
- **Clique e segure**: ele fica pendurado onde você pegou, balançando as
  pernas conforme você mexe o mouse. Solte e ele cai de pé.

No ícone da bandeja do sistema você encontra: **Brincar**, **Dormir**,
**Chamar o gato até o mouse**, **Cor** (laranja, preto, cinza, branco,
creme), **Tamanho**, **Subir nas janelas**, **Esconder com app em tela
cheia** (Windows), **Abrir junto com o computador** e **Sair**.

## Rodando a partir do código-fonte

Pré-requisitos: [Node.js](https://nodejs.org/) 18 ou mais recente.

```bash
git clone https://github.com/RyanBordin/cat-panial.git
cd cat-panial
npm install
npm start
```

Testes do "cérebro" do gato (física, pulos, superfícies), sem abrir janela:

```bash
npm test
```

## Gerando o executável você mesmo

```bash
npm run dist:win     # Windows (.exe)
npm run dist:linux   # Linux (.AppImage)
npm run dist:mac     # macOS (.dmg)
```

Os arquivos gerados ficam em `release/`.

## Estrutura do projeto

```
src/
  main.js          processo principal: janela do gato, loop de 60 quadros
                   por segundo, mouse, bandeja do sistema
  cat/frames.js    os quadros de pixel art, desenhados à mão como texto
  cat/brain.js     o cérebro: estados, física, pulos, decisões (Node puro)
  cat/layout.js    como um quadro vira pixels dentro da janelinha
  world/surfaces.js transforma monitores e janelas em lugares para pisar
  world/win32.js   lê as janelas abertas no Windows
  world/x11.js     lê as janelas abertas no Linux (X11)
  renderer.js      desenha o quadro atual e percebe o mouse em cima do gato
  preload.cjs      ponte segura entre o processo principal e o renderer
test/              testes do cérebro e das superfícies
```

## Trocando a aparência do gato

Os quadros ficam em [`src/cat/frames.js`](src/cat/frames.js), desenhados como
texto: cada `#` é um pixel do gato e cada `.` é vazio. Dá para editar
direto no arquivo e ver o resultado com `npm start`. As cores ficam na lista
`COLORS` no topo de `src/main.js`.

## Limitações conhecidas

- **Subir nas janelas** funciona no Windows e no Linux com X11. No Linux,
  instale o `wmctrl` (`sudo apt install wmctrl`); o `xprop` e o `xwininfo`
  normalmente já vêm instalados. No **Wayland** os programas não podem ver
  as janelas uns dos outros, então o gato fica só no chão. No macOS também,
  por enquanto.
- No Linux os cliques não atravessam o quadradinho em volta do gato (é uma
  limitação do Electron lá). No Windows e no macOS atravessam.
- Transparência no Linux depende de um compositor ativo; sem ele o gato
  aparece num quadradinho com fundo preto.
- O gato fica no monitor onde está; ele não atravessa de um monitor para
  outro sozinho (use **Chamar o gato até o mouse**).

## Licença

[MIT](LICENSE) — use, modifique e distribua como quiser.
