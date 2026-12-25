// Zrzuty najważniejszych ekranów w pięciu rozmiarach, wszystkie z jednej gry przy wspólnym stole.
// Uruchomienie: node testy/ekrany.mjs KATALOG [--gotowe DIST]
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { launch, until } from './przegladarka.mjs';
import { clear, MISSION, prepare, startServer, table, tool } from './stol.mjs';

const out = process.argv[2];
const SIZES = [[1440, 900], [1024, 768], [768, 1024], [390, 844], [844, 390]];
const IDLE = "'ready' in document.body.dataset && !['data-busy', 'data-moving'].some(mark => document.documentElement.hasAttribute(mark))";
const act = action => tool('act', { action });

try {
  mkdirSync(out, { recursive: true });
  const at = process.argv.indexOf('--gotowe');
  await prepare(at > 0 ? process.argv[at + 1] : null);
  await startServer();
  const browser = await launch();
  const pages = [];
  /// Czeka, aż każda karta pokaże to, co mówi `code`, i robi jej zrzut.
  const shoot = async (name, code) => {
    for (const p of pages) {
      await p.run('new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)))');
      await p.wait(name, `${IDLE} && (${code})`, 120000);
      await p.shot(join(out, `${name}-${p.width}x${p.height}.png`));
      if (p.errors.length) throw new Error(p.errors.join('\n'));
    }
    console.log(`ok  ${name}`);
  };
  const each = code => Promise.all(pages.map(p => p.run(code)));
  const mode = name => `document.documentElement.dataset.mode === '${name}'`;
  try {
    for (const [width, height] of SIZES) {
      const p = await browser.page({ width, height, touch: Math.min(width, height) < 500 });
      pages.push(p);
      await p.open(table());
    }
    await shoot('start-pusty', "!!document.getElementById('start-new')");
    await tool('start_mission', { id: MISSION, seed: 5 });
    await each('location.reload()');
    await shoot('start', "!!document.getElementById('start-continue')");
    await each("document.getElementById('start-continue').click()");
    await shoot('eksploracja', `${mode('explore')} && !document.getElementById('bubble').textContent`);
    await each("[...document.querySelectorAll('#targets button')].find(b => b.id === 'aim-use-unlock-krata').click()");
    await shoot('karta', "!!document.getElementById('card-roll')");
    await each("document.getElementById('card-close').click()");
    await act({ type: 'march', unit: 'bran', to: [3, 1] });
    await act({ type: 'talk', unit: 'bran', to: 'wit' });
    await shoot('rozmowa', "!!document.getElementById('choice-0')");
    await each("document.getElementById('choice-0').click()");
    await shoot('rozmowa-karta', "!!document.getElementById('card-roll')");
    await act({ type: 'choose', choice: 1 });
    await act({ type: 'torch', unit: 'bran', lit: true });
    await tool('direct', { effects: [{ type: 'open', prop: 'krata' }] });
    await act({ type: 'march', unit: 'bran', to: [7, 4] });
    await tool('direct', { effects: [{ type: 'rouse', unit: 'stroz' }] });
    await shoot('walka', `${mode('battle')} && !!document.getElementById('act-end') && !document.getElementById('bubble').textContent`);
    await each("[...document.querySelectorAll('#targets button')].find(b => b.id.startsWith('aim-attack') && b.dataset.do)?.click()");
    await shoot('walka-karta', "!!document.getElementById('card-box')");
    await tool('direct', { effects: [{ type: 'stand_down', unit: 'stroz' }] });
    await until('schody', async () => /Kaplica/.test(await act({ type: 'use', unit: 'bran', thing: 'schody', verb: 'go' })) || (await act({ type: 'march', unit: 'bran', to: [11, 2] }), false));
    await shoot('kaplica', mode('camp'));
    await act({ type: 'use', unit: 'bran', thing: 'oltarz', verb: 'search' });
    await act({ type: 'march', unit: 'bran', to: [4, 2] });
    await act({ type: 'use', unit: 'bran', thing: 'oltarz', verb: 'search' });
    await shoot('zakonczenie', mode('over'));
  } catch (error) {
    for (const p of pages) await p.shot(join(out, `blad-${p.width}x${p.height}.png`));
    throw error;
  } finally { await browser.close(); }
} catch (error) {
  console.error(error);
  process.exitCode = 1;
} finally { await clear(); }
process.exit();
