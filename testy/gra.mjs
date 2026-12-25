// Cała gra w Chromium bez okna: z serwerem i bez, także w podkatalogu.
// Uruchomienie: `./build-gry.sh` niepotrzebne, test sam buduje grę z misją z `testy/misja.json`.
//   node testy/gra.mjs [--gotowe KATALOG] [--zrzuty KATALOG]
// Potrzebne: Node 22+, Blood, wasm-opt i Chromium albo Chrome. Błąd to kod 1.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { cpSync, createReadStream, existsSync, mkdirSync, mkdtempSync, rmSync, statSync } from 'node:fs';
import http from 'node:http';
import net from 'node:net';
import { tmpdir } from 'node:os';
import { join, normalize } from 'node:path';
import { launch, until } from './przegladarka.mjs';

const repo = new URL('..', import.meta.url).pathname;
const flag = name => { const i = process.argv.indexOf(name); return i > 0 ? process.argv[i + 1] : null; };
const work = mkdtempSync(join(tmpdir(), 'krypta-gra-'));
const root = join(work, 'gra');
const binary = join(work, 'serwer');
const MISSION = 'misja-probna';

// --- Serwery ------------------------------------------------------------------------

async function freePort() {
  const probe = net.createServer();
  await new Promise(done => probe.listen(0, '127.0.0.1', done));
  const { port } = probe.address();
  await new Promise(done => probe.close(done));
  return port;
}

let server = null, port = 0;
async function startServer() {
  let log = '';
  server = spawn(binary, [], { env: { ...process.env, KRYPTA_PORT: String(port), KRYPTA_ROOT: root }, stdio: ['ignore', 'ignore', 'pipe'] });
  server.stderr.on('data', chunk => { log += chunk; });
  await until('start serwera', () => log.includes('Gra: http://'));
}
async function stopServer() {
  if (!server) return;
  const gone = new Promise(done => server.once('exit', done));
  server.kill('SIGKILL');
  await gone;
  server = null;
}

/// Zwykły serwer plików w podkatalogu, jak GitHub Pages.
const BASE = '/ktos/krypta/';
async function pages() {
  const types = { html: 'text/html; charset=utf-8', js: 'text/javascript', css: 'text/css', wasm: 'application/wasm', json: 'application/json', png: 'image/png' };
  const site = http.createServer((req, res) => {
    const path = new URL(req.url, 'http://x').pathname;
    const file = join(root, 'dist', normalize(path.slice(BASE.length) || 'index.html'));
    if (!path.startsWith(BASE) || !existsSync(file) || !statSync(file).isFile()) { res.writeHead(404); return res.end(); }
    res.writeHead(200, { 'content-type': types[file.split('.').at(-1)] ?? 'application/octet-stream' });
    createReadStream(file).pipe(res);
  });
  await new Promise(done => site.listen(0, '127.0.0.1', done));
  return site;
}

let calls = 0;
async function tool(name, args = {}) {
  const answer = await fetch(`http://127.0.0.1:${port}/mcp`, {
    method: 'POST', headers: { 'content-type': 'application/json', accept: 'application/json, text/event-stream', 'mcp-protocol-version': '2025-06-18' },
    body: JSON.stringify({ jsonrpc: '2.0', id: ++calls, method: 'tools/call', params: { name, arguments: args } }),
  });
  return (await answer.json()).result.content[0].text;
}

// --- Gracz ---------------------------------------------------------------------------

/// Gra stoi: nic nie jest w drodze, nic się nie odtwarza, a kamera dojechała.
const IDLE = "'ready' in document.body.dataset && !['data-busy', 'data-moving'].some(mark => document.documentElement.hasAttribute(mark))";
const mode = p => p.run('document.documentElement.dataset.mode ?? null');
const has = (p, id) => p.run(`!!document.getElementById(${JSON.stringify(id)})`);
const frames = p => p.run('new Promise(done => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(done))))');
/// Strona zmienia się raz na klatkę, więc zanim spyta się o spokój, muszą minąć dwie.
async function idle(p) {
  await frames(p);
  await p.wait('spokój', IDLE, 60000);
}
/// Prostokąty widocznych napisów nad figurkami.
const labels = p => p.run(`[...document.querySelectorAll('#labels > *')].filter(e => e.style.visibility === 'visible').map(e => { const b = e.getBoundingClientRect(); return { id: e.id, foe: e.classList.contains('foe'), x: b.left + b.width / 2, y: b.bottom, left: b.left, top: b.top, right: b.right, bottom: b.bottom }; })`);

async function open(p, url) {
  await p.open(url);
  await p.wait('ekran początkowy', "'ready' in document.body.dataset && !!document.getElementById('start-new')", 90000);
}

/// Wskazuje punkty, aż na karcie pojawi się `name`. Punkty idą spiralą od miejsca, w którym rzecz powinna być.
async function find(p, name, from, reach = 900) {
  const seen = () => p.run(`document.getElementById('card')?.textContent ?? ''`);
  for (let r = 0; r <= reach; r += 34) {
    const around = r ? Math.max(6, Math.round(2 * Math.PI * r / 40)) : 1;
    for (let k = 0; k < around; k++) {
      const x = from.x + r * Math.cos(2 * Math.PI * k / around), y = from.y + r * Math.sin(2 * Math.PI * k / around);
      if (x < 4 || y < 4 || x > p.width - 4 || y > p.height - 4) continue;
      if (!await p.run(`document.elementFromPoint(${x}, ${y})?.id === 'stage'`)) continue;
      await p.move(x, y);
      await frames(p);
      if ((await seen()).includes(name)) return { x, y };
    }
  }
  throw new Error(`nie znalazłem na planszy: ${name}`);
}

const middle = p => ({ x: p.width / 2, y: p.height * 0.42 });

/// Od napisu do środka figurki jest zawsze ta sama część wysokości ekranu, bo kamera się nie przybliża.
const body = p => p.height * 0.055;

/// Figurka stoi pod swoim napisem.
async function figure(p, id) {
  const label = (await labels(p)).find(l => l.id === `label-${id}`);
  assert.ok(label, `nie widać napisu ${id}`);
  return { x: label.x, y: label.y + body(p) };
}

/// Wynik próby stoi na karcie: słowo wyniku.
const outcome = p => p.run("document.querySelector('#card-result .word')?.textContent ?? ''");

// --- Przejście misji --------------------------------------------------------------------

/// Misja z listy na ekranie początkowym.
async function begin(p) {
  await p.press('start-missions');
  await p.press(`mission-${MISSION}`);
  await p.wait('stół', "document.documentElement.dataset.screen === 'table' && !!document.getElementById('act-torch')", 60000);
  await idle(p);
}

/// Cała misja myszą: rozmowa, zamek, walka, schody i ołtarz.
async function clickThrough(p) {
  await p.press('act-torch');
  await idle(p);
  const wit = await figure(p, 'wit');
  await p.tap(wit.x, wit.y);
  await p.wait('rozmowa', "!!document.getElementById('choice-0')", 60000);
  await p.press('choice-0');
  await p.press('card-roll');
  await p.wait('koniec rozmowy', "document.documentElement.dataset.mode === 'explore'", 60000);
  await idle(p);

  await until('otwarta krata', async () => {
    const gate = await find(p, 'Krata', middle(p));
    await p.tap(gate.x, gate.y);
    await p.wait('wynik przy kracie', "!!document.getElementById('card-result')", 60000);
    await idle(p);
    return (await outcome(p)).startsWith('udało się');
  }, 240000);

  // Przez otwartą kratę po prostu się idzie. Bran niesie pochodnię, więc z progu widać stróża.
  const gate = (await labels(p)).find(l => l.id === 'label-thing-krata');
  await p.tap(gate.x, gate.y + body(p) * 0.8);
  await idle(p);
  assert.ok((await labels(p)).some(l => l.foe), 'z progu widać stróża');
  await fight(p, async () => {
    const foe = (await labels(p)).find(l => l.foe);
    if (!foe) return;
    const at = await find(p, 'atakuje', { x: foe.x, y: foe.y + body(p) }, 140).catch(() => null);
    if (at) await p.tap(at.x, at.y);
  });

  const stairs = await find(p, 'Schody', middle(p));
  await p.tap(stairs.x, stairs.y);
  await p.wait('kaplica', "document.documentElement.dataset.mode === 'camp'", 60000);
  await idle(p);
  // Ołtarz stoi za wnęką, więc gracz odsuwa kamerę na bok.
  await p.pan(p.width / 2, 100, 400, 0);
  await idle(p);
  const altar = await find(p, 'Ołtarz', { x: p.width * 0.9, y: p.height * 0.3 });
  await p.tap(altar.x, altar.y);
  await p.wait('zakończenie', "document.documentElement.dataset.mode === 'over'", 60000);
}

/// Walka do końca: `strike` to jedna próba ciosu w turze bohatera.
async function fight(p, strike) {
  await until('wygrana walka', async () => {
    if (await mode(p) === 'explore' && !(await labels(p)).some(l => l.foe)) return true;
    await idle(p);
    await strike();
    await idle(p);
    if (await has(p, 'act-end')) await p.press('act-end', 5000).catch(() => {});
    await idle(p);
    return false;
  }, 240000);
}

/// Fokus na przycisku, do którego doszło się samym Tabem.
async function tabTo(p, id) {
  for (let i = 0; i < 60; i++) {
    if (await p.run(`document.activeElement?.id === ${JSON.stringify(id)}`)) return;
    await p.key('Tab');
  }
  throw new Error(`Tab nie dochodzi do ${id}`);
}

/// Przycisk z listy celów o początku `prefix`, do którego da się dojść Tabem.
const target = (p, prefix) => p.run(`[...document.querySelectorAll('#targets button')].find(b => b.id.startsWith(${JSON.stringify(prefix)}) && b.dataset.do)?.id ?? null`);

async function pressTarget(p, prefix) {
  const id = await until(`cel ${prefix}`, () => target(p, prefix), 30000);
  await tabTo(p, id);
  await p.key('Enter');
}

/// Druga połowa misji samą klawiaturą: od kraty do zakończenia.
async function typeThrough(p) {
  await until('otwarta krata', async () => {
    await pressTarget(p, 'aim-use-unlock-krata');
    await p.wait('karta', "document.activeElement?.id === 'card-roll'");
    await p.key('Enter');
    await p.wait('wynik', "!!document.getElementById('card-result')", 60000);
    await idle(p);
    return (await outcome(p)).startsWith('udało się');
  }, 240000);
  await until('stróż na widoku', async () => {
    if ((await labels(p)).some(l => l.foe)) return true;
    // Kursor idzie strzałkami od prowadzącego, a Enter prowadzi drużynę.
    for (let i = 0; i < 3; i++) await p.key('ArrowRight');
    await p.key('Enter');
    await idle(p);
    return false;
  }, 120000);
  await fight(p, async () => {
    const id = await target(p, 'aim-attack');
    if (!id) return;
    await tabTo(p, id);
    await p.key('Enter');
    await p.wait('karta ciosu', "document.activeElement?.id === 'card-roll'", 10000);
    await p.key('Enter');
  });
  await pressTarget(p, 'aim-use-go-schody');
  await p.wait('karta schodów', "document.activeElement?.id === 'card-roll'");
  await p.key('Enter');
  await p.wait('kaplica', "document.documentElement.dataset.mode === 'camp'", 60000);
  await idle(p);
  await pressTarget(p, 'aim-use-search-oltarz');
  await p.wait('karta ołtarza', "document.activeElement?.id === 'card-roll'");
  await p.key('Enter');
  await p.wait('zakończenie', "document.documentElement.dataset.mode === 'over'", 60000);
}

// --- Kroki ------------------------------------------------------------------------------

const steps = [];
const step = (name, run) => steps.push({ name, run });
const clean = p => assert.deepEqual(p.errors, []);
// Mniej punktów do narysowania: karta programowa jest wolna, a tu liczy się zachowanie.
const SMALL = { width: 1280, height: 960, scale: 0.3 };

step('z serwerem: cała misja klikaniem w planszę i pasek', async browser => {
  const p = await browser.page(SMALL);
  const began = Date.now();
  await open(p, `http://127.0.0.1:${port}/`);
  console.log(`    ekran początkowy po ${Date.now() - began} ms`);
  assert.equal(await has(p, 'start-continue'), false);
  await begin(p);
  await clickThrough(p);
  assert.match(await p.text('cover'), /Świeca na ołtarzu/);
  clean(p);
  await p.close();
});

try {
  const ready = flag('--gotowe');
  mkdirSync(join(work, 'scenariusze'), { recursive: true });
  cpSync(join(repo, 'testy/misja.json'), join(work, `scenariusze/${MISSION}.json`));
  mkdirSync(join(root, 'scenarios'), { recursive: true });
  cpSync(join(work, 'scenariusze'), join(root, 'scenarios'), { recursive: true });
  if (ready) cpSync(ready, join(root, 'dist'), { recursive: true });
  else execFileSync(join(repo, 'build-gry.sh'), [join(work, 'scenariusze'), join(root, 'dist')], { stdio: 'inherit' });
  execFileSync('blood', ['build', 'krypta.server.main', '-o', binary], { cwd: repo, stdio: ['ignore', 'ignore', 'inherit'] });
  port = await freePort();
  await startServer();
  const browser = await launch();
  try {
    for (const { name, run } of steps) {
      const began = Date.now();
      try { await run(browser); } catch (error) {
        for (const [i, p] of browser.pages.entries()) {
          console.error(`karta ${i}: ${JSON.stringify(await p.run("({ ...document.documentElement.dataset, wskazówka: document.getElementById('tip').textContent, karta: document.getElementById('card').textContent, pasek: document.getElementById('bar').textContent, fokus: document.activeElement?.id })"))}`, p.errors);
          if (flag('--zrzuty')) await p.shot(join(flag('--zrzuty'), `blad-${i}.png`));
        }
        throw new Error(`${name}: ${error.message}`, { cause: error });
      }
      console.log(`ok  ${name} (${((Date.now() - began) / 1000).toFixed(1)} s)`);
    }
  } finally { await browser.close(); }
} catch (error) {
  console.error(error);
  process.exitCode = 1;
} finally {
  await stopServer();
  rmSync(work, { recursive: true, force: true });
}
process.exit();
