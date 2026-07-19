# 🐈 Cat Panial

Um gatinho pixel art que vive na sua tela: anda livremente para qualquer uma
das 8 direções, de vez em quando se deita e dorme, acorda sozinho ou quando
você clica nele, e pode ser arrastado pelo mouse para qualquer lugar.

Feito para ser fácil de usar (baixe e rode) e fácil de modificar — qualquer
pessoa pode baixar o repositório, editar os arquivos e subir seu próprio
sprite pixel art sem precisar entender o código.

## Baixar e usar

Vá em [Releases](../../releases) e baixe o instalador do seu sistema:

- **Windows**: `Cat.Panial.Setup.x.x.x.exe` (instalador) ou a versão
  `portable`.
- **macOS**: `Cat.Panial-x.x.x.dmg`.
- **Linux**: `Cat.Panial-x.x.x.AppImage` (dê permissão de execução:
  `chmod +x Cat*.AppImage`).

## Como o gato se comporta

- Anda sozinho pela tela inteira, em qualquer uma das 8 direções (incluindo
  diagonais), mudando de direção aleatoriamente.
- De vez em quando para, e às vezes se deita e dorme por um tempo aleatório.
- Acorda sozinho depois de um tempo, ou na hora se você clicar nele.
- **Clique com o botão esquerdo nele para interagir**:
  - Se ele estiver **dormindo**, o clique só o **acorda**.
  - Se ele estiver **acordado**, o clique **fecha o programa**.
- **Arraste-o** (clique e segure, arrastando o mouse) para movê-lo para
  qualquer lugar da tela — isso nunca fecha o programa, mesmo que ele esteja
  dormindo.
- Clicando com o botão direito no ícone da bandeja do sistema (system tray)
  você encontra o menu **Skin** (para trocar a aparência do gato) e a opção
  **Sair**.

## Rodando a partir do código-fonte

Pré-requisitos: [Node.js](https://nodejs.org/) 18 ou mais recente.

```bash
git clone https://github.com/SEU-USUARIO/cat-panial.git
cd cat-panial
npm install
npm start
```

## Gerando o executável você mesmo

```bash
npm run dist:win     # Windows (.exe)
npm run dist:mac     # macOS (.dmg)
npm run dist:linux   # Linux (.AppImage)
npm run dist:all     # os três de uma vez (precisa rodar em cada SO, ou usar CI)
```

Os arquivos gerados ficam em `release/`. O repositório já vem com um workflow
do GitHub Actions (`.github/workflows/build.yml`) que compila para os três
sistemas automaticamente a cada push, e publica os instaladores em uma
Release do GitHub quando você criar uma tag `vX.Y.Z`.

## Trocando o gato por um sprite seu

Você **não precisa editar nenhum código** para mudar a aparência do gato:

1. Crie uma pasta em `assets/sprites/nome-da-sua-skin/`.
2. Coloque nela um `spritesheet.png` (sua pixel art) e um `manifest.json`
   descrevendo os frames e animações.
3. Abra o Cat Panial, clique com o botão direito no ícone da bandeja → **Skin**
   → escolha sua pasta na lista.

O formato completo do `manifest.json` (quais animações são obrigatórias,
como mapear as 8 direções de andar, etc.) está documentado em
[`assets/sprites/README.md`](assets/sprites/README.md).

O próprio skin padrão (embutido em `src/spriteData.js`, sem nenhuma imagem)
serve de referência de como as animações e direções se encaixam.

## Estrutura do projeto

```
src/
  main.js         processo principal do Electron: janela, "cérebro" do gato
                  (estados, movimento, temporizadores), bandeja do sistema
  preload.cjs     ponte seguríssima entre main e renderer (contextBridge)
  index.html      a janela em si (transparente, sem bordas)
  style.css
  renderer.js     desenha o gato no canvas e trata clique/arraste
  spriteData.js   pixel art do skin padrão (grades de caracteres → cor)
  spriteEngine.js carrega o skin padrão OU um sprite pack customizado
assets/sprites/   onde entram sprite packs customizados (não obrigatório)
build/icon.png    ícone do app e da bandeja
.github/workflows/build.yml  build multiplataforma + releases automáticas
```

Veja [CONTRIBUTING.md](CONTRIBUTING.md) para detalhes de como contribuir.

## Limitações conhecidas

- A janela fica por cima da maioria das janelas, mas o comportamento exato de
  "sempre no topo" (inclusive sobre apps em tela cheia) varia um pouco entre
  Windows, macOS e Linux — depende do gerenciador de janelas.
- Transparência de janela no Linux depende do compositor estar ativo (Wayland
  ou X11 com um compositor rodando); sem compositor, a janela pode aparecer
  com um fundo sólido.
- O gato considera apenas o monitor onde ele está no momento para calcular os
  limites da tela; suporte mais refinado a múltiplos monitores é bem-vindo
  como contribuição.

## Licença

[MIT](LICENSE) — use, modifique e distribua como quiser.
