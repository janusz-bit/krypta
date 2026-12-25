// Dokumenty prowadzą agentów, więc nieaktualny odnośnik kosztuje tyle co błąd w kodzie. Sprawdza odnośniki,
// umiejętności i backlog. Uruchomienie: node testy/dokumenty.mjs [KATALOG]
import { existsSync, lstatSync, readdirSync, readFileSync, realpathSync } from 'node:fs';
import { basename, dirname, join, relative, resolve } from 'node:path';

const root = resolve(process.argv[2] ?? '.');
const problems = [];
const read = path => readFileSync(join(root, path), 'utf8');
const list = path => (existsSync(join(root, path)) ? readdirSync(join(root, path)).sort() : []);
const complain = (path, why) => problems.push(`${path}: ${why}`);

const SKILLS = '.agents/skills';
const skills = list(SKILLS);
const guides = ['AGENTS.md', ...skills.map(name => `${SKILLS}/${name}/SKILL.md`)].filter(path => existsSync(join(root, path)));
const documents = [...new Set([...guides, 'README.md', 'TODO.md', ...list('docs').filter(name => name.endsWith('.md')).map(name => `docs/${name}`)])]
  .filter(path => existsSync(join(root, path)));

/** Treść bez bloków kodu: w nich są przykłady, a nie odnośniki. */
const prose = text => text.replace(/^```[\s\S]*?^```/gm, '');

/** Kotwica nagłówka tak, jak robi ją GitHub. */
const anchor = heading => heading.trim().toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, '').replace(/\s/g, '-');
const anchors = path => [...prose(read(path)).matchAll(/^#+ (.+)$/gm)].map(([, heading]) => anchor(heading));

for (const path of documents) {
  for (const [, target] of prose(read(path)).matchAll(/\]\(([^)\s]+)\)/g)) {
    if (/^[a-z]+:/.test(target)) continue;
    const [file, mark] = target.split('#');
    const place = file ? relative(root, resolve(root, dirname(path), file)) : path;
    if (!existsSync(join(root, place))) complain(path, `odnośnik donikąd: ${target}`);
    else if (mark && place.endsWith('.md') && !anchors(place).includes(decodeURIComponent(mark))) complain(path, `nie ma nagłówka: ${target}`);
  }
}

// Przewodniki dla agentów nie mogą wskazywać plików, których nie ma. Specyfikacje mogą: opisują też to, co dopiero powstanie.
// Katalog pakietu, który dopiero powstaje, stoi w tabeli architektury.
const packages = existsSync(join(root, 'docs/architektura.md')) ? [...read('docs/architektura.md').matchAll(/^\| `([\w/-]+\/)` \|/gm)].map(([, name]) => name) : [];
for (const path of guides) {
  for (const [, name] of prose(read(path)).matchAll(/`([\w.-]+(?:\/[\w.-]+)*\/|[\w.-]+(?:\/[\w.-]+)+\.\w+)`/g)) {
    if (packages.includes(name)) continue;
    if (!existsSync(join(root, name)) && !existsSync(join(root, dirname(path), name))) complain(path, `nie ma ścieżki \`${name}\``);
  }
}

const main = existsSync(join(root, 'AGENTS.md')) ? read('AGENTS.md') : '';
if (!main) complain('AGENTS.md', 'brakuje pliku');
for (const name of list('docs')) {
  if (name.endsWith('.md') && !main.includes(`docs/${name}`)) complain('AGENTS.md', `nie wymienia docs/${name}`);
}
if (!existsSync(join(root, 'CLAUDE.md')) || realpathSync(join(root, 'CLAUDE.md')) !== realpathSync(join(root, 'AGENTS.md'))) {
  complain('CLAUDE.md', 'ma być dowiązaniem do AGENTS.md');
}

for (const name of skills) {
  const path = `${SKILLS}/${name}/SKILL.md`;
  if (!existsSync(join(root, path))) { complain(`${SKILLS}/${name}`, 'brakuje SKILL.md'); continue; }
  const head = read(path).match(/^---\nname: (.+)\ndescription: (.*)\n((?: {2}.*\n)*)---\n/);
  if (!head) { complain(path, 'nagłówek ma mieć tylko `name` i `description`'); continue; }
  const [, id, first, rest] = head;
  if (id !== name || !/^[a-z0-9]+(-[a-z0-9]+)*$/.test(id) || id.length > 64) complain(path, `nazwa \`${id}\` ma być nazwą katalogu`);
  // Dwukropek ze spacją w zwykłym wierszu to dla YAML-a następne pole, więc opis idzie blokiem.
  if (first !== '>-') complain(path, 'opis zapisz blokiem `>-`');
  const description = rest.replace(/\s+/g, ' ').trim();
  if (description.length < 80 || description.length > 1024) complain(path, `opis ma ${description.length} znaków, a ma mieć 80-1024`);
  if (!main.includes(`\`${name}\``)) complain('AGENTS.md', `nie wymienia umiejętności ${name}`);
}
const linked = list('.claude/skills');
for (const name of new Set([...skills, ...linked])) {
  const link = join(root, '.claude/skills', name);
  const right = linked.includes(name) && skills.includes(name) && lstatSync(link).isSymbolicLink() && existsSync(link)
    && realpathSync(link) === realpathSync(join(root, SKILLS, name));
  if (!right) complain(`.claude/skills/${name}`, `ma być dowiązaniem do ${SKILLS}/${name}`);
}

// Po tych polach orkiestrator wybiera, co może iść równolegle, więc literówka w tytule zatrzymałaby pozycję na zawsze.
if (existsSync(join(root, 'TODO.md'))) {
  const backlog = read('TODO.md').split(/^## Backlog$/m)[1];
  if (backlog === undefined) complain('TODO.md', 'nie ma nagłówka `## Backlog`');
  const items = (backlog ?? '').split(/^- /m).slice(1).map(text => ({ title: text.match(/^\*\*(.+?)\*\*/)?.[1], text }));
  const titles = items.map(item => item.title);
  items.forEach(({ title, text }, at) => {
    if (!title) { complain('TODO.md', `pozycja ${at + 1} nie ma tytułu`); return; }
    if (titles.indexOf(title) !== at) complain('TODO.md', `powtórzony tytuł „${title}”`);
    for (const field of ['Scope', 'Requires', 'Problem', 'Done when', 'Tests', 'Model']) {
      if (!new RegExp(`^  - \\*\\*${field}:\\*\\* \\S`, 'm').test(text)) complain('TODO.md', `„${title}” nie ma pola ${field}`);
    }
    const needs = text.match(/^  - \*\*Requires:\*\* (.+)$/m)?.[1] ?? '–';
    if (needs === '–' || needs === 'wszystkie pozycje powyżej') return;
    for (const need of needs.split('; ')) {
      const where = titles.indexOf(need);
      if (where < 0) complain('TODO.md', `„${title}” czeka na „${need}”, a takiej pozycji nie ma`);
      else if (where >= at) complain('TODO.md', `„${title}” czeka na pozycję, która stoi niżej: „${need}”`);
    }
  });
}

for (const problem of problems) console.error(problem);
console.log(`${basename(root)}: ${documents.length} dokumentów, ${skills.length} umiejętności, uwagi: ${problems.length}`);
process.exitCode = problems.length ? 1 : 0;
