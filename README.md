# Jade

What you are looking at, for [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.3 in Rust, mod API 0.2): a tooltip at the top of the screen for the block or entity under the crosshair. A native mod, in English, French and Arabic; in a right-to-left language the box mirrors (icon on the right, lines and item rows from the right).

## Screenshots

| Block | Crop growth | Furnace |
| --- | --- | --- |
| ![A grass block with its name and mod](docs/screenshots/block.png) | ![Wheat with its growth percentage](docs/screenshots/crop-growth.png) | ![A furnace with its cooking progress](docs/screenshots/furnace.png) |

A villager's trades (in Arabic the box mirrors, so the arrows point left; the used-up bread trade's arrow is red):

![A farmer's six trades as icons in the tooltip](docs/screenshots/villager-trades-ar.png)

## What it shows

Every block has a box, as in the original Jade: plain dirt, sand and stone too, with the mod's name ("Minecraft" for the game's own things). Air and fluids show none.

- **Block**: icon, name (in the game's language), the mod it comes from, and depending on the block:
  - crop growth (wheat, carrots, potatoes, beetroots, melon and pumpkin stems, cocoa, nether wart, sweet berries, torchflower, pitcher plant, and any modded crop with an `age` property): "Growth: 57%" or "Mature";
  - honey level and bee count of a hive, compost level, respawn anchor charges, farmland moisture, turtle and sniffer egg hatching, cake slices left;
  - redstone: power (wire, daylight detector, target, sculk sensors, weighted pressure plates), repeater delay, comparator mode, lever state;
  - a note block's note and instrument, a jukebox's disc, a spawner's mob;
  - a container's contents (chest, barrel, hopper, furnace, campfire…), merged by item, up to 18 icons with counts; "Unopened loot" for a structure chest never opened; nothing for a locked container;
  - cooking progress of a furnace, smoker or blast furnace, brewing progress of a brewing stand;
  - at the end of the name line, the tools that harvest the block, as the original Jade shows them: the lowest tier of each kind that is correct (a wooden pickaxe for stone, an iron one for diamond ore, a shovel for dirt, a hoe for leaves), and for a block that needs a tool a green ✔ or a red ✕ for the tool in your hand (not in creative mode);
  - while you mine, "Needs the right tool" when the tool in your hand (after [Hands](https://github.com/ameliiom/hands) swaps one in) gets no drops;
  - a progress bar while mining.
- **Entity**: name, health as the HUD's own hearts (rows of ten; a mob with more than twenty hearts shows one heart and 18 / 20), the mod it comes from, and depending on the entity (a player shows the name only: their health is in Team's cards):
  - animals: time until adulthood, until they can breed again, love mode, next egg (chickens);
  - tamed animals: owner;
  - horses, donkeys, mules, llamas: speed (blocks/s), jump height (blocks), llama strength;
  - villagers: level (and profession when the name doesn't already say it), and their first 6 trades as icons, one row each: cost (one or two) → result with counts, a red arrow when out of stock (a villager nobody has traded with has none yet); a zombie villager being cured: time left;
  - active effects (name, level, duration);
  - item frame: the item it holds; primed TNT: time until it explodes.

**Numpad 0** shows or hides the tooltip (rebindable in Options > Controls).

## Settings

**Options > Mods > Jade > Config**: position (top centre, left, right), size (0.5 to 2), and one toggle per kind of information.

Health, animal, villager and horse data, trades, effects, contents and furnace/brewing progress are known only to the server: the mod asks for them a few times per second, for a target within 24 blocks. On a server without this mod the tooltip still works, without those lines.

## Install

Needs [Kit](https://github.com/ameliiom/kit) 0.1 or later, the shared code of these mods, installed the same way (`kit.hmod`, `mod.kit:true`).

1. Copy `jade.hmod` into `%APPDATA%\horizon\horizon-native-mods\`.
2. Add the line `mod.jade:true` to `%APPDATA%\horizon\horizon-mods.txt`.
3. Build: in the launcher's Mods page press **Build**, or run `horizon-launcher native-build --instance horizon --trust-native-code`. A native mod runs with your rights: install it only from a source you trust.
4. Play.

Built for Horizon Nightly `f037744` (2026-11-21).

## Build

```powershell
cargo horizon-mod build
```

The source package is `target\horizon-mod\jade.hmod`; the launcher compiles it (step 3 above).

## Licence and credits

CC BY-NC-SA 4.0 (see [LICENSE](LICENSE) and [NOTICE](NOTICE)): non-commercial use only. Adapted from [Jade](https://github.com/Snownee/Jade) by Snownee and contributors and from [jade-horizon](https://github.com/Pierddev/jade-horizon) by Pierddev. No Minecraft assets or data are included. Not affiliated with Snownee, Pierddev or the Horizon project.

## Craftorio fork

This is the Craftorio fork of [ameliiom/jade](https://github.com/ameliiom/jade) 0.4.3 (remote `upstream`). It builds against our Horizon fork (`craftorio/horizon`, commit in `HORIZON_COMMIT`) and uses our checkout of Kit (`../horizon-ameliiom-kit`). The licence (CC BY-NC-SA 4.0: non-commercial use only) and the credits stay as they are. Besides the pins, the Cargo target and the paths, the fork changes:

- **The box looks like the original Jade's** default theme (`jade:dark`): a dark panel at 70 % opacity, a 1 px outer line with cut corners and a light border that fades from top to bottom, 4 px from the edge to the content (`src/frame.rs`). **Options > Mods > Jade > Config > Look** brings back the game's own tooltip panel.
- **The block icon spans the name and the mod's name**: 18 px beside two or more lines (16 px beside one), 3 px from the text, as the original draws it.
- **Container contents**: rows of nine, up to four rows; a container with more items ends in a "+N" cell. The box always grows to hold all lines and rows.
- **A placed backpack shows what is inside it**, not its own icon: a block entity that keeps its own item (Sophisticated-style backpacks, our Craftorio Backpacks) is opened, from `minecraft:custom_data` → `inventory` or from `minecraft:container` (`src/nested.rs`). The client asks the server about every mod block, because its block table says a placed backpack has no block entity.
- **Icons for blocks without an item of their own** (`src/icon.rs`): the mod API has the block's item (`Block.asItem`) but not its pick-block item, so crops, bushes and potted plants had no icon. Now the icon is the item that plants the block, else the first item that exists among the usual seed and produce names (`tomato_seeds` for Gourmet's tomatoes, `coffee_beans` for Respite's coffee bush, `poppy` for a potted poppy). Wheat and beetroots show their produce, as the original's `CropProgressProvider` does.
- **No missing-texture icon** (`src/icon.rs`): an item is an icon only when its item model (`assets/<ns>/items/<path>.json`) is in the client's resources. A mod block that stands in for a vanilla one shows the item of the block it replaces (Lootr's `lootr_chest` shows a chest, `lootr_shulker` a shulker box); with none, no icon is drawn.
- **Russian and Ukrainian** translations.
- **Every block has a box**, as in the original Jade (upstream showed none for a block with only a name, as dirt or sand, and no "Minecraft" line).
- **The harvest tools** at the end of the name line, with ✔ or ✕, as the original's `HarvestToolProvider` (`src/harvest.rs`).
- A block has the name and the icon of its state, when a mod gives them (`src/look.rs`): the translation `block.<ns>.<path>.<property>.<value>`. A block in the tag `c:upper_halves` is named as the one below it.

These changes are kept in small commits, so `upstream` still merges; the icon and contents fixes are general and can be offered to ameliiom.
