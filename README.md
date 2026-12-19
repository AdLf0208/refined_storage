# Refined Storage for Horizon (slice 18)

A clean-room Rust port of **Refined Storage 2.0.9**
(`refinedmods/refinedstorage2`, MIT), scoped to the **item network core**:

- **Controller**: a network is online when its connected component holds one, with
  a 1,000 FE buffer, four energy levels, and a per-block charge (a network that
  cannot pay does no work and says why) — in the base colour and 15 dyed
  variants (upstream's 16 controller blocks; `light_blue` is the base
  controller's model), every colour the same block entity and buffer, with a
  dye recolouring one in a crafting table;
- **Cable**: carries the network between blocks, with its six connection states,
  in the base colour and 15 dyed variants (upstream's 16 cable blocks; the base
  cable is gray's model) — two dyed cables join only when their colours match,
  the base cable joins every colour, and a dye recolours one in a crafting table;
- **Disk Drive**: nine slots of storage disks, opened with a right click;
- **Storage Disks**: 1k (1,024 items), 4k, 16k, 64k and the creative disk, whose
  capacity travels in the disk item's own component beside its contents (the
  creative one has no ceiling and never refuses an item);
- **Grid**: a 9x6 menu that searches, withdraws and deposits across the network,
  in the base colour and 15 dyed variants (upstream's 16 grid blocks;
  `light_blue` is the base grid's model) — every colour is the same grid, with
  the same 54-slot view, and a dye recolours one in a crafting table;
- **Wireless Transmitter**: joins a network through its facing side and answers
  whether a player may use that network — same dimension, online, within 16 blocks;
- **Wireless Grid**: binds a transmitter's dimension and position into the item, then
  opens that network's 9x6 view from anywhere inside the transmitter's range, paying
  from its own 1,000 FE buffer;
- **Importer / Exporter**: the two transfer machines, each with nine filter entries
  and four upgrade slots, working on the neighbour its facing names;
- **External Storage**: exposes the inventory it faces to the network — a grid lists
  the chest's stock alongside the disks, deposits through the grid land in that chest,
  and breaking the block or removing the chest drops only that stock from the view;
- **Interface**: exports up to 64 of each configured resource per tick into nine
  intermediate slots that hoppers take through the `ITEMS` capability on every side,
  and puts back what an external block inserts into an unconfigured slot (4 FE/tick);
- **Relay**: two network nodes in one block — the input side joins every face but its
  output face, the output side only that face. With storage pass-through on, the
  output network sees the input network's disks and external inventories as its own
  (a grid there lists them, and a withdrawal takes them from the input disk); turning
  pass-through off with `/refinedstorage relay <pos> [on|off]` or breaking the relay
  stops it. Each node costs 8 FE/tick;
- **Storage Blocks**: 1k (1,024), 4k (4,096), 16k (16,384) and 64k (65,536) items of
  fixed-capacity storage on the network, charged 2/4/6/8 FE/tick by tier, plus the
  creative block with no ceiling at 16 FE/tick. A grid on the same network lists what
  a block holds and deposits into it; breaking the block keeps its contents in the
  dropped block item, and placing it again restores them;
- **Upgrades**: range (+8 blocks each, up to four) and creative range for the
  transmitter; speed (two ticks off the work interval, up to four) and stack
  (64 items per pass) for the machines;
- **Crafting Grid / Pattern Grid**: network grids with a 3x3 crafting matrix, a
  result slot and, for the pattern grid, a pattern input and encoded output (a
  blank pattern is encoded from the matrix) — each in the base colour and 15
  dyed variants, every colour the same menu over its own matrix, with a dye
  recolouring one in a crafting table;
- **The in-place disk upgrade**: a smaller disk and the next tier's storage part make
  that bigger disk in one crafting-table step — the contents come across with the
  destination's room, and the source disk's own part is returned.

The crafting chain that reaches them (quartz enriched iron and copper, silicon,
processors, the machine casing, cores, the storage parts and housing) is carried
too, with a recipe for every block and item, the item tags, and the
`refinedstorage:root` / `refinedstorage:wireless` advancements. A broken importer,
exporter or transmitter carries its own slots on its dropped item and restores them
when placed again — one unit's payload per placed machine, so placing one of a
stack of two leaves the other unit's payload intact, and a break that hands no
item over (creative, a cancelled break) leaves the container to the engine's own
spill instead of emptying it. The two energy commands (`/refinedstorage energy`,
`/refinedstorage charge`) are operator commands, and a charge names the item it
fills: the wireless grid, or nothing.

The rest of the mod (crafters, the security manager, fluids, the portable grid,
autocrafting, the filter screen on storage blocks, the other blocks' coloured
variants, and the upgrades whose blocks are not ported)
is the planned gap list in [notes.md](notes.md).

One flat package, the SDK layout: `horizon-mod.toml` is the only manifest,
`src/` is the code (compiled by the launcher against the pinned game build),
`assets/` and `data/` are the blocks, the items, the recipes and the tags with their
models, textures, loot tables and `horizon/` declarations.

- `src/runtime.rs` — the pure, unit-tested model (network, disks, the upgrade rule, the grid view).
- `src/support.rs` — the game glue (block entities, the disk cache, the menus, the commands).
- `FINDINGS.md` — the upstream behaviour analysis.
- `notes.md` — scope, the helper→hook table, deviations, gaps, verification.
- `tools/e2e.sh` — the in-game scenario (needs a launcher-built game).

Local-only until the maintainer approves publishing (ARCHITECTURE.md §8).

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo horizon-mod check
cargo horizon-mod check refinedstorage.hmod
cargo horizon-mod fits refinedstorage.hmod
```
