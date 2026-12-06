// Mede quanto o gato gasta de CPU e memória: abre o app, espera ele
// acordar, mede por um tempo com ele ativo e depois dormindo.
//
//   npm run medir                         (30 s em cada cenário, versão Electron)
//   npm run medir -- 60                   (60 s em cada cenário)
//   npm run medir -- 30 caminho\do\cat-panial.exe   (mede a versão nativa)
//
// Soma o processo principal e todos os filhos (janela, GPU, rede...).
// CPU em % de UM núcleo (100% = um núcleo inteiro ocupado). Funciona no
// Windows e no Linux.

import { spawn, execFile } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const secs = Number(process.argv[2]) || 30;
const exe = process.argv[3] ? path.resolve(process.argv[3]) : null;
const WARMUP = 8;
const win = process.platform === 'win32';
const electron = path.join(root, 'node_modules', 'electron', 'dist', win ? 'electron.exe' : 'electron');

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const MB = (b) => Math.round(b / 1024 / 1024);

// Lista os processos: { pid, ppid, type, cpu (s), priv (bytes), ws (bytes) }.
function listWindows() {
  const ps =
    'Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,CommandLine,KernelModeTime,UserModeTime,PrivatePageCount,WorkingSetSize | ConvertTo-Json -Compress';
  return new Promise((resolve, reject) => {
    execFile('powershell', ['-NoProfile', '-Command', ps], { maxBuffer: 64 * 1024 * 1024 }, (err, out) => {
      if (err) return reject(err);
      resolve(
        JSON.parse(out).map((p) => ({
          pid: p.ProcessId,
          ppid: p.ParentProcessId,
          type: ((p.CommandLine || '').match(/--type=([\w-]+)/) || [0, 'main'])[1],
          cpu: (Number(p.KernelModeTime) + Number(p.UserModeTime)) / 1e7,
          priv: Number(p.PrivatePageCount),
          ws: Number(p.WorkingSetSize),
        })),
      );
    });
  });
}

function listLinux() {
  const out = [];
  for (const d of fs.readdirSync('/proc')) {
    if (!/^\d+$/.test(d)) continue;
    try {
      const st = fs.readFileSync(`/proc/${d}/stat`, 'utf8');
      const f = st.slice(st.lastIndexOf(')') + 2).split(' ');
      const cmd = fs.readFileSync(`/proc/${d}/cmdline`, 'utf8');
      const sm = fs.readFileSync(`/proc/${d}/smaps_rollup`, 'utf8');
      const kb = (k) => Number((sm.match(new RegExp(`^${k}:\\s+(\\d+)`, 'm')) || [0, 0])[1]) * 1024;
      out.push({
        pid: Number(d),
        ppid: Number(f[1]),
        type: (cmd.match(/--type=([\w-]+)/) || [0, 'main'])[1],
        cpu: (Number(f[11]) + Number(f[12])) / 100,
        priv: kb('Private_Clean') + kb('Private_Dirty'),
        ws: kb('Rss'),
      });
    } catch {
      // processo terminou no meio da leitura
    }
  }
  return out;
}

async function sample(rootPid) {
  const all = win ? await listWindows() : listLinux();
  const inTree = new Set([rootPid]);
  for (let grew = true; grew; ) {
    grew = false;
    for (const p of all) {
      if (inTree.has(p.ppid) && !inTree.has(p.pid)) {
        inTree.add(p.pid);
        grew = true;
      }
    }
  }
  return all.filter((p) => inTree.has(p.pid));
}

async function scenario(label, env) {
  const [cmd, args] = exe ? [exe, []] : [electron, [...(win ? [] : ['--no-sandbox']), root]];
  const child = spawn(cmd, args, {
    env: { ...process.env, ...env },
    stdio: 'ignore',
  });
  await sleep(WARMUP * 1000);
  const a = await sample(child.pid);
  const t0 = Date.now();
  await sleep(secs * 1000);
  const b = await sample(child.pid);
  const el = (Date.now() - t0) / 1000;
  child.kill();

  const rows = b.map((p) => {
    const before = a.find((q) => q.pid === p.pid);
    return { ...p, pct: ((p.cpu - (before ? before.cpu : 0)) / el) * 100 };
  });
  const sum = (k) => rows.reduce((s, r) => s + r[k], 0);
  console.log(`\n${label}`);
  console.log(`  CPU: ${sum('pct').toFixed(1)}% de um núcleo`);
  console.log(`  Memória: ${MB(sum('priv'))} MB privada, ${MB(sum('ws'))} MB em uso (working set)`);
  for (const r of rows) console.log(`    ${r.type.padEnd(14)} ${r.pct.toFixed(1).padStart(5)}%  ${String(MB(r.priv)).padStart(4)} MB`);
  await sleep(1500);
}

console.log(`Medindo ${exe ? path.basename(exe) : 'a versão Electron'}: ${secs} s em cada cenário (mais ${WARMUP} s para abrir)...`);
await scenario('Gato ativo (energia do seu config)', {});
await scenario('Gato dormindo', { CAT_PANIAL_SLEEP: '1' });
