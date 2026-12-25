// Wspólne dla testów w przeglądarce: zbudowana gra, serwer stołu, agent przez MCP i zwykła strona bez serwera.
import { execFileSync, spawn } from 'node:child_process';
import { cpSync, createReadStream, existsSync, mkdtempSync, rmSync, statSync } from 'node:fs';
import http from 'node:http';
import net from 'node:net';
import { tmpdir } from 'node:os';
import { join, normalize } from 'node:path';
import { until } from './przegladarka.mjs';

const repo = new URL('..', import.meta.url).pathname;
const work = mkdtempSync(join(tmpdir(), 'krypta-gra-'));
const root = join(work, 'gra');
const binary = join(work, 'serwer');
export const MISSION = 'misja-probna';

/// Buduje serwer i grę z misją próbną; `ready` to gotowe już dist/.
export async function prepare(ready) {
  cpSync(join(repo, 'testy/misja'), join(root, 'scenarios'), { recursive: true });
  // Prawdziwa krótka misja, którą da się wygrać w parę minut.
  cpSync(join(repo, 'scenarios/krypta-strozow.json'), join(root, 'scenarios/krypta-strozow.json'));
  if (ready) cpSync(ready, join(root, 'dist'), { recursive: true });
  else execFileSync(join(repo, 'build-gry.sh'), [join(root, 'scenarios'), join(root, 'dist')], { stdio: 'inherit' });
  execFileSync('blood', ['build', 'krypta.server.main', '-o', binary], { cwd: repo, stdio: ['ignore', 'ignore', 'inherit'] });
  port = await freePort();
}

export async function clear() {
  await stopServer();
  rmSync(work, { recursive: true, force: true });
}

/// Adres stołu.
export const table = () => `http://127.0.0.1:${port}/`;

async function freePort() {
  const probe = net.createServer();
  await new Promise(done => probe.listen(0, '127.0.0.1', done));
  const { port } = probe.address();
  await new Promise(done => probe.close(done));
  return port;
}

let server = null, port = 0;
export async function startServer() {
  let log = '';
  server = spawn(binary, [], { env: { ...process.env, KRYPTA_PORT: String(port), KRYPTA_ROOT: root }, stdio: ['ignore', 'ignore', 'pipe'] });
  server.stderr.on('data', chunk => { log += chunk; });
  await until('start serwera', () => log.includes('Gra: http://'));
}
export async function stopServer() {
  if (!server) return;
  const gone = new Promise(done => server.once('exit', done));
  server.kill('SIGKILL');
  await gone;
  server = null;
}

/// Zwykły serwer plików w podkatalogu, jak GitHub Pages.
export const BASE = '/ktos/krypta/';
export async function pages() {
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
export async function tool(name, args = {}) {
  const answer = await fetch(`http://127.0.0.1:${port}/mcp`, {
    method: 'POST', headers: { 'content-type': 'application/json', accept: 'application/json, text/event-stream', 'mcp-protocol-version': '2025-06-18' },
    body: JSON.stringify({ jsonrpc: '2.0', id: ++calls, method: 'tools/call', params: { name, arguments: args } }),
  });
  return (await answer.json()).result.content[0].text;
}
