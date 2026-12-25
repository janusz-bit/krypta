// Nieudane budowanie gry: mówi, czego brakuje, i nie rusza poprzedniej strony. Uruchomienie: node testy/budowanie.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const repo = new URL('..', import.meta.url).pathname;
const work = mkdtempSync(join(tmpdir(), 'krypta-budowanie-'));
const dist = join(work, 'dist');
const which = name => (process.env.PATH ?? '').split(':').map(dir => join(dir, name)).find(existsSync);

/// Buduje na wierzch poprzedniej strony i sprawdza, że nic po sobie nie zostawia.
function fails(what, scenarios, env) {
  const got = spawnSync(join(repo, 'build-gry.sh'), [scenarios, dist], { encoding: 'utf8', env: { ...process.env, ...env } });
  assert.notEqual(got.status, 0, what);
  assert.equal(readFileSync(join(dist, 'index.html'), 'utf8'), 'poprzednia', what);
  assert.deepEqual(readdirSync(work).filter(name => name.startsWith('dist')), ['dist'], what);
  console.log(`ok  ${what}`);
  return got.stderr + got.stdout;
}

try {
  mkdirSync(dist);
  writeFileSync(join(dist, 'index.html'), 'poprzednia');

  // Ścieżka z samymi narzędziami systemu: jest wszystko prócz `wasm-opt`.
  const bin = join(work, 'bin');
  mkdirSync(bin);
  for (const name of ['sh', 'dirname', 'blood', 'gzip', 'cksum', 'rm', 'mkdir']) symlinkSync(which(name), join(bin, name));
  const text = fails('bez wasm-opt', join(repo, 'testy/misja'), { PATH: bin });
  assert.match(text, /^Brakuje: wasm-opt\. .*nix-shell/);

  const broken = join(work, 'scenariusze');
  mkdirSync(broken);
  const mission = JSON.parse(readFileSync(join(repo, 'testy/misja/misja-probna.json'), 'utf8'));
  mission.heroes = [];
  writeFileSync(join(broken, 'misja-probna.json'), JSON.stringify(mission));
  assert.match(fails('scenariusz z błędem', broken, {}), /misja-probna/);
} catch (error) {
  console.error(error);
  process.exitCode = 1;
} finally { rmSync(work, { recursive: true, force: true }); }
