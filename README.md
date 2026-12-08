<p align="center">
  <img src="build/icon.png" width="128" alt="Logo do Prismo: o gatinho laranja sentado, em pixel art" />
</p>

<h1 align="center">Prismo</h1>

<p align="center">
  Um gatinho laranja em pixel art que mora na sua área de trabalho e te faz
  companhia enquanto você usa o computador.
</p>

<p align="center">
  <b>Versão 4.0.0</b> · Windows 10/11 e Linux (X11 e XWayland) ·
  <a href="../../releases/latest">Baixar</a>
</p>

<p align="center">
  <i>Em desenvolvimento, a caminho da Steam.</i>
</p>

---

O Prismo não é uma imagem passeando pela tela: é um bichinho com vontade
própria. Ele cai do alto da tela e pousa na barra de tarefas, anda, corre,
pula em cima das janelas abertas, escala as laterais delas, brinca sozinho,
caça o ponteiro do mouse, senta para descansar, deita como um pãozinho e
tira cochilos. Quando acorda, se espreguiça.

Você também pode pegar ele com o mouse. Ele fica pendurado pelo cangote (ou
pelo rabo, se você pegar por trás), balança as perninhas enquanto você mexe
e, quando você solta, cai de pé. Dá até para arremessar.

Ele não atrapalha: não rouba o foco de nenhum programa, não aparece na barra
de programas abertos e, no Windows, os cliques passam direto pelo espaço
vazio em volta dele. Só o próprio gatinho é clicável.

E o Prismo tem uma casa. Abrindo o exe, abre a casinha dele: um quartinho em
pixel art onde ele vive, brinca com a bolinha e dorme na caminha. Pegando o
controle (Tab), vira um jogo: o Prismo sai do quarto, passa pelo corredor e
pelo jardim, enfrenta monstros na floresta com espada, escudo e arco e chega
em **Rivera**, uma cidade enorme cheia de gente, gatos e segredos.

## Baixar e usar

Vá em [Releases](../../releases/latest) e baixe o arquivo do seu sistema:

| Sistema | Arquivo | Como abrir |
| --- | --- | --- |
| Windows 10 e 11 | `Prismo-4.0.0.exe` | Dois cliques. Não precisa instalar. |
| Linux x86_64 | `prismo-linux-4.0.0.tar.gz` | Extraia e rode `./prismo-linux` |

No Windows é um arquivo só (os mapas e os desenhos vão dentro dele), que
roda sem instalar: é só abrir. Para ele abrir junto com o computador, marque
**Abrir com o Windows** no menu.

Na primeira vez, o Windows pode mostrar "O Windows protegeu o computador",
porque o exe não tem assinatura digital paga. Clique em **Mais informações**
e depois em **Executar assim mesmo**.

No **Linux** (x86_64), baixe o `prismo-linux-4.0.0.tar.gz` do mesmo
lugar, extraia e abra:

```bash
tar xzf prismo-linux-4.0.0.tar.gz
./prismo-linux        # abre a casinha
./prismo-linux --pc   # vai direto para a tela, sem a casinha
```

Funciona em qualquer gerenciador de janelas no X11 (i3, dwm, bspwm, Openbox,
Xfce, KDE, GNOME...), com ou sem compositor, e no Wayland pelo XWayland. O
binário é estático (musl): roda em qualquer distribuição x86_64, sem
instalar nada. No Linux nem todo
ambiente tem bandeja, então o **botão direito no gato** abre o menu completo.

No macOS, por enquanto, só dá para rodar a versão antiga em Electron a partir
do código (veja *Rodando a partir do código-fonte* abaixo).

Depois de aberto, o gatinho sentado aparece na bandeja do sistema (ao lado do
relógio). É por lá que você controla ele.

### Opções da linha de comando

| Comando | O que faz |
| --- | --- |
| `Prismo-4.0.0.exe` / `./prismo-linux` | Abre a casinha (o jogo). Se já estiver aberto, chama o gato até o mouse. |
| `--pc` | Vai direto para a tela do computador, sem abrir a casinha (é o que o **Abrir com o computador** usa). |
| `PRISMO_DEBUG=1` (Linux) | Mostra no terminal as janelas e monitores que o gato encontrou. |

## Comandos do jogo

Na casinha, clique em **Controlar o gato** (ou aperte **Tab**) para pegar o
controle. **Esc** abre o menu de pausa; na tela **Configurações > Controles**
o jogo mostra esta mesma lista.

| Ação | Teclado e mouse | Controle (Xbox/XInput) |
| --- | --- | --- |
| Andar | WASD ou setas (ou clique no chão) | Analógico esquerdo ou direcional |
| Correr | Shift (segurar) | RT ou RB |
| Rolar (só o laranja; invencível no começo) | Espaço | A |
| Ação: sentar, deitar, dormir, falar | E ou Ctrl | Y |
| Arma principal (combo de 3 clicando de novo) | Clique esquerdo | X |
| Defesa (escudo do laranja) | Botão direito (segurar) | B (segurar) |
| Habilidade da classe (arco do laranja) | F (segurar mira, clique atira) | LB ou LT (analógico direito mira) |
| Subir em árvore, poste ou casa | Correr contra ela | Correr contra ela |
| Lá no alto: olhar longe / descer | Espaço + direção / botão direito | A + analógico / B |
| Nadar | Só entrar na água | Só entrar na água |
| Pegar e soltar o controle | Tab | Start |
| Menu de pausa | Esc | |

Fora do controle, o mouse é do gato da tela: clique e segure para pegar ele,
arraste para fora da casinha para soltar no PC e solte em cima dela para
guardar de volta.

### As classes (uma por pelagem)

Cada pelagem é uma classe, sempre nos mesmos botões (clique esquerdo, botão
direito e F). Troque a pelagem em **Prismo**, no menu.

| Pelagem | Classe | Arma (esquerdo) | Defesa (direito) | Habilidade (F) |
| --- | --- | --- | --- | --- |
| Laranja | Guerreiro | Espada com combo de 3 | Escudo | Arco (e é o único que rola) |
| Cinza | Mago | Faísca arcana | Escudo de runas | Chuva de estrelas |
| Preto | Assassino | Garras | Passo sombrio | Sumir na sombra |
| Branco | Curandeiro | Cajado | Bolha | Bênção (o único que se cura) |
| Creme | Tanque | Maça | Escudão | Modo pãozinho |
| Tricolor | Arqueiro | Flecha (segure para carregar) | Salto com armadilha | Chuva de flechas |
| Amarelo | Relâmpago | Faísca que pula | Escudo estático | Corrida trovão |
| Roxo | Bruxo | Chicote de sombra | Casulo | Gatinhos fantasmas |

## Como brincar com ele

| Você faz | Ele faz |
| --- | --- |
| Clique rápido com ele dormindo | Acorda |
| Clique rápido com ele acordado | Leva um susto e dá um pulinho |
| Clique e segure | Fica pendurado onde você pegou |
| Arraste e solte | Cai de pé (ou sai voando, se você arremessar) |
| Arrasta uma janela com ele em cima | Ele vai junto |
| Fecha ou minimiza essa janela | Ele cai e pousa no que tiver embaixo |
| Clique com o botão direito nele | Abre o menu dele, ali do lado |

Sozinho ele alterna entre passear, correr, pular de janela em janela,
escalar, brincar (corre, rebola o bumbum e dá o bote), sentar, deitar e
dormir. Com mais de um monitor, ele passa de um para o outro.

Tudo o que ele faz tem um motivo: ele tem vontade de brincar, curiosidade,
carência e vontade de se limpar, que crescem com o tempo e passam quando ele
faz o que resolve. No modo **Automático** (o padrão) ele é companheiro: vem
para a janela em que você está trabalhando e brinca em cima dela, leva a
bolinha para lá, vai ver quando você abre uma janela nova, senta do lado do
mouse quando você fica um tempo parado e, com sono, sobe para o lugar mais
alto para dormir. Ele sai de cima de janela tocando vídeo, evita onde você
está clicando e, enquanto você assiste alguma coisa, fica quietinho. Do
teclado ele só sabe *quando* você usou, nunca quais teclas.

### Menu do gato (botão direito)

- **Brincar com a bolinha**: aparece uma bolinha. Arraste e jogue ela para
  onde quiser: em cima de uma janela, no chão, no outro monitor. Ele vai atrás
  pulando e escalando, e quando chega dá um tapa nela. **Guardar a bolinha**
  tira ela da tela.
- **Energia**, de 1 a 5: o jeito do gato.
  - **1 · Preguiçoso**: passeia devagar e dorme muito. Com a bolinha, vai
    andando até ela e se deita junto.
  - **2 · Calmo**: anda bastante e sobe numa janela de vez em quando.
  - **3 · Normal**: metade do tempo passeando, metade explorando.
  - **4 · Brincalhão**: pula bastante e emenda uns pulos.
  - **5 · Elétrico**: pula de janela em janela sem parar e joga a bolinha
    longe.
  - Do 3 pra cima ele caça a bolinha: espreita rebolando, salta por cima
    dela (ou em cima, para prender), vira e dá um tapa de volta, jogando a
    bolinha de um lado pro outro.
  - Todos dormem quando ficam cansados: o preguiçoso cansa rápido e dorme
    muito; o elétrico só tira cochilos curtos de vez em quando. Correr, pular
    e escalar cansa mais. Acordado antes da hora, ele volta a dormir mais cedo.
  - No 4 e no 5 ele também escala a lateral do monitor e anda de ponta-cabeça
    pelo teto, até se soltar e cair de pé.
  - **Automático** (só na versão nativa, e é o padrão): o nível acompanha o
    quanto você usa o mouse e o teclado nos últimos 3 minutos. Trabalhando,
    ele fica elétrico; vendo um vídeo, fica calmo. Parado há um minuto e
    meio, ele procura a janela mais alta de todos os monitores e dorme lá
    (quase sempre levando a bolinha na boca), até você voltar. Às vezes, em
    vez de dormir, leva a bolinha e fica de esfinge do lado dela esperando.
- Versão nativa, com a bolinha:
  - Segurando a bolinha, ele acompanha com o olhar. Do 3 pra cima fica em
    duas patas tentando pegar, vai atrás quando você leva ela para o lado, e
    no 4 e no 5 pula para pegar.
  - Em cima de uma janela ele cuida para ela não cair: se o tapa fosse
    derrubar, 8 em cada 10 vezes ele passa para o outro lado e bate para
    dentro. No chão joga livre.
  - Leva a bolinha na boca para o alto: ao ir dormir (8 em cada 10 vezes,
    em qualquer nível) e, do 3 pra cima, para brincar em cima das janelas,
    às vezes passeando com ela de uma janela para outra.
- Versão nativa, detalhes: descansando sem dormir ele fica de esfinge
  (pãozinho, mexendo a pontinha do rabo); dormindo aparece um "zzz"; sentado
  em cima de uma janela (e às vezes deitado) o rabo pende e dá uma voltinha
  na frente da borda dela. Já tem desenhos dele comendo e bebendo na
  vasilha, ainda sem uso.
- Versão nativa, jogar o gato: pegou e jogou longe, ele volta correndo para
  onde estava (dá para ficar jogando e ele voltando, como gato na cama).
  Colocado com calma em outro lugar, ele fica lá.
- Versão nativa, **Adicionar prateleira** (menu da bandeja ou do gato): nasce
  uma prateleira no meio do monitor do mouse, numa altura que ele alcança do
  chão; as próximas viram degraus acima da mais alta. Arraste para onde
  quiser: ela fica na frente de tudo, lembra a posição e vira lugar alto para
  ele (pula de uma para outra, dorme e leva a bolinha lá). Botão direito na
  prateleira tira ela.
- **Travar neste monitor** (com mais de um monitor): ele fica só no monitor
  onde está. Se você arrastar ele para o outro, a trava vai junto. Solto, ele
  passeia pelos dois, mas prefere o monitor onde está o mouse.
- **Cor** e **Dormir**.

### Menu da bandeja

- **Brincar com a bolinha**, **Brincar sozinho** e **Dormir**: pede para ele
  fazer isso agora.
- **Chamar o gato até o mouse**: ele cai do alto, bem onde está o ponteiro.
  Útil se ele sumir atrás de alguma coisa.
- **Cor**: laranja, preto, cinza, branco ou creme.
- **Tamanho**: pequeno, médio, grande ou enorme.
- **Subir nas janelas**: liga ou desliga os pulos em cima das janelas.
- **Esconder com app em tela cheia** (Windows): some enquanto você assiste a
  um vídeo ou joga em tela cheia.
- **Abrir junto com o computador** (Windows e macOS).
- **Sair**.

Abrir o Prismo de novo com ele já aberto também chama o gato até o mouse.

## Rodando a partir do código-fonte

O código é fechado: esta parte é para quem tem acesso ao repositório.

Pré-requisito: [Node.js](https://nodejs.org/) 18 ou mais recente.

```bash
git clone https://github.com/RyanBordin/prismo.git
cd prismo
npm install
npm start
```

Testes do "cérebro" do gato (física, pulos, escalada, superfícies), em Node
puro, sem abrir janela:

```bash
npm test
```

Quanto ele gasta de CPU e memória (abre o gato, mede com ele ativo e depois
dormindo, somando todos os processos):

```bash
npm run medir
```

Parado (sentado, deitado ou dormindo) e sem o mouse por perto, o gato roda a
8 quadros por segundo em vez de 60 e lê as janelas com metade da frequência,
então a CPU fica quase zerada.

## Gerando o executável

A versão dos Releases é a nativa, em Rust (`native/`). Com os mapas em
`pixelartpack/mapas` e o pacote de gatos em `cats_clipart/cats` (os dois
fora do Git, veja abaixo):

```bash
cd native
cargo build --release                                     # Linux: target/release/prismo
cargo build --release --target x86_64-pc-windows-gnu      # Windows (mingw-w64): .../prismo.exe
cargo build --release --target x86_64-unknown-linux-musl  # Linux estático, o dos Releases
```

Outra pasta para os mapas ou para o pacote: `PRISMO_MAPAS=caminho` e
`PRISMO_PACK=caminho`.

A versão antiga, em Electron, ainda gera pacotes pelo npm:

```bash
npm run dist:win     # Windows (instalador .exe e portable)
npm run dist:linux   # Linux (.AppImage)
npm run dist:mac     # macOS (.dmg), precisa rodar num Mac
```

Os arquivos saem em `release/`.

## Versão nativa (Windows e Linux)

Na pasta `native/` está o mesmo gato reescrito em Rust, sem Electron: é a
versão que vai nos Releases desde a 3.0. Um executável só, que desenha
direto numa janela transparente.
Mesmo cérebro, mesmos quadros, mesmos menus e o mesmo arquivo de
configuração. Precisa do [Rust](https://rustup.rs/):

```bash
cd native
cargo test               # os testes do cérebro, em Rust
cargo build --release    # gera native/target/release/prismo.exe
```

### Skins

No menu **Visual** dá para escolher entre a skin **Simples** (os quadros
desenhados aqui no projeto) e a **Detalhada**, feita com um pacote de pixel
art de gatos com licença de uso. Os desenhos do pacote **não ficam no
repositório**: coloque a pasta dele em `cats_clipart/cats/` (ou aponte
`PRISMO_PACK` para ela) antes do `cargo build`, e o `build.rs` monta os
quadros de todas as animações dentro do exe. Sem a pasta, o exe sai só com a
skin Simples. As cores (Laranja, Cinza, Preto, Branco, Tricolor, Amarelo,
Roxo e Creme) existem nas duas skins.

Para comparar o consumo com a versão Electron:

```bash
npm run medir -- 30 native/target/release/prismo.exe
```

No Linux, o mesmo `cargo build --release` gera `native/target/release/prismo`.
A parte de cada sistema fica em `native/src/win/` e `native/src/linux/`; o
resto (o app em `native/src/app.rs`, o cérebro, a casinha) é igual nos dois.

No Linux o Prismo fala direto com o servidor X (pelo crate `x11rb`, sem
precisar da libX11):

- as janelinhas do gato, da bolinha e das prateleiras ficam fora do
  gerenciador de janelas (override-redirect), por cima de tudo, e voltam
  para cima na hora quando outra janela sobe;
- com compositor (picom, KWin, Mutter, XWayland) a transparência é por pixel;
  sem compositor (i3, dwm puros) a janela é recortada no formato do desenho
  (SHAPE). Nos dois casos o clique passa pelos pixels vazios;
- as janelas para subir vêm da árvore do X (vale para qualquer gerenciador,
  inclusive os lado a lado), os monitores do RandR e as barras que reservam
  espaço (polybar, i3bar) são descontadas do chão;
- a Energia Automática usa o tempo sem mexer no mouse e no teclado
  (MIT-SCREEN-SAVER), quem está tocando som vem do `pactl` (PulseAudio ou
  PipeWire), e o controle de videogame é lido direto do kernel (evdev);
- o menu é desenhado pelo próprio Prismo com a fonte em pixels do jogo;
- a configuração fica em `~/.config/prismo/`, e **Abrir junto com o
  computador** cria `~/.config/autostart/prismo.desktop`.

Para ver as janelas que ele encontrou: `PRISMO_DEBUG=1 ./prismo --pc`.

## A casinha do gato

Abrindo o exe, abre a casinha: uma janela com um cômodo em pixel art e o gato
vivendo lá dentro (anda, senta, se lambe, deita e dorme na caminha). Dentro de
casa ele não sai sozinho.

- **Soltar no PC:** pegue o gato com o mouse e solte fora da janela. Ele vira o
  gatinho da tela de sempre, e aí dá para minimizar ou fechar a casinha.
- **Guardar em casa:** arraste o gato do PC e solte em cima da casinha.
- **Abrir o exe de novo** reabre a casinha (não abre um segundo gato).
- **Só o gato simples dentro de casa** (na pelagem escolhida), com movimento rápido de roguelike: acelera e para quase na hora e vira sem atraso. As animações de andar (pulinho), correr e deitar para dormir são os quadros `r_*` de `native/src/frames.rs`.
- **Bolinha no quarto:** menu "Pôr a bolinha na casinha"; com ela lá, clicar no chão (sem estar controlando) larga a bolinha ali. Sozinho, o gato fica com vontade de brincar com o tempo (e quando ela passa rolando), corre atrás, dá tapas, e cansado às vezes leva a bolinha na boca até a caminha e dorme. Controlando, encostar empurra a bolinha e a espada e a flecha rebatem.
- **Gema no canto (vida e recarga):** uma gema facetada no canto de baixo à esquerda, na cor da pelagem. Só aparece em combate (golpe, dano, cura, habilidade recarregando, monstro vindo atrás) e some 3 s depois; tem o mesmo tamanho na tela no quarto e fora dele. Cada vida é um lado (4 vidas): hexágono, pentágono, losango, triângulo. Meio dano solta uma lasca que fica piscando; perder um lado solta estilhaços; quanto menos vida, mais cinza. A borda é a recarga da habilidade do F: vai acendendo em volta e, quando fecha, brilha nas cores da luz (não há mais barrinha de recarga em cima do gato). Código: `casa::Hud` e `casa::render_hud`. No exe de teste, H tira uma vida e J devolve.
- **Origem dos quadros da casinha:** os `r_*` foram tirados da folha de sprites de um jogo gratuito do itch.io (s_cat, s_cat_run e s_cat_sleep) que o Ryan indicou como livre. **Antes da Steam:** guardar aqui o link da página e o texto da licença; se a licença não permitir uso comercial, trocar por quadros próprios.
- **Controlar o gato:** botão "Controlar o gato" no alto da casinha (ou Tab;
  Esc para soltar). Anda com WASD ou setas (Shift corre), clicando no chão ele
  vai até lá, e Ctrl (ou E) deita, levanta ou dorme na caminha (perto
  dela). O gato sempre olha para o mouse (bate e mira para ele). Espaço rola, estilo Dark Souls: nada machuca o gato no começo da
  rolada. Combate: clique esquerdo bate com a espada (clicando de novo no
  meio do golpe sai um combo de três: corte, volta e um golpe pesado que joga
  o monstro longe; o acerto congela um instante, treme a tela e solta
  faíscas, e a espada pega exatamente onde o rastro aparece; Espaço no fim
  do golpe corta a volta e rola), segurar o botão
  direito levanta o escudo (não toma dano), segurar F mira o arco para o
  mouse e o clique atira a flecha (crava na parede ou no móvel). Controlando,
  o mouse é do combate: para pegar o gato e tirar da casa, solte o controle
  (Esc) antes. Controle de videogame (Xbox/XInput): analógico ou direcional anda,
  gatilho direito (ou RB) corre, A rola, Y é a ação, X bate, B segura o
  escudo, gatilho esquerdo mira (analógico direito aponta) e Start liga e
  desliga o controle.
- **Menus:** o menu principal (Jogar, Passear em Rivera, Prismo,
  Quarto, Configurações, Sair) abre com a casinha. O Esc abre a pausa
  (Continuar, Voltar para o quarto ou Voltar para a aventura e Passear em
  Rivera, Prismo, Quarto, Bolinha, Configurações, Menu principal). Em **Prismo** você muda o nome e a
  pelagem do gato; em **Configurações** ficam os controles e as opções.
- **Editor do quarto:** em Quarto dá para arrumar os móveis do jeito que
  quiser: pegar, arrastar, espelhar, mudar o tamanho, trazer móveis novos do
  catálogo, desfazer e restaurar o quarto original.
- Fechar a casinha com o gato dentro fecha o jogo. Abrindo junto com o
  Windows (`--pc`), o gato vai direto para a tela.

Os cômodos são feitos no [Tiled](https://www.mapeditor.org) e ficam em
`pixelartpack/mapas/*.tmx`, junto com as folhas de pixel art compradas, fora do
Git (como `cats_clipart`). O `build.rs` lê os mapas e põe tudo dentro do exe:
- camadas de blocos de 16 px: blocos com a propriedade `solido` (em
  `piso.tsx`) são parede, e o gato não pisa neles;
- objetos de tipo `parede` e `tapete` vão para o fundo; os de tipo `chao` são
  móveis, desenhados na frente ou atrás do gato conforme a profundidade, e a
  parte de baixo deles (o "pé", ou a propriedade `pe` em pixels) é sólida;
- o objeto chamado `caminha` é onde ele dorme, e o ponto `entrada` é onde ele
  aparece.

Exe de teste com mapas ao vivo: `cargo build --release --features mapas-ao-vivo`.
Ele lê os mapas direto de `pixelartpack/mapas` (ao lado do exe ou até 3 pastas
acima) e recarrega quando você salva no Tiled. O exe normal leva os mapas
dentro dele. Outra pasta de mapas: `PRISMO_MAPAS=caminho`. Sem os mapas ou sem o
pacote de gatos, o exe funciona como antes, sem a casinha.

## Fora de casa: o mundo do Prismo

Controlando o gato, a saída pela esquerda do quarto leva para o mundo, e a da
direita leva aos fundos de casa. Os
mapas são grandes, com câmera que segue o gato, e foram gerados por script no
estilo que o jogo pede: formas orgânicas, desníveis, barrancos e muita
vegetação (geradores em `tools/mundo` e `tools/rivera`).

- **Hall dos fundos (saída da direita):** no estilo do corredor, com
  cabideiro, sapateira, banco, os potinhos do gato, ganchos de chave e a
  porta dos fundos com vidro, que dá no quintal.
- **Quintal dos fundos:** varal, lenha, horta largada,
  laguinho e mata em volta. No morro de pedra, meio escondida no mato, fica a
  boca de uma **caverna**: lá dentro é pedra e escuro (só clareia em volta do
  gato, dos cristais e dos cogumelos) e, no fundo, uma grade de ferro trancada
  que só abre com uma chave (vai ser achada em Rivera). Gerador:
  `tools/mundo/fundos.py`.
- **Corredor de molduras:** o caminho do quarto para fora. As molduras vão
  guardar conquistas secretas.
- **Jardim cercado:** flores, laguinho, horta e o portão para a floresta.
- **Floresta:** árvores, pedras, barrancos e os primeiros **monstros**
  (gosma, cogumelo-bufão, javali-espinho e gralha), cada um com o seu
  jeito de atacar. Cada golpe tira um pedaço da gema de vida; sem vidas, o
  gato desmaia e acorda em casa. A floresta tem bifurcações para Rivera,
  a praia, o pântano e o deserto.
- **Praia:** um arquipélago grande, com várias ilhas, vilas com moradores e
  mar para atravessar nadando (o gato nada com a cabecinha de fora em
  qualquer água).
- **Pântano:** brejo grande com vila de palafitas, lagoa de nadar com
  passarela, mata morta e juncos.
- **Deserto:** mesas de pedra, oásis de nadar, acampamento, ruínas com uma
  vila em volta e o vale dos ossos.
- **Seixo:** o inimigo da água. Fica afundado, surge e cospe pedra; uma
  flecha ou a própria pedra rebatida derruba. Tem uma cor para cada região.
- **Monstros:** desenhados por nós no estilo do gato (tools/monstros), 37
  quadros cada, quatro por região. Praia: caranguejo (o casco segura o golpe
  de frente), eremita, água-viva (dá choque em quem bate) e gaivota. Pântano:
  sapo (a língua puxa), afogado (sai da lama e agarra), fogo-fátuo (explode)
  e sanguessuga (gruda; rolar solta). Deserto: escorpião (veneno), cobra
  (anda enterrada), besouro com a bola e múmia (levanta uma vez). Caverna:
  morcego, esqueleto (monta de volta se não bater nos ossos), aranha (teia
  prende) e golem de cristal (brilha no escuro). Mapa de região sem pontos
  `m_<nome>` ganha os da região espalhados.
- **Rivera:** uma cidade de encosta cortada por um rio, com 5 níveis de altura.
  A Baixada pobre fica na beira do rio, a Praça Grande (chafariz, feira e
  comércios em volta) fica no meio, o Alto dos Lírios rico e as Oficinas ficam
  nos terraços e a Prefeitura fica no topo do morro. Também dá para ir direto
  pelo menu: **Passear em Rivera** e **Voltar para o quarto**.
- **Save da aventura:** fora de casa, Esc > **Voltar para o quarto** guarda o
  mapa e o ponto onde o gato estava (em `%APPDATA%\Prismo\aventura.txt`).
  No quarto, Esc (ou o menu principal) > **Voltar para a aventura** leva o gato
  de volta para lá, com os monstros do mapa nascendo de novo. Fechar o jogo
  fora de casa também salva. Desmaiar não salva: o save continua o último.

### O povo de Rivera

A cidade é bem povoada: **51 moradores com papel** (prefeito, guardas,
padeira, feirantes, ferreiro, pescadores, mendigo que sabe tudo...), mais **40
passantes** andando pelas ruas e **14 gatos**.

- Os NPCs são minimalistas, do tamanho do Prismo: cabeça sem olhos,
  bracinhos e perninhas de 1 pixel, andar em 4 quadros e respirando quando
  parados. Cada um é montado por peças (cabelo, camisa, calça ou saia,
  acessório) com as cores de Rivera, de pardos a loiros, e o papel escolhe a
  roupa. O visual de cada um é sempre o mesmo. As regras ficam em
  `tools/npcs` e o código em `native/src/povo.rs`.
- Comerciantes e guardas ficam no lugar deles; os outros andam pelo bairro e
  os passantes atravessam a cidade.
- Chegando perto, o morador para, olha para o Prismo e mostra um balãozinho.
  Com **E** (ou Ctrl, ou Y no controle) ele fala, e muitas falas são pistas
  dos segredos da cidade.
- Os gatos usam o desenho do Prismo em outras pelagens e cada um tem o seu
  jeito: o bando da Baixada anda atrás do chefe, o gato da biblioteca e o do
  prefeito dormem o tempo todo, o da padaria fica no balcão e os da praça
  passeiam. Dizem que existe um gato secreto...

Os pontos de cada morador, gato e bicho ficam na camada `povoar` do
`rivera.tmx` (`npc_<papel>`, `gato_<nome>`, `bicho_<nome>`).

## Estrutura do projeto

```
src/
  main.js            processo principal: janela do gato, loop de 60 quadros
                     por segundo, mouse e bandeja do sistema
  cat/frames.js      os quadros de pixel art, desenhados à mão como texto
  cat/brain.js       o cérebro: estados, física, pulos, escalada e decisões
                     (Node puro, sem Electron)
  cat/layout.js      como um quadro vira pixels dentro da janelinha do gato
  cat/ball.js        a bolinha: cai, quica, rola e é arremessada
  world/surfaces.js  transforma monitores e janelas em lugares para pisar
  world/win32.js     lê as janelas abertas no Windows (via koffi)
  world/x11.js       lê as janelas abertas no Linux (X11)
  renderer.js        desenha o quadro atual e percebe o mouse sobre o gato
  ball.html          janelinha da bolinha (ballRenderer.js desenha)
  preload.cjs        ponte segura entre o processo principal e o renderer
  icons/             ícone da bandeja (gerado)
build/               logo do app: icon.png e icon.ico (gerados)
scripts/
  make-icons.mjs     gera a logo e o ícone da bandeja a partir do quadro
                     do gato sentado
test/                testes do cérebro e das superfícies
```

## A logo

A logo é o próprio gatinho sentado, o mesmo quadro `sit_a` que ele usa na
tela, em laranja e sem fundo. Ela é gerada pixel por pixel, sem borrar em
nenhum tamanho, pelo script `scripts/make-icons.mjs`. Se você mudar o quadro
do gato sentado em `src/cat/frames.js`, rode:

```bash
npm run icons
```

## Mudando a aparência do gato

Os quadros ficam em [`src/cat/frames.js`](src/cat/frames.js), desenhados
como texto: cada `#` é um pixel do gato e cada `.` é vazio. Dá para editar
direto no arquivo e ver o resultado com `npm start`. As cores ficam na lista
`COLORS`, no topo de [`src/main.js`](src/main.js). Mais detalhes em
[DESENVOLVIMENTO.md](DESENVOLVIMENTO.md).

## Limitações conhecidas

- **Subir nas janelas** funciona no Windows e no Linux com X11. No
  **Wayland** o gato roda pelo XWayland, mas só enxerga (e sobe nas) janelas
  que também rodam pelo XWayland; as nativas do Wayland ainda não. No macOS
  também, por enquanto.
- No Linux sem compositor, a folga invisível de 1 pixel em volta do gato
  (que facilita pegar ele) não existe: pega-se em cima do desenho.

## Versões

### 4.0.0 (08/12/2026): o gatinho ganhou um mundo

- **Nome novo:** o projeto inteiro agora se chama Prismo.
- **Linux nativo:** o mesmo Prismo do Windows rodando direto no X11 (qualquer
  gerenciador de janelas, com ou sem compositor) e no Wayland pelo XWayland,
  com o menu completo no botão direito do gato.
- **A casinha:** o exe abre o quarto do Prismo, onde ele vive, brinca com a
  bolinha e dorme na caminha. Dá para soltar o gato no PC e guardar de volta.
- **Menus:** menu principal, pausa no Esc, nome e pelagem do gato,
  configurações, controles e um editor do quarto com todos os móveis.
- **Virou jogo:** controle pelo teclado, mouse ou controle de videogame,
  rolada, combate com combo de três golpes, escudo e arco, e as setas do
  canto como vidas.
- **Classes:** cada uma das 8 pelagens luta de um jeito.
- **O mundo:** corredor, jardim, floresta, hall e quintal dos fundos, a
  caverna escura, a praia em arquipélago, o pântano e o deserto, todos
  grandes, com câmera que segue o gato. Nadar, subir em lugares altos e olhar
  longe lá de cima.
- **Rivera:** a cidade de encosta com 51 moradores, 40 passantes e 14 gatos,
  e vilas com moradores na praia, no pântano e no deserto.
- **Monstros:** 20 monstros nossos, quatro por região, cada um com o seu
  jeito de lutar, e o Seixo, que cospe pedra da água.
- **Save da aventura:** voltar para o quarto guarda onde o gato parou.

### 3.0.1 e 3.0.0 (06/12/2026): Cat Panial nativo

- Reescrito em Rust, sem Electron: um exe de uns 430 KB que gasta quase
  nada do computador.
- Gato esperto: vontades (brincar, curiosidade, carência, se limpar),
  Energia Automática que acompanha o seu ritmo, companheiro na janela em que
  você trabalha e quieto quando você assiste a um vídeo.
- Bolinha na boca, prateleiras na tela, jogar o gato e ver ele voltar, skins
  Simples e Detalhada em 8 pelagens.

### 2.0.0 (06/12/2026): o gatinho da tela

- Gato em visão lateral com gravidade (Electron): cai, anda, pula e escala
  as janelas, passa entre monitores, brinca com a bolinha, tem 5 níveis de
  energia e pode ser pego e arremessado com o mouse. Logo nova.

## Licença

© 2026 Ryan Bordin. Todos os direitos reservados. O Prismo é um jogo
comercial em desenvolvimento, a caminho da Steam: o código, os desenhos, os
mapas, os sons e o resto deste repositório não podem ser copiados,
modificados nem distribuídos sem autorização. Veja [LICENSE](LICENSE).

As versões até a 4.0.0 foram publicadas sob a licença MIT, e quem já baixou
continua com elas sob essa licença.
