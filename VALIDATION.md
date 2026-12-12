# Validation

The port's own record is [notes.md](notes.md): the behaviour, the helper→hook
table of the SDK migration, the deviations, the gap list, and the verification
tables (the retired `.hnmod` ladder, the SDK-format one, slice 2's red→green
recipe proof, slice 3's wireless-transmitter red→green and in-game leg, slice
4's wireless-grid one, slice 5's network-keyed promise table, slice 6's upgrade
items and the raised range, slice 7's importer/exporter pair with the speed and stack
upgrades, slice 9's wireless-grid item buffer, slice 10's block drops that carry
the broken machine's own slots, slice 11's five disk sizes, slice 12's in-place disk upgrade, and
slice 13's review-round-two repairs: the placing hand and the payload on unplaced units, the
insertion and its consumption in one transaction, the break's completion gate, and the two
operator-only energy writes, and slice 14's external storage: the inventory a network node faces
as network storage, a grid listing it beside an empty disk, and deposits through the grid landing
in (and withdrawing from) that chest).

Quick reproduction (a build slot is required; see the campaign's AGENTS.md):

```sh
cd ports/refinedstorage
rustfmt --edition 2024 --check src/lib.rs src/support.rs src/runtime.rs
cargo test
cargo clippy --all-targets -- -D warnings

# the SDK gate (format + manifest + code, at the pinned build)
../tools/build-slot.sh run --job sdk-refinedstorage --port ports/refinedstorage \
    --step check -- bash -c 'cd ports/refinedstorage && cargo horizon-mod check'

# the relay's pass-storage toggle (slice 16; the command form of a GUI side button)
# /refinedstorage relay <pos> [on|off]  -> "Relay at x,y,z: facing F, storage pass-through on/off"

# the delivered package
rm -f Cargo.lock && cargo horizon-mod build   # -> target/horizon-mod/refinedstorage.hmod
cp target/horizon-mod/refinedstorage.hmod ./refinedstorage.hmod
cargo horizon-mod check refinedstorage.hmod
cargo horizon-mod fits refinedstorage.hmod --build 0a875da   # "made for" (the pin: tautology)
cargo horizon-mod fits refinedstorage.hmod --build 0b14f8a   # "fits" (a different build: the proof)
# Both fits runs print the file's sha256 first (sdk-fits-0.2.6.log). The GitHub releases
# list answers 403 (unauthenticated rate limit) while other legs on the box fetch too;
# retry the second run after the limit resets.
```

**All cargo steps forward automatically to the second box (`AdLf-PC`)** — do **not**
set `BUILD_LOCAL=1`; that was only correct while that box's `cargo-horizon-mod` was
missing. The forwarded command runs in the port directory on the far box, so pass a
command without a leading `cd`. The `--offscreen` in-game leg stays local (the far box
has no renderer); no game leg was forwarded for this slice.

Pin **`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Delivered package (0.2.16):
`refinedstorage.hmod`, **250,331 B**, SHA-256
`6b713d90a0f0391cb80cc0a4321a5db0249646983a015c7686a2908be0d9b576`, 293 entries, no packed
`Cargo.lock`; a copy of the delivered bytes is at
`ports/_shared/evidence/refinedstorage/refinedstorage.hmod`, which is the file both `fits`
runs used.

The in-game leg (`tools/e2e.sh`) needs a game the **launcher** built with this
package:

```sh
ports/tools/launcher-game.sh build refinedstorage --rebuild   # "Compiling refinedstorage (1 of 1)"
eval "$(ports/tools/launcher-game.sh env refinedstorage)"
ports/tools/build-slot.sh run --job W1-refinedstorage --port ports/refinedstorage \
    --step e2e -- bash ports/refinedstorage/tools/e2e.sh          # PASS + EXIT:0
GAME=$CONTROL_GAME … tools/e2e.sh                                 # the pre-package control: EXIT:1
SELFTEST=1 … tools/e2e.sh                                         # flipped command range: EXIT:1
SELFTEST=grid … tools/e2e.sh                                      # flipped grid view: EXIT:1
SELFTEST=offline … tools/e2e.sh                                   # flipped offline-grid assertion: EXIT:1
SELFTEST=networks … tools/e2e.sh                                  # flipped two-network assertion: EXIT:1
SELFTEST=range … tools/e2e.sh                                     # flipped raised-range assertion: EXIT:1
SELFTEST=creative … tools/e2e.sh                                  # flipped creative-range assertion: EXIT:1
SELFTEST=speed … tools/e2e.sh                                     # flipped importer interval: EXIT:1
SELFTEST=stack … tools/e2e.sh                                     # flipped importer quota: EXIT:1
SELFTEST=itemenergy … tools/e2e.sh                                # flipped item-energy gate: EXIT:1
SELFTEST=drops … tools/e2e.sh                                     # flipped block-drop carry: EXIT:1
SELFTEST=diskcap … tools/e2e.sh                                   # flipped 4k capacity (accepted the 4,097th): EXIT:1
SELFTEST=upgrade … tools/e2e.sh                                   # flipped: the source part was NOT returned: EXIT:1
SELFTEST=payload … tools/e2e.sh                                   # flipped: the unplaced unit lost its payload: EXIT:1
SELFTEST=break … tools/e2e.sh                                     # flipped: a creative break spilled nothing: EXIT:1
SELFTEST=external … tools/e2e.sh                                  # flipped external storage (0 items, no block): EXIT:1
SELFTEST=interface … tools/e2e.sh                                 # flipped interface (0 diamonds in hopper): EXIT:1
SELFTEST=relay … tools/e2e.sh                                     # flipped relay (0 items on the output network): EXIT:1
# review round two's two remaining phases (evidence only, the same package):
MODE=full … tools/review2.sh      # a full drive consumes no disk: PASS + EXIT:0
MODE=refused … tools/review2.sh   # a refused placement keeps the item and its payload: PASS + EXIT:0
SELFTEST=1 … tools/review2.sh     # each phase's inverted assertion: FAIL + EXIT:1
python3 ../tools/check-e2e-logs.py refinedstorage-e2e --strict
```

`tools/recipe_check.py` is the recipe family's driver: it reads this package's own
`data/refinedstorage/recipe/*.json` (41 recipes, including slice 3's `wireless_transmitter`,
slice 4's `wireless_grid`, slice 6's `upgrade` and `range_upgrade`, slice 7's `importer`,
`exporter`, `speed_upgrade` and `stack_upgrade`, and slice 11's `4k/16k/64k_storage_part` and
`4k/16k/64k_storage_disk`, and slice 12's three `{4k,16k,64k}_storage_disk_upgrade` files, the
package's own crafting kind) and crafts every one of them in a crafting table or a furnace,
asserting the output id and count, that the ingredients were consumed, and that a
wrong-ingredient control yields nothing — including one control per shaped tag ingredient
(slice 4 fixed the driver's tag lookup). Recorded in `notes.md` §"Slice 2", §"Slice 3" and
§"Slice 4" (the latter with the red run against the previous package).

Slice 3's in-game assertions (each with its differential) are listed in `notes.md` §"Slice 3":
the transmitter's facing-only connection, `/refinedstorage info` naming it and its range, the
range boundary at 16.0 vs 17.0, an offline transmitter, a position with no transmitter, the
cross-dimension use refused while the same command under `execute in` is accepted, the item
placing against the clicked face, the block dropping itself, and the `refinedstorage:wireless`
advancement (now granted by the grid **and** a transmitter, slice 4).

Slice 4's assertions are listed in `notes.md` §"Slice 4": the binding read back from the item's
own component, the unbound refusal, a use in range opening the 9×6 view with the network's
stock, a shift-click deposit and a shift-click withdrawal through the menu, 17 blocks out
refused naming the distance while 16 opens, the same item and binding refused as a different
dimension from the overworld and accepted in the End, and the advancement's two halves.

Slice 5's assertion is `notes.md` §"Slice 5": two networks in one dimension, each holding 3 gold,
each grid listing its own 3 (`SELFTEST=networks` asserts the old, wrong answer and fails, so the
assertion is fail-capable). Its first run was against the previous package (0.2.4), where one grid
answered `[]` while its disk held 3.

Slice 6's assertions are `notes.md` §"Slice 6": a range upgrade inserted into the transmitter's own
four upgrade slots raises its range to 24 blocks (the same 17.0-block use the slice-4 phase refuses
is accepted, and the wireless grid opens its view naming 24 blocks), the transmitter's menu shows the
four slots and refuses a diamond, and a creative range upgrade gives unlimited range (70.5 blocks out
accepted, another dimension still refused). `SELFTEST=range` and `SELFTEST=creative` invert the two
new assertions and exit 1.

Slice 7's assertions are `notes.md` §"Slice 7": the importer moves 3 items in 20 ticks with no
upgrade, empties its source in one pass (64) with a stack upgrade, and moves ~20 in 20 ticks with
four speed upgrades while `/refinedstorage info` names the counts and the interval (9 ticks down to
1); its filter blocks the one resource it names while an empty filter imports everything; the
exporter moves exactly the four gold its filter names into the chest it faces and a filterless
exporter moves nothing; a machine menu shows 13 slots and refuses a diamond in its upgrade row; and
the exporter block drops itself. `SELFTEST=speed` and `SELFTEST=stack` invert the two new
differentials and exit 1.

Slice 8's assertions are `notes.md` §"Slice 8": an isolated controller + cable + transmitter at 500
FE falls by exactly 16 × the server ticks the `info` line's counter shows; a lone controller reads
`off`/`nearly_off`/`nearly_on`/`on` at 0/50/350/500 FE (upstream's 1 %, 30 % and 40 % thresholds);
at 0 FE the transmitter is inactive and the same use is refused `not enough energy: 0 of 16 FE`
both inside and 17 blocks outside the range, while with energy the same 17 blocks name the distance
and 2.5 blocks are accepted; a grid at 0 FE is `active=false` and lists nothing while its disk keeps
the 3 gold (charged, it lists them); and an importer at 0 FE moves nothing in a 20-tick window that
moves 3 items once charged. `SELFTEST=energy` inverts the no-energy refusal and exits 1; the
slice-5 promise rule's `SELFTEST=networks` is re-run and still fails on purpose.

Slice 9's assertions are `notes.md` §"Slice 9": the grid item's own 1,000 FE buffer read twice 17
ticks apart does not move while the network beside it drains 30 FE a tick; the open, a deposit and a
withdrawal each cost exactly 5; at 0 item FE the same deposit is refused `not enough item energy: 0 of
5 FE` while the network stays online with its own energy line, and a use at 0 opens nothing while the
same use charged opens for 5. `SELFTEST=itemenergy` inverts the 0-FE deposit and exits 1. The
slice-8 rate window starts full (1,000 FE) after it ran dry under load and produced a false red.

Slice 10's assertions are `notes.md` §"Slice 10": an importer filled with four speed upgrades, one
stack upgrade and a dirt filter entry is broken in survival, and its drop lists only the block item —
none of the six spills beside it; the item is picked up and placed back at the same position, and
`ctl container` lists all six at their own indices; a second break with the item picked up **in
creative** restores once, is stripped, and placing the same item again yields an empty machine; a
transmitter's four range upgrades travel the same way and none spills. `SELFTEST=drops` asserts the
old, empty re-placed machine and exits 1. The control (the same Nightly with no package) fails at the
first phase, so the leg is not passing on the engine alone.

Slice 11's assertions are `notes.md` §"Slice 11": a 4k disk is written with a 5,000-item component
and reads back 4,096 (the pre-slice build cut every disk to 1,024), the 4,097th item deposited
through the grid's menu is refused with `net_items` flat over a 20-tick window, the refused item comes
back to the player, a 16k disk holds 16,384 and a 64k disk 65,536 (each named by the drive's own
info line), a full 64k disk refuses the same 1-item deposit the creative disk accepts (65,536 →
65,537, readout `65536/unlimited`), and a 4k disk keeps its 4,096 items across `save` + relaunch
beside the 1k disk's 3 gold (`2 disks, 4099 items in 2 resources`). `SELFTEST=diskcap` inverts the
capacity refusal and exits 1. The four earlier selftests (`networks`, `energy`, `itemenergy`,
`drops`) were re-run on this package and each still exits 1 on its own assertion.

Slice 12's assertions are `notes.md` §"Slice 12": a 4k disk holding 4,096 cobblestone (taken out of a
chest, its own component read back) plus a `16k_storage_part` make a `16k_storage_disk` in a crafting
table — the result's component reads `capacity:16384` with the source's `count:4096` cobblestone — and
after the shift-click the source disk is gone while **its own `4k_storage_part`** is back in the cell
the disk left. The crafted disk inserted into the drive's own menu slot reads `4096/16384 items` and
the network totals 4,096. `SELFTEST=upgrade` asserts the source part was not returned and exits 1.
The recipe driver crafts all three `storage_disk_upgrade` files (38 of 38 carried recipes, 36
wrong-ingredient controls — including, per upgrade file, its own tier's disk and the source tier's own
part, each yielding nothing). The five earlier selftests (`networks`, `energy`, `itemenergy`, `drops`,
`diskcap`) were re-run on this package and each still exits 1 on its own assertion; the 62-log gate is
green.

Slice 14's assertions are `notes.md` §"Slice 14": an external storage placed with
`facing=east` makes a grid list the 8 stones a chest holds while the drive's one disk stays empty
(`1 disks, 8 items in 1 resources`); a 5-gold shift-click deposit through that grid lands in the
**chest** (its container lists 5 gold and the 8 stone) and a withdrawal takes the gold back out;
reducing the chest to 3 shows 3 on the network, removing the block drops exactly those 3 while the
disk stays at 0, facing air with the block present also shows 0, and a fresh chest restores 8.
`SELFTEST=external` asserts the old no-block answer (0 items) and exits 1; the control (same Nightly,
no package) fails at the first phase. The 75-log `--strict` gate is green and the recipe driver
crafts all 39 carried recipes.

Slice 15's assertions are `notes.md` §"Slice 15": an interface with one diamond in its filter moves
the five diamonds a disk holds into its nine-slot buffer in one work tick, and a hopper beneath the
interface lists all five through the `ITEMS` capability; with no filter the hopper takes nothing
(the faithful counterpart of the brief's "facing air" assertion — the 2.0.9 block has no facing),
breaking the interface stops the transfer while a freshly seeded disk keeps its five, and a
re-placed unconfigured interface still moves nothing. `SELFTEST=interface` asserts the old,
no-interface answer (0 diamonds in the hopper) and exits 1; the control (same Nightly, no package)
fails at the first phase. The `--strict` log gate is green and the recipe driver crafts all 40
carried recipes, including `refinedstorage:interface`.

The artefact wins over this brief's prose: the interface has only `active` (no `facing`), exposes
nine intermediate slots on all six sides through the `ITEMS` capability, transfers up to 64 of a
resource per tick, and costs **4** FE/tick (`DefaultEnergyUsage.INTERFACE`), not the brief's 6
(that is `EXTERNAL_STORAGE`). `blocked(no-interface-facing)` records the gap with its surface
evidence instead of faking a side.

Slice 17's assertion is `notes.md` §"Slice 17": the four storage-block tiers carry
1,024 / 4,096 / 16,384 / 65,536 items and charge 2 / 4 / 6 / 8 FE a tick
(`DefaultEnergyUsage`); the artefact has **no disk slot**, so the block's own
fixed-capacity storage is read from its block entity and carried on the block
item's `refinedstorage:storage` component on break/place. In game: an empty 1k
block contributes 0 and its info names `1k, 0/1024 items, 2 FE/tick`; seeded with
5 diamonds the network totals 5, the block's info reads `5/1024 items`, and the
grid's parsed slots are exactly `{"count":5,"item":"minecraft:diamond"}`;
breaking it in survival drops the block item and takes the total back to 0, and
re-placing that item restores all 5. `SELFTEST=storageblock` asserts the old
no-block answer (0) after the block delivered 5 and exits 1; the control (same
Nightly, no package) fails at the first phase. The `--strict` log gate is green.

Two older e2e assertions were made load-tolerant without weakening them (the
un-upgraded importer window is bounded by the server's own tick counter, and the
raised-range use accepts a distance in 16.0..17.5 rather than literally 17.0);
both still fail under their `SELFTEST`. The delivered 0.2.17 package is
`refinedstorage.hmod`, **274,113 B**, SHA-256
`15798e8c7be12d12901c7ab52094112e29830345eb73085b44c7408ce5039e6c`, 325 entries,
no packed `Cargo.lock`; two builds from an empty lock are `cmp`-identical, both
`fits` runs print that sha first. The launcher build printed
`Compiling refinedstorage (1 of 1)` and installed
`native-0a875da-24d3ac97e389`. The 102-log `--strict` gate is green
(`missing-exit=0 bad-exit=0`) and `verify-sdk-package.py refinedstorage` (run from
the campaign root) reports **1/1**.

Slice 18's assertion is `notes.md` §"Slice 18": the fifth storage-block tier,
`refinedstorage:creative_storage_block`, has no ceiling (upstream's null
capacity) and charges 16 FE/tick. In game: the empty block reads
`0/unlimited items, 16 FE/tick` (the four finite tiers read 2/4/6/8); a block
item whose `refinedstorage:storage` component holds 100,000 diamonds is placed
at 34,64,22 and the network totals 100,000, the parsed grid view lists the
diamond and a stack withdrawal leaves 99,936; an identically seeded 64k block
clips to 65,536 and reads 8 FE/tick. `SELFTEST=creativestorage` asserts the
clipped 64k answer (65,536) after 100,000 were read and exits 1; the control
(same Nightly, no package) fails at the first phase. The 110-log `--strict`
gate is green. The delivered 0.2.18 package is `refinedstorage.hmod`,
**279,169 B**, SHA-256
`331aee55440712511e51298c380f54294e3e9d60e3e9d97483e53cf49fb0494c`, 332
entries, no packed `Cargo.lock`; two builds from an empty lock are
`cmp`-identical, both `fits` runs print that sha. The launcher build printed
`Compiling refinedstorage (1 of 1)` and installed
`native-0a875da-5442c7699b6b`. `verify-sdk-package.py refinedstorage` reports
**1/1**. Three harness repairs made under load (cache-clearing survival break
before the creative phase, charging the network immediately before the
load-sensitive wireless-grid use, and charging before the finite grid read) are
recorded in `notes.md`; none weakens an assertion and each still fails under its
`SELFTEST`.

Slice 19's assertion is `notes.md` §"Slice 19": the detector (`refinedstorage:detector`,
2 FE/tick) compares the configured resource's network amount with a set value under
UNDER/EQUAL/ABOVE and writes the boolean `powered` block state upstream's
`DetectorBlock` declares. In game: an unconfigured detector reads `powered=false`;
configured `ABOVE 4` over five diamonds it reads `powered=true`, `ABOVE 10` reads
`powered=false`, `EQUAL 5` powers and `UNDER 5` does not; `/refinedstorage info
33 64 22` parses `minecraft:diamond 4 above, network 5, powered, 2 FE/tick`.
`SELFTEST=detector` asserts the final (unpowered) config still powers and exits 1;
a control game without the package has no detector block to set and fails the same
phase. The red proof is 3 failed of 142 (`runtime-red-slice19-detector.log`), green
143 passed (`sdk-test-0.2.19.log`), clippy 0 warnings, fmt exit 0, `check` *"Made for
0a875da"*, two `cmp`-identical builds and both fits (`0a875da made for` and
`0b14f8a fits`, with full 40-hex shas because the short ids 404). The delivered
0.2.19 package is `refinedstorage.hmod`, **284,395 B**, SHA-256
`24d5353ecd60fafa76e22a160d1221de95c330138cdd93478a3e6f7851e07e1c`, 341 entries,
no packed `Cargo.lock`; `verify-sdk-package.py refinedstorage` reports **1/1**
including *"package matches the tree"*. The green leg is `PASS` + `EXIT:0` with
46/46 recipes, the counterfactual and control both end `EXIT:1`, and the strict
log gate reports **113 logs, ok=113, missing-exit=0, bad-exit=0**. Two in-game
defects were fixed while proving it (the recipe's object-form ingredients, which
the pin's loader would not match, and the detector's bare-id lookup against the
port's `id#damage#components` resource keys) — both recorded in `notes.md`.
The detector's gate probe is recorded at
`ports/_shared/evidence/refinedstorage/detector-gate-2026-11-24.md`.

Slice 20's assertion is `notes.md` §"Slice 20": the `storage_monitor` (4 FE/tick) displays
a configured resource's parsed network amount on its front face through a stamped
`block_entity_submit` renderer. In game, on the long-lived 40..43,64,0 network: an
unconfigured monitor reads `none 0, active`; configured for gold it reads
`minecraft:gold_ingot 3, active, 4 FE/tick` with `active=true`. A 5-gold deposit through
that network's grid raises the readout to 8 (total 4,104), and a shift-click withdrawal
takes all 8 back to 0 (total 4,096). `SELFTEST=monitor` asserts 4 where the readout is 3 and
exits 1; a control game without the package fails at the first phase; the green leg is
`PASS` + `EXIT:0` with 47/47 recipes and the strict gate is 116 logs, ok=116,
missing-exit=0, bad-exit=0. The shipped `/refinedstorage monitor` usage has two greedy
`text` arguments, which the pin refuses ("a text argument must be last"), so it is not
registered; the orchestrator ruled not to repack, so the readout comes from the
registered `/refinedstorage info` and insert/extract is exercised through the grid menu
(recorded as deviation 4 in `notes.md`). The red proof is 3 failed of 149
(`runtime-red-slice20-monitor.log`),
green 149 passed (`sdk-test-0.2.20.log`), clippy 0 warnings, fmt exit 0, `check` *"Made for
0a875da"* (737 API items, 25 hooks), two `cmp`-identical builds and both fits (full
40-hex build ids; short ids 404). The delivered 0.2.20 package is `refinedstorage.hmod`,
**299,558 B**, SHA-256 `86aa77a88b9a1931b65eb4c20958ad7d61ed27b982975e3d5907ee350b8c7d1a`,
353 entries, no packed `Cargo.lock`; `verify-sdk-package.py refinedstorage` reports **1/1**
including *"package matches the tree"*. The launcher build printed `Compiling refinedstorage
(1 of 1)` and installed `native-0a875da-39e40d2bbbd2`. The gate probe is
`storage-monitor-gate-2026-11-25.md`; the GUI, fuzzy mode and redstone-mode properties are
recorded deviations (the same shape as the detector's), and the visual renderer is not
pixel-asserted in a headless leg.

Slice 21's assertion is `notes.md` §"Slice 21": the repaired `/refinedstorage monitor` command
is registered with two `word` arguments (the retired two greedy `text`s were refused by
`native_server.rs:usage_nodes`), so `ctl chat "/refinedstorage monitor 44 64 0"` parses
`Storage monitor at 44,64,0: minecraft:gold_ingot 3, active, 4 FE/tick`, `… insert 5` parses
`inserted 5 minecraft:gold_ingot` and the readout rises 3→8, `extract` returns it to 0 and
`extract one` takes exactly one of a fresh two. Proving the insert exposed a second port
defect: the held stack's resource key is `minecraft:gold_ingot#0#` and `monitor_insert` compared
it to the bare configured id, so the first in-game insert was refused (`e2e-slice21-red-insert.log`,
`EXIT:1`); one shared `same_resource` id-part match now serves the monitor's three rules. The
unit reds are 3 failed of 153 (parser stub) and 1 failed of 154 (resource key), green 154
passed, clippy 0 warnings, fmt exit 0, `check` *"Made for 0a875da"* (737 API items, 25 hooks),
two `cmp`-identical builds and both fits (full 40-hex build ids). The delivered 0.2.21 package
is `refinedstorage.hmod`, **300,860 B**, SHA-256
`0766b114dfda39265621942cdd9cb93b7bf5e64e614bc67c7ed1ef4e14aefd57`, 353 entries, no packed
`Cargo.lock`; `verify-sdk-package.py refinedstorage` reports **1/1** including *"package
matches the tree"*. The launcher build printed `Compiling refinedstorage (1 of 1)` and
installed `native-0a875da-f8a8e070f247`. The green leg is `PASS` + `EXIT:0` with 47/47 recipes,
control and `SELFTEST=monitor` both end `EXIT:1`, and the strict gate reports **120 logs,
ok=120, missing-exit=0, bad-exit=0** — all 116 earlier legs still green. No registry/PR call
was made; 0.2.20 remains the held version.

Review fix (PR #1666 item 1, 0.2.23): the monitor insert/extract, relay
toggle and grid-search commands are operator usages now (`Command::op` at
level 2, re-checked in the bodies via `runtime::may_mutate_network`); the
bare monitor and relay readouts stay level 0. In game, a level-0 LAN guest
runs both readouts, is refused all four mutations, and the network total
(4097), monitor readout (1 gold), relay property, grid view and its own
gold (5) are parsed unchanged, while the operator toggle and search clear
work; `SELFTEST=authz` asserts the guest clear worked and ends `EXIT:1`,
and the unmodded control ends `EXIT:1` at the first phase. The delivered
0.2.23 package is `refinedstorage.hmod`, **301,915 B**, SHA-256
`f654e3917d8a60d1d0024c4da88c558003a13ed105e49becb084c9ee1f6fd62f`, 353
entries, no packed `Cargo.lock`; two builds are identical, `check` says
*Made for 11cd443*, fits pin says *11cd443 made for* (other builds refuse:
3 items changed), and `verify-sdk-package.py refinedstorage` reports
**1/1** (155 unit tests). Pin `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` +
mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; launcher build
`native-11cd443-e04e3e952f52`. Full record in `notes.md` under the review
fix heading. No registry/PR call was made by this slice.
