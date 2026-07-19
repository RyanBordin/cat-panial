# Sprite packs customizados

O gato padrão do Cat Panial é desenhado em código (veja `src/spriteData.js`),
então o repositório não depende de nenhuma imagem para funcionar. Mas trocar
a aparência do gato **não exige mexer em nenhum código**: basta criar uma
pasta aqui dentro com um `spritesheet.png` (sua pixel art) e um
`manifest.json` descrevendo os frames.

## Estrutura de uma pasta de skin

```
assets/sprites/meu-gato/
├── manifest.json
└── spritesheet.png
```

Depois de adicionar a pasta, abra o ícone do Cat Panial na bandeja do sistema
(system tray) → **Skin** → escolha `meu-gato` na lista. A escolha fica salva
e é carregada automaticamente da próxima vez que o app abrir.

## `spritesheet.png`

Uma grade de frames do mesmo tamanho, lado a lado, sem espaçamento entre
eles. Por exemplo, um sheet com frames de 32x32px e 4 colunas terá o frame na
coluna 2, linha 0 nos pixels `x: 64..96, y: 0..32`.

Use um fundo **transparente** (PNG com canal alpha) fora do desenho do gato.

## `manifest.json`

```json
{
  "name": "Meu Gato",
  "frameSize": 32,
  "sheet": "spritesheet.png",
  "frames": {
    "idle_1": { "x": 0, "y": 0 },
    "idle_2": { "x": 1, "y": 0 },
    "walk_down_1": { "x": 0, "y": 1 },
    "walk_down_2": { "x": 1, "y": 1 },
    "walk_up_1": { "x": 0, "y": 2 },
    "walk_up_2": { "x": 1, "y": 2 },
    "walk_side_1": { "x": 0, "y": 3 },
    "walk_side_2": { "x": 1, "y": 3 },
    "sleep_1": { "x": 0, "y": 4 },
    "sleep_2": { "x": 1, "y": 4 },
    "wake_1": { "x": 0, "y": 5 },
    "drag_1": { "x": 0, "y": 6 }
  },
  "animations": {
    "idle": { "frames": ["idle_1", "idle_2"], "fps": 1.4 },
    "walk_down": { "frames": ["walk_down_1", "walk_down_2"], "fps": 6 },
    "walk_up": { "frames": ["walk_up_1", "walk_up_2"], "fps": 6 },
    "walk_side": { "frames": ["walk_side_1", "walk_side_2"], "fps": 6 },
    "sleep": { "frames": ["sleep_1", "sleep_2"], "fps": 0.6 },
    "wake": { "frames": ["wake_1", "idle_1"], "fps": 3 },
    "drag": { "frames": ["drag_1"], "fps": 1 }
  },
  "directions": {
    "n": { "anim": "walk_up", "flip": false },
    "ne": { "anim": "walk_up", "flip": false },
    "e": { "anim": "walk_side", "flip": false },
    "se": { "anim": "walk_down", "flip": false },
    "s": { "anim": "walk_down", "flip": false },
    "sw": { "anim": "walk_down", "flip": true },
    "w": { "anim": "walk_side", "flip": true },
    "nw": { "anim": "walk_up", "flip": true }
  }
}
```

Campos:

- **`frameSize`**: largura/altura em pixels de cada frame no sheet (frames
  são sempre quadrados).
- **`frames`**: dá um nome a cada posição do sheet. `x`/`y` são **índices de
  coluna/linha** (não pixels) — o primeiro frame no canto superior esquerdo é
  `{ "x": 0, "y": 0 }`.
- **`animations`**: cada animação lista quais frames (por nome) tocar em
  sequência e a velocidade (`fps`, frames por segundo).
- **`directions`**: o gato anda livremente em 8 direções, mas você não
  precisa desenhar 8 poses — mapeie cada direção para uma das suas animações
  de caminhada e diga se ela deve ser espelhada horizontalmente (`flip`).
  Você é livre para desenhar as 8 direções de verdade se quiser: basta criar
  8 animações de caminhada distintas e apontar cada direção para a sua.

As animações obrigatórias são: `idle`, `walk_down`, `walk_up`, `walk_side` (ou
os nomes que você escolher e referenciar em `directions`), `sleep`, `wake` e
`drag`. Um sprite pack customizado precisa definir todas — não há mistura
parcial com o skin padrão.

## Dica para testar rapidamente

Depois de editar `manifest.json` ou o PNG, feche e abra o Cat Panial de novo
(ou troque de skin e volte pelo menu da bandeja) para recarregar os arquivos.
