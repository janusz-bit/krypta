// Zgodność: 50 rozgrywek nagranych programem natywnym daje w module WASM te same skróty.
// Uruchomienie: node testy/zgodnosc.mjs KATALOG_DIST (z `./build-gry.sh`). Błąd to kod 1.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const repo = new URL('..', import.meta.url).pathname;
const dist = process.argv[2] ?? join(repo, 'dist');
const module = new WebAssembly.Module(readFileSync(join(dist, readdirSync(dist).find(name => /^client\..*\.wasm$/.test(name)))));
const work = mkdtempSync(join(tmpdir(), 'krypta-zgodnosc-'));

/// Karta bez przeglądarki: strona i grafika nic nie robią, a liczy się tylko to, co gra robi z kanałem.
function card() {
  const channel = [];
  const env = Object.fromEntries(WebAssembly.Module.imports(module).map(({ name }) => [name, () => 0]));
  env.page_channel = open => { channel.push(open); };
  const { exports: wasm } = new WebAssembly.Instance(module, { env });
  wasm.__wasm_call_ctors?.();
  const app = wasm.app_new();
  const lend = (text, use) => {
    const bytes = new TextEncoder().encode(text), at = wasm.blood_alloc(Math.max(bytes.length, 1), 16) >>> 0;
    new Uint8Array(wasm.memory.buffer).set(bytes, at);
    use(at, bytes.length);
    wasm.blood_free(at, Math.max(bytes.length, 1));
  };
  const tell = (what, text = '') => lend(what, (a, n) => lend(text, (b, m) => wasm.app_tell(app, a, n, b, m)));
  const frame = () => wasm.app_frame(app, 0.016);
  tell('shown');
  frame();
  tell('open');
  return { channel, tell, frame };
}

/// Karta odtwarza rozgrywkę komenda po komendzie i porównuje skrót. Gdy się nie zgadza, zamyka kanał i łączy się od nowa.
function agrees(session) {
  const { channel, tell, frame } = card();
  const began = performance.now();
  tell('frame', JSON.stringify({ type: 'table', version: session.commands.length + 2, session }));
  const spent = performance.now() - began;
  tell('frame', JSON.stringify({ type: 'library', scenarios: [] }));
  frame();
  return { same: JSON.stringify(channel) === '[1]', spent };
}

try {
  execFileSync('blood', ['run', '--release', 'krypta.testy.record.main', '--', work, 'testy/misja/misja-probna.json', 'testy/wszystko.json'], { cwd: repo, stdio: ['ignore', 'ignore', 'inherit'] });
  const games = readdirSync(work).map(name => ({ name, session: JSON.parse(readFileSync(join(work, name))) }));
  assert.equal(games.length, 50);
  let commands = 0, time = 0;
  for (const { name, session } of games) {
    const { same, spent } = agrees(session);
    assert.ok(same, `${name}: inny skrót niż w programie natywnym (${session.scenario.id}, ziarno ${session.setup.seed})`);
    commands += session.commands.length;
    time += spent;
  }
  // Gdyby karta nie porównywała skrótów, wszystko powyżej też by przeszło.
  const forged = structuredClone(games[0].session);
  forged.checksum = forged.checksum.replace(/^./, first => (first === '0' ? '1' : '0'));
  assert.equal(agrees(forged).same, false);
  const shorter = structuredClone(games[0].session);
  shorter.commands.pop();
  assert.equal(agrees(shorter).same, false);
  console.log(`ok  50 rozgrywek, ${commands} komend: ten sam skrót natywnie i w WASM (średnio ${(time / commands).toFixed(2)} ms na komendę)`);
} catch (error) {
  console.error(error);
  process.exitCode = 1;
} finally { rmSync(work, { recursive: true, force: true }); }
