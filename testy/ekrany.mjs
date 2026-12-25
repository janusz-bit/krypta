// Każdy ekran w pięciu rozmiarach: czy da się dotknąć wszystkiego, co widać, i czy nic na nic nie nachodzi.
//   node testy/ekrany.mjs [KATALOG] [--gotowe DIST]
// Do KATALOGU, jeśli jest podany, trafiają zrzuty. Jedna karta zmienia rozmiar; czeka na stan strony, nigdy na upływ czasu.
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { launch, until } from './przegladarka.mjs';
import { clear, MISSION, prepare, startServer, table, tool } from './stol.mjs';

const at = process.argv.indexOf('--gotowe');
const out = at === 2 ? null : process.argv[2] ?? null;
const SIZES = [[1440, 900], [1024, 768], [768, 1024], [390, 844], [844, 390]];
const IDLE = "'ready' in document.body.dataset && !['data-busy', 'data-moving'].some(mark => document.documentElement.hasAttribute(mark))";
const act = action => tool('act', { action });

/// Działa na stronie. Zwraca listę usterek układu, każdą jednym zdaniem.
function inspect() {
  const wrong = [], name = e => e.id || e.textContent.trim().slice(0, 30);
  const scrolls = e => e && (/(auto|scroll)/.test(getComputedStyle(e).overflowY) && e.scrollHeight > e.clientHeight + 1 ? e : scrolls(e.parentElement));
  const shown = e => { const b = e.getBoundingClientRect(); return b.width > 1 && b.height > 1 && getComputedStyle(e).visibility === 'visible'; };

  for (const button of document.querySelectorAll('button, a[href]')) {
    // Listę celów widzą tylko klawiatura i czytnik ekranu.
    if (!shown(button) || button.closest('[inert]') || button.matches('.sr:not(:focus-visible)')) continue;
    // Tylko to, co człowiek sam może przewinąć.
    const box = scrolls(button.parentElement), before = box?.scrollTop;
    if (box) {
      const b = button.getBoundingClientRect(), a = box.getBoundingClientRect();
      box.scrollTop += b.top + b.height / 2 - (Math.max(a.top, 0) + Math.min(a.bottom, innerHeight)) / 2;
    }
    const b = button.getBoundingClientRect(), x = b.left + b.width / 2, y = b.top + b.height / 2;
    const top = document.elementFromPoint(x, y);
    if (!button.contains(top)) wrong.push(`„${name(button)}” nie dostaje dotknięcia: ${top ? `leży na nim ${name(top.closest('[id]') ?? top)}` : 'jest poza ekranem'}`);
    else if (!box && (b.left < 0 || b.top < 0 || b.right > innerWidth || b.bottom > innerHeight)) wrong.push(`„${name(button)}” wystaje za ekran`);
    if (box) box.scrollTop = before;
  }

  // Decyzji na karcie nie wolno szukać przewijaniem.
  const roll = document.getElementById('card-roll');
  if (roll && shown(roll)) {
    const b = roll.closest('.card').getBoundingClientRect(), a = scrolls(roll.parentElement)?.getBoundingClientRect() ?? { top: 0, bottom: innerHeight };
    if (b.top < a.top - 1 || b.bottom > a.bottom + 1) wrong.push(`karta próby nie mieści się na ekranie: ${Math.round(b.top)}–${Math.round(b.bottom)} w ${Math.round(a.top)}–${Math.round(a.bottom)}`);
  }

  // Chromium nie zna polskiego dzielenia, więc słowo łamie się tylko tam, gdzie ma miękki łącznik.
  for (const label of document.querySelectorAll('button .label')) {
    if (!shown(label)) continue;
    const words = document.createTreeWalker(label, NodeFilter.SHOW_TEXT);
    while (words.nextNode()) for (const { index, 0: part } of words.currentNode.data.matchAll(/[^\s\u00ad]+/g)) {
      // Prostokąt łącznika należy do litery za nim, więc liczy się ostatni.
      const row = i => {
        const range = document.createRange();
        range.setStart(words.currentNode, i);
        range.setEnd(words.currentNode, i + 1);
        return Math.round([...range.getClientRects()].at(-1)?.top ?? 0);
      };
      if (row(index) !== row(index + part.length - 1)) wrong.push(`„${part}” łamie się bez łącznika`);
    }
  }

  // Arkusz i okładka mają zasłaniać resztę. Kaplica jest przezroczystą siatką, więc liczą się jej części.
  const parts = [...document.querySelectorAll('#alert, #place, #tools, #order, #talk, #card, #bubble, #tip, #bar, .alcoves, .camp-foot')].filter(shown).map(e => {
    const b = e.getBoundingClientRect(), a = scrolls(e.parentElement)?.getBoundingClientRect() ?? { left: 0, top: 0, right: innerWidth, bottom: innerHeight };
    return { id: e.id || e.className, left: Math.max(b.left, a.left), top: Math.max(b.top, a.top), right: Math.min(b.right, a.right), bottom: Math.min(b.bottom, a.bottom) };
  });
  for (const [i, a] of parts.entries()) for (const b of parts.slice(i + 1)) {
    const w = Math.min(a.right, b.right) - Math.max(a.left, b.left), h = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
    if (w > 1 && h > 1) wrong.push(`„${a.id}” i „${b.id}” nachodzą na siebie: ${Math.round(w)}×${Math.round(h)}`);
  }
  return wrong;
}

const wrong = [];
try {
  if (out) mkdirSync(out, { recursive: true });
  await prepare(at > 0 ? process.argv[at + 1] : null);
  await startServer();
  const browser = await launch();
  const p = await browser.page({ scale: out ? 1 : 0.1 });
  /// Czeka, aż strona pokaże to, co mówi `code`, i ogląda ją w każdym rozmiarze.
  const look = async (name, code) => {
    for (const [width, height] of SIZES) {
      await p.resize(width, height, Math.min(width, height) < 500, out ? 1 : 0.1);
      await p.run('new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)))');
      await p.wait(name, `${IDLE} && (${code})`, 120000);
      for (const line of await p.run(`(${inspect})()`)) wrong.push(`${name} ${width}×${height}: ${line}`);
      if (out) await p.shot(join(out, `${name}-${width}x${height}.png`));
      if (p.errors.length) throw new Error(p.errors.join('\n'));
    }
    console.log(`obejrzane: ${name}`);
  };
  const click = id => until(`przycisk ${id}`, () => p.run(`(b => { b?.click(); return !!b; })(document.getElementById('${id}'))`));
  const is = id => `!!document.getElementById('${id}')`;
  const mode = name => `document.documentElement.dataset.mode === '${name}'`;
  const sheet = name => name ? `document.documentElement.dataset.sheet === '${name}'` : '!document.documentElement.dataset.sheet';
  const quiet = "!document.getElementById('bubble').textContent";
  /// Arkusz otwarty przyciskiem, obejrzany i zamknięty.
  const open = async (name, button, key) => {
    await click(button);
    await look(name, sheet(key));
    await click('sheet-close');
  };
  try {
    await p.open(table());
    await look('start-pusty', is('start-new'));
    await click('start-missions');
    await look('misje', is(`mission-${MISSION}`));
    await tool('start_mission', { id: MISSION, seed: 5 });
    await p.run('location.reload()');
    await look('start', is('start-continue'));
    await click('start-continue');
    await look('eksploracja', `${mode('explore')} && ${quiet}`);
    await open('dziennik', 'tool-journal', 'journal');
    await p.wait('zamknięty dziennik', sheet(''));
    await click('tool-menu');
    await look('menu', sheet('menu'));
    await open('ustawienia', 'menu-settings', 'settings');
    await p.wait('menu', sheet('menu'));
    await click('sheet-close');
    await p.wait('zamknięte menu', sheet(''));
    await click('aim-use-unlock-krata');
    await look('karta', is('card-roll'));
    await click('card-close');
    await act({ type: 'march', unit: 'bran', to: [3, 1] });
    await act({ type: 'talk', unit: 'bran', to: 'wit' });
    await look('rozmowa', is('choice-0'));
    await click('choice-0');
    await look('rozmowa-karta', is('card-roll'));
    await act({ type: 'choose', choice: 1 });
    await p.wait('koniec rozmowy', `${IDLE} && ${mode('explore')}`, 60000);
    await click('aim-use-unlock-krata');
    await click('card-roll');
    await look('wynik', is('card-result'));
    await act({ type: 'torch', unit: 'bran', lit: true });
    await tool('direct', { effects: [{ type: 'open', prop: 'krata' }] });
    await act({ type: 'march', unit: 'bran', to: [7, 4] });
    await tool('direct', { effects: [{ type: 'rouse', unit: 'stroz' }] });
    await p.wait('walka', `${IDLE} && ${mode('battle')} && ${is('act-end')}`, 60000);
    await p.run("document.getElementById('card-close')?.click()");
    await look('walka', `${mode('battle')} && ${is('act-end')} && !${is('card-box')} && ${quiet}`);
    await p.run("[...document.querySelectorAll('#targets button')].find(b => b.id.startsWith('aim-attack') && b.dataset.do).click()");
    await look('walka-karta', is('card-box'));
    // Każdy bohater ma inne czynności, więc pasek układa się inaczej.
    for (const [now, next] of [['bran', 'ilsa'], ['ilsa', 'mira']]) {
      await act({ type: 'end_turn', unit: now });
      await look(`walka-${next}`, `${mode('battle')} && !${is('card-box')} && document.querySelector('.hero.now')?.id === 'hero-${next}' && ${is('act-end')}`);
    }
    await tool('direct', { effects: [{ type: 'stand_down', unit: 'stroz' }] });
    await until('schody', async () => /Kaplica/.test(await act({ type: 'use', unit: 'bran', thing: 'schody', verb: 'go' })) || (await act({ type: 'march', unit: 'bran', to: [11, 2] }), false));
    await look('kaplica', mode('camp'));
    await act({ type: 'use', unit: 'bran', thing: 'oltarz', verb: 'search' });
    await act({ type: 'march', unit: 'bran', to: [4, 2] });
    await act({ type: 'use', unit: 'bran', thing: 'oltarz', verb: 'search' });
    await look('zakonczenie', mode('over'));
  } catch (error) {
    if (out) await p.shot(join(out, 'blad.png'));
    throw error;
  } finally { await browser.close(); }
  for (const line of wrong) console.error(line);
  if (wrong.length) throw new Error(`usterki układu: ${wrong.length}`);
  console.log('ok  każdy przycisk dostaje dotknięcie, a obszary nie nachodzą na siebie');
} catch (error) {
  console.error(error);
  process.exitCode = 1;
} finally { await clear(); }
process.exit();
