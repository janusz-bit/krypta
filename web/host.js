// Pośrednik między przeglądarką a modułem WASM: robi tylko to, czego moduł nie umie.
// Bez zasad gry i bez tekstów. Sekcje są niezależne; `start` na końcu składa je w całość.
//
// Moduł eksportuje: app_new, app_file, app_lost, app_resize, app_frame, app_touch, app_wheel, app_key, app_blur.
// Pierwszym argumentem każdej funkcji poza app_new jest uchwyt stanu z app_new.

// --- Pamięć modułu ----------------------------------------------------------------

/// Widoki pamięci trzeba tworzyć od nowa, gdy moduł ją powiększy: stare mają wtedy długość 0.
function memoryOf() {
  const memory = { wasm: null, u8: new Uint8Array(0) };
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

/// Pobiera pliki naraz. `progress` dostaje część całości od 0 do 1, liczoną w bajtach. Pierwszy błąd przerywa
/// resztę: inaczej jej postęp zasłoniłby na ekranie komunikat.
async function download(urls, progress) {
  const parts = urls.map(() => ({ got: 0, size: 250_000 })), rest = new AbortController();
  const report = () => {
    if (!rest.signal.aborted) progress(Math.min(1, parts.reduce((n, p) => n + p.got, 0) / parts.reduce((n, p) => n + p.size, 0)));
  };
  const all = Promise.all(urls.map(async (url, i) => {
    const answer = await fetch(url, { signal: rest.signal });
    if (!answer.ok) throw new Error(`${url}: ${answer.status}`);
    const size = +answer.headers.get('content-length');
    // Rozmiar spakowanego pliku nie mówi nic o liczbie bajtów, które przyjdą.
    if (size && !answer.headers.get('content-encoding')) parts[i].size = size;
    const chunks = [];
    for (const reader = answer.body.getReader(); ;) {
      const { done, value } = await reader.read();
      if (done) break;
      chunks.push(value);
      parts[i].got += value.length;
      report();
    }
    parts[i].size = parts[i].got;
    report();
    return new Blob(chunks);
  }));
  try { return await all; } finally { rest.abort(); }
}

// --- Wejście ----------------------------------------------------------------------

const PHASES = { pointerdown: 0, pointermove: 1, pointerup: 2, pointercancel: 3 };

/// Przekazuje wskaźnik, kółko i klawisze dalej. Co znaczą, wie moduł. `on` podpina nasłuch, który znika po błędzie.
function listen(canvas, memory, app, on) {
  canvas.style.touchAction = 'none';
  for (const [name, phase] of Object.entries(PHASES)) {
    on(canvas, name, event => {
      // Wskaźnik mógł zniknąć, zanim zdarzenie do nas doszło.
      if (phase === 0) try { canvas.setPointerCapture(event.pointerId); } catch {}
      const box = canvas.getBoundingClientRect();
      memory.wasm.app_touch(app, phase, event.pointerId, event.clientX - box.left, event.clientY - box.top,
        Math.max(event.button, 0), event.pointerType === 'mouse' ? 0 : 1);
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
  on(window, 'keydown', event => {
    if (event.ctrlKey || event.metaKey || event.altKey || event.target.closest?.('input, textarea, select')) return;
    if (key(event, 1)) event.preventDefault();
  });
  // Puszczenie dociera zawsze, bo inaczej kamera jechałaby dalej, gdy fokus przejdzie do pola albo dojdzie Ctrl.
  on(window, 'keyup', event => {
    key(event, 0);
    // Na macOS puszczenia klawiszy wciśniętych razem z Meta w ogóle nie przychodzą.
    if (event.key === 'Meta') memory.wasm.app_blur(app);
  });
  on(window, 'blur', () => memory.wasm.app_blur(app));
}

// --- Rozruch i pętla --------------------------------------------------------------

/// Wczytuje moduł i pliki, a potem rysuje klatkę po klatce.
///
/// `module` to adres WASM, `files` to `{ nazwa: adres }`: pliki `.png` zostają w przeglądarce jako obrazki,
/// resztę dostaje moduł. `imports` to dodatkowe funkcje dla modułu, tworzone z jego pamięcią.
/// `failed` dostaje błąd, po którym pętla stoi, a strona przestaje wołać moduł.
export async function start({ canvas, module, files, imports = () => ({}), progress = () => {}, failed = console.error }) {
  const memory = memoryOf(), pictures = new Map();
  const graphic = graphics(canvas, memory, pictures);
  if (!graphic) throw new Error('webgl2');
  let app = null, lost = false, request = 0;
  const quit = new AbortController();
  const stop = error => {
    if (quit.signal.aborted) return;
    quit.abort();
    cancelAnimationFrame(request);
    failed(error);
  };
  /// Nasłuch, który żyje do pierwszego błędu. Po nim stan modułu jest niepewny i nic już nie może go wołać.
  const on = (target, name, act) => target.addEventListener(name, event => {
    try { act(event); } catch (error) { stop(error); }
  }, { passive: false, signal: quit.signal });
  // Kontekst może zginąć już w trakcie wczytywania.
  on(canvas, 'webglcontextlost', event => { event.preventDefault(); lost = true; });
  on(canvas, 'webglcontextrestored', () => {
    graphic.forget();
    if (app !== null) memory.wasm.app_lost(app);
    lost = false;
  });

  const accept = async (name, blob) => {
    if (name.endsWith('.png')) {
      const picture = await createImageBitmap(blob, { colorSpaceConversion: 'none', premultiplyAlpha: 'none' });
      pictures.get(name)?.close();
      return pictures.set(name, picture);
    }
    const bytes = new Uint8Array(await blob.arrayBuffer());
    const known = memory.lendText(name, (at, length) => memory.lend(bytes, (from, size) => memory.wasm.app_file(app, at, length, from, size)));
    if (!known) throw new Error(`${name}: bad file`);
  };
  try {
    const names = Object.keys(files);
    const [code, ...blobs] = await download([module, ...names.map(name => files[name])], progress);
    const { instance } = await WebAssembly.instantiate(await code.arrayBuffer(), { env: { ...graphic.calls, ...imports(memory) } });
    memory.wasm = instance.exports;
    memory.wasm.__wasm_call_ctors?.();
    app = memory.wasm.app_new();
    // Obrazki najpierw: model prosi o swój od razu po wczytaniu.
    const order = names.map((name, i) => [name, blobs[i]]).sort(([a], [b]) => b.endsWith('.png') - a.endsWith('.png'));
    for (const [name, blob] of order) await accept(name, blob);
  } catch (error) {
    // Nieudany start nie zostawia nasłuchów, które wołałyby moduł wczytany w połowie.
    quit.abort();
    throw error;
  }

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
      memory.wasm.app_frame(app, last ? (now - last) / 1000 : 0);
      last = now;
    } catch (error) { stop(error); }
  };
  listen(canvas, memory, app, on);
  request = requestAnimationFrame(frame);

  /// Dokłada pliki w trakcie gry, np. modele następnego miejsca.
  const load = async more => {
    if (quit.signal.aborted) throw new Error('stopped');
    const list = Object.keys(more), got = await download(list.map(name => more[name]), () => {});
    for (const i of list.keys()) await accept(list[i], got[i]);
  };
  return { app, memory, gl: graphic.gl, wasm: memory.wasm, load };
}
