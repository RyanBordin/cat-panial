// O "cérebro" do gato: estados, física e decisões. Não depende do Electron,
// então roda (e é testado) em Node puro.
//
// Unidades: pixels de tela (DIP). `scale` é o tamanho em DIP de um pixel do
// desenho do gato; quase todas as constantes abaixo estão em "pixels do gato"
// e são multiplicadas por `scale`.
//
// O mundo é visto de lado, com gravidade. Superfícies são segmentos
// horizontais { key, x1, x2, y }: o chão (topo da barra de tarefas) e o topo
// das janelas abertas. `key` identifica a dona da superfície (uma janela ou
// um monitor) entre um quadro e outro, para o gato acompanhar uma janela que
// se move.

export const TUNING = {
  walkSpeed: 13, // pixels do gato por segundo
  runSpeed: 42,
  gravity: 420,
  jumpArc: 10, // altura extra do arco do pulo, acima do ponto mais alto
  hopArc: 6, // bote em cima da mesma superfície
  maxJumpUp: 90, // o quanto ele consegue pular para cima
  maxJumpSide: 130, // distância horizontal máxima de um pulo
  edgeMargin: 6, // distância mínima da beirada ao parar ou pousar
  headroom: 12, // espaço livre exigido acima de uma superfície
  maxThrow: 900, // velocidade máxima (DIP/s) ao ser arremessado
  climbSpeed: 34, // subindo pela lateral de uma janela
  minClimb: 24, // só escala se o topo estiver mais alto que isso
};

// Níveis de energia, de 1 (preguiçoso) a 5 (elétrico). Cada um muda o
// ritmo: velocidade, quanto pula e escala, quanto dorme e como brinca com a
// bolinha.
export const ENERGY = [
  null,
  // 1 Preguiçoso: passeia devagar de um lado para o outro e dorme muito. Com
  // a bolinha, vai andando até ela e quase sempre se deita junto.
  { label: 'Preguiçoso', speed: 0.7, run: 0, rest: 0.25, play: 0.02, jump: 0.06, spree: 1, climb: 0, wall: 0,
    sit: [5, 12], awake: 120, sleepFull: 150, react: 2.5, chaseRun: false, hunt: false,
    bat: 0.2, batPower: 0.35, nap: 0.7 },
  // 2 Calmo: anda bastante, sobe numa janela de vez em quando.
  { label: 'Calmo', speed: 0.85, run: 0.08, rest: 0.15, play: 0.05, jump: 0.22, spree: 1, climb: 0.3, wall: 0,
    sit: [3, 8], awake: 200, sleepFull: 100, react: 1.5, chaseRun: false, hunt: false,
    bat: 0.35, batPower: 0.55, nap: 0.4 },
  // 3 Normal: um gato comum, metade do tempo passeando, metade explorando. Caça
  // a bolinha.
  { label: 'Normal', speed: 1, run: 0.2, rest: 0.07, play: 0.1, jump: 0.45, spree: 2, climb: 1, wall: 0,
    sit: [1.5, 5], awake: 360, sleepFull: 60, react: 0.8, chaseRun: true, hunt: true,
    bat: 0.5, batPower: 0.8, nap: 0.1 },
  // 4 Brincalhão: pula bastante, emenda uns pulos e sobe pelas paredes.
  { label: 'Brincalhão', speed: 1, run: 0.35, rest: 0.04, play: 0.14, jump: 0.7, spree: 3, climb: 1.4, wall: 4,
    sit: [1, 3.5], awake: 540, sleepFull: 40, react: 0.5, chaseRun: true, hunt: true,
    bat: 0.6, batPower: 1, nap: 0.03 },
  // 5 Elétrico: pula de janela em janela sem parar, vive subindo pelas paredes
  // e joga a bolinha longe. Também dorme, mas pouco e raramente.
  { label: 'Elétrico', speed: 1.15, run: 0.5, rest: 0.02, play: 0.14, jump: 0.85, spree: 5, climb: 1.8, wall: 8,
    sit: [0.6, 2.5], awake: 900, sleepFull: 25, react: 0.35, chaseRun: true, hunt: true,
    bat: 0.8, batPower: 1.25, nap: 0 },
];
const E = (cat) => ENERGY[Math.round(clamp(cat.energy ?? 5, 1, 5))];

const CLIMB_H = 14; // altura do gato escalando, em pixels do desenho

const rnd = (a, b) => a + Math.random() * (b - a);
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const chance = (p) => Math.random() < p;

export function createCat({ x, y, scale = 4 }) {
  return {
    scale,
    x,
    y,
    vx: 0,
    vy: 0,
    face: 1,
    st: 'air', // começa caindo até achar onde pousar
    t: 0,
    dur: 0,
    frame: 'fall',
    dist: 0,
    surfKey: null,
    surfX1: 0,
    run: false,
    target: null, // { x, jump?: {x, y, key, arc} }
    play: 0, // botes restantes na brincadeira
    hold: null, // { by: 'scruff'|'tail', x, y, vx, vy, shear }
    climb: true,
    wall: null, // escalando: { key, side, clingAt? }
    energy: 5, // 1 (preguiçoso) a 5 (elétrico)
    tired: Math.random() * 0.5, // 0 descansado, 1 caindo de sono
    toSleep: false,
    sleepFrom: 0,
  };
}

function go(cat, st, dur = 1) {
  cat.st = st;
  cat.t = 0;
  cat.dur = dur;
}

/** Superfície (da lista atual) onde o gato está apoiado, se ainda existir. */
function currentSurface(cat, surfaces) {
  if (!cat.surfKey) return null;
  const tol = 2 * cat.scale;
  let best = null;
  for (const s of surfaces) {
    if (s.key !== cat.surfKey) continue;
    // Se a dona da superfície andou, testa a posição já deslocada junto.
    const shift = (s.ox ?? s.x1) - cat.surfX1;
    const x = cat.x + (Math.abs(shift) < 400 ? shift : 0);
    if (x < s.x1 - tol || x > s.x2 + tol) continue;
    if (!best || Math.abs(s.y - cat.y) < Math.abs(best.y - cat.y)) best = s;
  }
  return best;
}

/** Velocidade inicial para ir de (x0,y0) até (x1,y1) num arco. */
export function ballistic(x0, y0, x1, y1, arc, g) {
  const apex = Math.min(y0, y1) - arc;
  const vy = -Math.sqrt(2 * g * (y0 - apex));
  const t = -vy / g + Math.sqrt((2 * (y1 - apex)) / g);
  return { vx: (x1 - x0) / t, vy, t };
}

function launch(cat, x1, y1, arcPx) {
  const g = TUNING.gravity * cat.scale;
  const b = ballistic(cat.x, cat.y, x1, y1, arcPx, g);
  cat.vx = b.vx;
  cat.vy = b.vy;
  if (Math.abs(b.vx) > 1) cat.face = b.vx > 0 ? 1 : -1;
  cat.surfKey = null;
  go(cat, 'air');
  return b;
}

/** Lateral da janela que o gato está escalando (ou vai escalar). */
function wallOf(wall, world) {
  if (wall.screen !== undefined) {
    // Lateral do monitor: a borda esquerda (side -1) ou a direita (side 1).
    const sc = (world.screens || []).find((o) => o.id === wall.screen);
    if (!sc) return null;
    return { s: { y: sc.top, wy2: sc.bottom }, x: wall.side > 0 ? sc.x2 : sc.x1, screen: sc };
  }
  const s = world.surfaces.find((o) => o.key === wall.key && (wall.side > 0 ? o.cornerL : o.cornerR));
  if (!s) return null;
  return { s, x: wall.side > 0 ? s.wx1 : s.wx2 };
}

/**
 * Escaladas pela lateral do próprio monitor (níveis 4 e 5): lá em cima ele
 * vira de ponta-cabeça e anda pelo teto.
 */
function screenClimbOptions(cat, cur, screens) {
  const S = cat.scale;
  const e = E(cat);
  if (!e.wall || cur.kind !== 'ground') return [];
  const opts = [];
  for (const sc of screens || []) {
    if (Math.abs(cur.y - sc.bottom) > 2) continue;
    for (const [side, x, ok] of [[-1, sc.x1, sc.edgeL], [1, sc.x2, sc.edgeR]]) {
      if (!ok) continue;
      const foot = x - side * 5 * S;
      if (foot < cur.x1 + S || foot > cur.x2 - S) continue;
      opts.push({
        x: foot,
        w: e.wall,
        land: { x: x - side * 20 * S, y: sc.top, key: null },
        climb: { screen: sc.id, side, gap: 0 },
      });
    }
  }
  return opts;
}

/**
 * Escaladas possíveis: ir até o pé da lateral de uma janela mais alta e subir
 * por ela até o topo. side = 1 é a lateral esquerda (o gato sobe olhando para
 * a direita, com a janela à direita dele).
 */
function climbOptions(cat, cur, surfaces, bounds) {
  const S = cat.scale;
  const opts = [];
  for (const s of surfaces) {
    if (s.kind !== 'window' || s.key === cur.key) continue;
    const up = cur.y - s.y;
    if (up < TUNING.minClimb * S) continue;
    if (s.y - TUNING.headroom * S < bounds.top) continue;
    for (const side of [1, -1]) {
      if (!(side > 0 ? s.cornerL : s.cornerR)) continue;
      const e = side > 0 ? s.wx1 : s.wx2;
      const foot = e - side * 5 * S;
      if (foot < cur.x1 + 2 * S || foot > cur.x2 - 2 * S) continue;
      if (foot < bounds.x1 + 6 * S || foot > bounds.x2 - 6 * S) continue;
      // A janela não chega até o chão do gato: ele pula e se agarra na base.
      const gap = Math.max(0, cur.y - s.wy2);
      if (gap > TUNING.maxJumpUp * S) continue;
      opts.push({
        x: foot,
        // Escalar é o jeito dele chegar em janela alta: quanto mais alta, mais ele quer.
        w: (up > TUNING.maxJumpUp * S ? 6 : 3) * E(cat).climb,
        land: { x: e + side * 9 * S, y: s.y, key: s.key },
        climb: { key: s.key, side, gap },
      });
    }
  }
  return opts;
}

function startClimb(cat, c, world) {
  const S = cat.scale;
  const w = wallOf(c, world);
  if (!w) return go(cat, 'sit', 1);
  cat.face = c.side;
  cat.surfKey = null;
  cat.dist = 0;
  if (c.gap <= 2 * S) {
    cat.wall = { key: c.key, screen: c.screen, side: c.side };
    cat.x = w.x;
    go(cat, 'climb');
    return;
  }
  // Pulinho até a base da janela, e de lá agarra na lateral.
  const y = w.s.wy2 + 2 * S;
  const b = launch(cat, w.x, y, 5 * S);
  cat.wall = { key: c.key, side: c.side, clingAt: b.t };
}

function climbStep(cat, dt, world) {
  const S = cat.scale;
  const w = wallOf(cat.wall, world);
  if (!w || Math.abs(w.x - cat.x) > 400) {
    // A janela sumiu ou foi coberta: solta e cai.
    const side = cat.wall.side;
    cat.wall = null;
    cat.vx = -side * 25 * S;
    cat.vy = 0;
    go(cat, 'air');
    return;
  }
  cat.x = w.x;
  // Sobe em arrancadas, como gato de verdade escalando.
  const burst = 0.55 + 0.45 * Math.abs(Math.sin(cat.t * 5));
  const mv = TUNING.climbSpeed * S * burst * E(cat).speed * dt;
  cat.y -= mv;
  cat.dist += mv / S;
  cat.frame = ['climb1', 'climb2', 'climb3', 'climb4'][Math.floor(cat.dist / 2.4) % 4];
  if (cat.y > w.s.wy2 + 4 * S) cat.y = w.s.wy2 + 4 * S; // a janela subiu
  if (cat.y - CLIMB_H * S <= w.s.y) {
    const side = cat.wall.side;
    cat.wall = null;
    if (w.screen) {
      // No alto do monitor: vira de ponta-cabeça e sai andando pelo teto.
      // Anda um trecho pelo teto (às vezes vai e volta) e se solta.
      cat.ceil = { screen: w.screen.id, x: w.x - side * rnd(60, 160) * S, laps: Math.floor(rnd(1, 3)) };
      cat.y = w.screen.top;
      cat.x = w.x;
      cat.face = -side;
      cat.dist = 0;
      go(cat, 'ceiling');
      return;
    }
    // Chegou no topo: impulso para cima e para dentro da janela.
    launch(cat, w.x + side * 9 * S, w.s.y, 3 * S);
  }
}

/** Andando de ponta-cabeça no teto do monitor; depois se solta e cai. */
function ceilingStep(cat, dt, world) {
  const S = cat.scale;
  const sc = (world.screens || []).find((o) => o.id === cat.ceil.screen);
  if (!sc) {
    cat.ceil = null;
    go(cat, 'air');
    return;
  }
  cat.y = sc.top;
  const c = cat.ceil;
  const tx = clamp(c.x, sc.x1 + 8 * S, sc.x2 - 8 * S);
  const dx = tx - cat.x;
  if (Math.abs(dx) > 0.5) cat.face = dx > 0 ? 1 : -1;
  const mv = Math.min(Math.abs(dx), TUNING.walkSpeed * 1.6 * S * E(cat).speed * dt);
  cat.x += Math.sign(dx) * mv;
  cat.dist += mv / S;
  cat.frame = ['walk1', 'walk2', 'walk3', 'walk4'][Math.floor(cat.dist / 2.2) % 4];
  if (Math.abs(tx - cat.x) < 0.5) {
    c.laps -= 1;
    if (c.laps > 0) {
      c.x = cat.x + (chance(0.5) ? 1 : -1) * rnd(40, 120) * S;
    } else {
      // Se solta e cai de pé no que tiver embaixo.
      cat.ceil = null;
      cat.vx = 0;
      cat.vy = 0;
      cat.y += 2 * S;
      go(cat, 'air');
    }
  }
}

/** Pulos e escaladas possíveis a partir da superfície atual. */
function jumpOptions(cat, cur, surfaces, bounds, screens) {
  const S = cat.scale;
  const m = TUNING.edgeMargin * S;
  const opts = [];
  for (const s of surfaces) {
    if (s === cur || s.x2 - s.x1 < 2 * m) continue;
    if (s.key === cur.key && Math.abs(s.y - cur.y) < 2) continue;
    if (s.y - TUNING.headroom * S < bounds.top) continue;
    const up = cur.y - s.y;
    // Entre o chão de um monitor e o do outro ele pula mais alto, para não
    // ficar preso num monitor só.
    const reach = (s.kind === 'ground' && cur.kind === 'ground' ? 2.5 : 1) * TUNING.maxJumpUp * S;
    if (up > reach) continue;
    if (up < 0 && s.kind !== 'ground' && -up < 8 * S) continue;
    let lx;
    let tx;
    let arc = TUNING.jumpArc * S;
    if (up >= 0) {
      // Subindo: pousa no ponto da superfície mais perto do gato.
      lx = clamp(cat.x, s.x1 + m, s.x2 - m);
      // Ponto de impulso na superfície atual, a uma "corridinha" do pouso.
      const dir = lx >= cat.x ? 1 : -1;
      tx = clamp(lx - dir * 16 * S, cur.x1 + m, cur.x2 - m);
    } else {
      // Descendo: sai da beirada da superfície atual, com um arco baixo para
      // não cair de volta nela.
      const sides = [
        { lx: cur.x1 - 14 * S, tx: cur.x1 + 2 * S },
        { lx: cur.x2 + 14 * S, tx: cur.x2 - 2 * S },
      ].filter((o) => o.lx >= s.x1 + m && o.lx <= s.x2 - m);
      if (!sides.length) continue;
      const o = sides.reduce((a, b) => (Math.abs(b.tx - cat.x) < Math.abs(a.tx - cat.x) ? b : a));
      lx = o.lx;
      tx = o.tx;
      arc = 3 * S;
    }
    const dx = Math.abs(lx - tx);
    if (dx > TUNING.maxJumpSide * S) continue;
    if (dx < 4 * S && up > 0) {
      // Pulo quase vertical: só se houver espaço para o arco.
      if (cur.y - up - TUNING.jumpArc * S < bounds.top) continue;
    }
    opts.push({
      x: tx,
      w: s.kind === 'window' ? 3 : 1,
      land: { x: lx, y: s.y, key: s.key },
      jump: { x: lx, y: s.y, key: s.key, arc },
    });
  }
  if (cat.climb !== false) {
    opts.push(...climbOptions(cat, cur, surfaces, bounds));
    opts.push(...screenClimbOptions(cat, cur, screens));
  }
  return opts;
}

/** Escolhe um pulo ou escalada possível a partir da superfície atual, ou null. */
export function pickJump(cat, cur, surfaces, bounds, screens) {
  const opts = jumpOptions(cat, cur, surfaces, bounds, screens).filter((o) => o.w > 0);
  if (!opts.length) return null;
  // Prefere janelas a voltar para o chão.
  let r = Math.random() * opts.reduce((a, o) => a + o.w, 0);
  for (const o of opts) {
    r -= o.w;
    if (r <= 0) return o;
  }
  return opts[opts.length - 1];
}

function randomSpot(cat, cur) {
  const m = TUNING.edgeMargin * cat.scale;
  if (cur.x2 - cur.x1 <= 2 * m) return cat.x;
  return rnd(cur.x1 + m, cur.x2 - m);
}

const ballOn = (b, cur) =>
  b && !b.hold && b.key === cur.key && Math.abs(b.y - cur.y) < 2 && b.x >= cur.x1 - 2 && b.x <= cur.x2 + 2;

/**
 * Brincando de bolinha: vai atrás dela pelo caminho que der (andando,
 * pulando ou escalando) e, quando chega perto, dá um tapa nela.
 */
function chaseBall(cat, cur, world) {
  const S = cat.scale;
  const b = world.ball;
  const e = E(cat);
  cat.spree = 0;
  cat.play = 0;
  if (ballOn(b, cur)) {
    const dx = b.x - cat.x;
    const dir = Math.sign(dx) || cat.face;
    const dist = Math.abs(dx);
    const m = TUNING.edgeMargin * S;
    if (!e.hunt) {
      // Níveis 1 e 2: vai até ela com calma, dá um tapinha ou se deita junto.
      if (dist < 11 * S) {
        cat.face = dir;
        if (chance(e.nap)) return lieDown(cat, cat.tired > 0.3);
        if (chance(e.bat)) {
          cat.target = { x: cat.x, bat: true, soft: true };
          return go(cat, 'crouch', rnd(0.3, 0.6));
        }
        return go(cat, 'sit', rnd(1.5, 4));
      }
      cat.target = { x: b.x - dir * 8 * S, ball: true };
      cat.run = false;
      return go(cat, 'rise', 0.1);
    }
    // Nível 3 pra cima: caça de verdade. Chega a uma distância de bote,
    // espreita rebolando, salta por cima da bolinha (ou em cima dela, para
    // prender), vira e dá um tapa de volta. E repete, de um lado para o outro.
    if (dist > 30 * S) {
      cat.target = { x: b.x - dir * 22 * S, ball: true };
      cat.run = true;
      return go(cat, 'rise', 0.08);
    }
    cat.face = dir;
    if (dist > 12 * S) {
      const over = b.x + dir * rnd(10, 16) * S;
      if (over > cur.x1 + m && over < cur.x2 - m && chance(0.7)) {
        cat.target = { hopTo: over, arc: rnd(12, 18) * S };
      } else {
        cat.target = { hopTo: b.x, arc: rnd(7, 11) * S, trap: true };
      }
      return go(cat, 'crouch', rnd(0.6, 1.3) / e.speed);
    }
    // Pertinho: tapa. Nos níveis mais altos, às vezes um tapa forte com bote.
    const strong = chance((e.batPower - 0.8) * 0.6);
    cat.target = strong ? { x: cat.x, pounce: true, bat: true } : { x: cat.x, bat: true, soft: true };
    return go(cat, 'crouch', rnd(0.15, 0.35));
  }
  if (routeTo(cat, cur, world, b)) return;
  cat.face = b.x >= cat.x ? 1 : -1;
  go(cat, 'sit', rnd(1, 2));
}

/**
 * Vai na direção de um ponto (a bolinha, ou o monitor onde está o mouse) pelo
 * melhor caminho de um passo: pulo, escalada ou andando. Devolve false se já
 * está o mais perto que dá.
 */
function routeTo(cat, cur, world, goal) {
  const S = cat.scale;
  const score = (y, x) => Math.abs(y - goal.y) + 0.5 * Math.abs(x - goal.x);
  const here = score(cur.y, clamp(goal.x, cur.x1, cur.x2));
  let best = null;
  let bestScore = Infinity;
  for (const o of jumpOptions(cat, cur, world.surfaces, world.bounds)) {
    const sc = o.land.key === goal.key ? -1e9 + Math.abs(o.land.x - goal.x) : score(o.land.y, o.land.x);
    if (sc < bestScore) {
      best = o;
      bestScore = sc;
    }
  }
  if (best && (best.land.key === goal.key || bestScore < here - 10 * S)) {
    cat.target = best;
    cat.run = E(cat).chaseRun;
    go(cat, 'rise', 0.08);
    return true;
  }
  // Sem caminho melhor: chega o mais perto que dá andando.
  const m = TUNING.edgeMargin * S;
  const tx = clamp(goal.x, cur.x1 + m, cur.x2 - m);
  if (Math.abs(tx - cat.x) > 4 * S) {
    cat.target = { x: tx };
    cat.run = E(cat).chaseRun;
    go(cat, 'rise', 0.08);
    return true;
  }
  return false;
}

/** Tapa na bolinha: ela sai rolando (ou voando, se for forte) para o lado que ele olha. */
function batBall(cat, b, soft = false) {
  if (!b || b.hold || Math.abs(b.x - cat.x) > 16 * cat.scale) return;
  const p = E(cat).batPower;
  b.vx = cat.face * (soft ? rnd(140, 260) : rnd(160, 340)) * p;
  b.vy = -(soft ? rnd(20, 90) : rnd(120, 300)) * p;
  b.key = null;
  b.st = 'air';
}

/** Deita (enroladinho). Com sono, dorme em seguida; sem sono, só descansa. */
function lieDown(cat, sleepy) {
  cat.toSleep = sleepy;
  cat.target = null;
  cat.spree = 0;
  go(cat, 'loaf', sleepy ? rnd(0.6, 2) : rnd(4, 15));
}

function decide(cat, cur, world) {
  const r = Math.random();
  if (world.ball) {
    // Bolinha em jogo: vai atrás dela, ou fica olhando enquanto ela voa.
    if (!world.ball.hold && world.ball.key) return chaseBall(cat, cur, world);
    return go(cat, 'sit', 0.3);
  }
  if (cat.play > 0) return startPlayMove(cat, cur, world);
  // Numa sequência de pulos ele emenda um no outro, de janela em janela.
  const spree = cat.spree > 0;
  const e = E(cat);
  // Sono: quanto mais cansado, maior a chance de deitar para dormir. Cansado
  // demais, dorme de qualquer jeito.
  if (!spree && (cat.tired >= 1 || (cat.tired > 0.55 && chance((cat.tired - 0.55) * 0.8)))) return lieDown(cat, true);
  // Às vezes só deita um pouco para descansar, sem dormir.
  if (!spree && chance(e.rest)) return lieDown(cat, false);
  if (!spree && r < e.play) {
    cat.play = Math.floor(rnd(3, 7));
    return startPlayMove(cat, cur, world);
  }
  // Solto, ele prefere ficar no monitor onde está o mouse.
  const h = world.home;
  if (!spree && h && (cat.x < h.x1 || cat.x > h.x2) && chance(0.85)) {
    if (routeTo(cat, cur, world, { key: h.key, x: (h.x1 + h.x2) / 2, y: h.y })) return;
  }
  if ((spree || r < e.play + e.jump) && cat.climb) {
    let j = pickJump(cat, cur, world.surfaces, world.bounds, world.screens);
    // No monitor do mouse, não pula para fora dele.
    if (j && h && cat.x >= h.x1 && cat.x <= h.x2 && (j.land.x < h.x1 || j.land.x > h.x2)) j = null;
    if (j) {
      cat.spree = spree ? cat.spree - 1 : Math.floor(rnd(0, e.spree));
      cat.target = j;
      cat.run = spree || Math.abs(j.x - cat.x) > 40 * cat.scale;
      return go(cat, 'rise', spree ? 0.08 : 0.16);
    }
  }
  cat.spree = 0;
  cat.target = { x: randomSpot(cat, cur) };
  cat.run = chance(e.run);
  go(cat, 'rise', 0.16);
}

function startPlayMove(cat, cur, world) {
  const S = cat.scale;
  const c = world.cursor;
  // Às vezes ele "caça" o ponteiro do mouse, se estiver por perto.
  if (c && chance(0.5) && Math.abs(c.y - (cur.y - 6 * S)) < 30 * S && c.x > cur.x1 && c.x < cur.x2) {
    cat.target = { x: clamp(c.x, cur.x1 + 6 * S, cur.x2 - 6 * S), pounce: true };
  } else {
    cat.target = { x: randomSpot(cat, cur), pounce: true };
  }
  cat.run = true;
  go(cat, 'rise', 0.12);
}

/** Bote: pulinho para frente na mesma superfície. */
function pounce(cat, cur) {
  const S = cat.scale;
  const m = TUNING.edgeMargin * S;
  const x1 = clamp(cat.x + cat.face * rnd(14, 24) * S, cur.x1 + m, cur.x2 - m);
  cat.play = Math.max(0, cat.play - 1);
  launch(cat, x1, cur.y, TUNING.hopArc * S);
  cat.pouncing = true;
}

export function grab(cat, by) {
  cat.hold = { by, x: cat.x, y: cat.y, vx: 0, vy: 0, shear: 0, px: null, py: null };
  cat.surfKey = null;
  cat.target = null;
  cat.wall = null;
  cat.ceil = null;
  cat.play = 0;
  cat.spree = 0;
  go(cat, 'held');
}

export function release(cat) {
  if (!cat.hold) return;
  const lim = TUNING.maxThrow;
  cat.vx = clamp(cat.hold.vx, -lim, lim);
  cat.vy = clamp(cat.hold.vy, -lim, lim * 0.5);
  // Solto pelo cangote, os pés ficam uns pixels abaixo da mão.
  cat.x = cat.hold.x;
  cat.y = cat.hold.y + (cat.hold.by === 'scruff' ? 10 : 3) * cat.scale;
  cat.hold = null;
  go(cat, 'air');
}

/** Toque rápido no gato (sem arrastar). */
export function poke(cat) {
  if (cat.st === 'sleep' || cat.st === 'loaf') return go(cat, 'wake', 0.3);
  if (['air', 'held', 'climb', 'ceiling'].includes(cat.st)) return;
  // Susto: pulinho no lugar.
  launch(cat, cat.x, cat.y, 5 * cat.scale);
}

export function command(cat, what) {
  if (['air', 'held', 'climb', 'ceiling'].includes(cat.st)) return;
  if (what === 'ball') {
    cat.play = 0;
    cat.target = null;
    go(cat, 'sit', 0.3);
  } else if (what === 'play') {
    cat.play = Math.floor(rnd(4, 8));
    go(cat, 'sit', 0);
  } else if (what === 'sleep') {
    cat.play = 0;
    cat.tired = Math.max(cat.tired, 0.8);
    lieDown(cat, true);
  }
}

/**
 * Avança a simulação.
 * world = { surfaces, bounds: {x1, x2, top, bottom}, cursor: {x,y}|null }
 */
export function step(cat, dt, world) {
  const S = cat.scale;
  const g = TUNING.gravity * S;
  cat.t += dt;
  if (cat.st !== 'sleep' && cat.st !== 'loaf') {
    // Acordado, vai cansando; correndo, pulando e escalando cansa mais.
    const busy = cat.run || ['air', 'climb', 'ceiling', 'crouch'].includes(cat.st) ? 1.6 : 1;
    cat.tired = Math.min(1.2, cat.tired + (busy * dt) / E(cat).awake);
  }

  if (cat.st === 'held') {
    const h = cat.hold;
    if (h.px !== null) {
      const ivx = (h.x - h.px) / Math.max(dt, 1e-3);
      const ivy = (h.y - h.py) / Math.max(dt, 1e-3);
      h.vx = h.vx * 0.6 + ivx * 0.4;
      h.vy = h.vy * 0.6 + ivy * 0.4;
    }
    h.px = h.x;
    h.py = h.y;
    // As pernas e o rabo ficam para trás quando o mouse mexe, e balançam.
    const want = clamp(-h.vx / (60 * S), -3, 3) + Math.sin(cat.t * 3) * 0.4;
    h.shear += (want - h.shear) * Math.min(1, dt * 10);
    cat.x = h.x;
    cat.y = h.y;
    cat.frame = 'hang';
    return;
  }

  if (cat.st === 'air') {
    const py = cat.y;
    cat.vy += g * dt;
    cat.x += cat.vx * dt;
    cat.y += cat.vy * dt;
    if (cat.x < world.bounds.x1 + 4 * S || cat.x > world.bounds.x2 - 4 * S) {
      cat.x = clamp(cat.x, world.bounds.x1 + 4 * S, world.bounds.x2 - 4 * S);
      cat.vx = -cat.vx * 0.3;
    }
    if (Math.abs(cat.vx) > 5) cat.face = cat.vx > 0 ? 1 : -1;
    cat.frame = cat.vy < 0 ? 'leap' : 'fall';
    if (cat.wall && cat.wall.clingAt !== undefined && cat.t >= cat.wall.clingAt) {
      // Agarrou na lateral da janela.
      const w = wallOf(cat.wall, world);
      if (w) {
        delete cat.wall.clingAt;
        cat.x = w.x;
        cat.face = cat.wall.side;
        cat.vx = 0;
        cat.vy = 0;
        cat.dist = 0;
        go(cat, 'climb');
        return;
      }
      cat.wall = null;
    }
    if (cat.vy > 0) {
      // Pousa na primeira superfície que cruzou de cima para baixo.
      let land = null;
      for (const s of world.surfaces) {
        if (cat.x < s.x1 || cat.x > s.x2) continue;
        if (s.y < py - 0.5 || s.y > cat.y) continue;
        if (!land || s.y < land.y) land = s;
      }
      if (!land && cat.y >= world.bounds.bottom) {
        land = { key: 'floor', x1: world.bounds.x1, x2: world.bounds.x2, y: world.bounds.bottom };
      }
      if (land) {
        cat.wall = null;
        const b = world.ball;
        if (b && !b.hold && b.key === land.key && Math.abs(b.x - cat.x) < 6 * cat.scale) {
          if (cat.trap) {
            // Bote certeiro: prende a bolinha com as patas.
            b.vx = 0;
          } else {
            // Caiu de mau jeito em cima dela: ela escapa rolando.
            b.vx = (b.x >= cat.x ? 1 : -1) * rnd(40, 120) * E(cat).batPower;
          }
        }
        cat.trap = false;
        cat.y = land.y;
        cat.surfKey = land.key;
        cat.surfX1 = land.ox ?? land.x1;
        cat.vx = 0;
        cat.vy = 0;
        if (cat.pouncing) {
          cat.pouncing = false;
          go(cat, 'land', 0.18);
        } else {
          go(cat, 'land', 0.3);
        }
      }
    }
    return;
  }

  if (cat.st === 'climb') {
    if (!cat.wall) go(cat, 'air');
    else climbStep(cat, dt, world);
    return;
  }

  if (cat.st === 'ceiling') {
    if (!cat.ceil) go(cat, 'air');
    else ceilingStep(cat, dt, world);
    return;
  }

  // Daqui para baixo o gato está apoiado em alguma superfície.
  const cur = currentSurface(cat, world.surfaces);
  if (!cur) {
    // A janela sumiu, minimizou ou saiu de baixo dele: cai.
    cat.surfKey = null;
    cat.vx = 0;
    cat.vy = 0;
    go(cat, 'air');
    return;
  }
  // Anda junto com a janela.
  const ox = cur.ox ?? cur.x1;
  if (ox !== cat.surfX1) {
    const d = ox - cat.surfX1;
    if (Math.abs(d) < 400) cat.x += d;
    cat.surfX1 = ox;
  }
  cat.y = cur.y;
  cat.x = clamp(cat.x, cur.x1, cur.x2);

  switch (cat.st) {
    case 'sit': {
      cat.frame = Math.floor(cat.t * 1.3) % 5 === 4 ? 'sit_b' : 'sit_a';
      const b = world.ball;
      if (b && !b.hold) {
        // Fica de olho na bolinha.
        if (Math.abs(b.x - cat.x) > 2 * S) cat.face = b.x > cat.x ? 1 : -1;
        if (b.key && !ballOn(b, cur) && cat.t > E(cat).react) {
          decide(cat, cur, world);
          break;
        }
      }
      if (cat.t > cat.dur) decide(cat, cur, world);
      break;
    }
    case 'rise':
      cat.frame = 'rise';
      if (cat.t > cat.dur) go(cat, 'move');
      break;
    case 'move': {
      const tgt = cat.target;
      if (!tgt) {
        go(cat, 'sit', rnd(2, 5));
        break;
      }
      if (tgt.ball) {
        const b = world.ball;
        if (!ballOn(b, cur)) {
          cat.target = null;
          go(cat, 'sit', 0.2);
          break;
        }
        // A bolinha rolou: corrige o rumo.
        tgt.x = b.x - (b.x >= cat.x ? 1 : -1) * 8 * S;
        if (Math.abs(b.x - cat.x) < 11 * S) {
          cat.face = b.x >= cat.x ? 1 : -1;
          cat.target = { x: cat.x, pounce: true, bat: true };
          go(cat, 'crouch', rnd(0.2, 0.45));
          break;
        }
      }
      // Para pular ou escalar ele pode ir até a beirada.
      const m = tgt.jump || tgt.climb ? S : TUNING.edgeMargin * S;
      const tx = clamp(tgt.x, cur.x1 + m, cur.x2 - m);
      const dx = tx - cat.x;
      if (Math.abs(dx) > 0.5) cat.face = dx > 0 ? 1 : -1;
      const sp = (cat.run ? TUNING.runSpeed : TUNING.walkSpeed) * S * E(cat).speed;
      const mv = Math.min(Math.abs(dx), sp * dt);
      cat.x += Math.sign(dx) * mv;
      cat.dist += mv / S;
      cat.frame = cat.run
        ? ['run1', 'run2', 'run3', 'run4'][Math.floor(cat.dist / 3.4) % 4]
        : ['walk1', 'walk2', 'walk3', 'walk4'][Math.floor(cat.dist / 2.2) % 4];
      if (Math.abs(tx - cat.x) < 0.5) {
        if (tgt.climb) {
          cat.target = null;
          cat.face = tgt.climb.side;
          if (tgt.climb.gap > 2 * S) {
            cat.target = tgt;
            go(cat, 'crouch', rnd(0.3, 0.5));
          } else startClimb(cat, tgt.climb, world);
        } else if (tgt.jump) {
          cat.face = tgt.jump.x >= cat.x ? 1 : -1;
          go(cat, 'crouch', rnd(0.35, 0.6));
        } else if (tgt.pounce) {
          go(cat, 'crouch', rnd(0.3, 0.55));
        } else {
          cat.target = null;
          go(cat, cat.run ? 'stop' : 'sit', cat.run ? 0.22 : rnd(...E(cat).sit));
        }
      }
      break;
    }
    case 'stop':
      cat.frame = cat.t < 0.1 ? 'run4' : 'rise';
      if (cat.t > cat.dur) go(cat, 'sit', rnd(...E(cat).sit));
      break;
    case 'crouch':
      // Rebola o bumbum antes de pular.
      cat.frame = Math.floor(cat.t * 9) % 2 ? 'crouch1' : 'crouch2';
      if (cat.t > cat.dur) {
        const tgt = cat.target;
        cat.target = null;
        if (tgt && tgt.hopTo !== undefined) {
          launch(cat, tgt.hopTo, cur.y, tgt.arc);
          cat.pouncing = true;
          cat.trap = Boolean(tgt.trap);
        } else if (tgt && tgt.climb) startClimb(cat, tgt.climb, world);
        else if (tgt && tgt.jump) launch(cat, tgt.jump.x, tgt.jump.y, tgt.jump.arc);
        else if (tgt && tgt.soft) {
          batBall(cat, world.ball, true);
          go(cat, 'swat', 0.28);
        } else {
          if (tgt && tgt.bat) batBall(cat, world.ball);
          pounce(cat, cur);
        }
      }
      break;
    case 'land':
      cat.frame = cat.t < cat.dur * 0.4 ? 'fall' : 'run4';
      if (cat.t > cat.dur) {
        if (world.ball && world.ball.key && !world.ball.hold) go(cat, 'sit', 0.2);
        else if (cat.play > 0) startPlayMove(cat, cur, world);
        else go(cat, 'sit', cat.spree > 0 ? rnd(0.25, 0.8) : rnd(...E(cat).sit));
      }
      break;
    case 'loaf':
    case 'sleep':
      // Bolinha voando ou na mão de alguém acorda o gato.
      if (world.ball && (world.ball.hold || world.ball.st === 'air')) {
        go(cat, 'wake', 0.25);
        break;
      }
      if (cat.st === 'sleep') {
        cat.frame = Math.floor(cat.t * 0.9) % 2 ? 'sleep2' : 'sleep1';
        // Dormindo, o cansaço vai embora até acordar descansado.
        cat.tired = Math.max(0, cat.tired - (cat.sleepFrom / Math.max(cat.dur, 1)) * dt);
        if (cat.t > cat.dur) go(cat, 'wake', 0.4);
        break;
      }
      cat.frame = 'loaf';
      if (cat.t > cat.dur) {
        if (cat.toSleep || cat.tired > 0.6) {
          const e = E(cat);
          cat.sleepFrom = Math.max(cat.tired, 0.3);
          go(cat, 'sleep', e.sleepFull * cat.sleepFrom * rnd(0.7, 1.3));
        } else go(cat, 'stretch', 1);
      }
      break;
    case 'swat':
      // Tapa rápido com a pata da frente.
      cat.frame = 'stretch';
      if (cat.t > cat.dur) go(cat, 'sit', 0.15);
      break;
    case 'wake':
      cat.frame = 'loaf';
      if (cat.t > cat.dur) go(cat, 'stretch', 1);
      break;
    case 'stretch':
      cat.frame = 'stretch';
      if (cat.t > cat.dur) go(cat, 'sit', rnd(2, 4));
      break;
    default:
      go(cat, 'sit', 2);
  }
}

/** O que o renderer precisa para desenhar o quadro atual. */
export function pose(cat) {
  if (cat.st === 'held') {
    return { frame: 'hang', face: cat.face, mode: cat.hold.by, shear: Math.round(cat.hold.shear * 10) / 10 };
  }
  if (cat.st === 'climb') return { frame: cat.frame, face: cat.face, mode: 'climb', shear: 0 };
  if (cat.st === 'ceiling') return { frame: cat.frame, face: cat.face, mode: 'ceiling', shear: 0 };
  return { frame: cat.frame, face: cat.face, mode: 'stand', shear: 0 };
}
