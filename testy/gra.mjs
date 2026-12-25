// Cała gra w Chromium bez okna: z serwerem i bez, także w podkatalogu.
// Sam buduje grę z misją z `testy/misja.json`. Czeka na stan strony, nigdy na upływ czasu.
//   node testy/gra.mjs [--gotowe KATALOG] [--zrzuty KATALOG] [--krok TEKST]
// `--gotowe` bierze zbudowane już dist/, a do `--zrzuty` trafia obraz karty, w której coś poszło źle.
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

/// Ziarno gry losuje przeglądarka. Stałe „losowanie” daje w każdym przebiegu te same rzuty.
const fix = (p, seed) => p.send('Page.addScriptToEvaluateOnNewDocument', { source: `crypto.getRandomValues = list => list.fill(${seed});` });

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

/// Ustawienia przy stole: animacje dwa razy szybciej, jak zrobiłby niecierpliwy gracz.
async function hurry(p) {
  await p.press('tool-menu');
  await p.press('menu-settings');
  await p.press('set-pace-2');
  await p.wait('tempo 2×', "document.getElementById('set-pace-2')?.getAttribute('aria-pressed') === 'true'");
  await p.press('sheet-close');
  await p.press('sheet-close');
  await p.wait('zamknięty arkusz', "!document.documentElement.dataset.sheet");
  await idle(p);
}

/// Napis rzeczy, która zajmie się od pochodni w ręku: wskazuje, gdzie na ekranie stoi.
async function marked(p, id) {
  const label = await until(`napis ${id}`, async () => (await labels(p)).find(l => l.id === `label-thing-${id}`), 30000);
  return { x: label.x, y: label.y + body(p) * 0.8 };
}

/// Cała misja myszą: rozmowa, zamek, walka, schody i ołtarz.
async function clickThrough(p) {
  await hurry(p);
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
    const gate = await find(p, 'Krata', await marked(p, 'krata'), 100);
    await p.tap(gate.x, gate.y);
    await p.wait('wynik przy kracie', "!!document.getElementById('card-result')", 60000);
    await idle(p);
    return (await outcome(p)).startsWith('udało się');
  }, 240000);

  // Przez otwartą kratę po prostu się idzie. Bran niesie pochodnię, więc z progu widać stróża.
  if (!await threatened(p)) {
    const gate = await marked(p, 'krata');
    await p.tap(gate.x, gate.y);
    await idle(p);
    assert.ok(await threatened(p), 'z progu widać stróża');
  }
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

/// Stróż jest na widoku albo zgrzyt zamka już go obudził.
const threatened = async p => await mode(p) === 'battle' || (await labels(p)).some(l => l.foe);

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

/// Prowadzi drużynę na pole samymi strzałkami. Kursor nie wychodzi za mapę, więc droga od rogu trafia zawsze,
/// gdziekolwiek stoi prowadzący.
async function walkTo(p, x, y) {
  const press = async (code, times) => { for (let i = 0; i < times; i++) await p.key(code); };
  await press('ArrowLeft', 32);
  await press('ArrowUp', 32);
  await press('ArrowRight', x);
  await press('ArrowDown', y);
  await p.key('Enter');
  await idle(p);
}

/// Cała misja samą klawiaturą. `pause` dzieje się w połowie, przy otwartej kracie.
async function typeThrough(p, pause) {
  await tabTo(p, 'start-missions');
  await p.key('Enter');
  await p.wait('misje', `!!document.getElementById('mission-${MISSION}')`);
  await tabTo(p, `mission-${MISSION}`);
  await p.key('Enter');
  await p.wait('stół', "!!document.getElementById('act-torch')", 60000);
  await idle(p);
  // Trzecia czynność paska to pochodnia.
  await p.key('Digit3');
  await idle(p);
  await pressTarget(p, 'aim-talk-wit');
  await p.wait('rozmowa', "!!document.getElementById('choice-1')", 60000);
  await idle(p);
  await p.key('Digit2');
  await p.wait('koniec rozmowy', "document.documentElement.dataset.mode === 'explore'", 60000);
  await idle(p);
  await until('otwarta krata', async () => {
    await pressTarget(p, 'aim-use-unlock-krata');
    await p.wait('karta', "document.activeElement?.id === 'card-roll'");
    await p.key('Enter');
    await p.wait('wynik', "!!document.getElementById('card-result')", 60000);
    await idle(p);
    return (await outcome(p)).startsWith('udało się');
  }, 240000);
  await pause();
  if (!await threatened(p)) {
    await walkTo(p, 7, 4);
    assert.ok(await threatened(p), 'z progu widać stróża');
  }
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
const SMALL = { width: 1280, height: 960, scale: 0.1 };

/// Czego nie da się uniknąć, gdy serwera nie ma: przeglądarka sama zgłasza nieudane połączenia.
const offline = text => /ERR_|\/events|\/ask/.test(text);
const version = async () => Number(/Wersja (\d+)/.exec(await tool('get_state'))[1]);
const alert = p => p.text('alert');

step('z serwerem: cała misja klikaniem w planszę i pasek', async browser => {
  const p = await browser.page(SMALL);
  await fix(p, 7);
  const began = Date.now();
  await open(p, `http://127.0.0.1:${port}/`);
  console.log(`    ekran początkowy po ${Date.now() - began} ms`);
  assert.equal(await has(p, 'start-continue'), false);
  await begin(p);
  console.log(`    pierwszy ruch możliwy po ${Date.now() - began} ms`);
  await clickThrough(p);
  assert.match(await p.text('cover'), /Świeca na ołtarzu/);
  await p.press('end-home');
  await p.wait('początek bez Kontynuuj', "!!document.getElementById('start-new') && !document.getElementById('start-continue')");
  clean(p);
  await p.close();
});

step('bez serwera, w podkatalogu: cała misja klawiaturą z odświeżeniem w połowie', async browser => {
  const site = await pages();
  const url = `http://127.0.0.1:${site.address().port}${BASE}`;
  const p = await browser.page(SMALL);
  await fix(p, 11);
  await open(p, url);
  await typeThrough(p, async () => {
    const saved = () => p.run("JSON.parse(localStorage.getItem('krypta.gra')).checksum");
    const before = [await p.text('place'), await p.text('bar'), await saved()];
    await open(p, url);
    assert.ok(await has(p, 'start-continue'));
    await tabTo(p, 'start-continue');
    await p.key('Enter');
    await p.wait('stół', "!!document.getElementById('bar').textContent", 60000);
    await idle(p);
    assert.deepEqual([await p.text('place'), await p.text('bar'), await saved()], before);
  });
  assert.match(await p.text('cover'), /Świeca na ołtarzu/);
  clean(p);
  await p.close();
  await new Promise(done => { site.close(done); site.closeAllConnections(); });
});

step('agent przy stole, dwie karty, zerwanie i powrót serwera w trakcie tury', async browser => {
  await tool('start_mission', { id: MISSION, seed: 5 });
  const a = await browser.page(SMALL), b = await browser.page({ ...SMALL, context: a.context });
  for (const p of [a, b]) {
    await open(p, `http://127.0.0.1:${port}/`);
    await p.press('start-continue');
    await p.wait('stół', "!!document.getElementById('act-torch')", 60000);
    await idle(p);
  }
  // Agent zapala pochodnię, gdy gracz patrzy na kartę: karta i fokus zostają, a ruch widać w obu kartach.
  await pressTarget(a, 'aim-use-unlock-krata');
  await a.wait('fokus na karcie', "document.activeElement?.id === 'card-roll'");
  await tool('act', { action: { type: 'torch', unit: 'ilsa', lit: true } });
  for (const p of [a, b]) await p.wait('ruch agenta w karcie', "document.getElementById('labels').querySelectorAll('.thing').length > 0 || document.getElementById('label-ilsa')?.textContent.includes('w świetle')", 60000);
  await idle(a);
  assert.match(await a.text('card'), /Krata/);
  assert.equal(await a.run('document.activeElement.id'), 'card-roll');
  await a.key('Escape');

  await tool('direct', { effects: [{ type: 'rouse', unit: 'stroz' }] });
  for (const p of [a, b]) {
    await p.wait('walka', "document.documentElement.dataset.mode === 'battle' && !!document.getElementById('act-end')", 60000);
    await idle(p);
  }
  // Przytrzymany Enter kończy jedną turę, a nie wszystkie po kolei.
  const before = await version();
  await tabTo(a, 'act-end');
  await a.key('Enter', { repeat: 12 });
  await until('koniec jednej tury', async () => await version() > before);
  await idle(a);
  assert.equal(await version(), before + 1);
  await idle(b);
  assert.equal(await a.text('bar'), await b.text('bar'));
  assert.equal(await a.text('order'), await b.text('order'));
  clean(a);
  clean(b);

  // Zasłonięta karta zwalnia kanał, a po odsłonięciu dogania stół bez komunikatu.
  const c = await browser.page({ ...SMALL, context: a.context, over: true });
  const covered = await until('zasłonięta karta', async () => (await Promise.all([a, b].map(async p => await p.run('document.hidden') && p))).find(Boolean));
  const stock = await covered.text('stock-candles');
  await tool('direct', { effects: [{ type: 'supply', candles: 1 }] });
  await c.close();
  await covered.wait('odsłonięta karta', '!document.hidden');
  await covered.wait('nowe zapasy', `document.getElementById('stock-candles').textContent !== ${JSON.stringify(stock)}`);
  await idle(a);
  await idle(b);
  assert.equal(await a.text('bar'), await b.text('bar'));
  assert.equal(await alert(covered), '');

  await stopServer();
  for (const p of [a, b]) await p.wait('komunikat o zerwaniu', "document.getElementById('alert').textContent.includes('Utracono połączenie')", 60000);
  const bar = await a.text('bar');
  await startServer();
  for (const p of [a, b]) {
    await p.wait('powrót połączenia', "!document.getElementById('alert').textContent", 60000);
    await idle(p);
  }
  assert.equal(await a.text('bar'), bar);
  // Po restarcie serwer liczy wersje od nowa, z zapisu.
  const last = await version();
  await b.press('act-end');
  await until('tura po powrocie', async () => await version() > last);
  await idle(a);
  await idle(b);
  assert.equal(await a.text('bar'), await b.text('bar'));
  for (const p of [a, b]) { p.errors = p.errors.filter(text => !offline(text)); clean(p); await p.close(); }
});

step('przycisk, który wyrósł pod palcem, nie jest naciskany; dźwięk rusza po pierwszym geście', async browser => {
  await tool('start_mission', { id: MISSION, seed: 5 });
  // Na szerokim ekranie pasek kończy się przed kartą, więc pod nią jest plansza.
  const p = await browser.page({ ...SMALL, width: 1900 });
  await p.send('Page.addScriptToEvaluateOnNewDocument', { source: `window.played = 0; const start = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (...a) { window.played++; return start.apply(this, a); };` });
  await open(p, `http://127.0.0.1:${port}/`);
  assert.equal(await p.run('played'), 0);
  await p.press('start-continue');
  await p.wait('stół', "!!document.getElementById('act-torch')", 60000);
  await idle(p);
  // Wskaźnik schodzi na planszę tam, gdzie za chwilę stanie „Rzuć”, i podnosi się już nad przyciskiem.
  await pressTarget(p, 'aim-use-unlock-krata');
  const roll = await until('Rzuć', () => p.spot('card-roll'));
  await p.key('Escape');
  await p.wait('karta zamknięta', "!document.getElementById('card-roll')");
  assert.equal(await p.run(`document.elementFromPoint(${roll.x}, ${roll.y}).id`), 'stage');
  await p.move(roll.x, roll.y);
  const before = await version();
  await p.point('mousePressed', roll.x, roll.y, { button: 'left', clickCount: 1, buttons: 1 });
  await pressTarget(p, 'aim-use-unlock-krata');
  await until('Rzuć pod wskaźnikiem', () => p.spot('card-roll'));
  await p.point('mouseReleased', roll.x, roll.y, { button: 'left', clickCount: 1 });
  await idle(p);
  // Kliknięcie należy do planszy, na której się zaczęło: zamyka kartę, a nic nie idzie do serwera.
  assert.equal(await version(), before);
  assert.equal(await has(p, 'card-roll'), false);
  await p.wait('dźwięki policzone i zagrane', 'played > 0', 60000);
  clean(p);
  await p.close();
});

step('błąd startu mówi, co się stało', async browser => {
  const p = await browser.page(SMALL);
  await p.send('Page.addScriptToEvaluateOnNewDocument', { source: 'HTMLCanvasElement.prototype.getContext = () => null;' });
  await p.open(`http://127.0.0.1:${port}/`);
  await p.wait('komunikat o WebGL2', "document.getElementById('status').textContent.includes('WebGL2') && !!document.getElementById('loading').dataset.hasOwnProperty('error')");
  await p.close();
  const q = await browser.page(SMALL);
  await q.send('Network.setBlockedURLs', { urls: ['*rogue.kmod*'] });
  await q.open(`http://127.0.0.1:${port}/`);
  await q.wait('komunikat o wczytaniu', "document.getElementById('loading').dataset.error === ''", 60000);
  assert.match(await q.text('status'), /Gra się zatrzymała|Nie udało się wczytać/);
  assert.ok(await q.spot('retry'));
  await q.close();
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
    for (const { name, run } of steps.filter(s => s.name.includes(flag('--krok') ?? ''))) {
      const began = Date.now();
      try { await run(browser); } catch (error) {
        for (const [i, p] of browser.pages.entries()) {
          console.error(`karta ${i}: ${JSON.stringify(await p.run("({ ...document.documentElement.dataset, wskazówka: document.getElementById('tip')?.textContent, karta: document.getElementById('card')?.textContent, pasek: document.getElementById('bar')?.textContent, wczytywanie: document.getElementById('status')?.textContent, fokus: document.activeElement?.id })"))}`, p.errors);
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
