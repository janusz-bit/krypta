// Pośrednik między przeglądarką a modułem WASM: robi tylko to, czego moduł nie umie.
// Bez zasad gry i bez tekstów. Sekcje są niezależne; `start` składa je w scenę, a `play` w całą grę.
//
// Moduł eksportuje: app_new, app_file, app_lost, app_resize, app_frame, app_touch, app_wheel, app_key, app_blur,
// a gra jeszcze app_tell i app_render. Pierwszym argumentem każdej poza app_new i app_render jest uchwyt z app_new.
// Ten sam plik jest też Web Workerem, który liczy dźwięki (na samym końcu).

// --- Pamięć modułu ----------------------------------------------------------------

/// Widoki pamięci trzeba tworzyć od nowa, gdy moduł ją powiększy: stare mają wtedy długość 0.
function memoryOf() {
  const memory = { wasm: null, u8: new Uint8Array(0), running: false };
  const decoder = new TextDecoder(), encoder = new TextEncoder();
  memory.bytes = () => (memory.u8.length ? memory.u8 : (memory.u8 = new Uint8Array(memory.wasm.memory.buffer)));
  memory.text = (at, length) => decoder.decode(memory.bytes().subarray(at, at + length));
  memory.numbers = (at, length) => new Int32Array(memory.bytes().buffer, at, length);
  /// Kopiuje bajty do modułu na czas wywołania `use(wskaźnik, długość)`.
  memory.lend = (bytes, use) => {
    const at = memory.wasm.blood_alloc(Math.max(bytes.length, 1), 16) >>> 0;
    if (!at) throw new Error('out of memory');
    memory.bytes().set(bytes, at);
    try { return use(at, bytes.length); } finally { memory.wasm.blood_free(at, Math.max(bytes.length, 1)); }
  };
  memory.lendText = (text, use) => memory.lend(encoder.encode(text), use);
  return memory;
}

// --- Grafika ----------------------------------------------------------------------

/// Wywołania `Gl` z pakietu `krypta.stage.web`. Numery obiektów nadaje moduł.
function graphics(canvas, memory, pictures) {
  const gl = canvas.getContext('webgl2', { alpha: false, antialias: devicePixelRatio < 2, powerPreference: 'high-performance' });
  if (!gl) return null;
  const programs = [], buffers = [], meshes = [], textures = [], targets = [];
  const KINDS = [gl.ARRAY_BUFFER, gl.ELEMENT_ARRAY_BUFFER, gl.UNIFORM_BUFFER];
  // Tekstury powstają na ostatnim miejscu, którego shadery nie używają.
  const SPARE = gl.TEXTURE0 + 15;

  const compile = (type, source) => {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    return shader;
  };
  const bufferOf = (id, kind) => {
    gl.deleteBuffer(buffers[id]?.object);
    buffers[id] = { object: gl.createBuffer(), kind: KINDS[kind] };
    gl.bindVertexArray(null);
    gl.bindBuffer(KINDS[kind], buffers[id].object);
    return KINDS[kind];
  };
  const textureOf = (id, filter) => {
    gl.deleteTexture(textures[id]);
    textures[id] = gl.createTexture();
    gl.activeTexture(SPARE);
    gl.bindTexture(gl.TEXTURE_2D, textures[id]);
    for (const side of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, side, gl.CLAMP_TO_EDGE);
    for (const size of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, size, filter);
    return textures[id];
  };
  const toggle = (flag, on) => (on ? gl.enable(flag) : gl.disable(flag));

  const calls = {
    gl_program(id, vertex, vertexLength, fragment, fragmentLength) {
      const program = gl.createProgram();
      const parts = [
        compile(gl.VERTEX_SHADER, memory.text(vertex, vertexLength)),
        compile(gl.FRAGMENT_SHADER, memory.text(fragment, fragmentLength)),
      ];
      for (const part of parts) gl.attachShader(program, part);
      gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS) && !gl.isContextLost()) {
        throw new Error(`shader ${id}: ` + parts.map(p => gl.getShaderInfoLog(p)).join(' ') + gl.getProgramInfoLog(program));
      }
      for (const part of parts) gl.deleteShader(part);
      gl.deleteProgram(programs[id] ?? null);
      gl.useProgram(program);
      const count = what => gl.getProgramParameter(program, what) ?? 0;
      for (let i = 0; i < count(gl.ACTIVE_UNIFORM_BLOCKS); i++) {
        gl.uniformBlockBinding(program, i, +gl.getActiveUniformBlockName(program, i).at(-1));
      }
      for (let i = 0; i < count(gl.ACTIVE_UNIFORMS); i++) {
        const { name } = gl.getActiveUniform(program, i);
        if (/^tex\d$/.test(name)) gl.uniform1i(gl.getUniformLocation(program, name), +name[3]);
      }
      programs[id] = program;
    },
    gl_buffer(id, kind, at, length) {
      gl.bufferData(bufferOf(id, kind), memory.bytes().subarray(at, at + length), gl.STATIC_DRAW);
    },
    gl_room(id, kind, size) { gl.bufferData(bufferOf(id, kind), size, gl.DYNAMIC_DRAW); },
    gl_write(id, at, length) {
      const { object, kind } = buffers[id];
      gl.bindBuffer(kind, object);
      gl.bufferSubData(kind, 0, memory.bytes(), at, length * 4);
    },
    gl_mesh(id, indices, at, length) {
      gl.deleteVertexArray(meshes[id]);
      gl.bindVertexArray(meshes[id] = gl.createVertexArray());
      const list = memory.numbers(at, length);
      for (let i = 0; i < length; i += 8) {
        const [place, parts, type, read, stride, offset, step, buffer] = list.subarray(i, i + 8);
        gl.bindBuffer(gl.ARRAY_BUFFER, buffers[buffer].object);
        gl.enableVertexAttribArray(place);
        if (read === 2) gl.vertexAttribIPointer(place, parts, type, stride, offset);
        else gl.vertexAttribPointer(place, parts, type, read === 1, stride, offset);
        gl.vertexAttribDivisor(place, step);
      }
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, buffers[indices].object);
      gl.bindVertexArray(null);
    },
    gl_picture(id, at, length) {
      const name = memory.text(at, length);
      textureOf(id, gl.LINEAR);
      const picture = pictures.get(name);
      if (picture) gl.texImage2D(gl.TEXTURE_2D, 0, gl.SRGB8_ALPHA8, gl.RGBA, gl.UNSIGNED_BYTE, picture);
      else {
        console.error('no picture:', name);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.SRGB8_ALPHA8, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([150, 150, 150, 255]));
      }
    },
    gl_pixels(id, w, h, at, length) {
      const known = textures[id];
      if (known?.w === w && known.h === h) {
        gl.activeTexture(SPARE);
        gl.bindTexture(gl.TEXTURE_2D, known);
        gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, memory.bytes(), at);
      } else {
        Object.assign(textureOf(id, gl.NEAREST), { w, h });
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, memory.bytes(), at);
      }
    },
    gl_target(id, texture, w, h, colors) {
      gl.deleteFramebuffer(targets[id]);
      gl.bindFramebuffer(gl.FRAMEBUFFER, targets[id] = gl.createFramebuffer());
      const attach = (place, i) => gl.framebufferTexture2D(gl.FRAMEBUFFER, place, gl.TEXTURE_2D, textures[texture + i], 0);
      for (let i = 0; i < colors; i++) {
        textureOf(texture + i, gl.LINEAR);
        gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, w, h);
        attach(gl.COLOR_ATTACHMENT0 + i, i);
      }
      if (colors) gl.drawBuffers(Array.from({ length: colors }, (_, i) => gl.COLOR_ATTACHMENT0 + i));
      else {
        textureOf(texture, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
        gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, w, h);
        attach(gl.DEPTH_ATTACHMENT, 0);
      }
    },
    gl_pass(target, w, h, r, g, b) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, target ? targets[target] : null);
      gl.viewport(0, 0, w, h);
      gl.clearColor(r, g, b, 1);
      gl.depthMask(true);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    },
    gl_mode(flags) {
      toggle(gl.CULL_FACE, flags & 1);
      toggle(gl.DEPTH_TEST, flags & 2);
      gl.depthMask(!!(flags & 4));
      toggle(gl.BLEND, flags & 24);
      if (flags & 8) gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
      if (flags & 16) gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      toggle(gl.POLYGON_OFFSET_FILL, flags & 32);
      gl.polygonOffset(2, 3);
    },
    gl_shader(id) { gl.useProgram(programs[id]); },
    gl_texture(slot, id) {
      gl.activeTexture(gl.TEXTURE0 + slot);
      gl.bindTexture(gl.TEXTURE_2D, textures[id]);
    },
    gl_block(slot, buffer, offset, size) { gl.bindBufferRange(gl.UNIFORM_BUFFER, slot, buffers[buffer].object, offset, size); },
    gl_draw(mesh, count, copies) {
      gl.bindVertexArray(meshes[mesh]);
      gl.drawElementsInstanced(gl.TRIANGLES, count, gl.UNSIGNED_SHORT, 0, copies);
    },
  };
  /// Po utracie kontekstu stare obiekty są nieważne, a nowe powstaną pod tymi samymi numerami.
  const forget = () => { for (const list of [programs, buffers, meshes, textures, targets]) list.length = 0; };
  return { gl, calls, forget };
}

// --- Pliki ------------------------------------------------------------------------

/// Pobiera plik i mówi `gained` o każdym kawałku.
async function download(url, gained, signal) {
  const answer = await fetch(url, { signal });
  if (!answer.ok) throw new Error(`${url}: ${answer.status}`);
  const chunks = [];
  for (const reader = answer.body.getReader(); ;) {
    const { done, value } = await reader.read();
    if (done) return new Blob(chunks);
    chunks.push(value);
    gained(value.length);
  }
}

// --- Wejście ----------------------------------------------------------------------

const PHASES = { pointerdown: 0, pointermove: 1, pointerup: 2, pointercancel: 3, pointerleave: 4 };

/// Przekazuje wskaźnik, kółko i klawisze dalej. Co znaczą, wie moduł. `on` podpina nasłuch, który znika po błędzie.
function listen(canvas, memory, app, on) {
  canvas.style.touchAction = 'none';
  for (const [name, phase] of Object.entries(PHASES)) {
    on(canvas, name, event => {
      const mouse = event.pointerType === 'mouse';
      if (phase === 4 && !mouse) return;
      // Wskaźnik mógł zniknąć, zanim zdarzenie do nas doszło.
      if (phase === 0) try { canvas.setPointerCapture(event.pointerId); } catch {}
      const box = canvas.getBoundingClientRect();
      memory.wasm.app_touch(app, phase, event.pointerId, event.clientX - box.left, event.clientY - box.top, Math.max(event.button, 0), mouse ? 0 : 1);
    });
  }
  on(canvas, 'contextmenu', event => event.preventDefault());
  on(canvas, 'wheel', event => {
    // Ctrl i kółko, także szczypanie gładzika, powiększa stronę i należy do przeglądarki.
    if (event.ctrlKey) return;
    event.preventDefault();
    // Przeglądarki liczą kółko w pikselach, wierszach albo stronach.
    memory.wasm.app_wheel(app, event.deltaMode === 0 ? event.deltaY / 100 : event.deltaMode === 1 ? event.deltaY / 3 : event.deltaY);
  });
  const key = (event, down) => memory.lendText(event.code, (at, length) => memory.wasm.app_key(app, down, at, length));
  const pressable = event => event.target.closest?.('button, a');
  on(window, 'keydown', event => {
    if (event.ctrlKey || event.metaKey || event.altKey || event.target.closest?.('input, textarea, select')) return;
    const taken = key(event, 1 | (event.repeat ? 2 : 0) | (pressable(event) ? 4 : 0) | (event.target.closest?.('#card') ? 8 : 0));
    if (taken) event.preventDefault();
    if (taken === 2) document.getElementById('board').focus({ preventScroll: true });
  });
  // Puszczenie dociera zawsze, bo inaczej kamera jechałaby dalej, gdy fokus przejdzie do pola albo dojdzie Ctrl.
  on(window, 'keyup', event => {
    key(event, 0);
    if (event.code === 'Space' && pressable(event)) event.preventDefault();
    // Na macOS puszczenia klawiszy wciśniętych razem z Meta w ogóle nie przychodzą.
    if (event.key === 'Meta') memory.wasm.app_blur(app);
  });
  on(window, 'blur', () => memory.wasm.app_blur(app));
}

// --- Rozruch i pętla --------------------------------------------------------------

/// Wczytuje moduł i pliki, a potem rysuje klatkę po klatce.
///
/// `module` to adres WASM, `files` to `{ nazwa: adres }`: pliki `.png` zostają w przeglądarce jako obrazki,
/// resztę dostaje moduł. `total` to liczba bajtów, przy której `progress` pokaże całość. `imports` to dodatkowe
/// funkcje dla modułu, tworzone z jego pamięcią. `failed` dostaje błąd, po którym pętla stoi, a strona przestaje wołać moduł.
export async function start({ canvas, module, files = {}, total = 4e6, imports = () => ({}), progress = () => {}, failed = console.error }) {
  const memory = memoryOf(), pictures = new Map();
  const graphic = graphics(canvas, memory, pictures);
  if (!graphic) throw new Error('webgl2');
  let app = null, lost = false, request = 0, got = 0;
  const gained = bytes => progress(Math.min(1, (got += bytes) / total));
  const quit = new AbortController();
  const stop = error => {
    if (quit.signal.aborted) return;
    quit.abort();
    cancelAnimationFrame(request);
    failed(error);
  };
  /// Nasłuch, który żyje do pierwszego błędu. Po nim stan modułu jest niepewny i nic już nie może go wołać.
  const on = (target, name, act, options) => target.addEventListener(name, event => {
    try { act(event); } catch (error) { stop(error); }
  }, { passive: false, signal: quit.signal, ...options });
  // Kontekst może zginąć już w trakcie wczytywania.
  on(canvas, 'webglcontextlost', event => { event.preventDefault(); lost = true; });
  on(canvas, 'webglcontextrestored', () => {
    graphic.forget();
    if (app !== null) memory.wasm.app_lost(app);
    lost = false;
  });

  /// Pobiera pliki `{ nazwa: adres }` i oddaje je modułowi. Obrazki najpierw: model prosi o swój od razu po wczytaniu.
  const load = async list => {
    const names = Object.keys(list).sort((a, b) => b.endsWith('.png') - a.endsWith('.png'));
    const blobs = await Promise.all(names.map(name => download(list[name], gained, quit.signal)));
    for (const [i, name] of names.entries()) {
      if (name.endsWith('.png')) {
        const picture = await createImageBitmap(blobs[i], { colorSpaceConversion: 'none', premultiplyAlpha: 'none' });
        pictures.get(name)?.close();
        pictures.set(name, picture);
        continue;
      }
      const bytes = new Uint8Array(await blobs[i].arrayBuffer());
      if (quit.signal.aborted) return;
      if (!memory.lendText(name, (at, length) => memory.lend(bytes, (from, size) => memory.wasm.app_file(app, at, length, from, size)))) throw new Error(`${name}: bad file`);
    }
  };
  let code;
  try {
    code = await WebAssembly.compile(await (await download(module, gained, quit.signal)).arrayBuffer());
    memory.wasm = (await WebAssembly.instantiate(code, { env: { ...graphic.calls, ...imports(memory) } })).exports;
    memory.wasm.__wasm_call_ctors?.();
    app = memory.wasm.app_new();
    await load(files);
  } catch (error) {
    // Nieudany start nie zostawia nasłuchów, które wołałyby moduł wczytany w połowie.
    quit.abort();
    throw error;
  }

  /// Klatka. Moduł zmienia w niej stronę, a przeglądarka zgłasza część zmian od razu, np. przeniesiony fokus.
  /// Drugie wejście do modułu w połowie pierwszego zatrzymałoby grę, więc obsługa pyta wtedy o `memory.running`.
  const step = seconds => {
    memory.running = true;
    try { memory.wasm.app_frame(app, seconds); } finally { memory.running = false; }
  };
  let last = 0, width = 0, height = 0, ratio = 0;
  const fit = () => {
    // Ekrany telefonów mają nawet trzy piksele na punkt; dwa wystarczą i nie dławią karty.
    const now = [canvas.clientWidth, canvas.clientHeight, Math.min(Math.max(devicePixelRatio, 0.25), 2)];
    if (now[0] === width && now[1] === height && now[2] === ratio) return;
    [width, height, ratio] = now;
    canvas.width = Math.max(1, Math.round(width * ratio));
    canvas.height = Math.max(1, Math.round(height * ratio));
    memory.wasm.app_resize(app, width, height, ratio);
  };
  const frame = now => {
    request = requestAnimationFrame(frame);
    if (lost) return;
    try {
      fit();
      step(last ? (now - last) / 1000 : 0);
      last = now;
    } catch (error) { stop(error); }
  };
  listen(canvas, memory, app, on);
  request = requestAnimationFrame(frame);
  return { app, memory, step, gl: graphic.gl, wasm: memory.wasm, code, load, on, stop, signal: quit.signal };
}

// --- Strona -----------------------------------------------------------------------

/// Doprowadza `old` do postaci `fresh`, zostawiając na miejscu to, co się nie zmieniło: dzięki temu fokus,
/// zaznaczenie, przewinięcie i najechanie myszą przeżywają zmianę treści.
function patch(old, fresh) {
  let at = old.firstChild;
  const wanted = new Set([...fresh.children].map(node => node.id).filter(Boolean));
  for (const node of [...fresh.childNodes]) {
    const same = node.id ? [...old.children].find(child => child.id === node.id) : at;
    // Stare elementy, których już nie ma, ustępują miejsca temu, który został.
    if (node.id && same) while (at && at !== same && !wanted.has(at.id)) { const next = at.nextSibling; at.remove(); at = next; }
    if (!same || same.nodeName !== node.nodeName || (same.id ?? '') !== (node.id ?? '')) { old.insertBefore(node, at); continue; }
    if (same !== at) old.insertBefore(same, at);
    at = same.nextSibling;
    if (node.nodeType !== Node.ELEMENT_NODE) { if (same.data !== node.data) same.data = node.data; continue; }
    for (const { name } of [...same.attributes]) if (!node.hasAttribute(name)) same.removeAttribute(name);
    for (const { name, value } of node.attributes) if (same.getAttribute(name) !== value) same.setAttribute(name, value);
    patch(same, node);
  }
  while (at) { const next = at.nextSibling; at.remove(); at = next; }
}

const byId = id => document.getElementById(id);
/// Co zasłania planszę i odsuwa od siebie napisy. Kolejność zna klient (`CARD_WALL`).
const WALLS = ['alert', 'place', 'tools', 'order', 'card', 'bubble', 'tip', 'bar', 'talk'];

/// Funkcje, które zmieniają stronę.
function pageCalls(memory) {
  const lists = [byId('labels').children, byId('floats').children];
  return {
    page_html(id, idLength, html, htmlLength) {
      const region = byId(memory.text(id, idLength)), fresh = document.createElement('template');
      fresh.innerHTML = memory.text(html, htmlLength);
      const focus = region.contains(document.activeElement) && document.activeElement;
      patch(region, fresh.content);
      // Element z fokusem zniknął: fokus zostaje w tym samym obszarze, a gdy ten opustoszał, schodzi na pasek.
      if (focus && !focus.isConnected) for (const next of [region.querySelector('[tabindex="-1"]'), region, byId('bar')]) {
        next?.focus({ preventScroll: true });
        if (document.activeElement === next) break;
      }
      // Przestawiony element przeglądarka na chwilę wyjmuje ze strony, a wtedy traci on fokus.
      else if (focus && document.activeElement !== focus) focus.focus({ preventScroll: true });
    },
    page_mark(name, nameLength, value, valueLength, on) {
      const root = document.documentElement, mark = memory.text(name, nameLength);
      if (on) root.setAttribute(mark, memory.text(value, valueLength)); else root.removeAttribute(mark);
      // Pod arkuszem nic nie działa; wskazówka zostaje, bo mówi, czemu przycisk w arkuszu jest niedostępny.
      if (mark === 'data-sheet') for (const part of document.querySelectorAll('#hud > :not(#sheet, #alert, #foot), #foot > :not(#tip)')) part.inert = !!on;
    },
    page_focus(id, idLength, other, otherLength) { (byId(memory.text(id, idLength)) ?? byId(memory.text(other, otherLength)))?.focus(); },
    page_measure(labels, floats, at, length) {
      const out = new Float32Array(memory.bytes().buffer, at, length);
      let n = 0;
      for (const [i, count] of [labels, floats].entries()) for (let k = 0; k < count; k++) {
        out[n++] = lists[i][k]?.offsetWidth ?? 0;
        out[n++] = lists[i][k]?.offsetHeight ?? 0;
      }
      for (const id of WALLS) {
        const box = byId(id).getBoundingClientRect();
        const shown = box.width > 0 && box.height > 0;
        for (const edge of ['left', 'top', 'right', 'bottom']) out[n++] = shown ? box[edge] : 0;
      }
      return n;
    },
    page_place(kind, i, x, y, alpha) {
      const style = lists[kind][i]?.style;
      if (!style) return;
      style.visibility = alpha > 0 ? 'visible' : 'hidden';
      if (alpha > 0) { style.transform = `translate(${x}px, ${y}px)`; if (kind) style.opacity = alpha; }
    },
  };
}

/// Pamięć przeglądarki. W trybie prywatnym bywa zamknięta, a gra ma wtedy działać bez niej.
const store = {
  read(key) { try { return localStorage.getItem(key); } catch { return null; } },
  write(key, text) { try { if (text) localStorage.setItem(key, text); else localStorage.removeItem(key); } catch {} },
};

/// Kliknięcia i fokus przycisków. Liczy się przycisk, na którym wskaźnik się zaczął i skończył, więc dotknięcie
/// planszy nie naciśnie karty, która wyrosła pod palcem, a podmiana treści w trakcie kliknięcia go nie zgubi.
function buttons(on, tell, memory) {
  let held = null;
  const press = (button, pointer) => {
    if (!button || !byId('hud').contains(button) || button.closest('[inert]')) return;
    if (button.dataset.why) tell('why', button.dataset.why);
    else if (button.dataset.do) tell('button', `{"id":${JSON.stringify(button.id)},"decision":${button.dataset.do},"pointer":"${pointer}"}`);
  };
  const under = event => document.elementFromPoint(event.clientX, event.clientY)?.closest('button');
  on(document, 'pointerdown', event => { held = event.button ? null : event.target.closest?.('button')?.id; });
  on(document, 'pointerup', event => {
    if (held && under(event)?.id === held) press(byId(held), event.pointerType === 'mouse' ? 'mouse' : 'touch');
    held = null;
  });
  on(document, 'pointercancel', () => { held = null; });
  // Bez wskaźnika naciska klawiatura i czytnik ekranu.
  on(document, 'click', event => { if (event.detail === 0) press(event.target.closest?.('button'), ''); });
  // O powód pyta gracz, który doszedł do przycisku, a nie gra, która sama oddała mu fokus.
  on(document, 'focusin', event => { if (!memory.running && event.target.dataset?.why) tell('why', event.target.dataset.why); });
}

// --- Serwer -----------------------------------------------------------------------

function serverCalls(memory, tell) {
  let channel = null, known = false;
  const close = () => { channel?.close(); channel = null; };
  const calls = {
    async page_channel(open) {
      close();
      if (!open) return;
      const quit = new AbortController(), mine = channel = { close: () => quit.abort() };
      // Bez serwera pod tym adresem jest zwykły plik. `EventSource` zgłosiłby to w konsoli jako błąd.
      if (!known) {
        const answer = await fetch('./events', { signal: quit.signal }).catch(() => null);
        quit.abort();
        if (channel !== mine) return;
        if (!answer?.headers.get('content-type')?.startsWith('text/event-stream')) { channel = null; return tell('broken'); }
        known = true;
      }
      const source = channel = new EventSource('./events');
      source.onopen = () => tell('open');
      source.onmessage = event => tell('frame', event.data);
      source.onerror = () => {
        source.close();
        if (channel === source) { channel = null; tell('broken'); }
      };
    },
    async page_ask(id, body, length) {
      try {
        const answer = await fetch('./ask', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: memory.text(body, length) });
        if (!answer.ok) throw new Error(answer.status);
        tell('reply', `{"id":${id},"reply":${await answer.text()}}`);
      } catch { tell('unanswered', `${id}`); }
    },
  };
  return { calls, close };
}

// --- Dźwięk -----------------------------------------------------------------------

const RATE = 48000;

/// Próbki liczy drugi moduł w Web Workerze. Czego jeszcze nie ma, tego nie słychać: gra nigdy na dźwięk nie czeka
/// ani przez niego nie staje. Każdy błąd dźwięku to cisza do końca wizyty i jedno ostrzeżenie w konsoli.
function soundCalls() {
  let context = null, worker = null;
  const ready = new Map(), beds = new Map();
  const close = () => {
    worker?.terminate();
    context?.close().catch(() => {});
    context = worker = null;
  };
  const safe = act => (...values) => {
    try { act(...values); } catch (error) {
      close();
      console.warn('Gra bez dźwięku:', error);
    }
  };
  const loop = code => {
    const bed = beds.get(code), buffer = ready.get(`1/${code}/0`);
    if (!context || !bed || !buffer || bed.source) return;
    bed.source = new AudioBufferSourceNode(context, { buffer, loop: true });
    bed.source.connect(bed.volume);
    bed.source.start();
  };
  const calls = {
    page_render(kind, code, variant) { worker?.postMessage([kind, code, variant]); },
    page_sound(code, variant, gain, pan) {
      const buffer = ready.get(`0/${code}/${variant}`);
      if (!context || !buffer) return;
      const source = new AudioBufferSourceNode(context, { buffer });
      source.connect(new GainNode(context, { gain })).connect(new StereoPannerNode(context, { pan })).connect(context.destination);
      source.start();
    },
    page_bed(code, gain) {
      if (!context) return;
      if (!beds.has(code)) {
        const volume = new GainNode(context, { gain: 0 });
        volume.connect(context.destination);
        beds.set(code, { volume, source: null });
      }
      const { volume } = beds.get(code);
      volume.gain.cancelScheduledValues(context.currentTime);
      volume.gain.setTargetAtTime(gain, context.currentTime, 0.6);
      loop(code);
    },
  };
  /// Przeglądarka pozwala grać dopiero po geście gracza, więc dopiero wtedy cokolwiek powstaje.
  const unlock = safe(code => {
    context = new AudioContext({ sampleRate: RATE });
    worker = new Worker(import.meta.url, { type: 'module' });
    worker.onerror = safe(event => { throw event.message; });
    worker.onmessage = safe(({ data: { kind, code, variant, sides } }) => {
      const buffer = context.createBuffer(sides.length, sides[0].length, RATE);
      sides.forEach((side, c) => buffer.copyToChannel(side, c));
      ready.set(`${kind}/${code}/${variant}`, buffer);
      if (kind) loop(code);
    });
    worker.postMessage(code);
  });
  for (const name of Object.keys(calls)) calls[name] = safe(calls[name]);
  return { calls, unlock, close, rest: on => { (on ? context?.suspend() : context?.resume())?.catch(() => {}); } };
}

// --- Gra --------------------------------------------------------------------------

/// Cała gra na `web/index.html`. Teksty ekranu wczytywania stoją w HTML-u.
export async function play(module) {
  const status = byId('status'), bar = byId('progress'), sound = soundCalls();
  const say = why => { status.textContent = status.dataset[why]; };
  const fail = (why, error) => {
    say(why);
    byId('loading').dataset.error = '';
    delete document.body.dataset.ready;
    server?.close();
    sound.close();
    console.error(error);
  };
  let game, server;
  const tell = (what, text = '') => {
    if (!game || game.signal.aborted) return;
    try { game.memory.lendText(what, (a, n) => game.memory.lendText(text, (b, m) => game.wasm.app_tell(game.app, a, n, b, m))); } catch (error) { game.stop(error); }
  };
  const isReady = () => 'ready' in document.body.dataset;
  try {
    game = await start({
      canvas: byId('stage'), module, total: +bar.dataset.bytes || undefined,
      progress: part => { bar.value = part; }, failed: error => fail(isReady() ? 'crash' : 'load', error),
      imports: memory => ({
        ...pageCalls(memory), ...(server = serverCalls(memory, tell)).calls, ...sound.calls,
        page_samples() {},
        page_keep(key, keyLength, text, textLength) { store.write(memory.text(key, keyLength), memory.text(text, textLength)); },
        page_ready() { document.body.dataset.ready = ''; },
        page_load(at, length) {
          const urls = memory.text(at, length).split(' ');
          game.load(Object.fromEntries(urls.map(url => [url.split('/').at(-1), url]))).catch(error => {
            if (game.signal.aborted) return;
            if (!isReady() && urls[0].startsWith('assets/')) game.stop(error); else tell('missing', urls.at(-1));
          });
        },
      }),
    });
  } catch (error) { return fail(error.message === 'webgl2' ? 'webgl' : 'load', error); }

  say('wait');
  const { on } = game, calm = matchMedia('(prefers-reduced-motion: reduce)');
  tell('seed', `${crypto.getRandomValues(new Uint32Array(1))[0]}`);
  for (const [what, key] of [['prefs', 'krypta.ustawienia'], ['save', 'krypta.gra'], ['trial', 'krypta.proba']]) if (store.read(key)) tell(what, store.read(key));
  tell('calm', calm.matches ? '1' : '0');
  on(calm, 'change', () => tell('calm', calm.matches ? '1' : '0'));
  buttons(on, tell, game.memory);
  const attend = () => {
    tell(document.hidden ? 'hidden' : 'shown');
    sound.rest(document.hidden);
    // Ukryta karta nie dostaje klatek, a kanał ma się zamknąć teraz.
    if (document.hidden) game.step(0);
  };
  on(document, 'visibilitychange', attend);
  attend();
  const wake = new AbortController();
  for (const name of ['pointerup', 'keydown']) on(window, name, () => { wake.abort(); sound.unlock(game.code); tell('gesture'); }, { capture: true, signal: AbortSignal.any([wake.signal, game.signal]) });
  document.fonts.ready.then(() => tell('measure'));
  return game;
}

// --- Web Worker -------------------------------------------------------------------

if (typeof document === 'undefined') {
  const memory = memoryOf();
  let ready, sides;
  onmessage = async ({ data }) => {
    if (data instanceof WebAssembly.Module) {
      const env = Object.fromEntries(WebAssembly.Module.imports(data).map(({ name }) => [name, () => 0]));
      // Moduł podaje kanały na przemian, a przeglądarka chce każdy osobno.
      env.page_samples = (channels, at, length) => {
        const all = new Float32Array(memory.bytes().buffer, at, length);
        sides = Array.from({ length: channels }, (_, c) => all.filter((_, i) => i % channels === c));
      };
      ready = WebAssembly.instantiate(data, { env }).then(({ exports }) => { memory.wasm = exports; exports.__wasm_call_ctors?.(); });
      return;
    }
    await ready;
    const [kind, code, variant] = data;
    memory.wasm.app_render(kind, code, variant);
    postMessage({ kind, code, variant, sides }, sides.map(side => side.buffer));
  };
}
