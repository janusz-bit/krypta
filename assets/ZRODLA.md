# Źródła zasobów

## Modele 3D, tekstury i portrety

- **KayKit** (Kay Lousberg, www.kaylousberg.com), [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/):
  - `KayKit-Character-Pack-Adventures-1.0` (`Knight.glb`, `Mage.glb`, `Rogue.glb`, `Barbarian.glb` bez kaptura i broni, portret `rogue.png` z `Samples/rogue.png`; portret `villager.png` wyrenderowany z modelu bez kaptura przez `tools/preview.blood`)
  - `KayKit-Character-Pack-Skeletons-1.0` (`Skeleton_Minion.glb`, `Skeleton_Rogue.glb`, `Skeleton_Mage.glb`, `Skeleton_Warrior.glb` oraz bronie `Skeleton_Blade`, `Skeleton_Crossbow`, `Skeleton_Staff`, `Skeleton_Axe`, `Skeleton_Shield_Large_A`)
  - `KayKit-Dungeon-Remastered-1.0` (ściana, podłogi, gruz, skrzynie, beczka, skrzynka, pochodnia, drzwi, kufer, schody w górę oraz `dungeon_texture.png`)
  - `KayKit-Halloween-Bits-1.0` (`coffin.gltf`, `shrine_candles.gltf`, `gravestone.gltf` oraz `halloweenbits_texture.png`)
  - Rdzeń ściany (`wall_core`), znicz (`brazier_unlit`/`brazier_lit`), dźwignia (`lever`), schody w dół (`stairs_down`), pajęczyna (`web`), plama oliwy (`oil`) i płomień (`flame`) w `board.kmod` to proste siatki własne w `tools/props.blood` z paletą KayKit.
- Odtworzenie modeli, tekstur (≤ 512×512) i portretów: `blood run --release krypta.tools.assets.main -- <KATALOG_Z_KLONAMI_KAYKIT> assets`.

## Ikony UI (64×64, białe na przezroczystym)

Źródło: [game-icons.net](https://game-icons.net) (repozytorium `github.com/game-icons/icons`), [CC BY 3.0](https://creativecommons.org/licenses/by/3.0).
Odtworzenie: z pliku `<autor>/<ikona>.svg` usunąć czarne tło (`<path d="M0 0h512v512H0z"/>`) i zrasteryzować białe ścieżki (`#fff`) do PNG 64×64 RGBA z przezroczystym tłem.

| Plik w `assets/ui/` | Autor (CC BY 3.0) | Ikona w `game-icons` |
|---|---|---|
| `longsword.png` | Lorc (http://lorcblog.blogspot.com) | `lorc/broadsword` |
| `javelin.png` | Lorc | `lorc/thrown-spear` |
| `fire_bolt.png` | Lorc | `lorc/fire-ray` |
| `quarterstaff.png` | Lorc | `lorc/wizard-staff` |
| `shatter.png` | Lorc | `lorc/sonic-shout` |
| `dash.png` | Lorc | `lorc/sprint` |
| `end_turn.png` | Lorc | `lorc/candle-flame` |
| `missions.png` | Lorc | `lorc/scroll-unfurled` |
| `log.png` | Lorc | `lorc/quill-ink` |
| `pebble.png` | Lorc | `lorc/rock` |
| `short_rest.png` | Lorc | `lorc/campfire` |
| `trick.png` | Lorc | `lorc/cloak-dagger` |
| `talent.png` | Lorc | `lorc/beveled-star` |
| `spark.png` | Lorc | `lorc/comet-spark` |
| `candle.png` | Lorc | `lorc/candle-holder` |
| `hood.png` | Lorc | `lorc/hood` |
| `lock.png` | Lorc | `lorc/padlock` |
| `settings.png` | Lorc | `lorc/cog` |
| `dagger.png` | Lorc | `lorc/plain-dagger` |
| `thrown_knife.png` | Lorc | `lorc/flying-dagger` |
| `together.png` | Delapouite (http://delapouite.com) | `delapouite/three-friends` |
| `apart.png` | Delapouite | `delapouite/person` |
| `torch.png` | Delapouite | `delapouite/torch` |
| `long_rest.png` | Delapouite | `delapouite/night-sleep` |
| `shove.png` | Delapouite | `delapouite/push` |
| `help.png` | Delapouite | `delapouite/shaking-hands` |
| `raise.png` | Delapouite | `delapouite/healing` |
| `stairs.png` | Delapouite | `delapouite/stairs` |
| `talk.png` | Delapouite | `delapouite/chat-bubble` |
| `asleep.png` | Delapouite | `delapouite/eyelashes` |
| `watching.png` | Delapouite | `delapouite/eye-target` |
| `wary.png` | Delapouite | `delapouite/human-ear` |

`flame.png` jest własna.

## Kroje pisma

- Kroje Alegreya Sans i Alegreya Sans SC: Juan Pablo del Peral, Huerta Tipográfica, SIL OFL 1.1 (`fonts/OFL.txt`).
