// Przygotowuje katalog assets/ z darmowych paczek. Potrzebne tylko przy zmianie modeli:
//   cd tools && npm install && node assets.mjs <katalog z klonami repozytoriów KayKit-Game-Assets>
//
// Ładowarka glTF w Bevy 0.20 nie zna kwantyzacji ani WebP, dlatego zostają zwykłe liczby i PNG.
import { readFileSync, writeFileSync } from 'node:fs';
import { NodeIO } from '@gltf-transform/core';
import { ALL_EXTENSIONS } from '@gltf-transform/extensions';
import { clearNodeTransform, dedup, mergeDocuments, prune, resample, textureCompress, unpartition } from '@gltf-transform/functions';
import sharp from 'sharp';

const root = process.argv[2];
if (!root) throw new Error('Podaj katalog z repozytoriami KayKit.');
const out = '../assets';
const io = new NodeIO().registerExtensions(ALL_EXTENSIONS);

const heroes = `${root}/KayKit-Character-Pack-Adventures-1.0/addons/kaykit_character_pack_adventures`;
const bones = `${root}/KayKit-Character-Pack-Skeletons-1.0/addons/kaykit_character_pack_skeletons`;
const dungeon = `${root}/KayKit-Dungeon-Remastered-1.0/addons/kaykit_dungeon_remastered/Assets/gltf`;

/** Wysokość ścian w grze. Wyższe zasłaniałyby postacie. */
const CUT = 1.25;

// --- Postacie -------------------------------------------------------------------

const clips = { idle: 'Idle', run: 'Running_A', hit: 'Hit_A', death: 'Death_A', cast: 'Spellcast_Raise' };
const undead = { ...clips, death: 'Death_C_Skeletons', spawn: 'Spawn_Ground_Skeletons' };
const characters = {
  fighter: {
    file: `${heroes}/Characters/gltf/Knight.glb`,
    drop: ['1H_Sword_Offhand', 'Badge_Shield', 'Round_Shield', 'Spike_Shield', '2H_Sword'],
    clips: { ...clips, melee: '1H_Melee_Attack_Slice_Diagonal', shoot: 'Throw' },
    portrait: [`${heroes}/Samples/knight.png`, 0.416, 0.35, 0.155],
  },
  wizard: {
    file: `${heroes}/Characters/gltf/Mage.glb`,
    drop: ['Spellbook', 'Spellbook_open', '1H_Wand'],
    clips: { ...clips, melee: '2H_Melee_Attack_Slice', shoot: 'Spellcast_Shoot' },
    portrait: [`${heroes}/Samples/mage.png`, 0.42, 0.355, 0.19],
  },
  skeleton: {
    file: `${bones}/Characters/gltf/Skeleton_Minion.glb`,
    hold: { 'handslot.r': 'Skeleton_Blade' },
    clips: { ...undead, idle: 'Idle_Combat', melee: '1H_Melee_Attack_Chop', shoot: '1H_Ranged_Shoot' },
    portrait: [`${bones}/Samples/minion.png`, 0.617, 0.4, 0.14],
  },
  skeleton_archer: {
    file: `${bones}/Characters/gltf/Skeleton_Rogue.glb`,
    hold: { 'handslot.r': 'Skeleton_Crossbow' },
    clips: { ...undead, melee: '1H_Melee_Attack_Stab', shoot: '2H_Ranged_Shoot' },
    portrait: [`${bones}/Samples/rogue.png`, 0.6, 0.39, 0.15],
  },
  skeleton_mage: {
    file: `${bones}/Characters/gltf/Skeleton_Mage.glb`,
    hold: { 'handslot.r': 'Skeleton_Staff' },
    clips: { ...undead, melee: '2H_Melee_Attack_Slice', shoot: 'Spellcast_Shoot' },
    portrait: [`${bones}/Samples/mage.png`, 0.614, 0.36, 0.18],
  },
  skeleton_captain: {
    file: `${bones}/Characters/gltf/Skeleton_Warrior.glb`,
    hold: { 'handslot.r': 'Skeleton_Axe', 'handslot.l': 'Skeleton_Shield_Large_A' },
    clips: { ...undead, idle: 'Idle_Combat', melee: '1H_Melee_Attack_Chop', shoot: 'Throw' },
    portrait: [`${bones}/Samples/warrior.png`, 0.638, 0.35, 0.165],
  },
};

for (const [name, spec] of Object.entries(characters)) {
  const doc = await io.read(spec.file);
  const node = (id) => doc.getRoot().listNodes().find((n) => n.getName() === id) ?? fail(`${name}: brak węzła ${id}`);
  for (const id of spec.drop ?? []) node(id).dispose();
  for (const [slot, item] of Object.entries(spec.hold ?? {})) {
    const hand = node(slot);
    mergeDocuments(doc, await io.read(`${bones}/Assets/gltf/${item}.gltf`));
    const extra = doc.getRoot().listScenes()[1];
    for (const child of extra.listChildren()) hand.addChild(child);
    extra.dispose();
  }
  const found = new Map(doc.getRoot().listAnimations().map((clip) => [clip.getName(), clip]));
  const kept = Object.entries(spec.clips).map(([to, from]) => (found.get(from) ?? fail(`${name}: brak animacji ${from}`)).setName(to));
  for (const clip of found.values()) {
    if (kept.includes(clip)) continue;
    // Samo clip.dispose() zostawia próbniki, a z nimi dane wszystkich klatek.
    for (const part of [...clip.listChannels(), ...clip.listSamplers(), clip]) part.dispose();
  }
  await doc.transform(unpartition(), dedup(), resample(), prune(), textureCompress({ encoder: sharp, targetFormat: 'png', resize: [512, 512] }));
  await io.write(`${out}/models/${name}.glb`, doc);

  const [file, x, y, size] = spec.portrait;
  const { width, height } = await sharp(file).metadata();
  const side = Math.round(size * width);
  await sharp(file)
    .extract({ left: Math.round(x * width - side / 2), top: Math.round(y * height - side / 2), width: side, height: Math.round(side * 1.2) })
    .resize(160, 192)
    .png({ palette: true })
    .toFile(`${out}/ui/${name}.png`);
}

// --- Plansza --------------------------------------------------------------------

const pieces = {
  wall: 'wall_half', floor: 'floor_tile_small', floor_worn: 'floor_tile_small_broken_A', floor_cracked: 'floor_tile_small_broken_B',
  floor_weeds: 'floor_tile_small_weeds_A', rubble: 'floor_tile_large_rocks',
  crates: 'crates_stacked', barrel: 'barrel_large', box: 'box_large', torch: 'torch_mounted',
};
const board = await io.read(`${dungeon}/${pieces.wall}.gltf.glb`);
for (const file of Object.values(pieces).slice(1)) {
  mergeDocuments(board, await io.read(`${dungeon}/${file}.gltf.glb`));
  const [target, extra] = board.getRoot().listScenes();
  for (const child of extra.listChildren()) target.addChild(child);
  extra.dispose();
}
const nodes = board.getRoot().listScenes()[0].listChildren();
for (const [i, name] of Object.keys(pieces).entries()) {
  if (!nodes[i].getMesh() || nodes[i].listChildren().length) fail(`${name}: spodziewałem się pojedynczej siatki`);
  clearNodeTransform(nodes[i]);
  nodes[i].setName(name).getMesh().setName(name);
}
cut(nodes[0].getMesh().listPrimitives()[0], CUT);

// Cała plansza używa jednej tekstury, więc gra wczytuje ją raz, osobno.
const texture = board.getRoot().listTextures()[0];
await sharp(texture.getImage()).png({ palette: true }).toFile(`${out}/models/dungeon.png`);
for (const m of board.getRoot().listMaterials()) m.setBaseColorTexture(null);
await board.transform(unpartition(), dedup(), prune({ keepAttributes: true }));
await io.write(`${out}/models/dungeon.glb`, board);

/** Obcina siatkę na wysokości `top`: trójkąty na granicy dzieli, a te nad nią usuwa. */
function cut(prim, top) {
  const semantics = prim.listSemantics();
  const read = (i) => Object.fromEntries(semantics.map((s) => [s, prim.getAttribute(s).getElement(i, [])]));
  const mix = (a, b, t) => Object.fromEntries(semantics.map((s) => [s, a[s].map((v, k) => v + (b[s][k] - v) * t)]));
  const index = prim.getIndices();
  const vertices = [];
  for (let i = 0; i < index.getCount(); i += 3) {
    const corners = [0, 1, 2].map((k) => read(index.getScalar(i + k)));
    const kept = corners.flatMap((a, k) => {
      const b = corners[(k + 1) % 3];
      const [ya, yb] = [a.POSITION[1], b.POSITION[1]];
      const crossing = ya <= top !== yb <= top ? [mix(a, b, (top - ya) / (yb - ya))] : [];
      return ya <= top ? [a, ...crossing] : crossing;
    });
    for (let k = 1; k + 1 < kept.length; k++) vertices.push(kept[0], kept[k], kept[k + 1]);
  }
  for (const s of semantics) prim.getAttribute(s).setNormalized(false).setArray(new Float32Array(vertices.flatMap((v) => v[s])));
  index.setArray(Uint16Array.from(vertices.keys()));
}

// --- Ikony ------------------------------------------------------------------------

const { icons } = JSON.parse(readFileSync('node_modules/@iconify-json/game-icons/icons.json', 'utf8'));
const picked = {
  longsword: 'broadsword', javelin: 'thrown-spear', fire_bolt: 'fire-ray', quarterstaff: 'wizard-staff', shatter: 'sonic-shout',
  dash: 'sprint', end_turn: 'candle-flame', missions: 'scroll-unfurled', log: 'quill-ink',
};
for (const [name, id] of Object.entries(picked)) {
  const body = (icons[id] ?? fail(`brak ikony ${id}`)).body.replaceAll('currentColor', '#fff');
  await draw(name, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512">${body}</svg>`, 64, 64);
}
const flame = '<path fill="#fff" d="M10 0C16 9 20 14 20 20a10 10 0 0 1-20 0C0 14 4 9 10 0Z"/>';
await draw('flame', `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 30">${flame}</svg>`, 40, 60);

function draw(name, svg, width, height) {
  return sharp(Buffer.from(svg), { density: 300 }).resize(width, height).png().toFile(`${out}/ui/${name}.png`);
}

writeFileSync(`${out}/ZRODLA.md`, `# Źródła zasobów

- Modele, tekstury i portrety: KayKit (Kay Lousberg, www.kaylousberg.com), CC0.
- Ikony: Lorc (game-icons.net), [CC BY 3.0](https://creativecommons.org/licenses/by/3.0), zamienione na PNG. `flame.png` jest własna.
- Kroje Alegreya Sans i Alegreya Sans SC: Juan Pablo del Peral, Huerta Tipográfica, SIL OFL 1.1 (\`fonts/OFL.txt\`).
`);

function fail(message) {
  throw new Error(message);
}
