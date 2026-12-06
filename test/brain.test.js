import test from 'node:test';
import assert from 'node:assert/strict';
import { createCat, step, grab, release, poke, command, pickJump, ballistic, TUNING } from '../src/cat/brain.js';
import { buildSurfaces, buildWorld, subtract } from '../src/world/surfaces.js';
import { createBall, stepBall, grabBall, releaseBall } from '../src/cat/ball.js';

const S = 4;
const display = { id: 1, bounds: { x: 0, y: 0, width: 1920, height: 1080 }, workArea: { x: 0, y: 0, width: 1920, height: 1040 } };
const bounds = { x1: 0, x2: 1920, top: 0, bottom: 1040 };

function world(windows = [], cursor = null) {
  return { surfaces: buildSurfaces([display], windows), bounds, cursor };
}

function run(cat, w, seconds, dt = 1 / 60) {
  for (let t = 0; t < seconds; t += dt) step(cat, dt, typeof w === 'function' ? w(t) : w);
}

test('subtract corta os trechos cobertos', () => {
  assert.deepEqual(subtract(0, 100, [[20, 30], [80, 200]]), [[0, 20], [30, 80]]);
  assert.deepEqual(subtract(0, 100, [[-10, 200]]), []);
});

test('topo de janela vira plataforma, menos onde outra janela está na frente', () => {
  const s = buildSurfaces([display], [
    { key: 'a', x: 300, y: 200, width: 400, height: 300 }, // na frente
    { key: 'b', x: 100, y: 400, width: 800, height: 300 }, // atrás, topo em y=400
  ]);
  const b = s.filter((x) => x.key === 'win:b');
  assert.deepEqual(b.map((x) => [x.x1, x.x2]), [[100, 300], [700, 900]]);
  assert.ok(s.some((x) => x.key === 'win:a' && x.y === 200));
  assert.ok(s.some((x) => x.kind === 'ground' && x.y === 1040));
});

test('janela maximizada não vira plataforma', () => {
  const s = buildSurfaces([display], [{ key: 'm', x: 0, y: 0, width: 1920, height: 1040 }]);
  assert.equal(s.filter((x) => x.kind === 'window').length, 0);
});

test('o gato cai e pousa no chão', () => {
  const cat = createCat({ x: 500, y: 100, scale: S });
  run(cat, world(), 3);
  assert.equal(cat.y, 1040);
  assert.notEqual(cat.st, 'air');
  assert.equal(cat.surfKey, 'ground:1');
});

test('caindo, ele pousa em cima de uma janela que está no caminho', () => {
  const cat = createCat({ x: 500, y: 100, scale: S });
  const w = world([{ key: 'w', x: 300, y: 600, width: 500, height: 300 }]);
  run(cat, w, 0.2);
  for (let i = 0; i < 200 && cat.st === 'air'; i += 1) step(cat, 1 / 60, w);
  assert.equal(cat.y, 600);
  assert.equal(cat.surfKey, 'win:w');
});

test('o arco balístico chega no ponto pedido', () => {
  const g = TUNING.gravity * S;
  const b = ballistic(0, 1000, 200, 700, 40, g);
  const x = b.vx * b.t;
  const y = 1000 + b.vy * b.t + (g * b.t * b.t) / 2;
  assert.ok(Math.abs(x - 200) < 1e-6);
  assert.ok(Math.abs(y - 700) < 1e-6);
});

test('ele acha um pulo para uma janela ao alcance e não para uma longe demais', () => {
  const cat = createCat({ x: 500, y: 1040, scale: S });
  const near = world([{ key: 'n', x: 450, y: 900, width: 400, height: 140 }]);
  const cur = near.surfaces.find((s) => s.kind === 'ground');
  cat.surfKey = cur.key;
  const j = pickJump(cat, cur, near.surfaces, bounds);
  assert.ok(j && j.land.key === 'win:n');
  const far = world([{ key: 'f', x: 450, y: 200, width: 400, height: 140 }]);
  const cur2 = far.surfaces.find((s) => s.kind === 'ground');
  assert.equal(pickJump(cat, cur2, far.surfaces, bounds), null);
});

test('pulando, ele sobe numa janela e fica lá', () => {
  const w = world([{ key: 'n', x: 450, y: 900, width: 400, height: 140 }]);
  let ok = false;
  for (let tries = 0; tries < 40 && !ok; tries += 1) {
    const cat = createCat({ x: 380, y: 1040, scale: S });
    run(cat, w, 0.5);
    const cur = w.surfaces.find((s) => s.kind === 'ground');
    cat.target = pickJump(cat, cur, w.surfaces, bounds);
    cat.st = 'move';
    cat.t = 0;
    run(cat, w, 4);
    ok = cat.surfKey === 'win:n' && cat.y === 900;
  }
  assert.ok(ok);
});

test('ele anda junto quando a janela é arrastada', () => {
  const cat = createCat({ x: 500, y: 100, scale: S });
  const at = (dx) => world([{ key: 'w', x: 300 + dx, y: 600, width: 500, height: 300 }]);
  run(cat, at(0), 2);
  command(cat, 'sleep');
  run(cat, at(0), 0.5);
  const x0 = cat.x;
  run(cat, (t) => at(Math.min(150, t * 300)), 1);
  assert.equal(cat.surfKey, 'win:w');
  assert.ok(Math.abs(cat.x - (x0 + 150)) < 1e-6);
});

test('se a janela some, ele cai até o chão', () => {
  const cat = createCat({ x: 500, y: 100, scale: S });
  run(cat, world([{ key: 'w', x: 300, y: 600, width: 500, height: 300 }]), 2);
  assert.equal(cat.surfKey, 'win:w');
  run(cat, world(), 2);
  assert.equal(cat.surfKey, 'ground:1');
});

test('pendurado segue a mão e, solto, cai de pé', () => {
  const cat = createCat({ x: 500, y: 1040, scale: S });
  const w = world();
  run(cat, w, 1);
  grab(cat, 'scruff');
  for (let i = 0; i < 30; i += 1) {
    cat.hold.x = 500 + i * 10;
    cat.hold.y = 400;
    step(cat, 1 / 60, w);
  }
  assert.equal(cat.x, 790);
  assert.ok(cat.hold.shear < 0); // pernas ficam para trás do movimento
  release(cat);
  assert.equal(cat.st, 'air');
  assert.ok(cat.vx > 0); // foi arremessado para a direita
  run(cat, w, 3);
  assert.equal(cat.y, 1040);
});

test('cutucar acorda o gato dormindo', () => {
  const cat = createCat({ x: 500, y: 1040, scale: S });
  const w = world();
  run(cat, w, 1);
  command(cat, 'sleep');
  run(cat, w, 2.5);
  assert.equal(cat.st, 'sleep');
  poke(cat);
  assert.equal(cat.st, 'wake');
});

test('vive dez minutos sem sair da tela nem travar', () => {
  const cat = createCat({ x: 900, y: 50, scale: S });
  const w = world([
    { key: 'a', x: 200, y: 700, width: 600, height: 340 },
    { key: 'b', x: 700, y: 820, width: 700, height: 220 },
  ], { x: 600, y: 680 });
  const seen = new Set();
  for (let i = 0; i < 60 * 600; i += 1) {
    step(cat, 1 / 60, w);
    seen.add(cat.st);
    assert.ok(cat.x >= 0 && cat.x <= 1920, `x fora da tela: ${cat.x}`);
    assert.ok(cat.y <= 1040 + 1e-6, `y abaixo do chão: ${cat.y}`);
    assert.ok(Number.isFinite(cat.x) && Number.isFinite(cat.y));
  }
  for (const st of ['sit', 'move', 'air', 'land']) assert.ok(seen.has(st), `nunca entrou em ${st}`);
});

test('a lateral visível de uma janela alta vira caminho para escalar', () => {
  const s = buildSurfaces([display], [{ key: 't', x: 600, y: 200, width: 500, height: 840 }]);
  const top = s.find((x) => x.key === 'win:t');
  assert.equal(top.cornerL, true);
  assert.equal(top.cornerR, true);
  assert.equal(top.wy2, 1040);
});

function climbTo(windows, startX) {
  const w = world(windows);
  for (let tries = 0; tries < 40; tries += 1) {
    const cat = createCat({ x: startX, y: 1040, scale: S });
    run(cat, w, 0.5);
    const cur = w.surfaces.find((s) => s.kind === 'ground');
    let j = null;
    for (let k = 0; k < 50 && !(j && j.climb); k += 1) j = pickJump(cat, cur, w.surfaces, bounds);
    if (!j || !j.climb) continue;
    cat.target = j;
    cat.st = 'move';
    cat.t = 0;
    const seen = new Set();
    for (let i = 0; i < 60 * 40 && cat.surfKey !== j.climb.key; i += 1) {
      step(cat, 1 / 60, w);
      seen.add(cat.st);
    }
    return { cat, seen, key: j.climb.key };
  }
  return null;
}

test('sozinho, ele escala a lateral de uma janela alta e chega no topo', () => {
  const r = climbTo([{ key: 't', x: 600, y: 200, width: 500, height: 840 }], 300);
  assert.ok(r, 'não achou escalada');
  assert.ok(r.seen.has('climb'));
  assert.equal(r.cat.surfKey, 'win:t');
  assert.equal(r.cat.y, 200);
});

test('numa janela que não encosta no chão, ele pula, agarra na base e sobe', () => {
  const r = climbTo([{ key: 'f', x: 600, y: 250, width: 500, height: 650 }], 300);
  assert.ok(r, 'não achou escalada');
  assert.ok(r.seen.has('climb'));
  assert.equal(r.cat.surfKey, 'win:f');
  assert.equal(r.cat.y, 250);
});

test('sem mexer em nada, em alguns minutos ele chega no topo de janelas altas', () => {
  const cat = createCat({ x: 100, y: 1040, scale: S });
  const w = world([
    { key: 'a', x: 300, y: 150, width: 600, height: 890 },
    { key: 'b', x: 1100, y: 300, width: 600, height: 600 },
  ]);
  const visited = new Set();
  for (let i = 0; i < 60 * 600; i += 1) {
    step(cat, 1 / 60, w);
    if (cat.surfKey) visited.add(cat.surfKey);
  }
  assert.ok(visited.has('win:a') || visited.has('win:b'), [...visited].join());
});

test('ele passa de um monitor para o outro', () => {
  const left = { id: 1, bounds: { x: 0, y: 0, width: 1920, height: 1080 }, workArea: { x: 0, y: 0, width: 1920, height: 1040 } };
  const right = { id: 2, bounds: { x: 1920, y: 0, width: 2560, height: 1440 }, workArea: { x: 1920, y: 0, width: 2560, height: 1400 } };
  const w = { surfaces: buildSurfaces([left, right], []), bounds: { x1: 0, x2: 4480, top: 0, bottom: 1400 }, cursor: null };
  const cat = createCat({ x: 1700, y: 900, scale: S });
  const visited = new Set();
  for (let i = 0; i < 60 * 600; i += 1) {
    step(cat, 1 / 60, w);
    if (cat.surfKey) visited.add(cat.surfKey);
    assert.ok(cat.y <= 1400 + 1e-6);
  }
  assert.ok(visited.has('ground:1') && visited.has('ground:2'), [...visited].join());
});

test('com várias janelas, ele pula bastante entre elas', () => {
  const cat = createCat({ x: 100, y: 1040, scale: S });
  const w = world([
    { key: 'a', x: 200, y: 700, width: 400, height: 340 },
    { key: 'b', x: 700, y: 600, width: 400, height: 300 },
    { key: 'c', x: 1200, y: 750, width: 400, height: 290 },
  ]);
  let hops = 0;
  let last = cat.surfKey;
  for (let i = 0; i < 60 * 300; i += 1) {
    step(cat, 1 / 60, w);
    if (cat.surfKey && cat.surfKey !== last) {
      if (cat.surfKey.startsWith('win:')) hops += 1;
      last = cat.surfKey;
    }
  }
  assert.ok(hops >= 15, `só pulou ${hops} vezes em 5 minutos`);
});

test('a bolinha cai, quica e para em cima de uma janela', () => {
  const w = world([{ key: 'w', x: 300, y: 600, width: 500, height: 300 }]);
  const b = createBall({ x: 500, y: 100, scale: S });
  for (let i = 0; i < 60 * 5; i += 1) stepBall(b, 1 / 60, w);
  assert.equal(b.key, 'win:w');
  assert.equal(b.y, 600);
  assert.equal(b.vx, 0);
});

function chaseTest(ballAt, windows) {
  const w = world(windows);
  const cat = createCat({ x: 100, y: 1040, scale: S });
  run(cat, w, 1);
  const b = createBall({ ...ballAt, scale: S });
  command(cat, 'ball');
  let near = 0;
  for (let i = 0; i < 60 * 90; i += 1) {
    stepBall(b, 1 / 60, w);
    step(cat, 1 / 60, { ...w, ball: b });
    if (cat.surfKey && cat.surfKey === b.key && Math.abs(cat.x - b.x) < 20 * S) near += 1;
  }
  return near;
}

test('ele vai atrás da bolinha no chão', () => {
  assert.ok(chaseTest({ x: 1500, y: 900 }, []) > 60);
});

test('ele vai atrás da bolinha em cima de uma janela alta', () => {
  assert.ok(chaseTest({ x: 1000, y: 100 }, [{ key: 'a', x: 800, y: 300, width: 500, height: 740 }]) > 60);
});

test('jogada pelo mouse, a bolinha sai com a velocidade da mão', () => {
  const w = world();
  const b = createBall({ x: 500, y: 1040, scale: S });
  grabBall(b);
  for (let i = 0; i < 10; i += 1) {
    b.hold.x = 500 + i * 15;
    b.hold.y = 600;
    stepBall(b, 1 / 60, w);
  }
  releaseBall(b);
  assert.ok(b.vx > 300);
  for (let i = 0; i < 60 * 10; i += 1) stepBall(b, 1 / 60, w);
  assert.equal(b.y, 1040);
});

test('dormindo, ele acorda quando a bolinha é jogada', () => {
  const w = world();
  const cat = createCat({ x: 500, y: 1040, scale: S });
  run(cat, w, 1);
  command(cat, 'sleep');
  run(cat, w, 2.5);
  assert.equal(cat.st, 'sleep');
  const b = createBall({ x: 900, y: 500, scale: S });
  step(cat, 1 / 60, { ...w, ball: b });
  assert.equal(cat.st, 'wake');
});

function activity(energy) {
  const w = world([
    { key: 'a', x: 200, y: 700, width: 400, height: 340 },
    { key: 'b', x: 700, y: 400, width: 400, height: 640 },
    { key: 'c', x: 1200, y: 750, width: 400, height: 290 },
  ]);
  let jumps = 0;
  let sleep = 0;
  for (let k = 0; k < 3; k += 1) {
    const cat = createCat({ x: 100, y: 1040, scale: S });
    cat.energy = energy;
    let last = null;
    for (let i = 0; i < 60 * 300; i += 1) {
      step(cat, 1 / 60, w);
      if (cat.st === 'sleep' || cat.st === 'loaf') sleep += 1;
      if (cat.surfKey && cat.surfKey !== last) {
        jumps += 1;
        last = cat.surfKey;
      }
    }
  }
  return { jumps, sleep };
}

test('nível 1 dorme mais e pula menos que o nível 5', () => {
  const a = activity(1);
  const z = activity(5);
  assert.ok(a.jumps * 4 < z.jumps, `pulos ${a.jumps} x ${z.jumps}`);
  assert.ok(a.sleep > z.sleep * 3, `sono ${a.sleep} x ${z.sleep}`);
});

test('no nível 1 ele chega na bolinha e se deita junto dela', () => {
  const w = world();
  let napped = false;
  for (let k = 0; k < 5 && !napped; k += 1) {
    const cat = createCat({ x: 300, y: 1040, scale: S });
    cat.energy = 1;
    run(cat, w, 1);
    const b = createBall({ x: 900, y: 1040, scale: S });
    b.st = 'roll';
    b.key = 'ground:1';
    command(cat, 'ball');
    for (let i = 0; i < 60 * 60 && !napped; i += 1) {
      stepBall(b, 1 / 60, w);
      step(cat, 1 / 60, { ...w, ball: b });
      napped = (cat.st === 'loaf' || cat.st === 'sleep') && Math.abs(cat.x - b.x) < 12 * S;
    }
  }
  assert.ok(napped);
});

const left = { id: 1, bounds: { x: 0, y: 0, width: 1920, height: 1080 }, workArea: { x: 0, y: 0, width: 1920, height: 1040 } };
const right = { id: 2, bounds: { x: 1920, y: 0, width: 1920, height: 1080 }, workArea: { x: 1920, y: 0, width: 1920, height: 1040 } };

test('as laterais livres dos monitores viram parede; a do meio não', () => {
  const w = buildWorld([left, right], []);
  const [a, b] = w.screens;
  assert.deepEqual([a.edgeL, a.edgeR, b.edgeL, b.edgeR], [true, false, false, true]);
  const lk = buildWorld([left, right], [], { lockId: 2 });
  assert.deepEqual([lk.screens.length, lk.screens[0].edgeL, lk.bounds.x1], [1, true, 1920]);
});

test('no nível 5 ele escala a lateral do monitor e anda de ponta-cabeça no teto', () => {
  const w = buildWorld([display], []);
  const seen = new Set();
  for (let k = 0; k < 3 && !seen.has('ceiling'); k += 1) {
    const cat = createCat({ x: 960, y: 1040, scale: S });
    cat.energy = 5;
    for (let i = 0; i < 60 * 300; i += 1) {
      step(cat, 1 / 60, w);
      seen.add(cat.st);
      if (cat.st === 'ceiling') assert.equal(cat.y, 0);
    }
  }
  assert.ok(seen.has('ceiling'));
});

test('nos níveis 1 a 3 ele não sobe pela lateral do monitor', () => {
  const w = buildWorld([display], []);
  for (const energy of [1, 2, 3]) {
    const cat = createCat({ x: 960, y: 1040, scale: S });
    cat.energy = energy;
    for (let i = 0; i < 60 * 200; i += 1) {
      step(cat, 1 / 60, w);
      assert.notEqual(cat.st, 'ceiling');
    }
  }
});

test('travado num monitor, ele nunca sai dele', () => {
  const w = buildWorld([left, right], [], { lockId: 1 });
  const cat = createCat({ x: 1800, y: 1040, scale: S });
  cat.energy = 5;
  for (let i = 0; i < 60 * 300; i += 1) {
    step(cat, 1 / 60, w);
    assert.ok(cat.x <= 1920, `saiu para ${cat.x}`);
  }
});

test('solto, ele vai para o monitor onde está o mouse', () => {
  const w = buildWorld([left, right], [], { cursor: { x: 2800, y: 500 } });
  const cat = createCat({ x: 300, y: 1040, scale: S });
  cat.tired = 0;
  let onRight = 0;
  for (let i = 0; i < 60 * 300; i += 1) {
    step(cat, 1 / 60, w);
    if (i > 60 * 60 && cat.x > 1920) onRight += 1;
  }
  assert.ok(onRight > 60 * 200, `ficou ${onRight / 60}s no monitor do mouse`);
});

test('a partir do nível 3 ele caça a bolinha pulando dos dois lados dela', () => {
  const w = buildWorld([display], []);
  const cat = createCat({ x: 600, y: 1040, scale: S });
  cat.energy = 3;
  run(cat, w, 1);
  const b = createBall({ x: 800, y: 1040, scale: S });
  b.st = 'roll';
  b.key = 'ground:1';
  command(cat, 'ball');
  const sides = new Set();
  let hops = 0;
  let prev = cat.st;
  for (let i = 0; i < 60 * 60; i += 1) {
    stepBall(b, 1 / 60, w);
    step(cat, 1 / 60, { ...w, ball: b });
    if (cat.st === 'air' && prev !== 'air') hops += 1;
    if (cat.st === 'sit' && Math.abs(cat.x - b.x) < 20 * S) sides.add(Math.sign(cat.x - b.x));
    prev = cat.st;
  }
  assert.ok(hops > 10, `só ${hops} pulos`);
  assert.ok(sides.has(1) && sides.has(-1), 'não rodeou a bolinha');
});

test('todo nível dorme: o elétrico pouco e raramente, o preguiçoso muito e mais vezes', () => {
  const w = buildWorld([display], []);
  const stats = {};
  for (const energy of [1, 5]) {
    const cat = createCat({ x: 960, y: 1040, scale: S });
    cat.energy = energy;
    cat.tired = 0;
    let naps = 0;
    let asleep = 0;
    let prev = '';
    for (let i = 0; i < 60 * 60 * 30; i += 1) {
      step(cat, 1 / 60, w);
      if (cat.st === 'sleep') asleep += 1;
      if (cat.st === 'sleep' && prev !== 'sleep') naps += 1;
      prev = cat.st;
    }
    stats[energy] = { naps, asleep };
  }
  assert.ok(stats[5].naps >= 1, 'o elétrico nunca dormiu');
  assert.ok(stats[1].naps > stats[5].naps, `sonecas ${stats[1].naps} x ${stats[5].naps}`);
  assert.ok(stats[1].asleep > stats[5].asleep * 4, `sono ${stats[1].asleep} x ${stats[5].asleep}`);
});

test('caçando, ele salta por cima da bolinha e dá tapa de volta', () => {
  const w = buildWorld([display], []);
  const cat = createCat({ x: 600, y: 1040, scale: S });
  cat.energy = 3;
  cat.tired = 0;
  run(cat, w, 1);
  const b = createBall({ x: 900, y: 1040, scale: S });
  b.st = 'roll';
  b.key = 'ground:1';
  command(cat, 'ball');
  let overs = 0;
  let swats = 0;
  let prev = '';
  let before = 0;
  for (let i = 0; i < 60 * 60; i += 1) {
    stepBall(b, 1 / 60, w);
    if (cat.st !== 'air') before = Math.sign(cat.x - b.x);
    step(cat, 1 / 60, { ...w, ball: b });
    if (prev === 'air' && cat.st !== 'air' && before && Math.sign(cat.x - b.x) === -before) overs += 1;
    if (cat.st === 'swat' && prev !== 'swat') swats += 1;
    prev = cat.st;
  }
  assert.ok(overs >= 5, `só saltou por cima ${overs}x`);
  assert.ok(swats >= 5, `só ${swats} tapas`);
});
