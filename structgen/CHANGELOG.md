# Changelog

## 0.4.6 - 2026-12-15

### Changed

- Builds against Weft v26.12.2.

## 0.4.5 - 2026-12-11

### Changed

- Builds against Weft v26.12.1. Base renamed its stone to limestone, so plinths, streets and paving are cobbled limestone and limestone bricks, and white infill and sailcloth are white wool.

## 0.4.4 - 2026-11-28

### Changed

- Builds against Weft v26.11.8.

## 0.4.3 - 2026-11-22

### Changed

- Built for Weft 26.11.7.
- Settlements also grow in the base game's new open biomes: hills, lavender fields and the
  tallgrass and clover meadows.
- The showcase film flies where seed 42 puts its settlements in Weft 26.11.7: a hamlet, a
  village and a town, one after the other on a flight east.

### Fixed

- Towns are found again on the new terrain, about as often as in Weft 26.11.6: a town is tried
  in every square of open land, not every other one.

## 0.4.2 - 2026-11-20

### Changed

- Built for Weft 26.11.6.

### Fixed

- The mod loads in Weft 26.11.6: the beds of its buildings no longer fill their head's cell
  with `core:covered`, a block that release dropped, which kept the game from loading any mod.

## 0.4.1 - 2026-11-15

### Added

- A building whose bottom layer stands over a cave just under the ground has the gap filled
  with the ground's block, so no paving or yard hangs over air.

### Changed

- Built for Weft 26.11.5.
- Settlements read the water instead of taking base's sea level, 63: no building stands where
  water or ice covers the ground, in any dimension, and dry ground below 63 can be built on.
  Settlements may stand elsewhere at any seed; seed 42's stand where they did.
- The showcase film turns more slowly out of the church and the town hall.

## 0.4.0 - 2026-11-12

### Added

- One or two buildings of each hamlet, village and town have something in their chests: bread,
  apples, wheat, torches, coal, iron, now and then gold or arrows.

### Changed

- Built for Weft 26.11.4, on the engine's own structures: hamlets, villages and towns are
  features of base's overworld, and the buildings are templates in the engine's structure files
  (`assets/structures/*.json`), turned by this mod as before so frames and ladders stay right.
- `/structure` is the engine's command now: `save` takes both corners, `load` takes a template
  (`structgen:hof`, `structgen:hof/right`) or a saved file and places it at a corner,
  `locate structgen:village` finds a settlement. Saved files keep chest contents and mobs.
- The world grows no trees inside a settlement, which the engine keeps them out of.
- The buildings' beds are base's new beds, one block over two cells.
- No more `structgen_api`: another mod uses the engine's templates, palettes and features.
- No more `.wst` files, Structure Wand or structgen `/structure` of its own (`pos1`, `pos2`,
  styles in `load`).
- No more cottages, farms, chapels and mills standing alone in the country.
- The showcase film flies where seed 42 now puts its settlements: a hamlet, a village, a town
  and, over the mountains, a last hamlet.

## 0.3.0 - 2026-11-09

### Added

- A film for the showcase mod, built with `--features showcase`: a flight through seed 42's
  hamlets, villages and town and into some of their houses, tavern, church, town hall and smithy.
- Hamlets, villages and towns laid out afresh each time: a green or market square, roads that
  wind along the ground, buildings facing them, kitchen gardens, small fields and a mill.
  Villages have gravel lanes, a church, a tavern and a smithy; towns have cobbled streets with
  kerbs, a town hall, a guildhall and a coaching inn. `/structure locate town` finds one.
- `.priority(n)` on planned and placed structures: where two would overlap, only the one of
  higher priority stands, so a lone cottage no longer stands in a village's lane.
- `p.replace(from, to, &tag, &block)` on a plan: only blocks the world generates with that tag
  become `block`, such as leaves to air.
- New buildings in one timber-framed style, Hearthwood: cottages, burgher houses, farm
  buildings, mills, inns, smithies, market stalls and hall, a well and a fountain, workyards,
  a guildhall and town hall, chapels and churches. `/structure load` places any of them.
- Material slots: a structure can name a role (`roof/stair`) instead of a block, and the code
  placing it fills the role: `Materials`, `Structure::with_slots`, `.materials(..)` on plans
  and static structures. The settlements give their buildings different roofs and frames this
  way, and `/structure load <name> [turn] [styles]` takes styles such as `brick_roof`.
- `tools/structure-shots.sh` photographs structures in the game, for checking them without
  building them by hand. `--layout` lays several side by side and shoots them together.
- Tiles for village paths and cart tracks and for town streets and squares: straights,
  corners, tees, crossings, ends, slopes, a street lamp, and the pieces where a track meets a
  path, a path a street and a street a square. Styles pave them in gravel or dirt, and in
  cobblestone, stone, brick or sandstone. `/structure load` places them; nothing lays them in
  the world yet.
- Trees and a bush to plant on greens and in orchards: `oak_tree`, `oak_tree_large`,
  `birch_tree`, `fruit_tree`, `bush`. Style `cobble_ground` paves a building's surroundings.
- The `ground` slot takes the ground's own top block wherever a structure generates: grass,
  snow or sand.
- `.biome(..)` takes biome names as well as `#tags`, several apart by spaces and `!` leaving
  one out: `"#forest !base:birch_forest"`. A name no biome has is logged as an error.
- `structgen_api::put_back` undoes a `place_in`.
- `Fit::min_height` and `.min_height(y)` keep a structure off ground lower than `y`, such as
  the bed of a lake.
- Each structure generates as a decoration named like it, so another mod can remove it:
  `r.remove(&Decoration::named("structgen:crofter_cottage"))`.

### Changed

- The hamlet and the buildings that stand alone are the new ones: a draw well with cottages,
  a granary and fields around it, and lone crofter's cottages, farmhouses, wayside chapels and
  post mills. The old cottage, watchtower, well, wheat farm and ruined shrine are gone, and with
  them their names in `/structure load` and `/structure locate`.
- Buildings stand in the grass, not on a pad of gravel.
- Buildings stand only on open plains above sea level, so none lands in a lake or among trees
  cut through it.
- `.wst` files are version 2, with a table of slots; version 1 files no longer load, so a
  structure saved before has to be saved again from a world it stands in. Mods using
  `structgen_api` have to be rebuilt: `place_in` takes the `Materials` to fill slots with.
- The mod is now Structgen: its id is `structgen` and its API crate `structgen_api`, so the
  wand is `structgen:wand` and structures are `structgen:<name>`. Mods using `structures_api`
  switch to `structgen_api`. Where structures stand comes from their names, so in a world made
  before, they turn up in other places in land not yet generated, and the wand has to be taken
  again.
- Built for Weft 26.11.3. Mods using `structgen_api` have to be rebuilt: `template` takes a
  `&'static Template`, `Fit::biome` a `&'static Biomes`, and `place_in` gives back every block
  of each cell it replaced.
- The mod's description opens with a shorter summary, which the Weft mod index also shows.
- For mods using `structgen_api`: block positions are now `Pos` and block states `BlockState`
  instead of `[i32; 3]` and `u32`, in `Plan`, `Structure::place_in`, `Structure::blocks`,
  `Replaced`, `locate` and `Turn::pos`. A box is an `Area` instead of two corners:
  `PlanError::OutsideRegion { what, area }` and `Region::holds(&area)`. All three are
  re-exported from the crate; sizes stay `[i32; 3]` and columns `[i32; 2]`.

### Fixed

- The watchtower's ladder uses the new ladder's states, so the mod loads again.
- Levers, buttons, redstone torches, repeaters and comparators in a turned structure point and
  hang the way the structure turned.
- `/structure undo` puts back everything a cell held, such as the water in a slab or the snow
  on a flower, not only its first block.
- A loaded structure replaces all of a cell, so no water stays behind in a slab it puts there.
