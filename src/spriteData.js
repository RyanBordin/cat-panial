// Sprite pixel art padrão do Cat Panial.
//
// Cada frame é uma grade 16x16 de caracteres. Cada caractere mapeia para uma
// cor na PALETTE abaixo ('.' é transparente). Isso é só o "skin" embutido de
// fábrica — qualquer pessoa pode trocar a aparência do gato sem tocar em
// nenhum código: veja assets/sprites/README.md para o formato de um sprite
// pack customizado (manifest.json + spritesheet.png).

export const FRAME_SIZE = 16;

export const PALETTE = {
  '#': '#2b1d14', // contorno
  O: '#e8934f', // pelagem laranja
  D: '#b5642a', // sombra / listras
  W: '#faf1de', // branco (focinho, barriga, patas)
  E: '#1a1a1a', // olho aberto
  '-': '#2b1d14', // olho fechado
};

// Espelha uma metade esquerda (8 colunas) em uma linha completa de 16 colunas.
function mirror(left) {
  if (left.length !== 8) {
    throw new Error(`linha de sprite precisa ter 8 colunas, recebeu ${left.length}: "${left}"`);
  }
  return left + [...left].reverse().join('');
}

function sym(rows) {
  return rows.map(mirror);
}

export const FRAMES = {
  idle_1: sym([
    '........',
    '...#....',
    '..###...',
    '.#OOO#..',
    '.#OOOOO#',
    '#OOOOOOO',
    '#OOOOOEO',
    '#OOOOOOO',
    '#OOOOOWW',
    '#OOOOWWD',
    '#OOOODWW',
    '#OOODDWW',
    '.#ODDDWW',
    '..#OODDW',
    '...#OO#W',
    '....##.#',
  ]),

  idle_2: sym([
    '........',
    '...#....',
    '..###...',
    '.#OOO#..',
    '.#OOOOO#',
    '#OOOOOOO',
    '#OOOOO-O',
    '#OOOOOOO',
    '#OOOOOWW',
    '#OOOOWWD',
    '#OOOODWW',
    '#OOODDWW',
    '.#ODDDWW',
    '..#OODDW',
    '...#OO#W',
    '....##.#',
  ]),

  sleep_1: sym([
    '........',
    '........',
    '........',
    '........',
    '....#...',
    '..#####.',
    '.#OOOOO#',
    '#OOOOOOO',
    '#OOOOOOO',
    '#WWWWWWW',
    '#WWWWWWW',
    '#OODDDDD',
    '.#OOOOO#',
    '..#####.',
    '........',
    '........',
  ]),

  sleep_2: sym([
    '........',
    '........',
    '........',
    '........',
    '........',
    '..####..',
    '.#OOOOO#',
    '#OOOOOOO',
    '#OOOOOOO',
    '#WWWWWWW',
    '#WWWWWWW',
    '#OODDDDD',
    '.#OOOOO#',
    '..#####.',
    '........',
    '........',
  ]),

  wake_1: sym([
    '........',
    '...#....',
    '..###...',
    '.#OOO#..',
    '.#OOOOO#',
    '#OOOOOOO',
    '#OOOOO-O',
    '#OOOOOOO',
    '#OOOOOWW',
    '#OOOOWWD',
    '#OOOODWW',
    '#OOODDWW',
    '.#ODDDWW',
    '..#OODDW',
    '...#OO#W',
    '....##.#',
  ]),

  drag_1: sym([
    '........',
    '...#....',
    '..###...',
    '.#OOO#..',
    '.#OOOOO#',
    '#OOOOOOO',
    '#OOOOOEO',
    '#OOOOOOO',
    '#OOOOOWW',
    '#OOOOWWD',
    '#OOOO#..',
    '..##....',
    '..##....',
    '..##....',
    '..##....',
    '........',
  ]),

  walk_up_1: sym([
    '........',
    '...#....',
    '..###...',
    '.#OOO#..',
    '.#OOOOO#',
    '#OOOOOOO',
    '#OOOOOOO',
    '#OODOOOD',
    '#OOOOOOO',
    '#OODOOOD',
    '#OOOOOOO',
    '#OOODDDO',
    '.#ODDDDO',
    '..#OODDO',
    '...#OO#O',
    '....##.#',
  ]),

  walk_up_2: sym([
    '........',
    '...#....',
    '..###...',
    '.#OOO#..',
    '.#OOOOO#',
    '#OOOOOOO',
    '#OOOOOOO',
    '#OODOOOD',
    '#OOOOOOO',
    '#OODOOOD',
    '#OOOOOOO',
    '#OOODDDO',
    '..#ODDDO',
    '...#OODO',
    '....#O#.',
    '.....##.',
  ]),

  walk_side_1: [
    '................',
    '................',
    '......##........',
    '.....#OO#.......',
    '....#OOOO#......',
    '...#OOOOOOOOOOO#',
    '..#OOOOOOOOOOOOO',
    '..#OOEOOOOOOOODO',
    '..#OWWOOOOOOOOO#',
    '..#OWWOOOOOODOO#',
    '...#OOOOOOOOOOO#',
    '....#OO###OOO#..',
    '....#WW#.#OWW#..',
    '....###..#WWW#..',
    '.........####...',
    '................',
  ],

  walk_side_2: [
    '................',
    '................',
    '......##........',
    '.....#OO#.......',
    '....#OOOO#......',
    '...#OOOOOOOOOOO#',
    '..#OOOOOOOOOOOOO',
    '..#OOEOOOOOOOODO',
    '..#OWWOOOOOOOOO#',
    '..#OWWOOOOOODOO#',
    '...#OOOOOOOOOOO#',
    '....#OOO###OO#..',
    '....#OWW#.#WW#..',
    '.....###..###...',
    '................',
    '................',
  ],
};

// Manifesto padrão: descreve quais frames compõem cada animação, a
// velocidade (fps) e para qual animação/flip cada uma das 8 direções aponta.
// Um sprite pack customizado pode ter seu próprio manifest.json com esse
// mesmo formato (veja assets/sprites/README.md).
export const DEFAULT_MANIFEST = {
  name: 'Gato pixel padrão',
  frameSize: FRAME_SIZE,
  animations: {
    idle: { frames: ['idle_1', 'idle_2'], fps: 1.4 },
    walk_down: { frames: ['idle_1', 'idle_2'], fps: 5 },
    walk_up: { frames: ['walk_up_1', 'walk_up_2'], fps: 5 },
    walk_side: { frames: ['walk_side_1', 'walk_side_2'], fps: 6 },
    sleep: { frames: ['sleep_1', 'sleep_2'], fps: 0.6 },
    wake: { frames: ['wake_1', 'idle_1'], fps: 3 },
    drag: { frames: ['drag_1'], fps: 1 },
  },
  // Mapeia cada uma das 8 direções de movimento para uma animação + flip
  // horizontal. Isso permite reaproveitar poucos desenhos (frente/costas/
  // lado) para as 8 direções livres em que o gato pode andar.
  directions: {
    n: { anim: 'walk_up', flip: false },
    ne: { anim: 'walk_up', flip: false },
    e: { anim: 'walk_side', flip: false },
    se: { anim: 'walk_down', flip: false },
    s: { anim: 'walk_down', flip: false },
    sw: { anim: 'walk_down', flip: true },
    w: { anim: 'walk_side', flip: true },
    nw: { anim: 'walk_up', flip: true },
  },
};
