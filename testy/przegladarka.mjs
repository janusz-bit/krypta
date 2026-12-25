// Chromium bez okna, sterowany wprost przez CDP. Bez npm: wystarcza `WebSocket` z Node 22.
import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export const sleep = ms => new Promise(done => setTimeout(done, ms));

/// Czeka, aż `ready` odda coś prawdziwego. Progi są szerokie, bo maszyna w CI bywa wolna.
export async function until(what, ready, ms = 30000) {
  const end = Date.now() + ms;
  for (;;) {
    const got = await ready();
    if (got) return got;
    if (Date.now() > end) throw new Error(`nie doczekałem się: ${what}`);
    await sleep(15);
  }
}

/// Przeglądarka z systemu albo z obrazu maszyny CI; inną wskazuje zmienna `CHROMIUM`.
function program() {
  if (process.env.CHROMIUM) return process.env.CHROMIUM;
  for (const dir of (process.env.PATH ?? '').split(':').concat('/usr/bin', '/usr/local/bin')) {
    for (const name of ['chromium', 'google-chrome', 'google-chrome-stable', 'chromium-browser']) if (existsSync(join(dir, name))) return join(dir, name);
  }
  throw new Error('nie ma Chromium ani Chrome; ścieżkę można podać w CHROMIUM');
}

const KEYS = {
  Enter: [13, '\r'], Escape: [27], Tab: [9], Space: [32, ' '], ArrowLeft: [37], ArrowUp: [38], ArrowRight: [39], ArrowDown: [40],
};

export async function launch() {
  const profile = mkdtempSync(join(tmpdir(), 'krypta-chromium-'));
  const child = spawn(program(), [
    '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--use-angle=swiftshader', '--enable-unsafe-swiftshader',
    '--no-first-run', '--no-default-browser-check', '--disable-background-networking', '--mute-audio', '--force-color-profile=srgb', '--hide-scrollbars',
    ...(process.env.CI ? ['--no-sandbox', '--disable-dev-shm-usage'] : []), 'about:blank',
  ], { stdio: ['ignore', 'ignore', 'pipe'] });
  let log = '';
  const address = await new Promise((done, fail) => {
    child.stderr.on('data', chunk => { log += chunk; const found = /ws:\/\/\S+/.exec(log); if (found) done(found[0]); });
    child.on('exit', code => fail(new Error(`przeglądarka zakończyła się kodem ${code}\n${log}`)));
    setTimeout(() => fail(new Error(`przeglądarka nie wstała\n${log}`)), 30000).unref();
  });
  const socket = new WebSocket(address);
  await new Promise((done, fail) => { socket.onopen = done; socket.onerror = fail; });
  const waiting = new Map(), sessions = new Map();
  let last = 0;
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    if (message.id) {
      const { done, fail } = waiting.get(message.id);
      waiting.delete(message.id);
      if (message.error) fail(new Error(message.error.message)); else done(message.result);
    } else sessions.get(message.sessionId)?.(message);
  };
  const send = (method, params = {}, sessionId) => new Promise((done, fail) => {
    waiting.set(++last, { done, fail });
    socket.send(JSON.stringify({ id: last, method, params, sessionId }));
  });
  const pages = [];
  return {
    /// Otwarte karty: po błędzie mówią, co było na ekranie.
    pages,
    /// Nowa karta. `context` wspólny dla kart, które mają dzielić pamięć przeglądarki. Każda ma własne okno, więc
    /// żadna nie jest ukryta, chyba że `over`: wtedy staje w oknie poprzedniej i ją zasłania.
    async page({ width = 1440, height = 900, touch = false, scale = 1, context, over = false } = {}) {
      const browserContextId = context ?? (await send('Target.createBrowserContext')).browserContextId;
      const { targetId } = await send('Target.createTarget', { url: 'about:blank', browserContextId, newWindow: !over });
      const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true });
      const page = new Page((method, params) => send(method, params, sessionId), browserContextId);
      sessions.set(sessionId, message => page.hear(message));
      pages.push(page);
      page.close = () => { pages.splice(pages.indexOf(page), 1); return send('Target.closeTarget', { targetId }); };
      for (const domain of ['Page', 'Runtime', 'Log', 'Network']) await page.send(`${domain}.enable`);
      await page.resize(width, height, touch, scale);
      return page;
    },
    async close() {
      const gone = new Promise(done => child.once('exit', done));
      child.kill('SIGKILL');
      await gone;
      rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
    },
  };
}

class Page {
  /// Wszystko, co przeglądarka zgłosiła jako błąd albo ostrzeżenie.
  errors = [];
  mouse = { x: 0, y: 0 };
  constructor(send, context) { this.send = send; this.context = context; }

  hear({ method, params }) {
    if (method === 'Runtime.exceptionThrown') this.errors.push(params.exceptionDetails.exception?.description ?? params.exceptionDetails.text);
    if (method === 'Runtime.consoleAPICalled' && ['error', 'warning', 'assert'].includes(params.type)) this.errors.push(params.args.map(a => a.description ?? a.value).join(' '));
    if (method === 'Log.entryAdded' && ['error', 'warning'].includes(params.entry.level)) this.errors.push(`${params.entry.text} ${params.entry.url ?? ''}`);
  }

  async resize(width, height, touch = this.touch ?? false, scale = 1) {
    Object.assign(this, { width, height, touch });
    await this.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: scale, mobile: touch });
    await this.send('Emulation.setTouchEmulationEnabled', { enabled: touch });
  }

  async open(url) {
    const loaded = this.send('Page.navigate', { url });
    await loaded;
  }

  async run(code) {
    const { result, exceptionDetails } = await this.send('Runtime.evaluate', { expression: code, returnByValue: true, awaitPromise: true });
    if (exceptionDetails) throw new Error(`${exceptionDetails.exception?.description ?? exceptionDetails.text}\nw: ${code}`);
    return result.value;
  }

  /// Czeka, aż wyrażenie na stronie będzie prawdą.
  wait(what, code, ms) { return until(what, () => this.run(code).catch(() => false), ms); }

  text(id) { return this.run(`document.getElementById(${JSON.stringify(id)})?.textContent ?? ''`); }

  /// Środek elementu, jeśli widać go i nic go nie zasłania.
  spot(id) {
    return this.run(`(() => { const e = document.getElementById(${JSON.stringify(id)}); if (!e) return null; e.scrollIntoView({ block: 'nearest' }); const b = e.getBoundingClientRect();
      const x = b.left + b.width / 2, y = b.top + b.height / 2; const top = document.elementFromPoint(x, y); return b.width && (top === e || e.contains(top)) ? { x, y } : null; })()`);
  }

  async point(type, x, y, extra = {}) {
    this.mouse = { x, y };
    await this.send('Input.dispatchMouseEvent', { type, x, y, button: 'none', pointerType: 'mouse', ...extra });
  }

  async move(x, y) { await this.point('mouseMoved', x, y); }

  async tap(x, y) {
    if (this.touch) {
      await this.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x, y }] });
      await this.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
      return;
    }
    await this.move(x, y);
    await this.point('mousePressed', x, y, { button: 'left', clickCount: 1, buttons: 1 });
    await this.point('mouseReleased', x, y, { button: 'left', clickCount: 1 });
  }

  /// Przeciąga po planszy prawym przyciskiem: przesuwa kamerę.
  async pan(x, y, dx, dy) {
    await this.move(x, y);
    await this.point('mousePressed', x, y, { button: 'right', clickCount: 1, buttons: 2 });
    for (let i = 1; i <= 8; i++) await this.point('mouseMoved', x + dx * i / 8, y + dy * i / 8, { button: 'right', buttons: 2 });
    await this.point('mouseReleased', x + dx, y + dy, { button: 'right', clickCount: 1 });
  }

  /// Naciska przycisk tak jak gracz: we współrzędnych ekranu.
  async press(id, ms) {
    const at = await until(`przycisk ${id}`, () => this.spot(id), ms);
    await this.tap(at.x, at.y);
  }

  /// Naciska klawisz. `held` to kolejna powtórka klawisza, który został wciśnięty z `up: false`.
  async key(code, { up = true, held = false } = {}) {
    const digit = /^Digit(\d)$/.exec(code), letter = /^Key(.)$/.exec(code);
    const [number, text] = KEYS[code] ?? (digit ? [48 + +digit[1], digit[1]] : [letter[1].charCodeAt(0), letter[1].toLowerCase()]);
    const key = code === 'Space' ? ' ' : digit ? digit[1] : letter ? letter[1].toLowerCase() : code;
    const event = { code, key, windowsVirtualKeyCode: number, nativeVirtualKeyCode: number, ...(text && { text }) };
    await this.send('Input.dispatchKeyEvent', { type: text ? 'keyDown' : 'rawKeyDown', autoRepeat: held, ...event });
    if (up) await this.send('Input.dispatchKeyEvent', { type: 'keyUp', ...event });
  }

  async shot(path) {
    const { data } = await this.send('Page.captureScreenshot', { format: 'png' });
    writeFileSync(path, Buffer.from(data, 'base64'));
  }
}
