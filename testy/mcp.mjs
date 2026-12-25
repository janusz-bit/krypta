// Serwer na prawdziwym gnieździe: karta przez /events, agent przez /mcp, ubicie i powrót.
// Uruchomienie: `node testy/mcp.mjs` (potrzebne `blood` i Node 20+). Sprząta po sobie; błąd to kod 1.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import http from 'node:http';
import net from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';

const repo = new URL('..', import.meta.url).pathname;
const work = mkdtempSync(join(tmpdir(), 'krypta-serwer-'));
const root = join(work, 'gra');
const binary = join(work, 'serwer');
let server, port, log = '';

const sleep = ms => new Promise(done => setTimeout(done, ms));

// Progi czasu są szerokie, bo maszyna w CI bywa wolna: liczy się zachowanie, nie szybkość.
async function until(what, ready, ms = 30000) {
  const end = Date.now() + ms;
  for (;;) {
    const got = await ready();
    if (got) return got;
    if (Date.now() > end) throw new Error(`nie doczekałem się: ${what}\ndziennik serwera:\n${log}`);
    await sleep(10);
  }
}

// --- Scenariusz i pliki -----------------------------------------------------------

const scenario = (id, scenes = []) => ({
  id, title: `Próba ${id}`, intro: 'Krótka sala.',
  heroes: [{ id: 'bran', kind: 'fighter', name: 'Bran' }, { id: 'ilsa', kind: 'wizard', name: 'Ilsa' }],
  places: [{
    id: 'sala', name: 'Sala',
    map: ['########', '#......#', '#......#', '#......#', '#......#', '#......#', '#......#', '########'],
    entries: [{ id: 'a', at: [2, 2] }], zones: [{ id: 'kat', at: [5, 5], size: [2, 2] }],
  }],
  goals: [{ id: 'kat', text: 'Stańcie razem w kącie.', done: [{ type: 'party_in', zone: 'kat' }] }],
  scenes,
});

// Setki kilobajtów w granicach kontroli: sceny, które czekają na klęskę.
const say = text => ({ type: 'say', who: 'Narrator', text });
const bulk = Array.from({ length: 150 }, (_, i) => ({ id: `tlo-${i}`, on: { type: 'party_down' }, do: [1, 2, 3].map(() => say('słowo '.repeat(66))) }));

// Najcięższa kontrola z recenzji: wielka sala, czworo bohaterów, szesnastu śpiących łuczników i 48 dźwigni.
const heavy = id => {
  const hall = Array(32).fill('.'.repeat(32));
  const levers = Array.from({ length: 48 }, (_, i) => ({ id: `d${i}`, kind: 'lever', at: [2 + (i % 16) * 2 - (i % 16 === 15 ? 1 : 0), 6 + Math.floor(i / 16) * 6] }));
  return {
    ...scenario(id, levers.map((lever, i) => ({ id: `s${i}`, on: { type: 'use', prop: lever.id }, do: [{ type: 'tick', clock: `z${i % 4}` }, { type: 'set', fact: `f${i}` }] }))),
    heroes: ['fighter', 'wizard', 'rogue', 'wizard'].map((kind, i) => ({ id: `h${i}`, kind, name: `H${i}` })),
    places: [
      { id: 'oboz', name: 'Obóz', safe: true, map: Array(8).fill('........'), entries: [{ id: 'a', at: [2, 2] }], props: [{ id: 'w-dol', kind: 'stairs', at: [7, 7], to: 'sala' }] },
      {
        id: 'sala', name: 'Sala', map: hall, entries: [{ id: 'a', at: [1, 1] }], props: levers,
        units: Array.from({ length: 16 }, (_, i) => ({ id: `u${i}`, kind: 'skeleton_archer', at: [i * 2, 30], stance: 'asleep' })),
      },
    ],
    clocks: [0, 1, 2, 3].map(i => ({ id: `z${i}`, name: `Zegar ${i}`, size: 12 })),
    goals: [{ id: 'cel', text: 'Uciszcie wszystkich.', done: Array.from({ length: 16 }, (_, i) => ({ type: 'down', unit: `u${i}` })) }],
  };
};

function prepare() {
  for (const dir of ['dist', 'scenarios']) mkdirSync(join(root, dir), { recursive: true });
  writeFileSync(join(root, 'scenarios/mala.json'), JSON.stringify(scenario('mala')));
  writeFileSync(join(root, 'scenarios/duza.json'), JSON.stringify(scenario('duza', bulk)));
  writeFileSync(join(root, 'dist/index.html'), '<p>Krypta</p>');
  writeFileSync(join(root, 'dist/client.wasm'), 'moduł'.repeat(400000));
  writeFileSync(join(root, 'dist/client.wasm.gz'), gzipSync('moduł'.repeat(400000)));
  writeFileSync(join(work, 'poza.txt'), 'TAJNE');
  symlinkSync(join(work, 'poza.txt'), join(root, 'dist/ucieczka.txt'));
  symlinkSync(work, join(root, 'dist/katalog'));
  symlinkSync('index.html', join(root, 'dist/swoje.html'));
  writeFileSync(join(root, 'dist/.env'), 'TAJNE');
  writeFileSync(join(work, 'obcy.json'), JSON.stringify({ ...scenario('obcy'), intro: 'TAJNE' }));
  symlinkSync(join(work, 'obcy.json'), join(root, 'scenarios/obcy.json'));
}

// --- Serwer ------------------------------------------------------------------------

async function freePort() {
  const probe = net.createServer();
  await new Promise(done => probe.listen(0, '127.0.0.1', done));
  const { port } = probe.address();
  await new Promise(done => probe.close(done));
  return port;
}

async function start() {
  log = '';
  server = spawn(binary, [], { env: { ...process.env, KRYPTA_PORT: String(port), KRYPTA_ROOT: root }, stdio: ['ignore', 'pipe', 'pipe'] });
  server.stdout.on('data', chunk => { log += chunk; });
  server.stderr.on('data', chunk => { log += chunk; });
  await until('start serwera', () => log.includes('Gra: http://'));
}

async function stop(signal) {
  if (server.exitCode !== null || server.signalCode !== null) return server.exitCode;
  const gone = new Promise(done => server.once('exit', (code, sig) => done(code ?? sig)));
  server.kill(signal);
  return gone;
}

// --- Klienci -----------------------------------------------------------------------

function request({ method = 'GET', path = '/', headers = {}, body }) {
  return new Promise((done, fail) => {
    const req = http.request({ host: '127.0.0.1', port, method, path, headers, agent: false }, res => {
      const chunks = [];
      res.on('data', chunk => chunks.push(chunk));
      res.on('end', () => done({ status: res.statusCode, headers: res.headers, body: Buffer.concat(chunks) }));
    });
    req.on('error', fail);
    req.end(body);
  });
}

const own = () => ({ origin: `http://127.0.0.1:${port}`, 'content-type': 'application/json' });

async function ask(message) {
  const answer = await request({ method: 'POST', path: '/ask', headers: own(), body: JSON.stringify(message) });
  assert.equal(answer.status, 200, answer.body.toString());
  return JSON.parse(answer.body);
}

const torch = (unit, lit) => ({ type: 'play', command: { type: 'act', action: { type: 'torch', unit, lit } } });

// Karta: czyta zdarzenia z /events tak jak EventSource.
async function card() {
  const frames = [];
  let buffer = '';
  const req = http.get({ host: '127.0.0.1', port, path: '/events', agent: false });
  const res = await new Promise((done, fail) => { req.on('response', done); req.on('error', fail); });
  const state = { frames, status: res.statusCode, closed: false, close: () => req.destroy() };
  res.setEncoding('utf8');
  res.on('data', chunk => {
    buffer += chunk;
    let at;
    while ((at = buffer.indexOf('\n\n')) >= 0) {
      const data = buffer.slice(0, at).split('\n').filter(line => line.startsWith('data: ')).map(line => line.slice(6)).join('\n');
      buffer = buffer.slice(at + 2);
      if (data) frames.push(JSON.parse(data));
    }
  });
  res.on('close', () => { state.closed = true; });
  res.on('error', () => {});
  req.on('error', () => {});
  return state;
}

let calls = 0;
async function rpc(method, params, extra = {}) {
  const message = { jsonrpc: '2.0', method, ...(params && { params }), ...(!method.startsWith('notifications/') && { id: ++calls }) };
  const answer = await request({
    method: 'POST', path: '/mcp', body: JSON.stringify(message),
    headers: { 'content-type': 'application/json', accept: 'application/json, text/event-stream', 'mcp-protocol-version': '2025-06-18', ...extra },
  });
  return { status: answer.status, message: answer.body.length ? JSON.parse(answer.body) : null };
}

async function tool(name, args = {}) {
  const { status, message } = await rpc('tools/call', { name, arguments: args });
  assert.equal(status, 200);
  assert.ok(message.result, JSON.stringify(message));
  return { text: message.result.content[0].text, failed: message.result.isError === true };
}

const rss = () => Number(/VmRSS:\s+(\d+)/.exec(readFileSync(`/proc/${server.pid}/status`, 'utf8'))[1]);

// --- Przebieg ----------------------------------------------------------------------

const steps = [];
const step = (name, run) => steps.push({ name, run });
let watcher;

step('pliki: typy, gzip, ETag i nic spoza dist/', async () => {
  const page = await request({});
  assert.equal(page.body.toString(), '<p>Krypta</p>');
  assert.equal(page.headers['cache-control'], 'no-cache');
  const packed = await request({ path: '/client.wasm', headers: { 'accept-encoding': 'gzip' } });
  assert.equal(packed.headers['content-encoding'], 'gzip');
  assert.equal(packed.headers['content-type'], 'application/wasm');
  const plain = await request({ path: '/client.wasm' });
  assert.equal(plain.body.length, Buffer.byteLength('moduł'.repeat(400000)));
  const cached = await request({ path: '/client.wasm', headers: { 'if-none-match': plain.headers.etag } });
  assert.equal(cached.status, 304);
  assert.equal((await request({ path: '/swoje.html' })).status, 200);
  for (const path of ['/ucieczka.txt', '/katalog/poza.txt', '/../poza.txt', '/%2e%2e/%2e%2e/poza.txt', '/..%2fpoza.txt', '/scenarios/mala.json', '/.env', '/%2eenv']) {
    const got = await request({ path });
    assert.ok(got.status >= 400 && !got.body.includes('TAJNE'), `${path} → ${got.status}`);
  }
});

step('obcy Host, obcy Origin i za duże żądanie', async () => {
  for (const headers of [{ host: 'evil.test' }, { host: `evil.test:${port}` }, { origin: 'http://localhost:1' }, { origin: 'http://evil.test' }]) {
    assert.equal((await request({ path: '/', headers })).status, 403, JSON.stringify(headers));
  }
  assert.equal((await request({ method: 'POST', path: '/ask', headers: { 'content-type': 'application/json' }, body: '{}' })).status, 403);
  const big = await request({ method: 'POST', path: '/mcp', headers: { 'content-type': 'application/json' }, body: ' '.repeat(262145) })
    .catch(error => ({ status: error.code }));
  assert.equal(big.status, 413);
});

// Wysyła dokładnie te bajty i oddaje status; `http.request` nie pozwoliłby na takie nagłówki.
function raw(bytes) {
  return new Promise((done, fail) => {
    const socket = net.connect(port, '127.0.0.1', () => socket.write(bytes));
    let got = '';
    socket.on('data', chunk => {
      got += chunk;
      if (got.includes('\r\n')) { done(Number(got.split(' ')[1])); socket.destroy(); }
    });
    socket.on('error', fail);
  });
}

step('nagłówek podwojony albo nieczytelny to odmowa', async () => {
  const request = headers => Buffer.from(`POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:${port}\r\n${headers}Content-Type: application/json\r\nContent-Length: 2\r\n\r\n{}`, 'latin1');
  assert.equal(await raw(request(`Origin: http://127.0.0.1:${port}\r\n`)), 200);
  assert.equal(await raw(request(`Origin: http://127.0.0.1:${port}\r\nOrigin: http://evil.test\r\n`)), 403);
  assert.equal(await raw(request('Origin: http://evil\xff\r\n')), 403);
});

step('niedokończone nagłówki dostają 408', async () => {
  const socket = net.connect(port, '127.0.0.1');
  let got = '';
  socket.on('data', chunk => { got += chunk; });
  socket.on('error', () => {});
  socket.write('GET / HTTP/1.1\r\nHost: 127.0.0');
  assert.equal((await request({})).status, 200);
  await until('408', () => got.startsWith('HTTP/1.1 408'), 40000);
  socket.destroy();
});

step('agent: initialize i tools/list', async () => {
  const hello = await rpc('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'test', version: '1' } });
  assert.equal(hello.message.result.serverInfo.name, 'krypta');
  assert.equal((await rpc('notifications/initialized')).status, 202);
  const list = await rpc('tools/list');
  assert.deepEqual(list.message.result.tools.map(t => t.name).sort(), ['act', 'check_mission', 'control', 'direct', 'get_state', 'list_missions', 'mission_guide', 'save_mission', 'start_mission', 'wait_for_change']);
});

step('karta widzi grę rozpoczętą przez agenta i jego komendę', async () => {
  watcher = await card();
  await until('menu', () => watcher.frames.length === 1);
  assert.equal(watcher.frames[0].type, 'library');
  const started = await tool('start_mission', { id: 'mala', seed: 1 });
  assert.ok(!started.failed, started.text);
  const act = await tool('act', { action: { type: 'torch', unit: 'bran', lit: true } });
  assert.match(act.text, /Bran zapala pochodnię/);
  await until('komenda agenta w karcie', () => watcher.frames.length === 3);
  assert.equal(watcher.frames[1].type, 'table');
  assert.deepEqual(watcher.frames[2].command, { type: 'act', action: { type: 'torch', unit: 'bran', lit: true, } });
  assert.equal(watcher.frames[2].version, 3);
});

step('dwie czynności naraz: każda odpowiedź opisuje swoją', async () => {
  const [a, b] = await Promise.all([
    tool('act', { action: { type: 'torch', unit: 'bran', lit: false } }),
    tool('act', { action: { type: 'torch', unit: 'ilsa', lit: true } }),
  ]);
  assert.match(a.text, /Bran gasi/);
  assert.doesNotMatch(a.text, /Ilsa zapala/);
  assert.match(b.text, /Ilsa zapala/);
  assert.doesNotMatch(b.text, /Bran gasi/);
});

step('czynność z opisu stołu da się wkleić do act', async () => {
  const rows = (await tool('get_state')).text.split('\n').filter(row => row.startsWith('- '));
  assert.ok(rows.length > 2, rows.join('\n'));
  const action = JSON.parse(rows[0].slice(rows[0].indexOf('{"type"')));
  assert.equal(action.type, 'march');
  const moved = await tool('act', { action });
  assert.ok(!moved.failed, moved.text);
  assert.match(moved.text, new RegExp(`Bran idzie na \\[${action.to[0]}, ${action.to[1]}\\]`));
});

step('wait_for_change nie blokuje i puszcza po cudzym ruchu', async () => {
  let news;
  const waiting = tool('wait_for_change').then(got => { news = got; });
  await sleep(200);
  const before = Date.now();
  assert.match((await tool('get_state')).text, /Próba mala: Sala/);
  assert.ok(Date.now() - before < 5000);
  assert.equal(news, undefined);
  assert.equal((await ask(torch('bran', true))).type, 'done');
  await waiting;
  assert.match(news.text, /Bran zapala/);
});

step('wait_for_change trzyma dłużej niż limit na nagłówki i kończy się sam', async () => {
  const before = Date.now();
  const quiet = await tool('wait_for_change', { timeout_seconds: 17 });
  assert.match(quiet.text, /^Bez zmian/);
  const seconds = (Date.now() - before) / 1000;
  assert.ok(seconds > 16.5 && seconds < 30, `${seconds} s`);
});

step('rozłączony agent zwalnia miejsce', async () => {
  for (let i = 0; i < 40; i++) {
    const req = http.request({ host: '127.0.0.1', port, method: 'POST', path: '/mcp', headers: { 'content-type': 'application/json' }, agent: false });
    req.on('error', () => {});
    req.end(JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'tools/call', params: { name: 'wait_for_change', arguments: {} } }));
    await sleep(15);
    req.destroy();
  }
  await sleep(200);
  assert.match((await tool('wait_for_change', { timeout_seconds: 1 })).text, /^Bez zmian/);
});

step('scenariusz spoza granic i dowiązanie na zewnątrz nie szkodzą serwerowi', async () => {
  const idle = rss();
  const huge = scenario('wielka');
  huge.places[0].map = Array.from({ length: 400 }, () => '.'.repeat(400));
  const before = Date.now();
  assert.match((await tool('check_mission', { mission: huge })).text, /mapa ma 400 na 400 pól/);
  assert.ok(Date.now() - before < 5000 && rss() - idle < 100000, `${Date.now() - before} ms, ${idle} → ${rss()} KiB`);
  const rich = { ...scenario('iskry'), sparks: 2147483647 };
  assert.match((await tool('check_mission', { mission: rich })).text, /`sparks`/);
  assert.doesNotMatch((await tool('list_missions')).text, /TAJNE/);
  const outside = await tool('start_mission', { id: 'obcy', challenge: 'story' });
  assert.ok(outside.failed && !outside.text.includes('TAJNE'), outside.text);
  assert.match((await tool('get_state')).text, /Próba mala/);
});

step('check_mission nie zatrzymuje stołu, a save_mission odświeża menu', async () => {
  let report;
  const began = Date.now();
  const checking = tool('save_mission', { mission: scenario('nowa') }).then(got => { report = got; });
  let between = 0, slowest = 0;
  while (!report) {
    const before = Date.now();
    await tool('get_state');
    slowest = Math.max(slowest, Date.now() - before);
    between++;
  }
  await checking;
  assert.ok(!report.failed, report.text);
  assert.match(report.text, /rozegrane: 200/);
  assert.ok(between > 0 && slowest < 5000, `${between} odpowiedzi w trakcie, najwolniejsza ${slowest} ms`);
  assert.ok(existsSync(join(root, 'scenarios/nowa.json')));
  await until('library', () => watcher.frames.at(-1).type === 'library');
  assert.ok(watcher.frames.at(-1).scenarios.some(s => s.id === 'nowa'));
  console.log(`    200 gier w ${Date.now() - began} ms, w tym ${between} innych odpowiedzi (najwolniejsza ${slowest} ms)`);
});

/**
 * Strona odpowiadała, gdy serwer liczył. Próg rośnie z czasem pracy, bo na wolnej albo zajętej maszynie oba
 * wydłużają się razem, a kontrola w jednym kawałku zatrzymałaby stronę na co najmniej trzecią część tego czasu.
 * Budżet na zwykłym komputerze to 300 ms; wypisany pomiar mówi, ile wyszło.
 */
function assertServed(slowest, working) {
  assert.ok(slowest < Math.max(1500, working / 10), `przerwa ${slowest} ms przy pracy ${working} ms`);
}

step('duże kontrole naraz stoją w kolejce i nie zatrzymują strony', async () => {
  const row = '.'.repeat(32);
  const huge = scenario('ogrom');
  huge.places = Array.from({ length: 12 }, (_, n) => ({ id: `p${n}`, name: 'P', map: Array(32).fill(row), entries: [{ id: 'a', at: [1, 1] }], zones: [{ id: n ? `z${n}` : 'kat', at: [8, 8], size: [8, 8] }] }));
  let left = 3, slowest = 0;
  const began = Date.now();
  const checks = Array.from({ length: left }, () => tool('check_mission', { mission: huge }).finally(() => left--));
  let last = began;
  while (left) {
    await request({});
    slowest = Math.max(slowest, Date.now() - last);
    last = Date.now();
    await sleep(2);
  }
  // Ile z 200 gier zmieści się w terminie, zależy od maszyny, a ostatnia w kolejce może nie doczekać się żadnej.
  // Nie zależy to, że odpowie każda, a pierwsza coś rozegra.
  const answers = (await Promise.all(checks)).map(answer => answer.text);
  for (const text of answers) assert.match(text, /rozegrane: \d+|Nie starczyło czasu na żadną próbną grę/);
  assert.ok(answers.some(text => /rozegrane: [1-9]/.test(text)), answers[0]);
  assertServed(slowest, Date.now() - began);
  console.log(`    trzy kontrole 12 map 32×32: ${((Date.now() - began) / 1000).toFixed(0)} s, najdłuższa przerwa strony ${slowest} ms`);
});

step('najcięższa kontrola nie zatrzymuje strony i kończy się w terminie', async () => {
  let done = false, slowest = 0;
  const began = Date.now();
  const checking = tool('check_mission', { mission: heavy('ciezka') }).finally(() => { done = true; });
  while (!done) {
    const before = Date.now();
    await request({});
    slowest = Math.max(slowest, Date.now() - before);
    await sleep(5);
  }
  const report = await checking;
  const seconds = (Date.now() - began) / 1000;
  assert.match(report.text, /rozegrane: \d+/);
  assert.ok(seconds < 55, `${seconds} s`);
  assertServed(slowest, Date.now() - began);
  console.log(`    ${report.text.split('\n')[1]} Czas ${seconds.toFixed(0)} s, najdłuższa przerwa strony ${slowest} ms`);
});

step('10 kart: czas POST /ask i pamięć', async () => {
  const idle = rss();
  const cards = [];
  for (let i = 0; i < 10; i++) cards.push(await card());
  const times = [];
  let version = 0;
  for (let i = 0; i < 200; i++) {
    const before = process.hrtime.bigint();
    version = (await ask(torch('bran', i % 2 === 1))).version;
    times.push(Number(process.hrtime.bigint() - before) / 1e6);
  }
  await until('wszystkie karty na bieżąco', () => cards.every(c => c.frames.at(-1)?.version === version));
  times.sort((a, b) => a - b);
  console.log(`    POST /ask przy 10 kartach: mediana ${times[100].toFixed(1)} ms, p95 ${times[190].toFixed(1)} ms; pamięć ${idle} → ${rss()} KiB`);
  cards.forEach(c => c.close());
});

step('32 karty, 33. dostaje 429, a zamknięte zwalniają miejsca', async () => {
  const cards = [];
  for (let i = 0; i < 31; i++) cards.push(await card());
  assert.ok(cards.every(c => c.status === 200));
  const extra = await card();
  assert.equal(extra.status, 429);
  cards.forEach(c => c.close());
  await until('wolne miejsca', async () => {
    const again = await card();
    again.close();
    return again.status === 200;
  });
});

step('karta, która nie czyta, jest odcinana, a gra idzie dalej', async () => {
  const slow = net.connect(port, '127.0.0.1');
  let closed = false;
  slow.on('error', () => {});
  slow.on('end', () => { closed = true; });
  slow.on('close', () => { closed = true; });
  await new Promise(done => slow.once('connect', done));
  slow.pause();
  slow.write(`GET /events HTTP/1.1\r\nHost: 127.0.0.1:${port}\r\n\r\n`);
  await sleep(200);
  let version = 0;
  // Około 18 MB: więcej, niż zmieści się w buforach gniazda po obu stronach.
  for (let i = 0; i < 100; i++) version = (await ask({ type: 'start', scenario: 'duza', setup: { seed: i } })).version;
  await until('zdrowa karta na bieżąco', () => watcher.frames.some(f => f.version === version));
  assert.ok(!watcher.closed);
  // Odcięcie widać po tym, że zaległy odbiorca czyta to, co utknęło w gnieździe, i dostaje koniec.
  slow.on('data', () => {});
  slow.resume();
  await until('odcięcie wolnej karty', () => closed, 60000);
  assert.ok((await ask({ type: 'start', scenario: 'mala', setup: { seed: 3 } })).type === 'done');
  assert.equal((await ask(torch('ilsa', true))).type, 'done');
});

step('start w środku opowieści: druga karta i pozostałe czynności widzą tę samą grę', async () => {
  const start = [{ type: 'set', fact: 'wiedza', value: 2 }, { type: 'hurt', unit: 'ilsa', amount: 1 }];
  const refused = await tool('start_mission', { id: 'mala', start: [...start, { type: 'join', hero: 'nikt' }] });
  assert.ok(refused.failed);
  assert.match(refused.text, /^`start`, skutek 3: nieznany bohater `nikt`/);
  const began = await tool('start_mission', { id: 'mala', seed: 1, start });
  assert.match(began.text, /Ilsa: 1 obr\./);
  await until('gra ze start w karcie', () => watcher.frames.at(-1).session?.setup.start);
  assert.deepEqual(watcher.frames.at(-1).session.setup, { seed: 1, challenge: 'journey', start });
  const second = await card();
  await until('gra ze start w drugiej karcie', () => second.frames.length === 2);
  assert.deepEqual(second.frames[0].session, watcher.frames.at(-1).session);
  second.close();
  assert.deepEqual(JSON.parse(readFileSync(join(root, 'saves/stol.json'), 'utf8')).setup.start, start);
});

step('po ubiciu procesu gra wraca', async () => {
  const saved = JSON.parse(readFileSync(join(root, 'saves/stol.json'), 'utf8'));
  const before = (await tool('get_state')).text;
  const old = Number(/Wersja (\d+)/.exec(before)[1]);
  assert.equal(await stop('SIGKILL'), 'SIGKILL');
  await start();
  const back = await card();
  await until('cała rozgrywka i menu', () => back.frames.length === 2);
  assert.deepEqual(back.frames.map(f => f.type), ['table', 'library']);
  assert.deepEqual(back.frames[0].session, saved);
  assert.equal(saved.setup.start.length, 2);
  const news = await tool('wait_for_change', { since: old });
  assert.match(news.text, /od nowa/);
  back.close();
});

step('uszkodzony zapis idzie na bok, a gra zaczyna od listy', async () => {
  await stop('SIGKILL');
  writeFileSync(join(root, 'saves/stol.json'), '{"ucięty');
  await start();
  const fresh = await card();
  await until('menu', () => fresh.frames.length === 1);
  await sleep(200);
  assert.deepEqual(fresh.frames.map(f => f.type), ['library']);
  assert.match(log, /uszkodzony/);
  assert.deepEqual(readdirSync(join(root, 'saves')), ['stol.uszkodzony-1.json']);
  fresh.close();
});

step('Ctrl-C zamyka czysto, także z otwartą kartą i czekającym agentem', async () => {
  const open = await card();
  tool('wait_for_change').catch(() => {});
  await sleep(200);
  const before = Date.now();
  assert.equal(await stop('SIGINT'), 0);
  assert.ok(Date.now() - before < 10000);
  open.close();
});

step('bez dist/ strona mówi, jak ją zbudować, a MCP działa', async () => {
  rmSync(join(root, 'dist'), { recursive: true });
  await start();
  const page = await request({});
  assert.equal(page.status, 200);
  assert.match(page.body.toString(), /build-gry\.sh/);
  assert.match((await tool('list_missions')).text, /`mala`/);
});

try {
  execFileSync('blood', ['build', 'krypta.server.main', '-o', binary], { cwd: repo, stdio: ['ignore', 'ignore', 'inherit'] });
  prepare();
  port = await freePort();
  await start();
  for (const { name, run } of steps) {
    await run();
    console.log(`ok  ${name}`);
  }
} catch (error) {
  console.error(error);
  process.exitCode = 1;
} finally {
  if (server) await stop('SIGKILL');
  rmSync(work, { recursive: true, force: true });
}
// Niedokończone żądania z testu nie mają już kogo pytać.
process.exit();
