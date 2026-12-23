#!/usr/bin/env bash
# In-game check for Refined Storage slice 1: the item network core.
#
# The End arena (stone floor at y=63, the network at y=64):
#   controller 0,64,0 - cable 1,64,0 - disk drive 2,64,0 - grid 3,64,0
# Every mod command is typed with `ctl chat "/cmd"` because `ctl command` runs
# the console path and bypasses the native `perform_command` hook.
#
# Default run:
#  - the cable's six connection bits follow the blocks beside it, and the grid
#    reports `active=true` while its network has a controller;
#  - the grid opens a 9x6 menu (54 container slots) that is empty with no disk;
#  - a storage disk right-clicked onto the drive goes into it (and leaves the
#    hand), and the network then reports 1 disk;
#  - 5 diamonds and 3 gold deposited *through the grid's menu* are in the
#    network: the grid lists both and `/refinedstorage info` totals 8 items in
#    2 resources;
#  - the search filters the listing (`gold` lists only the gold), and clearing
#    it lists both again;
#  - a shift-click on the diamond view slot withdraws 5 into the inventory and
#    the network totals 3 items in 1 resource;
#  - a broken controller takes the network offline (the grid lists nothing while
#    the disk still holds the gold), and putting it back lists the gold again;
#  - an online network with no disk drive lists nothing while the first grid
#    still lists its gold (the listing comes from the drive's disk);
#  - a stick right-clicked onto the drive is not a disk and does not enter it;
#  - a vanilla barrel is not a network block (and `/refinedstorage info` says
#    so);
#  - the disk keeps its contents across `save` + relaunch.
#
# Slice 3 (the wireless transmitter):
#  - it joins the network through its facing side only: the same block at the
#    same position is offline facing away and active facing the cable;
#  - `/refinedstorage info` on it names it and prints `range 16 blocks`, and a
#    cable's info prints no range;
#  - a use 2.5 blocks away and one exactly 16 blocks away are accepted, 17
#    blocks away is refused `out of range: 17.0 > 16 blocks`, an offline
#    transmitter refuses `the network is offline`, and a position with no
#    transmitter refuses `No wireless transmitter there.`;
#  - a use from the End against the overworld transmitter (same coordinates,
#    force-loaded chunks) is refused `different dimension`, and the same
#    command under `execute in minecraft:overworld` is accepted;
#  - the item places against the clicked face, the block drops itself, and the
#    `refinedstorage:wireless` advancement is granted when the item is obtained
#    (and was absent before).
#
# Slice 5 (the promise table's key):
#  - two networks in one dimension each show their own stock: network A and
#    network B both hold 3 gold, and each grid lists its own 3 (keyed by
#    dimension alone, one of them listed 0 and hid 3 items it did have).
#
# Slice 6 (the upgrade items):
#  - a range upgrade in the transmitter's own four upgrade slots raises its
#    range from 16 to 24 blocks: the same 17.0-block use the wireless-grid
#    phase refuses is accepted, and the item opens its view naming 24 blocks;
#  - the transmitter's menu opens with four upgrade slots holding the upgrade,
#    and a diamond shift-clicked from the inventory does not enter them;
#  - a creative range upgrade makes the range unlimited (a use 70.5 blocks out
#    is accepted, beyond the 48-block maximum of four range upgrades) and still
#    refuses another dimension.
#
# Slice 7 (the importer and the exporter):
#  - the importer works on the source block its `facing` names;
#  - with no upgrade it moves one item per nine ticks (1..5 in a 20-tick
#    window), a stack upgrade moves 64 in one pass, and four speed upgrades
#    make the same 20 ticks move a stack (work interval 9, 7, 5, 3, 1);
#  - /refinedstorage info names each machine, its upgrade counts, that interval
#    and its filter entries;
#  - an empty filter imports everything and a filter entry blocks what it names
#    (upstream's BLOCK mode);
#  - the exporter pushes only what its filter names into the chest it faces and
#    an exporter with no filter moves nothing;
#  - the 13-slot menu opens, an upgrade slot refuses a diamond, and both machines
#    break and drop themselves.
#
# SELFTEST=1 flips the wireless range assertion (a use 17 blocks out must be
# accepted, so the run FAILS); SELFTEST=offline flips the older "offline lists
# nothing" assertion the same way; SELFTEST=grid flips the wireless grid's empty
# view; SELFTEST=networks flips the two-network assertion (one grid must hide the
# other network's stock, so the run FAILS now that the key is the network);
# SELFTEST=range asserts the 17-block use is still refused with the range
# upgrade in; SELFTEST=creative asserts the creative upgrade left the finite
# range; SELFTEST=speed asserts the un-upgraded importer moved a stack in
# 20 ticks and SELFTEST=stack asserts the stack upgrade left the un-upgraded
# count, so both fail on the working importer; SELFTEST=energy asserts a use
# with no energy in the network is accepted, so the run fails on the gate;
# SELFTEST=itemenergy asserts a deposit at 0 item FE went through, so the run
# fails on the grid's own gate; SELFTEST=drops asserts the re-placed importer
# came back empty, so the run fails once the slots travel on the item;
# SELFTEST=diskcap asserts a 4k disk accepted the 4,097th item, so the run fails
# now that a disk enforces the capacity its item names; SELFTEST=upgrade asserts
# the source disk's own part was not returned by the in-place upgrade, so the run
# fails now that it is; SELFTEST=payload asserts the unit that was not placed
# lost its payload (its machine comes back empty), so the run fails now that it
# is kept; SELFTEST=break asserts a creative break carried its slots (spilled
# none), so the run fails now that the engine's spill is left intact;
# SELFTEST=relay asserts the old no-relay answer (0 items on the output network)
# after the working relay has passed the input disk's 8, so the run fails.
# SELFTEST=storageblock asserts the old no-block answer (0 items on the network)
# after the working storage block has contributed 5, so the run fails.
# SELFTEST=creativestorage asserts the clipped 64k answer (65,536) on the creative
# block after the full 100,000 were read, so the run fails.
# SELFTEST=portable asserts the re-placed portable grid came back empty, so the
# run fails now that its disk travels on the item; SELFTEST=craftinggrid asserts
# the network total was left unchanged by a craft, so the run fails now that the
# result slot consumes the ingredients; SELFTEST=patterngrid asserts the pattern
# grid left its output empty, so the run fails now that a matching matrix is
# encoded into a pattern item; SELFTEST=processing asserts the pattern grid left
# its processing output empty, so the run fails now that the processing cells are
# encoded; SELFTEST=storagefilter asserts a gold ingot was accepted by a storage
# block filtered to diamonds, so the run fails now that the filter refuses it;
# SELFTEST=storageaccess asserts the extract-only storage block accepted a
# deposit, so the run fails now that the access mode refuses it; the sibling
# families storagevoid, storagepriority and storagefuzzy invert their own
# assertions the same way (the kept excess diamond, the low-priority block
# emptying first, the exact filter accepting a damaged sword);
# SELFTEST=dyedgrid asserts the white grid's view is empty, so the run fails while
# the dyed grid is a grid of the same network; SELFTEST=dyedcrafting asserts the
# white crafting grid's result is empty, so the run fails while its matrix
# matches a recipe; SELFTEST=dyedcable asserts a black cable joins a white one,
# so the run fails while two dyed cables of different colours are refused;
# SELFTEST=dyedcontroller asserts a white controller's network stays offline
# (it is online), so the run fails; SELFTEST=dyeddetector asserts the white
# detector configured ABOVE 10 over five diamonds still powers (it does not), so
# the run fails; SELFTEST=search asserts a tag
# term lists a resource outside the tag, so the
# run fails once the query language filters by tag.
# SELFTEST=detectordirection asserts the east cable reached the whole detector
# network (it does not: a detector refuses the back of its direction), so the
# run fails now that the directional connection rule is in.
# SELFTEST=detectorsignal asserts the ABOVE 10 detector still lit the lamp (it
# does not: the powered state drives no redstone yet at the pre-slice bytes), so
# the run fails now that `powered` is wired into dust, a lamp and a comparator.
# SELFTEST=detectormenu asserts the detector's filter slot refused the diamond
# (it accepted it), so the run fails now that the menu has a filter slot.
# SELFTEST=fuzzydetector asserts the fuzzy-off readout was 1 (it is 0: a plain
# sword is not the damage-5 resource), so the run fails now that the fuzzy button
# widens the match to the item id.
# SELFTEST=driveconfig asserts the extract-only drive accepted a deposit, so
# the run fails now that the drive's access mode refuses it.
# SELFTEST=drivepriority asserts the low-priority drive took the deposit, so the
# run fails now that the drive's insert priority decides.
# SELFTEST=drivefilter asserts the gold was stored while the drive's emerald
# filter entry was set, so the run fails now that the entry refuses it.
# SELFTEST=gridsort asserts the default grid order after `sort quantity desc`
# was set, so the run fails now that the order applies.
# SELFTEST=gridlastmodified asserts the diamonds are still first after a fresh
# gold deposit, so the run fails now that last-modified tracking orders it.
# SELFTEST=gridscroll asserts the first entry is still listed after scrolling to
# page 1, so the run fails now that a page moves the view's window.
# SELFTEST=gridview asserts the craftable view listed the diamonds, so the run
# fails now that the craftable view is refused (there is no autocrafting system).
# SELFTEST=driveredstone asserts the HIGH-mode drive still listed its disk with
# no redstone beside it, so the run fails now that the redstone mode gates it.
# SELFTEST=gridredstone asserts the HIGH-mode grid still opened its view with no
# redstone beside it, so the run fails now that the grid's redstone mode gates it.
# SELFTEST=storageredstone asserts the HIGH-mode storage block still took a
# deposit with no redstone beside it, so the run fails now that the storage
# block's redstone mode gates it.
#
# Slice 18 (the creative storage block):
#  - the empty creative block reads `0/unlimited items, 16 FE/tick` (finite tiers
#    read 2/4/6/8) and contributes nothing to its network;
#  - a block item carrying `refinedstorage:storage` with 100,000 diamonds places
#    into the network and the parsed grid view lists the diamond; the network
#    total is 100,000 and a grid withdrawal drops it by exactly one stack;
#  - an identically seeded 64k block clips to 65,536 and charges 8 FE/tick —
#    the differential that proves the creative block has no ceiling;
#  - SELFTEST=creativestorage inverts the count and ends EXIT:1.
#
# Slice 19 (the detector):
#  - an unconfigured detector reads `powered=false`;
#  - configured ABOVE 4 over a network holding 5 diamonds it reads `powered=true`,
#    raised to ABOVE 10 it reads `powered=false`, EQUAL 5 powers and UNDER 5 does
#    not, and `/refinedstorage info` parses the same resource/amount/mode/count;
#  - SELFTEST=detector asserts the final UNDER 5 config still powers, so the run
#    ends EXIT:1. A control game without the package has no `refinedstorage:detector`
#    block to set, so the same phase fails there too.
#
# Slice 8 (the controller's energy model):
#  - the controller's buffer is 1,000 FE, its `energy_type` is upstream's four
#    levels at 40 %, 30 % and 1 % (0 / 50 / 350 / 500 FE read back), and a
#    transmitter's charge is exactly 16 FE a tick measured against the server
#    tick counter the info line prints;
#  - with no energy the transmitter is inactive and the same use is refused
#    `not enough energy: 0 of 16 FE`, before the range is asked (17 blocks out
#    with no energy is refused for energy, with energy it names the distance);
#  - a grid and an importer on a 0-FE network do no work and are dark, while
#    their disks keep what they hold; charged, both work again.
#
# Slice 9 (the wireless grid's own item buffer):
#  - the grid item holds its own 1,000 FE and pays exactly 5 for the open, 5 for
#    a deposit and 5 for a withdrawal (read against the server tick its readout
#    prints; ticks alone cost nothing);
#  - at 0 item FE the same deposit is refused `not enough item energy: 0 of 5 FE`
#    while the network stays online and still prints its own energy line, and a
#    use at 0 opens nothing; charged, both work again.
#
# Slice 10 (a broken machine's own slots travel on its item):
#  - an importer filled with four speed upgrades, one stack upgrade and a dirt
#    filter entry is broken in survival: its item drops with every slot and the
#    upgrade and filter items do not spill onto the ground beside it;
#  - the item is picked up and placed back at the same position, and the
#    machine's 13 slots list all six where they were;
#  - a transmitter's four range upgrades travel the same way.
#
# Slice 11 (the other disk sizes):
#  - a 4k disk right-clicked onto a drive reports 0/4096 items, a saved component
#    of 5,000 items is cut to 4,096 (not the 1k default), and the 4,097th item
#    deposited through the grid is refused — net_items does not move over a
#    20-tick window and the item stays in the inventory;
#  - a 16k disk holds 16,384 and a 64k disk 65,536, each named by the drive's own
#    info line;
#  - a full 64k disk refuses a 1-item deposit while the creative disk — given,
#    since it has no recipe upstream — takes the same deposit and keeps ingesting
#    past 65,536, its readout saying `unlimited`;
#  - a 4k disk keeps its 4,096 items across `save` + relaunch, beside the 1k
#    disk's 3 gold on one network.
#
# Slice 12 (the in-place disk upgrade):
#  - a 4k disk holding 4,096 cobblestone plus a 16k storage part make a 16k disk
#    in a crafting table (the package's own `refinedstorage:storage_disk_upgrade`
#    kind): the result carries the 4k disk's contents and the destination's
#    16,384-item capacity, the 4k disk is consumed, and the source disk's **own**
#    4k part is returned into the cell the disk left;
#  - the crafted disk inserted into the drive reads `4096/16384 items` and the
#    network totals 4,096.
#
# Slice 13 (review round two, three blockers):
#  - placing one of a stack of two payload importers leaves the hand with one
#    item that still carries its own payload (a machine each), and both machines
#    list their six slots at their own indices — no loss, no duplicate;
#  - a creative break (a break that hands no item over) spills all five slot
#    items on the ground, drops no machine item and leaves the player holding
#    none: the port's carry and the engine's spill neither double-handle nor
#    both skip;
#  - /refinedstorage charge and /refinedstorage energy are operator commands: a
#    level-0 LAN guest (which runs the mod's own level-0 info command, the
#    differential) is refused both and neither buffer moves; the owner's charge
#    works; with a stick in hand the charge is refused as "not a grid"
#    (it names the wireless and the portable grid) and the stick gains no
#    energy component.
#  - review fix (PR #1666 item 1): the mutating monitor insert/extract, relay
#    toggle and grid search are operator commands too; the level-0 guest runs
#    the bare monitor and relay readouts, is refused all four mutations, and
#    the network total, monitor readout, relay property, grid view and the
#    guest's own gold are parsed unchanged afterwards, while the owner's
#    toggle and search clear work. SELFTEST=authz asserts the guest's clear
#    worked, so the run fails.
# Slice 35 (the dyed controllers):
#  - the 15 dyed controller ids read back in a row, each its own block;
#  - a white controller on a fresh network (cable, grid, 1k storage block) is a
#    controller: its 1,000 FE buffer charges through the block (a full charge
#    reads 1000/1000 was 0), its energy_type reads back `on`, the grid's 54-slot
#    menu opens online and lists a 2-emerald deposit;
#  - a break takes the network offline and a re-place makes it the network's
#    buffer again (the new block entity reads was 0, then 1000/1000, on), the
#    stored emeralds still listed;
#  - the base controller is the differential (same charge reply, same
#    energy_type), and a survival break of the white controller drops itself.
# SELFTEST=dyedcontroller asserts the white controller's network stays offline
# (it is online), so the run fails and ends EXIT:1.
# Slice 41 (the disk drive's configuration):
#  - /refinedstorage drive <pos> reads and writes the drive's saved access mode,
#    void excess and fuzzy mode, and the drive's saved filter applies to its disks;
#  - an extract-only drive refuses a grid deposit while its disk stays listed;
#  - a full disk under an ALLOW filter bounces the deposit without void excess
#    and destroys it with void on (the network total stays at capacity);
#  - a plain filter entry refuses a damaged sword exactly and takes it fuzzily,
#    while the plain sword stores exactly;
#  - SELFTEST=driveconfig inverts the access refusal and ends EXIT:1.
#
# Slice 42 (the drive's priorities and filter mode):
#  - /refinedstorage drive <pos> priority <insert> [extract] writes both saved
#    priorities and the readout names them;
#  - two drives on one network: the higher insert priority takes a grid deposit
#    (1/1024 against 0/1024), the reversed priorities send the next deposit to
#    the other drive, and a right-click withdrawal empties the higher extract
#    priority drive first;
#  - /refinedstorage drive <pos> filter <allow|block> writes the filter's mode:
#    allow stores the item its entry names, block refuses it (both drives, so
#    the refusal is the network's), and allow again stores it;
#  - SELFTEST=drivepriority inverts the insert-priority assertion and ends
#    EXIT:1.
#
# Slice 43 (the drive's filter entries through the command):
#  - /refinedstorage drive <pos> filter add <resource> writes one entry (the
#    readout lists it), filter remove takes it back and filter clear empties
#    the list;
#  - under allow mode the emerald entry stores an emerald and refuses a gold
#    ingot (the gold stays in the view, the disk 0/1024); clearing the entries
#    under allow still refuses it (upstream's empty allow filter allows
#    nothing) and block mode stores it again;
#  - nine entries fit and the tenth is refused naming the nine-entry cap;
#  - SELFTEST=drivefilter asserts the gold was stored while the emerald entry
#    was set, so the run fails.
#
# Slice 46 (the grid's paging past its 54 entries):
#  - a network holding 60 distinct resources lists the first 54 on page 0, in
#    the chosen order (id ascending), and not the 55th;
#  - /refinedstorage grid <pos> page 1 lists the rest: the 55th first, the first
#    gone, six entries;
#  - page 0 restores the first entry, and page 2 is refused naming the two
#    pages;
#  - SELFTEST=gridscroll asserts the first entry is still listed on page 1, so
#    the run fails.
#
# Slice 47 (the grid's view type and autocraftable filter through the command):
#  - the readout names view all, filter off, and both resources are listed;
#  - the storable (non-autocraftable) view lists both too - nothing here is
#    autocraftable;
#  - the craftable view and `filter autocraftable on` are refused naming
#    blocked(no-autocrafting-system): no pattern or crafting queue exists;
#  - `filter off` reads back, and an unknown view is refused naming it;
#  - SELFTEST=gridview asserts the craftable view listed the diamonds, so the
#    run fails.
#
# Slice 49 (the drive's redstone mode):
#  - /refinedstorage drive <pos> redstone <ignore|high|low> writes the drive's
#    saved mode (upstream's `RedstoneMode` on the network block entity);
#  - in HIGH an unpowered drive stops mirroring: the grid's view is empty and
#    the comparator beside it reads 0; a powered dust line (asserted 15 at the
#    far wire, 14 at the near one) lists it again at comparator 8;
#  - LOW is the inverse on the same line (powered blocks, unpowered works) and
#    IGNORE works in both input states;
#  - SELFTEST=driveredstone asserts the HIGH-mode drive still listed its disk
#    with no redstone, so the run fails.
#
# Slice 50 (the grid's redstone mode):
#  - /refinedstorage grid <pos> redstone <ignore|high|low> writes the grid's
#    saved mode (the same upstream `RedstoneMode` on the network block entity);
#  - in HIGH an unpowered grid stops working: the view is empty, the block reads
#    active=false and its comparator dust 0; a powered dust line (asserted 15 at
#    the far wire, 14 at the near one) lists it again at comparator 8;
#  - LOW is the inverse on the same line (powered blocks, unpowered works) and
#    IGNORE works in both input states; an unknown mode is refused naming it;
#  - SELFTEST=gridredstone asserts the HIGH-mode grid still opened its view with
#    no redstone, so the run fails.
set -euo pipefail
# A `set -e` abort would otherwise end the run silently (a suppressed command's
# answer is the only clue): name the failing line and command, then dump the
# game's own log so a crash or a refusal is visible in the mirrored evidence.
trap 'code=$?; echo "ABORT: line $LINENO: $BASH_COMMAND (exit $code)" >&2; tail -n 30 "$SCRATCH/game-console.log" >&2 2>/dev/null || true; ctl logs --lines 30 >&2 2>/dev/null || true' ERR
export LC_ALL=C

CLONE=$(cd "$(dirname "$0")/../.." && pwd)
PORT=$(cd "$(dirname "$0")/.." && pwd)
SHARED=$CLONE/ports/_shared/bin/horizon-c666da0
CTL=${CTL:-$SHARED/horizon-ctl}
# Since the SDK migration (2026-11-18) the mod is one flat `.hmod` the launcher
# compiles into the game, so GAME must name a game the launcher built with it.
# `ports/tools/gh-slice.sh (hosted) refinedstorage` builds, exports and runs this
# script with GAME/CTL/CONTROL_GAME/RES/E2E_TMP/SOCK already exported:
#   GAME=<launcher-built horizon-client>, CONTROL_GAME=<the same Nightly, no package>
# The fallback names the retired `tools/horizon.py build` output, which no longer
# exists, so a hand-run without GAME fails with "missing horizon-client" rather
# than silently running an unmodded game.
GAME=${GAME:-$PORT/target/horizon-cargo/fast/horizon-client}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
TMP=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$TMP/refinedstorage-e2e.sock}
# A second game instance joined to this world over LAN, at permission level 0:
# the only non-operator a single-player world can produce (slice 13's operator
# gate needs one).
GSOCK=${GSOCK:-$TMP/refinedstorage-e2e-guest.sock}
SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}
WORLD=RefinedStorageE2E

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

# The package this leg belongs to. The leg runs a game the launcher compiled from
# this same tree, so the line names the *delivered* bytes, and the archive is
# checked against the tree's sources first: a package built before a doc or source
# edit must fail here rather than pass as "the delivery" (`verify-sdk-package.py`
# asks the same question of the archive).
package_line() {
    local hmod=$PORT/refinedstorage.hmod sha bytes drift
    if [ ! -f "$PORT/refinedstorage.hmod" ]; then
        echo "package: absent ($hmod)"
        return 1
    fi
    sha=$(sha256sum "$hmod" | cut -d' ' -f1)
    bytes=$(stat -c %s "$hmod")
    drift=$(python3 - "$hmod" "$PORT" <<'PY'
import pathlib
import sys
import zipfile
hmod, port = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
with zipfile.ZipFile(hmod) as archive:
    for name in ("horizon-mod.toml", "src/lib.rs", "src/support.rs", "src/runtime.rs"):
        if archive.read(name) != (port / name).read_bytes():
            print(name)
PY
)
    echo "package: $sha $bytes refinedstorage.hmod"
    if [ -n "$drift" ]; then
        echo "package: the archive's $drift differs from the tree — rebuild before this leg"
        return 1
    fi
}
package_line || { echo "FAIL: the delivered package is not the tree's bytes" >&2; exit 1; }

mkdir -p "$TMP"
SCRATCH=$(mktemp -d "$TMP/refinedstorage-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl_raw() { "$CTL" --socket "$SOCK" "$@"; }
# Every control call is retried once. On a loaded box a single request
# occasionally answers nothing (the socket read returns empty while the game is
# fine), and with `set -e` that aborted a leg several phases in with no message.
# A refused command whose answer names an open (or dead) screen — a menu whose
# block was broken lives on, and the engine refuses every blocking command while
# it is up — is retried after closing it. A retry does not weaken an assertion:
# a wrong answer is still compared, and a genuinely broken command fails both
# attempts and aborts.
ctl() {
    local out
    if out=$(ctl_raw "$@"); then printf '%s\n' "$out"; return 0; fi
    case "$out" in
        *screen*) ctl_raw close >/dev/null 2>&1 || true ;;
    esac
    sleep 1
    if out=$(ctl_raw "$@"); then printf '%s\n' "$out"; return 0; fi
    case "$out" in
        *screen*) ctl_raw close >/dev/null 2>&1 || true ;;
    esac
    # More tries under a loaded box (10 concurrent games were measured here): a
    # wrong answer is still compared, so an extra attempt only absorbs a dropped
    # socket read, never weakens a proof.
    for attempt in 1 2 3; do
        sleep 2
        if out=$(ctl_raw "$@"); then printf '%s\n' "$out"; return 0; fi
        case "$out" in
            *screen*) ctl_raw close >/dev/null 2>&1 || true ;;
        esac
    done
    printf '%s\n' "$out"
    return 1
}
say() { ctl chat "/$1" >/dev/null; }
# The LAN guest's own control client: a guest's command runs on the server at
# the guest's own permission level, which is 0 with guest commands off.
gctl() { "$CTL" --socket "$GSOCK" "$@"; }
fail() { ctl logs --lines 60 >&2 || true; echo "FAIL: $*" >&2; exit 1; }

# The non-null slots of the container at a position, as JSON.
slots() { ctl container "$1" "$2" "$3" | jq -c '[.slots[] | select(. != null)]'; }
# The same with the index every item sits in: a carried payload must come back
# to the slot it left, which the order-only list above cannot prove.
slots_indexed() { ctl container "$1" "$2" "$3" | jq -c '[.slots | to_entries[] | select(.value != null) | {slot: .key} + .value]'; }
# The open menu's container slots (the grid's view, the drive's disks).
view() { ctl screen | jq -c '[(.slots // [])[] | select(.slot >= 300 and .item != null)]'; }
# How many entries the open grid's view lists, and its first entry's id.
view_len() { view | jq -r 'length'; }
view_first() { view | jq -r '.[0].item // empty'; }
count_of() { # count_of ITEM
    ctl inventory | jq -r --arg item "$1" \
        '[((.hotbar // [])[] | select(.item == $item) | .count), ((.main // [])[] | select(.item == $item) | .count)] | add // 0'
}
# Use the held item in the air: `ctl interact` leaves the crosshair on a block,
# and a use on the transmitter would bind again instead of opening the grid.
# Slice 9: the wireless grid is an item with its own 1,000 FE buffer, charged
# 5 FE per open, and it starts empty — so a use charges it first, as a player's
# charger would. `use_held_raw` skips that charge (the phase that proves an empty
# item opens nothing).
use_held() { charge_grid 1000; ctl look 0 -90 >/dev/null; ctl wait 2; ctl use-item; }
use_held_raw() { ctl look 0 -90 >/dev/null; ctl wait 2; ctl use-item; }
# The network's 1,000 FE buffer drains 30 a tick, and under a loaded slot queue
# `charge_net`'s own 4-second wait can empty it before the use arrives (measured:
# a charged use refused `not enough energy: 12 of 16 FE`). Charge immediately
# before the use, after the aim wait; the chat command and the use queue in order.
use_held_charged() { # use_held_charged DIM X Y Z
    ctl look 0 -90 >/dev/null
    ctl wait 2
    say "execute in $1 run refinedstorage energy $2 $3 $4 1000"
    ctl use-item
}
# Aim level at a block before right-clicking it (`ctl interact` needs a face of
# the block visible from where the player stands; `use_held` looks at the sky).
# Right-click a block with the held item, aiming the crosshair at one of its
# faces: a player binds the grid by right-clicking the transmitter.
use_on_block() { ctl look-at block "$1" "$2" "$3" "$4" >/dev/null; ctl wait 2; ctl use-item; }
# The first player-inventory slot (0-35 in a container menu) holding ITEM.
inv_slot() { # inv_slot ITEM
    ctl screen | jq -r --arg item "$1" \
        '[(.slots // [])[] | select(.slot < 36 and .item == $item)][0].slot // empty'
}
# The first empty player-inventory slot (0-35 in a container menu).
empty_inv_slot() {
    ctl screen | jq -r '[(.slots // [])[] | select(.slot < 36 and .item == null)][0].slot // empty'
}
# Slice 30: give ITEM and shift-click it from the inventory into the open grid's
# network (the pattern grid's proven quick-move deposit). The caller asserts the
# network total afterwards.
deposit_grid_item() { # deposit_grid_item ITEM
    local slot
    # Exactly one: leftovers of the same item from an earlier step would merge
    # in the inventory and the quick-move would carry them all.
    ctl command "clear @s $1" >/dev/null
    ctl give "$1" 1 >/dev/null
    ctl wait 4
    slot=$(inv_slot "$1")
    [ -n "$slot" ] || fail "no $1 in the grid menu's inventory"
    charge_net
    ctl click-slot "$slot" shift
    ctl wait 8
    charge_net
    echo "  deposit $1: network total $(net_items 32 64 22), view $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .item != null) | {slot, item, count}]')"
}
# Slice 30: take every non-empty view slot back and park it in the inventory, so
# the next deposit starts from an empty view. A refused deposit stays in its view
# slot "owned" by the player, and a later deposit merges into it and is never
# retried (measured: the block-mode gold merged into the allow-mode refusal and
# the network stayed at 1).
drain_grid_view() {
    local tries=0 slot empty
    while [ "$tries" -lt 8 ]; do
        tries=$((tries + 1))
        slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300 and .item != null)][0].slot // empty')
        [ -n "$slot" ] || break
        ctl click-slot "$slot"
        ctl wait 2
        empty=$(empty_inv_slot)
        [ -n "$empty" ] || fail "no empty inventory slot for the view's stack"
        ctl click-slot "$empty"
        ctl wait 2
    done
    charge_net
}
# Slice 33: take the view stack of ITEM back to the inventory (a refused
# deposit stays in its view slot owned by the player). Only safe when the
# network holds no other stack of the same id - the caller arranges that.
take_view() { # take_view ITEM
    local slot empty
    slot=$(ctl screen | jq -r --arg item "$1" \
        '[(.slots // [])[] | select(.slot >= 300 and .item == $item)][0].slot // empty')
    [ -n "$slot" ] || fail "no $1 in the grid view to take back"
    ctl click-slot "$slot"
    ctl wait 2
    empty=$(empty_inv_slot)
    [ -n "$empty" ] || fail "no empty inventory slot for the taken $1"
    ctl click-slot "$empty"
    ctl wait 2
}
# How many of ITEM the open grid's view slots list (the refused stacks and the
# network's own entries together).
view_item_count() { # view_item_count ITEM
    ctl screen | jq -r --arg item "$1" \
        '[.slots[] | select(.slot >= 300 and .item == $item) | .count] | add // 0'
}
expect_slots() { # expect_slots JSON
    local got want attempt
    want=$(jq -S -c . <<<"$1")
    # A loaded runner can lag the drive's disk mirror by many ticks after a
    # command (measured 2026-12-23: the last-modified view stayed empty for the
    # first five attempts in two SELFTEST-leg runs). Eight attempts with a
    # longer tick wait absorb that; the assertion stays exact.
    for attempt in 1 2 3 4 5 6 7 8; do
        got=$(view | jq -S -c .)
        if [ "$got" = "$want" ]; then
            echo "  grid view: $got"
            return 0
        fi
        # A loaded box can lag the drive's disk mirror by a tick or two after a
        # command: pay the network if one is named and let it tick, then read
        # again. The assertion stays exact - a real mismatch still fails.
        if [ -n "$NET" ]; then charge_net; fi
        ctl wait 8 >/dev/null
    done
    fail "the grid's view is $got, expected $want"
}
info() { # info X Y Z: the /refinedstorage info line
    say "refinedstorage info $1 $2 $3"
    ctl wait 4 >/dev/null
    ctl messages 6 | jq -r '.chat[]' | grep -m1 -E 'Refined Storage network|No Refined Storage' || true
}
# Only the chat lines a command printed: `events --since <seq>` names the
# sequence from before the command, so an earlier phase's feedback can neither
# satisfy nor break an assertion.
event_seq() { ctl events | jq -r '.last'; }
since_seq() { ctl events --since "$1" | jq -r '.events[] | select(.event == "chat") | .text'; }
# A /refinedstorage command's parsed reply: the lines it printed, oldest first.
reply() { # reply "command text"
    local seq
    seq=$(event_seq)
    say "$1"
    ctl wait 4 >/dev/null
    since_seq "$seq"
}
expect_reply() { # expect_reply "command text" "text the reply must contain"
    local line
    line=$(reply "$1")
    echo "  /$1 -> $line"
    case "$line" in
        *"$2"*) ;;
        *) fail "expected '$1' to answer '$2', got '$line'" ;;
    esac
}
expect_info() { # expect_info X Y Z TEXT
    local line
    line=$(info "$1" "$2" "$3")
    echo "  info($1,$2,$3): $line"
    case "$line" in
        *"$4"*) ;;
        *) fail "expected /refinedstorage info to say '$4', got '$line'" ;;
    esac
}
# The transmitter's own info line (a second chat line, after the network's):
# `expect_info` reads the network line only.
expect_range() { # expect_range X Y Z TEXT
    local line
    line=$(reply "refinedstorage info $1 $2 $3" | grep -m1 'Wireless transmitter' || true)
    echo "  info($1,$2,$3) range: $line"
    case "$line" in
        *"$4"*) ;;
        *) fail "expected the transmitter's range line to say '$4', got '$line'" ;;
    esac
}
# A machine's own info line (a second chat line after the network's): its
# upgrade counts, the work interval they set, and its filter entries.
expect_machine() { # expect_machine X Y Z TEXT
    local line
    line=$(reply "refinedstorage info $1 $2 $3" | grep -m1 -E '^(Importer|Exporter)' || true)
    echo "  info($1,$2,$3) machine: $line"
    case "$line" in
        *"$4"*) ;;
        *) fail "expected the machine's info line to say '$4', got '$line'" ;;
    esac
}
# Open a block's menu, asking again when a click did not register: a right
# click is a press/release pair, and on a loaded box one occasionally reaches
# the server without opening the menu (measured while other legs ran here). The
# assertion is the slot count that follows, never the retry.
open_menu() { # open_menu X Y Z EXPECTED_CONTAINER_SLOTS
    local tries got
    for tries in 1 2 3; do
        # A click occasionally fails outright on a loaded box; the slot-count
        # assertion below is the proof, so absorb the click's own failure here.
        ctl interact "$1" "$2" "$3" >/dev/null 2>&1 || true
        ctl wait 8 || true
        got=$(ctl screen 2>/dev/null | jq -r '[ (.slots // [])[] | select(.slot >= 300)] | length' 2>/dev/null || echo 0)
        [ "${got:-0}" = "$4" ] && return 0
        ctl close >/dev/null 2>&1 || true
        ctl wait 4
    done
    fail "the menu at $1,$2,$3 has ${got:-0} container slots, expected $4: $(ctl screen | jq -c '{screen,slots:((.slots // [])|length)}')"
}
shot() { # shot NAME: the rendered GUI of the leg, for the hosted e2e-shots artifact
    [ -n "${SHOT_DIR:-}" ] || return 0
    mkdir -p "$SHOT_DIR"
    if ctl screenshot "$SHOT_DIR/$1.png" >/dev/null 2>&1 && [ -f "$SHOT_DIR/$1.png" ]; then
        echo "  screenshot $1: sha256 $(sha256sum "$SHOT_DIR/$1.png" | cut -d' ' -f1) ($(stat -c%s "$SHOT_DIR/$1.png") B)"
    else
        echo "  screenshot $1: no PNG written"
    fi
}
# How many items `/refinedstorage info` totals for a network.
net_items() { # net_items X Y Z
    info "$1" "$2" "$3" | sed -n 's/.*disks, \([0-9]*\) items.*/\1/p'
}
# A drive's own info line (a second chat line after the network's): every disk in
# it and the room its item gives it (`… 4096/4096 items`, and `… 65536/unlimited` for
# the creative variant, which reports no ceiling at all).
expect_drive() { # expect_drive X Y Z TEXT
    local line
    line=$(reply "refinedstorage info $1 $2 $3" | grep -m1 'Disk drive' || true)
    echo "  info($1,$2,$3) drive: $line"
    case "$line" in
        *"$4"*) ;;
        *) fail "expected the drive's info line to say '$4', got '$line'" ;;
    esac
}
# Fill a drive's first slot with a disk whose saved component holds COUNT
# cobblestone — the shape a disk carries between worlds (its item's own
# `refinedstorage:storage` component: `{capacity, stacks}`). CAPACITY is what the
# component records; 0 is the creative disk's unlimited marker.
fill_drive() { # fill_drive X Y Z ITEM CAPACITY COUNT
    ctl command "data merge block $1 $2 $3 {Items:[{Slot:0b,id:\"$4\",count:1,components:{\"refinedstorage:storage\":{capacity:$5,stacks:[{id:\"minecraft:cobblestone\",count:$6}]}}}]}" >/dev/null
    ctl wait 8
}
# The player's saved advancement progress (`players/advancements/<uuid>.json`),
# written by `ctl save`. The game's data folder is the launch directory
# (`$SCRATCH`), not `HORIZON_HOME`.
adv_file() { ls -t "$SCRATCH"/saves/*/players/advancements/*.json 2>/dev/null | head -1; }
block() { ctl block "$1" "$2" "$3" | jq -r '.state'; }
expect_state() { # expect_state X Y Z TEXT
    local got
    got=$(block "$1" "$2" "$3")
    case "$got" in
        *"$4"*) ;;
        *) fail "the block at $1,$2,$3 is $got, expected $4" ;;
    esac
    echo "  block($1,$2,$3): $got"
}

# Charge a network's buffer through the controller's own energy capability, the
# way an FE cable would: the harness has no generator at this pin, so the
# command is the source (upstream's controller is filled by its neighbours).
# `charge DIM X Y Z [amount]` names any block of the network, in that dimension.
# A network pays per tick (a grid 10, a drive 10 plus 4 a disk, a transmitter
# 16 plus 8 a range upgrade) and per work pass (a machine 2 plus its upgrades),
# exactly as upstream's `doWork` does, so a long leg charges before it reads.
charge() { # charge DIM X Y Z [amount]
    say "execute in $1 run refinedstorage energy $2 $3 $4 ${5:-1000}"
    ctl wait 4
}
# The same, asserted: the energy phase prints the reply and checks it names the
# buffer, so the charge command itself is evidence there.
charge_ok() { # charge_ok DIM X Y Z [amount]
    expect_reply "execute in $1 run refinedstorage energy $2 $3 $4 ${5:-1000}" "FE"
}
# The wireless grid's own buffer (slice 9), the item-side twin of the two above:
# upstream's grid item is an `ItemEnergyStorage` of 1,000 FE, and the harness has
# no charger at this pin.
charge_grid() { # charge_grid [amount]
    say "refinedstorage charge ${1:-1000}"
    ctl wait 4
}
# The held grid's buffer as `/refinedstorage grid` prints it: STORED CAPACITY
# TICK (`Wireless grid energy: <stored>/<capacity> FE, t=<server tick>`).
grid_energy() {
    reply "refinedstorage grid" \
        | sed -n 's/.*energy: \([0-9]*\)\/\([0-9]*\) FE, t=\([0-9]*\)$/\1 \2 \3/p'
}
# The network the current phase works on, and a top-up for it: every node pays
# its reference charge per tick (a grid 10, a drive 10 + 4 a disk, a
# transmitter 16 + 8 a range upgrade) and a machine per work pass, so a
# 1,000 FE buffer lasts ordinary leg lengths. The harness has no generator, so
# this stands in for one; a phase with no network set charges nothing.
NET=""
net() { # net DIM X Y Z
    NET="$1 $2 $3 $4"
}
charge_net() {
    # shellcheck disable=SC2086 # the four words are the network's coordinates
    [ -n "$NET" ] && charge $NET
}
# The network's energy as `/refinedstorage info` prints it: STORED CAPACITY TICK.
energy_of() { # energy_of X Y Z -> "stored capacity tick"
    info "$1" "$2" "$3" | sed -n 's/.*energy \([0-9]*\)\/\([0-9]*\) FE, drawing [0-9]*\/tick.* t=\([0-9]*\)$/\1 \2 \3/p'
}

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() {
    rm -f "$SOCK"
    cd "$SCRATCH"
    local code=0
    "$CTL" --socket "$SOCK" launch \
        --game "$GAME" --world "$WORLD" --seed 20261105 --creative --offscreen --wait \
        --resources "$RES" >"$SCRATCH/game-console.log" 2>&1 || code=$?
    if [ "$code" -ne 0 ]; then
        # The console log lives in the scratch dir and is not archived; print
        # its tail into the transcript so a failed launch is diagnosable.
        echo "FAIL: the game launch exited $code; console tail:"
        tail -n 80 "$SCRATCH/game-console.log" 2>/dev/null || true
        return "$code"
    fi
    ctl wait-ready 120
    ctl wait 40
}

# The first launch only: a stone floor and a clear volume in The End.
arena() {
    ctl command "execute in minecraft:the_end run tp @s 40.5 64 3.5"
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5
        if [ "$(ctl block 40 63 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the End arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill 32 63 -8 56 63 24 minecraft:stone"
    ctl command "execute in minecraft:the_end run fill 32 64 -8 56 74 24 minecraft:air"
    ctl command "execute in minecraft:the_end run kill @e[type=item]"
    # The End dragon otherwise flies through the arena and kills the player in
    # the middle of unrelated phases (measured as intermittent FAILs under a
    # loaded box). The arena is far from the exit podium, so removing it cannot
    # trigger the end credits; no assertion in this leg names the dragon.
    ctl command "execute in minecraft:the_end run kill @e[type=minecraft:ender_dragon]" >/dev/null 2>&1 || true
    ctl wait 20
}

echo "== launch (The End arena, the flat package) =="
launch
arena

echo "== the storage block's redstone mode: HIGH and LOW gate its storage =="
# Slice 51 (gap 11, on the storage block): upstream's `RedstoneMode` (IGNORE,
# HIGH, LOW) sits on every network block entity and gates `calculateActive`; an
# inactive storage block is not part of the network's storage, so a grid on it
# lists none of the block's items and refuses a deposit. The rig is the grid
# phase's arena plus a two-wire dust line on the storage block's south side,
# fed by a redstone block that is placed and removed - the line's own power is
# asserted each time, so the block's input is parsed, not assumed.
ctl command "execute in minecraft:the_end run tp @s 100.5 88 104.5" >/dev/null
ctl command "execute in minecraft:the_end run fill 96 87 96 108 87 108 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 96 88 96 108 92 108 minecraft:air" >/dev/null
ctl wait 8
ctl command "execute in minecraft:the_end run setblock 100 88 100 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 101 88 100 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 100 refinedstorage:1k_storage_block" >/dev/null
ctl command "execute in minecraft:the_end run setblock 103 88 100 refinedstorage:grid" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 101 minecraft:redstone_wire" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 102 minecraft:redstone_wire" >/dev/null
ctl wait 10
net minecraft:the_end 100 88 100
charge_net
ctl tp 103.5 88 102.5
# One item from the inventory shift-clicked into the open grid: the deposit
# probe the mode decides. The caller asserts the network total afterwards.
storage_deposit() { # storage_deposit ITEM
    ctl command "clear @s $1" >/dev/null
    ctl give "$1" 1 >/dev/null
    ctl wait 4
    local slot
    slot=$(inv_slot "$1")
    [ -n "$slot" ] || fail "no $1 in the grid menu's inventory"
    charge_net
    ctl click-slot "$slot" shift
    ctl wait 8
    charge_net
}
# The default IGNORE works with no input: five diamonds seed the block and the
# grid lists them.
open_menu 103 88 100 54
charge_net
ctl command "clear @s minecraft:diamond" >/dev/null
ctl give minecraft:diamond 5 >/dev/null
ctl wait 4
ctl click-slot "$(inv_slot minecraft:diamond)" shift
ctl wait 8
charge_net
[ "$(net_items 100 88 100)" = 5 ] || fail "the IGNORE-mode storage block took no deposit: $(net_items 100 88 100)"
[ "$(view_len)" = 1 ] || fail "the IGNORE-mode storage block is not listed: $(view)"
ctl close
ctl wait 4
echo "  ignore, unpowered: the 5 diamonds are stored and listed"
# HIGH with no redstone: the block is inactive, so the grid lists nothing and a
# deposit is refused (the item stays in the view as the player's, taken back).
expect_reply "refinedstorage storage 102 88 100 redstone high" "redstone high"
expect_reply "refinedstorage storage 102 88 100" "access insert_extract, void off, priority insert 0 extract 0, fuzzy off, redstone high"
charge_net
ctl wait 6
open_menu 103 88 100 54
[ "$(view_len)" = 0 ] || fail "the HIGH-mode storage block still listed with no redstone: $(view)"
storage_deposit minecraft:emerald
[ "$(net_items 100 88 100)" = 0 ] || fail "the HIGH-mode storage block took a deposit: $(net_items 100 88 100)"
[ "$(view_item_count minecraft:emerald)" = 1 ] || fail "the refused emerald did not stay in the view: $(view)"
take_view minecraft:emerald
ctl command "clear @s minecraft:emerald" >/dev/null
ctl close
ctl wait 4
echo "  high, unpowered: the storage left the network (view empty, deposit refused)"
# The powered dust line restores it: the redstone block feeds the far wire 15,
# the near wire 14, and the storage block reads the near wire.
ctl command "execute in minecraft:the_end run setblock 102 88 103 minecraft:redstone_block" >/dev/null
ctl wait 6
expect_state 102 88 102 "power=15"
expect_state 102 88 101 "power=14"
charge_net
ctl wait 6
open_menu 103 88 100 54
[ "$(view_len)" = 1 ] || fail "the powered HIGH-mode storage block did not list: $(view)"
storage_deposit minecraft:gold_ingot
[ "$(net_items 100 88 100)" = 6 ] || fail "the powered HIGH-mode storage block refused a deposit: $(net_items 100 88 100)"
shot storage-redstone
ctl close
ctl wait 4
echo "  high, powered: the line powers the block (15 -> 14) and it works again"
# LOW is the inverse on the same line: powered blocks, unpowered works.
expect_reply "refinedstorage storage 102 88 100 redstone low" "redstone low"
charge_net
ctl wait 6
open_menu 103 88 100 54
[ "$(view_len)" = 0 ] || fail "the LOW-mode storage block listed while powered: $(view)"
storage_deposit minecraft:emerald
[ "$(net_items 100 88 100)" = 0 ] || fail "the LOW-mode storage block took a deposit while powered: $(net_items 100 88 100)"
[ "$(view_item_count minecraft:emerald)" = 1 ] || fail "the refused emerald did not stay in the view: $(view)"
take_view minecraft:emerald
ctl command "clear @s minecraft:emerald" >/dev/null
ctl close
ctl wait 4
echo "  low, powered: the inverse on the same line (view empty, deposit refused)"
ctl command "execute in minecraft:the_end run setblock 102 88 103 minecraft:air" >/dev/null
ctl wait 6
charge_net
ctl wait 6
open_menu 103 88 100 54
[ "$(view_len)" = 2 ] || fail "the unpowered LOW-mode storage block did not list: $(view)"
storage_deposit minecraft:emerald
[ "$(net_items 100 88 100)" = 7 ] || fail "the unpowered LOW-mode storage block refused a deposit: $(net_items 100 88 100)"
ctl close
ctl wait 4
echo "  low, unpowered: it works"
# IGNORE works in both input states.
expect_reply "refinedstorage storage 102 88 100 redstone ignore" "redstone ignore"
charge_net
ctl wait 6
open_menu 103 88 100 54
[ "$(view_len)" = 3 ] || fail "the IGNORE-mode storage block did not list while unpowered: $(view)"
ctl close
ctl command "execute in minecraft:the_end run setblock 102 88 103 minecraft:redstone_block" >/dev/null
ctl wait 6
charge_net
ctl wait 6
open_menu 103 88 100 54
[ "$(view_len)" = 3 ] || fail "the IGNORE-mode storage block did not list while powered: $(view)"
ctl close
ctl wait 4
echo "  ignore: works powered and unpowered"
expect_reply "refinedstorage storage 102 88 100 redstone sideways" "Unknown redstone mode sideways"
# Counterfactual: the pre-slice answer (a storage block with no redstone gate)
# fails now that HIGH blocks an unpowered block.
ctl command "execute in minecraft:the_end run setblock 102 88 103 minecraft:air" >/dev/null
expect_reply "refinedstorage storage 102 88 100 redstone high" "redstone high"
ctl wait 6
if [ "$SELFTEST" = storageredstone ]; then
    charge_net
    storage_deposit minecraft:emerald
    echo "(selftest: must fail) asserting the HIGH-mode storage block still took a deposit with no redstone"
    [ "$(net_items 100 88 100)" = 8 ] || fail "the HIGH-mode storage block refused the deposit"
fi
ctl command "execute in minecraft:the_end run fill 96 88 96 108 92 108 minecraft:air" >/dev/null
ctl wait 6


echo "== the wireless advancement starts unobtained =="
ctl save
ctl wait 10
before=$(adv_file)
[ -n "$before" ] || fail "no player advancements file under $SCRATCH/saves"
echo "  advancement before the give: $(jq -c '.["refinedstorage:wireless"] // "absent"' "$before")"
if jq -e 'has("refinedstorage:wireless")' "$before" >/dev/null; then
    fail "the player already had refinedstorage:wireless before obtaining a transmitter"
fi

echo "== the overworld transmitter, for the cross-dimension use =="
net minecraft:overworld 40 64 0
# The player starts in the overworld; the network there is built and ticked now,
# then the chunks are force-loaded so a use from the End can still find it.
ctl command "execute in minecraft:overworld run tp @s 41.5 64 2.5"
charge_net
ctl wait 40
ctl command "execute in minecraft:overworld run fill 32 63 -8 56 63 24 minecraft:stone"
ctl command "execute in minecraft:overworld run fill 32 64 -8 56 74 24 minecraft:air"
ctl wait 10
ctl command "execute in minecraft:overworld run setblock 40 64 0 refinedstorage:controller"
ctl command "execute in minecraft:overworld run setblock 41 64 0 refinedstorage:cable"
ctl command "execute in minecraft:overworld run setblock 41 64 1 refinedstorage:wireless_transmitter[facing=north]"
ctl command "execute in minecraft:overworld run forceload add 32 0 48 8"
ctl wait 12
charge minecraft:overworld 40 64 0
expect_state 41 64 1 'facing=north'
expect_state 41 64 1 'active=true'
charge_net
expect_info 41 64 1 "online (3 nodes, 1 controller, 0 drive, 0 grid, 1 transmitter)"
# Back to the End: everything after this reads the End.
ctl command "execute in minecraft:the_end run tp @s 40.5 64 3.5"
charge_net
ctl wait 20

echo "== the network is built: controller, cable, disk drive, grid =="
net minecraft:the_end 40 64 0
ctl command "execute in minecraft:the_end run setblock 40 64 0 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 41 64 0 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 42 64 0 refinedstorage:disk_drive"
ctl command "execute in minecraft:the_end run setblock 43 64 0 refinedstorage:grid"
ctl wait 12
charge minecraft:the_end 40 64 0
expect_state 41 64 0 'west=true'
expect_state 41 64 0 'east=true'
expect_state 41 64 0 'north=false'
expect_state 43 64 0 'active=true'
charge_net
expect_info 43 64 0 "online (4 nodes, 1 controller, 1 drive, 1 grid); 0 disks, 0 items in 0 resources"

echo "== the wireless transmitter joins through its facing side only =="
net minecraft:the_end 52 64 4
ctl command "execute in minecraft:the_end run setblock 52 64 4 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 53 64 4 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 54 64 4 refinedstorage:wireless_transmitter[facing=east]"
ctl wait 12
# Facing away from the cable (east, nothing there): its own offline component.
expect_state 54 64 4 'facing=east'
expect_state 54 64 4 'active=false'
charge_net
expect_info 54 64 4 "offline (1 nodes, 0 controller, 0 drive, 0 grid, 1 transmitter)"
# Turned to face the cable (west): the controller's network, so active.
ctl command "execute in minecraft:the_end run setblock 54 64 4 refinedstorage:wireless_transmitter[facing=west]"
ctl wait 12
charge minecraft:the_end 52 64 4
expect_state 54 64 4 'facing=west'
expect_state 54 64 4 'active=true'
charge_net
expect_info 54 64 4 "online (3 nodes, 1 controller, 0 drive, 0 grid, 1 transmitter)"

echo "== /refinedstorage info names the transmitter and its range =="
transmitter_lines=$(reply "refinedstorage info 54 64 4")
echo "$transmitter_lines" | sed 's/^/  info(54,64,4): /'
echo "$transmitter_lines" | grep -q 'Wireless transmitter at 54,64,4: range 16 blocks, active' \
    || fail "the transmitter's info line does not name its range: $transmitter_lines"
# The differential: the same command on the cable names no range at all.
cable_lines=$(reply "refinedstorage info 53 64 4")
echo "$cable_lines" | sed 's/^/  info(53,64,4): /'
if echo "$cable_lines" | grep -q 'range'; then
    fail "a cable's info named a range: $cable_lines"
fi

echo "== a use in range is accepted, beyond it refused naming the reason =="
charge minecraft:the_end 52 64 4
ctl tp 54.5 64 6.5 # exact coordinates: `tp @s` would centre them
ctl wait 6
# Charged immediately before each command: the transmitter draws 16 FE/tick and
# a loaded box's chat round trip can outlast a 1,000 FE buffer charged earlier.
charge minecraft:the_end 52 64 4
expect_reply "refinedstorage wireless 54 64 4 minecraft:the_end" "accepted (2.5 of 16 blocks"
# The boundary is inclusive: exactly 16 blocks out (z = 4 + 16), same y, same x.
ctl tp 54 64 20
ctl wait 6
charge minecraft:the_end 52 64 4
expect_reply "refinedstorage wireless 54 64 4 minecraft:the_end" "accepted (16.0 of 16 blocks"
ctl tp 54 64 21
ctl wait 6
charge minecraft:the_end 52 64 4
if [ "$SELFTEST" = 1 ]; then
    echo "(selftest, must fail) asserting a use 17 blocks out is accepted"
    expect_reply "refinedstorage wireless 54 64 4 minecraft:the_end" "accepted (17.0 of 16 blocks"
else
    expect_reply "refinedstorage wireless 54 64 4 minecraft:the_end" "refused (out of range: 17.0 > 16 blocks"
fi

echo "== an offline transmitter refuses a use within its range =="
ctl tp 54.5 64 6.5 # exact coordinates: `tp @s` would centre them
ctl command "execute in minecraft:the_end run setblock 54 64 4 refinedstorage:wireless_transmitter[facing=east]"
ctl wait 12
expect_state 54 64 4 'active=false'
expect_reply "refinedstorage wireless 54 64 4 minecraft:the_end" "refused (the network is offline)"
ctl command "execute in minecraft:the_end run setblock 54 64 4 refinedstorage:wireless_transmitter[facing=west]"
ctl wait 12
charge minecraft:the_end 52 64 4
expect_state 54 64 4 'active=true'
# A position that holds no transmitter is not a wireless use at all.
expect_reply "refinedstorage wireless 52 64 4 minecraft:the_end" "No wireless transmitter there."

echo "== a use from another dimension is refused, and only the dimension differs =="
# The overworld network sits at the same coordinates as this End spot, so the
# two commands below differ in the dimension the use happens in and nothing else.
ctl command "execute in minecraft:the_end run tp @s 41.5 64 2.5"
ctl wait 6
charge minecraft:overworld 40 64 0
expect_reply "refinedstorage wireless 41 64 1 minecraft:overworld" "refused (different dimension)"
expect_reply "execute in minecraft:overworld run refinedstorage wireless 41 64 1 minecraft:overworld" "accepted (1.6 of 16 blocks"

echo "== the item places against the clicked face and turns to face it =="
# The advancement before the item is obtained: the player's saved progress has no
# entry (the pre-check ran right after the arena).
# Upstream's `DefaultDirectionType.FACE_CLICKED` answers `clickedFace.getOpposite()`
# (toward the block the machine was placed on), which is what the slice-7 fix
# applies; the machine below is the same click, read back as `south`.
ctl command "execute in minecraft:the_end run setblock 55 64 6 minecraft:stone"
ctl command "execute in minecraft:the_end run tp @s 56.5 64 5.5"
ctl wait 6
ctl give refinedstorage:wireless_transmitter 1
ctl wait 4
ctl select refinedstorage:wireless_transmitter
ctl wait 4
charge_net
ctl interact 55 64 6 north
ctl wait 8
expect_state 55 64 5 'refinedstorage:wireless_transmitter'
expect_state 55 64 5 'facing=south'
charge_net
ctl wait 20
ctl save
ctl wait 10
after=$(adv_file)
[ -n "$after" ] || fail "no player advancements file under $SCRATCH/saves"
echo "  advancement after the transmitter alone: $(jq -c '.["refinedstorage:wireless"] // "absent"' "$after")"
# Upstream's criteria need the wireless grid *and* a transmitter in the
# inventory (data/refinedstorage/advancement/wireless.json), so a transmitter
# alone must not grant it; the grid half is asserted in the wireless grid
# section below, where the item is obtained.
if jq -e '.["refinedstorage:wireless"].done == true' "$after" >/dev/null; then
    fail "a wireless transmitter alone granted refinedstorage:wireless: $(jq -c '.["refinedstorage:wireless"]' "$after")"
fi

echo "== the transmitter block drops itself =="
# The stone the item was placed against is removed, and the player stands two
# blocks south: `ctl break` aims at the block's centre, and the nub is 4x4x10,
# so a ray from above grazes past it (measured: "no face ... is visible").
ctl command "execute in minecraft:the_end run setblock 55 64 6 minecraft:air"
ctl command "gamemode survival"
ctl give minecraft:diamond_pickaxe 1
ctl wait 4
ctl select minecraft:diamond_pickaxe
ctl command "execute in minecraft:the_end run tp @s 55.5 64 7.5"
ctl wait 6
# The transmitter is a nub: aim its top face rather than let the aimmer pick.
ctl look-at block 55 64 5 up >/dev/null 2>&1 || true
ctl wait 2
broken=$(ctl break 55 64 5) || fail "cannot break the transmitter: $broken"
echo "  transmitter drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:wireless_transmitter"] // 0')" -ge 1 ] \
    || fail "the transmitter did not drop itself: $(echo "$broken" | jq -c '.drops')"
ctl command "gamemode creative"
ctl command "clear @s"
ctl wait 4

echo "== the grid opens its 9x6 menu, empty with no disk =="
net minecraft:the_end 40 64 0
charge minecraft:the_end 40 64 0
ctl command "execute in minecraft:the_end run tp @s 42.5 64 2.5"
ctl wait 4
charge_net
open_menu 43 64 0 54
charge_net
expect_slots '[]'
ctl close
ctl wait 4

echo "== a storage disk right-clicked onto the drive goes in, out of the hand =="
ctl give refinedstorage:1k_storage_disk 1
ctl wait 4
ctl select refinedstorage:1k_storage_disk
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 41.5 64 2.5"
ctl wait 4
charge_net
ctl interact 42 64 0
ctl wait 8
[ "$(count_of refinedstorage:1k_storage_disk)" = 0 ] \
    || fail "the disk stayed in the hand: $(ctl inventory | jq -c '[.hotbar[] | select(.item == "refinedstorage:1k_storage_disk")]')"
slots 42 64 0 | jq -e '[.[] | select(.item == "refinedstorage:1k_storage_disk")] | length == 1' >/dev/null \
    || fail "the drive does not hold the disk: $(slots 42 64 0)"
echo "  drive: $(slots 42 64 0)"
charge_net
expect_info 43 64 0 "1 disks, 0 items in 0 resources"

echo "== items deposited through the grid's menu are on the network =="
charge minecraft:the_end 40 64 0
ctl give minecraft:diamond 5
ctl give minecraft:gold_ingot 3
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 42.5 64 2.5"
ctl wait 4
charge_net
ctl interact 43 64 0
ctl wait 8
diamond_slot=$(inv_slot minecraft:diamond)
[ -n "$diamond_slot" ] || fail "no diamond stack in the menu's player inventory: $(ctl screen | jq -c '[.slots[] | select(.item != null)]')"
charge_net
ctl click-slot "$diamond_slot"
ctl wait 2
charge_net
ctl click-slot 300
ctl wait 8
gold_slot=$(inv_slot minecraft:gold_ingot)
[ -n "$gold_slot" ] || fail "no gold stack in the menu's player inventory"
charge_net
ctl click-slot "$gold_slot"
ctl wait 2
charge_net
ctl click-slot 301
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
[ "$(count_of minecraft:diamond)" = 0 ] || fail "5 diamonds are still in the inventory"
charge_net
expect_info 43 64 0 "1 disks, 8 items in 2 resources"

echo "== the grid's sort order through the command =="
charge minecraft:the_end 40 64 0
# Upstream's default is quantity ascending: the 3 gold before the 5 diamonds.
expect_reply "refinedstorage grid 43 64 0" "sort quantity ascending"
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
# Descending quantity puts the larger stack first.
expect_reply "refinedstorage grid 43 64 0 sort quantity desc" "sort quantity descending"
expect_slots '[{"slot":300,"item":"minecraft:diamond","count":5},{"slot":301,"item":"minecraft:gold_ingot","count":3}]'
if [ "$SELFTEST" = gridsort ]; then
    echo "(selftest: must fail) asserting the default order after sort quantity desc"
    expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
fi
# By id: minecraft:diamond sorts before minecraft:gold_ingot.
expect_reply "refinedstorage grid 43 64 0 sort id" "sort id ascending"
expect_slots '[{"slot":300,"item":"minecraft:diamond","count":5},{"slot":301,"item":"minecraft:gold_ingot","count":3}]'
# An unknown field is refused naming it.
expect_reply "refinedstorage grid 43 64 0 sort nope" "Unknown sort field nope"
# Upstream's fourth field reads each resource's last change: the gold was
# deposited after the diamonds, so the newest-first order lists the gold first.
expect_reply "refinedstorage grid 43 64 0 sort last_modified" "sort last_modified descending"
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
# Back to the default for the phases after this one.
expect_reply "refinedstorage grid 43 64 0 sort quantity asc" "sort quantity ascending"
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
shot grid-sort

echo "== the grid's view type and autocraftable filter through the command =="
charge minecraft:the_end 40 64 0
# The readout names both settings; the default lists both resources.
expect_reply "refinedstorage grid 43 64 0" "view all, filter off"
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
# Upstream's non-autocraftable view: nothing here is autocraftable, so the
# same two resources stay listed.
expect_reply "refinedstorage grid 43 64 0 view storable" "view storable, filter off"
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
# The craftable view needs a pattern and a crafting queue: refused, naming the gap.
expect_reply "refinedstorage grid 43 64 0 view craftable" "blocked(no-autocrafting-system)"
# The filter toggle is the same rule: on is refused the same way, off reads back.
expect_reply "refinedstorage grid 43 64 0 filter autocraftable on" "blocked(no-autocrafting-system)"
expect_reply "refinedstorage grid 43 64 0 filter off" "view storable, filter off"
# An unknown view is refused naming it.
expect_reply "refinedstorage grid 43 64 0 view nope" "Unknown view nope"
# Back to the all view for the phases after this one.
expect_reply "refinedstorage grid 43 64 0 view all" "view all, filter off"
if [ "$SELFTEST" = gridview ]; then
    echo "(selftest: must fail) asserting the craftable view listed the diamonds"
    say "refinedstorage grid 43 64 0 view craftable"
    ctl wait 8
    charge_net
    expect_slots '[{"slot":300,"item":"minecraft:diamond","count":5}]'
fi
shot grid-view

echo "== the search filters the grid's listing =="
charge minecraft:the_end 40 64 0
say "refinedstorage filter 43 64 0 gold"
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
say "refinedstorage filter 43 64 0 diamond"
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:diamond","count":5}]'
ctl messages 6 | jq -r '.chat[]' | grep -q 'Grid search: diamond' \
    || fail "no search feedback in chat"
say "refinedstorage filter 43 64 0"
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'

echo "== the search query language: @mod, #tag, !, ||, counts, quotes =="
# One more resource, of another mod and in a tag the others are not in, so
# every term has something to include and something to leave out.
charge minecraft:the_end 40 64 0
ctl give refinedstorage:silicon 2
ctl wait 4
charge_net
silicon_slot=$(inv_slot refinedstorage:silicon)
[ -n "$silicon_slot" ] || fail "no silicon stack in the menu's player inventory"
ctl click-slot "$silicon_slot"
ctl wait 2
charge_net
# Slot 302 is the first empty view slot: a click on an occupied one swaps
# with the cursor instead of depositing.
ctl click-slot 302
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"refinedstorage:silicon","count":2},{"slot":301,"item":"minecraft:gold_ingot","count":3},{"slot":302,"item":"minecraft:diamond","count":5}]'
# `@` is the mod id (the id's namespace).
say "refinedstorage filter 43 64 0 @minecraft"
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
say "refinedstorage filter 43 64 0 @refinedstorage"
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"refinedstorage:silicon","count":2}]'
# `#` is a tag name: the silicon is in c:silicon, the others are not.
say "refinedstorage filter 43 64 0 #c:silicon"
ctl wait 8
charge_net
if [ "$SELFTEST" = search ]; then
    echo "(selftest: asserting a tag term lists a resource outside the tag)"
    expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
else
    expect_slots '[{"slot":300,"item":"refinedstorage:silicon","count":2}]'
fi
# A tag nobody is in lists nothing: the tag read is not "match everything".
say "refinedstorage filter 43 64 0 #no_such_tag"
ctl wait 8
charge_net
expect_slots '[]'
# `!` negates.
say "refinedstorage filter 43 64 0 !minecraft"
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"refinedstorage:silicon","count":2}]'
# `||` is either side.
say "refinedstorage filter 43 64 0 gold||diamond"
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
# Count comparisons read the network total, not the stack.
say "refinedstorage filter 43 64 0 >4"
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:diamond","count":5}]'
say "refinedstorage filter 43 64 0 =3"
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
# A quoted literal is one term.
say "refinedstorage filter 43 64 0 \"gold_ing\""
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
# Parentheses group, and `&&` binds tighter than `||`.
say "refinedstorage filter 43 64 0 (gold||diamond) && >4"
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:diamond","count":5}]'
say "refinedstorage filter 43 64 0"
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"refinedstorage:silicon","count":2},{"slot":301,"item":"minecraft:gold_ingot","count":3},{"slot":302,"item":"minecraft:diamond","count":5}]'
# Take the silicon back out so the phases after this one read the same view
# they did before it (gold then diamond).
ctl click-slot 300 shift
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
[ "$(count_of refinedstorage:silicon)" = 2 ] \
    || fail "the withdrawn silicon is not in the inventory: $(ctl inventory | jq -c '[.hotbar // [], .main // []]')"

echo "== a shift-click on the diamond view withdraws it into the inventory =="
charge minecraft:the_end 40 64 0
charge_net
ctl click-slot 301 shift
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
[ "$(count_of minecraft:diamond)" = 5 ] \
    || fail "the withdrawn diamonds are not in the inventory: $(ctl inventory | jq -c '[.hotbar // [], .main // []]')"
charge_net
expect_info 43 64 0 "1 disks, 3 items in 1 resources"
ctl close
ctl wait 4

echo "== every dyed grid is a grid: 15 ids, the same 54-slot view as the base =="
python3 "$PORT/tools/gen_dyed_grids.py" --check || fail "the dyed grid content drifted from its generator"
# Upstream registers one grid block per dye (#refinedstorage:grids names 16
# variants; light_blue is the base grid's model, so the port carries 15 more).
# The dyed grid is the same kind as the base: its own block id, the same
# 9x6 menu, the same view of the same disk. The base variant is the
# differential: the same network, the same state, one menu at a time.
ctl command "execute in minecraft:the_end run tp @s 40.5 64 13.5"
x=40
for colour in white orange magenta yellow lime pink gray light_gray cyan purple blue brown green red black; do
    ctl command "execute in minecraft:the_end run setblock $x 64 11 refinedstorage:${colour}_grid" >/dev/null
    x=$((x + 1))
done
ctl wait 10
x=40
for colour in white orange magenta yellow lime pink gray light_gray cyan purple blue brown green red black; do
    expect_state "$x" 64 11 "refinedstorage:${colour}_grid"
    x=$((x + 1))
done
# The row was only for the read-back: it is a controller-less network of grids,
# and the phases after this one count the first network's nodes.
ctl command "execute in minecraft:the_end run fill 40 64 11 54 74 11 minecraft:air" >/dev/null
ctl wait 8
ctl command "execute in minecraft:the_end run setblock 44 64 0 refinedstorage:white_grid[facing=north]" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 44.5 64 2.5"
ctl wait 8
# The 1,000 FE buffer must hold the charge of both grids and the drive for the
# active assertion below (the row phase above spent ticks without a top-up).
charge_net
expect_state 44 64 0 'refinedstorage:white_grid'
expect_state 44 64 0 'active=true'
charge_net
expect_info 44 64 0 "5 nodes, 1 controller, 1 drive, 2 grid"
open_menu 44 64 0 54
charge_net
# Two grids of one network never show the same items twice (the phase above):
# the base grid at 43,64,0 has already promised the 3 gold, so the dyed grid
# shows nothing of it. A resource no other grid promises proves the same menu
# reconciles: the 2 diamonds deposited below appear here and leave again.
expect_slots '[]'
ctl command "clear @s minecraft:diamond" >/dev/null
ctl give minecraft:diamond 2
ctl wait 4
ctl click-slot "$(inv_slot minecraft:diamond)"
ctl wait 2
charge_net
ctl click-slot 300
ctl wait 8
charge_net
if [ "$SELFTEST" = dyedgrid ]; then
    echo "(selftest: must fail) asserting the dyed grid's view is empty"
    expect_slots '[]'
else
    expect_slots '[{"slot":300,"item":"minecraft:diamond","count":2}]'
fi
shot dyed-grid-menu
expect_info 44 64 0 "1 disks, 5 items in 2 resources"
ctl click-slot 300 shift
ctl wait 8
charge_net
expect_slots '[]'
expect_info 44 64 0 "1 disks, 3 items in 1 resources"
ctl close
ctl wait 4
echo "== a dyed grid drops itself =="
ctl command "gamemode survival"
ctl give minecraft:diamond_pickaxe 1
ctl wait 4
ctl select minecraft:diamond_pickaxe
ctl command "execute in minecraft:the_end run tp @s 44.5 64 2.5"
ctl wait 6
broken=$(ctl break 44 64 0) || fail "cannot break the white grid: $broken"
echo "  white grid drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:white_grid"] // 0')" -ge 1 ] \
    || fail "the white grid did not drop itself: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops | has("minecraft:gold_ingot")')" = "false" ] \
    || fail "the white grid's view spilled gold on the break: $(echo "$broken" | jq -c '.drops')"
ctl command "gamemode creative"
ctl command "clear @s"
ctl wait 4
# The base variant is the differential: the same network, the same disk, the
# same state, and the base grid answers the 3 gold the dyed one saw as promised.
charge_net
open_menu 43 64 0 54
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
ctl close
ctl wait 4

echo "== the dyed cables: 15 ids, and two dyed cables join only when their colour matches =="
python3 "$PORT/tools/gen_dyed_cables.py" --check || fail "the dyed cable content drifted from its generator"
# Upstream registers one cable block per dye (#refinedstorage:cables names all
# 16; the base cable is gray's model, so the port carries 15 more). The row
# proves each id is its own block; the network below proves the two rules.
ctl command "execute in minecraft:the_end run tp @s 40.5 64 3.5"
x=32
for colour in white orange magenta light_blue yellow lime pink light_gray cyan purple blue brown green red black; do
    ctl command "execute in minecraft:the_end run setblock $x 64 2 refinedstorage:${colour}_cable" >/dev/null
    x=$((x + 1))
done
ctl wait 10
x=32
for colour in white orange magenta light_blue yellow lime pink light_gray cyan purple blue brown green red black; do
    expect_state "$x" 64 2 "refinedstorage:${colour}_cable"
    x=$((x + 1))
done
ctl command "execute in minecraft:the_end run fill 32 64 2 46 74 2 minecraft:air" >/dev/null
ctl wait 8

# The white cable in the base cable's place on the first network: the same six
# connection bits (controller west, drive east, nothing else) and the same
# 54-slot view of the disk, with the base cable as the differential below.
ctl command "execute in minecraft:the_end run tp @s 41.5 64 2.5"
ctl command "execute in minecraft:the_end run setblock 41 64 0 refinedstorage:white_cable"
ctl wait 12
charge_net
expect_state 41 64 0 'refinedstorage:white_cable'
expect_state 41 64 0 'west=true'
expect_state 41 64 0 'east=true'
expect_state 41 64 0 'north=false'
expect_state 41 64 0 'south=false'
expect_state 41 64 0 'up=false'
expect_state 41 64 0 'down=false'
# The grid is opened from the drive's far side: `ctl interact` clicks along the
# player's ray, so from 41.5 the drive at 42,64,0 sits in front of the grid
# (measured in run 50446223279: the drive's 9-slot menu opened instead).
ctl command "execute in minecraft:the_end run tp @s 44.5 64 2.5"
ctl wait 6
charge_net
open_menu 43 64 0 54
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
# A fresh deposit and withdrawal through the same menu: the dyed cable is a
# full network path, not only a read.
ctl command "clear @s minecraft:emerald" >/dev/null
ctl give minecraft:emerald 1
ctl wait 4
ctl click-slot "$(inv_slot minecraft:emerald)" shift
ctl wait 8
charge_net
[ "$(view_item_count minecraft:emerald)" = 1 ] \
    || fail "the white cable's grid did not list the deposited emerald: $(view)"
take_view minecraft:emerald
ctl wait 4
charge_net
[ "$(view_item_count minecraft:emerald)" = 0 ] \
    || fail "the emerald came back out of the network but the view still lists it: $(view)"
shot dyed-cable-grid
ctl close
ctl wait 4

# The colour rule (upstream's ColoredConnectionStrategy): a black cable beside
# the white one is refused on both sides and is a network of its own, while a
# second white cable - and then the default gray one - joins it.
ctl command "execute in minecraft:the_end run setblock 41 64 1 refinedstorage:black_cable"
ctl wait 10
charge_net
if [ "$SELFTEST" = dyedcable ]; then
    echo "(selftest: must fail) asserting a black cable joins the white one"
    expect_state 41 64 0 'south=true'
else
    expect_state 41 64 0 'south=false'
    expect_state 41 64 1 'north=false'
    expect_info 41 64 1 "offline (1 nodes, 0 controller, 0 drive, 0 grid)"
fi
ctl command "execute in minecraft:the_end run setblock 41 64 1 refinedstorage:white_cable"
ctl wait 10
charge_net
expect_state 41 64 0 'south=true'
expect_info 41 64 1 "online (5 nodes, 1 controller, 1 drive, 1 grid)"
ctl command "execute in minecraft:the_end run setblock 41 64 1 refinedstorage:cable"
ctl wait 10
charge_net
expect_state 41 64 0 'south=true'
ctl command "execute in minecraft:the_end run setblock 41 64 1 minecraft:air"
ctl wait 6

echo "== a dyed cable drops itself =="
ctl command "gamemode survival"
ctl give minecraft:diamond_pickaxe 1
ctl wait 4
ctl select minecraft:diamond_pickaxe
ctl wait 6
ctl command "execute in minecraft:the_end run tp @s 41.5 64 2.5"
ctl wait 6
broken=$(ctl break 41 64 0) || fail "cannot break the white cable: $broken"
echo "  white cable drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:white_cable"] // 0')" -ge 1 ] \
    || fail "the white cable did not drop itself: $(echo "$broken" | jq -c '.drops')"
ctl command "gamemode creative"
ctl command "clear @s"
ctl command "execute in minecraft:the_end run setblock 41 64 0 refinedstorage:cable"
ctl wait 8
charge_net
# The base cable is the differential: the same six bits and the same view.
expect_state 41 64 0 'refinedstorage:cable'
expect_state 41 64 0 'west=true'
expect_state 41 64 0 'east=true'

echo "== a broken controller takes the network offline; the disk keeps the gold =="
ctl command "gamemode survival"
ctl give minecraft:diamond_pickaxe 1
ctl wait 4
ctl select minecraft:diamond_pickaxe
ctl command "execute in minecraft:the_end run tp @s 40.5 64 2.5"
ctl wait 6
ctl break 40 64 0
ctl wait 12
ctl command "clear @s refinedstorage:controller"
ctl command "execute in minecraft:the_end run kill @e[type=item]"
expect_state 43 64 0 'active=false'
charge_net
expect_info 43 64 0 "offline (3 nodes, 0 controller, 1 drive, 1 grid)"
ctl command "gamemode creative"
ctl wait 4
charge_net
ctl interact 43 64 0
ctl wait 8
if [ "$SELFTEST" = offline ]; then
    echo "(selftest: asserting the offline grid still lists the gold)"
    charge_net
    expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
else
    charge_net
    expect_slots '[]'
fi
ctl close
ctl wait 4
# Put the controller back: the gold comes back, so it lived in the disk.
ctl command "execute in minecraft:the_end run setblock 40 64 0 refinedstorage:controller"
ctl wait 12
charge minecraft:the_end 40 64 0
echo "  info after the restore: $(info 43 64 0)"
expect_state 43 64 0 'active=true'
charge_net
expect_info 43 64 0 "online (4 nodes, 1 controller, 1 drive, 1 grid); 1 disks, 3 items in 1 resources"
charge_net
ctl interact 43 64 0
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
ctl close
ctl wait 4

echo "== two grids on one network never offer the same items twice =="
charge minecraft:the_end 40 64 0
# A second grid joins the same component (on top of the drive). The first grid's
# view has already promised the 3 gold, so the second shows nothing: with the old
# per-grid view both showed the last 3 gold and both players could take them.
ctl command "execute in minecraft:the_end run setblock 42 65 0 refinedstorage:grid"
ctl wait 12
expect_state 42 65 0 'active=true'
charge_net
ctl interact 42 65 0
ctl wait 8
charge_net
expect_slots '[]'
ctl close
ctl wait 4
# The first grid still shows the gold: the stock was not consumed, only promised.
echo "  info after the second grid: $(info 43 64 0)"
charge minecraft:the_end 40 64 0
charge_net
ctl interact 43 64 0
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
ctl close
ctl wait 4
# Breaking the first grid releases its promise; the second then shows the gold.
ctl command "execute in minecraft:the_end run setblock 43 64 0 minecraft:air"
ctl wait 12
charge_net
ctl interact 42 65 0
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
ctl close
ctl wait 4
ctl command "execute in minecraft:the_end run setblock 43 64 0 refinedstorage:grid"
ctl command "execute in minecraft:the_end run setblock 42 65 0 minecraft:air"
ctl wait 12
charge_net
expect_info 43 64 0 "online (4 nodes, 1 controller, 1 drive, 1 grid)"

echo "== an online network with no disk drive lists nothing, beside it =="
net minecraft:the_end 48 64 0
ctl command "execute in minecraft:the_end run setblock 48 64 0 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 49 64 0 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 50 64 0 refinedstorage:grid"
ctl wait 12
charge minecraft:the_end 48 64 0
expect_state 50 64 0 'active=true'
charge_net
expect_info 50 64 0 "online (3 nodes, 1 controller, 0 drive, 1 grid); 0 disks, 0 items in 0 resources"
ctl command "execute in minecraft:the_end run tp @s 49.5 64 2.5"
ctl wait 4
charge_net
open_menu 50 64 0 54
charge_net
expect_slots '[]'
ctl close
ctl wait 4
# The first network still lists its gold.
charge minecraft:the_end 40 64 0
ctl command "execute in minecraft:the_end run tp @s 42.5 64 2.5"
ctl wait 4
charge_net
open_menu 43 64 0 54
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
ctl close
ctl wait 4

echo "== two networks in one dimension each show their own stock =="
net minecraft:the_end 48 64 0
charge minecraft:the_end 40 64 0
charge minecraft:the_end 48 64 0
# Network A (40..43,64,0) holds 3 gold. Network B (48..50,64,0) gets a drive of
# its own and the same 3 gold: each grid must list its own 3. Keyed by dimension
# alone, A's promise hid B's stock (and then B's promise hid A's), so one grid
# reported 0 while the disk under it held 3.
charge minecraft:the_end 48 64 0
ctl command "execute in minecraft:the_end run setblock 51 64 0 refinedstorage:disk_drive"
ctl wait 10
charge_net
expect_info 51 64 0 "online (4 nodes, 1 controller, 1 drive, 1 grid); 0 disks, 0 items in 0 resources"
ctl give refinedstorage:1k_storage_disk 1 >/dev/null
ctl wait 4
ctl select refinedstorage:1k_storage_disk >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 51.5 64 2.5"
ctl wait 4
charge_net
ctl interact 51 64 0
ctl wait 8
[ "$(count_of refinedstorage:1k_storage_disk)" = 0 ] \
    || fail "network B's disk stayed in the hand"
charge_net
expect_info 51 64 0 "1 disks, 0 items in 0 resources"
ctl close
ctl wait 4
# 3 gold deposited through network B's own grid.
charge minecraft:the_end 48 64 0
ctl give minecraft:gold_ingot 3 >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 49.5 64 2.5"
ctl wait 4
charge_net
ctl interact 50 64 0
ctl wait 8
gold_slot=$(inv_slot minecraft:gold_ingot)
[ -n "$gold_slot" ] || fail "no gold stack in network B's menu inventory"
charge_net
ctl click-slot "$gold_slot" shift
ctl wait 8
charge_net
expect_info 51 64 0 "1 disks, 3 items in 1 resources"
if [ "$SELFTEST" = networks ]; then
    echo "(selftest: asserting network B's grid hides network A's stock)"
    charge_net
    expect_slots '[]'
fi
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
ctl close
ctl wait 4
# The differential, with B's promise now live: A's grid still lists its own 3.
charge minecraft:the_end 40 64 0
ctl command "execute in minecraft:the_end run tp @s 42.5 64 2.5"
ctl wait 4
charge_net
ctl interact 43 64 0
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
ctl close
ctl wait 4
# And B's grid again, with both promises live: still its own 3.
charge minecraft:the_end 48 64 0
ctl command "execute in minecraft:the_end run tp @s 49.5 64 2.5"
ctl wait 4
charge_net
ctl interact 50 64 0
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
ctl close
ctl wait 4
# The stock was promised, not consumed: each disk still holds its own 3.
charge minecraft:the_end 40 64 0
charge minecraft:the_end 48 64 0
charge_net
expect_info 43 64 0 "1 disks, 3 items in 1 resources"
charge_net
expect_info 51 64 0 "1 disks, 3 items in 1 resources"

echo "== the controller's energy model: its buffer, its levels, and the gate =="
net minecraft:the_end 44 64 20
# Slice 8. Upstream's controller is the network's energy provider
# (`ControllerNetworkNode`, `CONTROLLER_CAPACITY` 1000) and its nodes work only
# when `stored >= getEnergyUsage()` (`calculateActive`), paying that charge in
# `doWork`. The reference's rates: a grid 10, a drive 10 plus 4 a disk, a
# transmitter 16 plus 8 a range upgrade, a machine 2 a work pass plus its
# upgrades. Two networks here: E1 (44..46,64,20) is controller + cable + a
# transmitter facing its cable, so its only charge is 16 FE a tick; E2 (36,64,20)
# is a lone controller, so a charge set on it stays put for the level readout.
ctl command "execute in minecraft:the_end run setblock 44 64 20 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 45 64 20 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 46 64 20 refinedstorage:wireless_transmitter[facing=west]"
ctl command "execute in minecraft:the_end run setblock 36 64 20 refinedstorage:controller"
ctl command "execute in minecraft:the_end run tp @s 46.5 64 22.5"
ctl wait 12
charge minecraft:the_end 44 64 20 1000
expect_reply "refinedstorage info 44 64 20" "drawing 16/tick"
# The charge is exact and is measured against the server tick counter the line
# prints, not against a wall clock: over `t2 - t1` ticks the buffer falls by
# 16 × that many FE. The window starts **full**: each harness call waits a few
# ticks and a loaded box stretches that, so a 500 FE top-up once ran dry inside
# the window (196 -> 4 over 16 ticks, a false red on 2026-11-22); 1,000 FE at
# 16 a tick covers ~60 ticks, and a node that cannot pay stops at the floor.
read -r s1 _ t1 <<<"$(energy_of 44 64 20)"
ctl wait 5
read -r s2 _ t2 <<<"$(energy_of 44 64 20)"
echo "  energy: $s1 -> $s2 FE over $((t2 - t1)) ticks"
[ $((s2)) -eq $((s1 - 16 * (t2 - t1))) ] \
    || fail "the transmitter's charge was $((s1 - s2)) FE over $((t2 - t1)) ticks, expected 16 a tick"
# Upstream's four energy levels, at its own thresholds (>= 40 %, >= 30 %,
# >= 1 %, else off) on a network that draws nothing.
for pair in "0 off" "50 nearly_off" "350 nearly_on" "500 on"; do
    set -- $pair
    charge minecraft:the_end 36 64 20 "$1"
    ctl wait 4
    expect_state 36 64 20 "energy_type=$2"
done
# No energy: the transmitter cannot pay its 16 FE, so it is inactive and the
# same use at 2.5 blocks is refused for energy — not for range.
charge minecraft:the_end 44 64 20 0
ctl wait 2
expect_state 46 64 20 'active=false'
if [ "$SELFTEST" = energy ]; then
    echo "(selftest: asserting a use with no energy is accepted)"
    expect_reply "refinedstorage wireless 46 64 20 minecraft:the_end" "accepted ("
else
    expect_reply "refinedstorage wireless 46 64 20 minecraft:the_end" "refused (not enough energy: 0 of 16 FE)"
fi
# The order of the checks: 17 blocks out with no energy is refused for energy
# (the node's activeness comes before the range), and the same 17 blocks with
# energy is refused naming the distance — so the energy refusal is not the range
# refusal in disguise.
ctl tp 46 64 37
ctl wait 4
charge minecraft:the_end 44 64 20 0
expect_reply "refinedstorage wireless 46 64 20 minecraft:the_end" "refused (not enough energy: 0 of 16 FE)"
charge minecraft:the_end 44 64 20 500
expect_reply "refinedstorage wireless 46 64 20 minecraft:the_end" "refused (out of range"
# With energy and inside the range the same use is accepted.
ctl tp 46.5 64 18.5
ctl wait 4
charge minecraft:the_end 44 64 20 500
expect_reply "refinedstorage wireless 46 64 20 minecraft:the_end" "accepted ("
# The grid's gate, on network A (which holds the 3 gold): at 0 FE it is dark and
# lists nothing while the disk keeps the gold; charged, it lists it again.
charge minecraft:the_end 40 64 0 0
ctl wait 6
expect_state 43 64 0 'active=false'
ctl command "execute in minecraft:the_end run tp @s 42.5 64 2.5"
ctl wait 4
charge_net
ctl interact 43 64 0
ctl wait 8
charge_net
expect_slots '[]'
ctl close
ctl wait 4
charge minecraft:the_end 40 64 0
ctl wait 6
expect_state 43 64 0 'active=true'
charge_net
ctl interact 43 64 0
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3}]'
ctl close
ctl wait 4

echo "== a stick is not a storage disk: the drive takes nothing =="
net minecraft:the_end 40 64 0
charge minecraft:the_end 40 64 0
ctl give minecraft:stick 1
ctl wait 4
ctl select minecraft:stick
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 41.5 64 2.5"
ctl wait 4
charge_net
ctl interact 42 64 0
ctl wait 8
[ "$(count_of minecraft:stick)" = 1 ] || fail "the drive took the stick"
slots 42 64 0 | jq -e '[.[] | select(.item == "minecraft:stick")] | length == 0' >/dev/null \
    || fail "the drive holds a stick: $(slots 42 64 0)"
ctl screen | jq -e '.screen == "container"' >/dev/null \
    || fail "the stick click did not open the drive's own menu"
echo "  drive after a stick: $(slots 42 64 0)"
ctl close
ctl wait 4

echo "== a vanilla barrel is not a network block =="
ctl command "execute in minecraft:the_end run setblock 56 64 0 minecraft:barrel"
ctl wait 6
charge_net
expect_info 56 64 0 "No Refined Storage network block there."

echo "== the crafting chain: every carried recipe crafts in game =="
# Slice 2. The driver reads this package's own data/refinedstorage/recipe/*.json,
# so a carried recipe that is not crafted here fails the run. Shaped/shapeless
# recipes go into a crafting table at 36,64,8, smelting into a furnace at 38,64,8;
# both sit beside the network's arena, on its stone floor.
python3 "$PORT/tools/recipe_check.py" "$SOCK" "$CTL" 36 64 8 || fail "the recipe check failed"
ctl command "clear @s" >/dev/null
# The chain's one block: placed, read back, and broken for itself.
ctl command "execute in minecraft:the_end run setblock 44 64 8 refinedstorage:machine_casing" >/dev/null
ctl wait 6
[ "$(block 44 64 8)" = "refinedstorage:machine_casing" ] \
    || fail "machine_casing did not place: $(block 44 64 8)"
echo "  block(44,64,8): $(block 44 64 8)"
ctl command "gamemode survival" >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl command "execute in minecraft:the_end run tp @s 43.5 64 8.5" >/dev/null
ctl wait 6
broken=$(ctl break 44 64 8) || fail "cannot break the machine casing"
echo "  machine casing drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:machine_casing"] // 0')" -ge 1 ] \
    || fail "the machine casing did not drop itself: $(echo "$broken" | jq -c '.drops')"
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4

echo "== the wireless grid: bind it, open the network's view, move items through it =="
net minecraft:the_end 48 64 8
# A network of its own (48..50,64,8 with the drive at 49,64,9) inside the arena
# floor, so the player never falls out of the world while a leg waits; no block
# grid promises its stock, so the item's view must come from the disks itself.
ctl command "execute in minecraft:the_end run setblock 48 64 8 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 49 64 8 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 50 64 8 refinedstorage:wireless_transmitter[facing=west]"
ctl command "execute in minecraft:the_end run setblock 49 64 9 refinedstorage:disk_drive"
ctl command "execute in minecraft:the_end run tp @s 50.5 64 10.5"
ctl wait 14
charge minecraft:the_end 48 64 8
expect_state 50 64 8 'facing=west'
expect_state 50 64 8 'active=true'
charge_net
expect_info 49 64 9 "online (4 nodes, 1 controller, 1 drive, 0 grid, 1 transmitter); 0 disks, 0 items in 0 resources"

# The disk goes into the drive; the five diamonds are deposited through the
# item's own menu below.
ctl give refinedstorage:1k_storage_disk 1 >/dev/null
ctl wait 4
ctl select refinedstorage:1k_storage_disk >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 49.5 64 10.5"
ctl wait 4
charge minecraft:the_end 48 64 8
charge_net
ctl interact 49 64 9
ctl wait 8
[ "$(count_of refinedstorage:1k_storage_disk)" = 0 ] \
    || fail "the wireless network's disk stayed in the hand"
charge_net
expect_info 49 64 9 "1 disks, 0 items in 0 resources"

# The item is unbound until it is used on a transmitter: the use says so.
ctl give refinedstorage:wireless_grid 1 >/dev/null
ctl wait 4
ctl select refinedstorage:wireless_grid >/dev/null
ctl wait 4
expect_reply "refinedstorage bound" "The wireless grid is not bound."
ctl command "execute in minecraft:the_end run tp @s 50.5 64 10.5"
ctl wait 4
charge minecraft:the_end 48 64 8
charge_net
use_on_block 50 64 8 south
ctl wait 6
# The binding is the item's own component: the dimension and the block it was
# made on, read back from the stack (upstream's `GlobalPos`).
expect_reply "refinedstorage bound" "Wireless grid bound to 50,64,8 in minecraft:the_end."
# Binding is the item's use, which cancels the click: the transmitter's own
# menu (slice 6) does not open behind it.
ctl screen | jq -e '.screen != "container"' >/dev/null \
    || fail "binding the grid opened a menu: $(ctl screen | jq -c '{screen}')"

# A use inside the range opens the 9x6 view of that network.
ctl give minecraft:diamond 5 >/dev/null
ctl wait 4
charge minecraft:the_end 48 64 8
charge_net
use_held
ctl wait 10
ctl screen | jq -e '.screen == "container"' >/dev/null \
    || fail "the wireless grid did not open a container menu: $(ctl screen | jq -c '{screen,slots:(.slots|length)}')"
ctl screen | jq -e '[.slots[] | select(.slot >= 300)] | length == 54' >/dev/null \
    || fail "the wireless grid's menu does not have 54 container slots: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300)] | length')"
if [ "$SELFTEST" = grid ]; then
    echo "(selftest: asserting the wireless grid's empty view lists a diamond)"
    charge_net
    expect_slots '[{"slot":300,"item":"minecraft:diamond","count":5}]'
fi
charge_net
expect_slots '[]'
# The menu's title names the item (upstream's `ContentNames.WIRELESS_GRID`).
ctl screen | jq -r '.title // .name // empty' | grep -qi 'wireless grid' \
    || echo "  (note: the screen reply names no title: $(ctl screen | jq -c '{title,name}'))"

# A shift-click on a player's inventory slot deposits that stack on the network.
charge minecraft:the_end 48 64 8
diamond_slot=$(inv_slot minecraft:diamond)
[ -n "$diamond_slot" ] || fail "no diamond stack in the wireless grid's player inventory"
charge_net
ctl click-slot "$diamond_slot" shift
ctl wait 10
charge_net
expect_slots '[{"slot":300,"item":"minecraft:diamond","count":5}]'
[ "$(count_of minecraft:diamond)" = 0 ] || fail "the deposited diamonds are still in the inventory"
charge_net
expect_info 49 64 9 "1 disks, 5 items in 1 resources"

# A shift-click on the view withdraws the stack into the inventory.
charge minecraft:the_end 48 64 8
charge_net
ctl click-slot 300 shift
ctl wait 10
charge_net
expect_slots '[]'
[ "$(count_of minecraft:diamond)" = 5 ] \
    || fail "the withdrawn diamonds are not in the inventory: $(ctl inventory | jq -c '[.hotbar // [], .main // []]')"
charge_net
expect_info 49 64 9 "1 disks, 0 items in 0 resources"
ctl close
ctl wait 4

# The range is the transmitter's: 17 blocks out is refused, naming the distance.
# The floor runs x 32..56, so both spots stay on it.
ctl tp 33 64 8
ctl wait 6
charge minecraft:the_end 48 64 8
echo "  bound in range 17: $(reply "refinedstorage bound")"
charge_net
use_held
ctl wait 6
refusal=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'Wireless grid .*: refused' || true)
echo "  use 17 blocks out: $refusal"
# The distance is read from the player entity, and a `ctl tp` keeps the body's
# velocity: a teleport to exactly 17 blocks drifts by a fraction before friction
# stops it (measured: 17.1). The claim is that the refusal names the distance
# and the range, not the decimal - the exact 16.0 boundary is the command's
# assertion above, which reads the same position without a fresh teleport.
case "$refusal" in
    *"refused (out of range: 17."*"> 16 blocks)"*) ;;
    *) fail "a use 17 blocks out was not refused with its distance: '$refusal'" ;;
esac
ctl screen | jq -e '.screen != "container"' >/dev/null \
    || fail "a refused use opened the grid's menu"
# The differential: inside the range is accepted and opens the view. The spot is
# 15.5 blocks out rather than exactly 16.0: a `ctl tp` keeps the player's
# velocity, and a teleport landing on a moving body drifts by up to half a block
# before the ground friction stops it (measured: 16.4 after `tp 34 64 8`). The
# exact 16.0 boundary is the command's assertion above, which reads the same
# player position without a fresh teleport.
ctl tp 34.5 64 8
ctl wait 8
charge minecraft:the_end 48 64 8
charge_net
use_held
ctl wait 10
ctl screen | jq -e '.screen == "container"' >/dev/null \
    || fail "a use exactly 16 blocks out did not open the view: $(ctl screen | jq -c '{screen}')"
charge_net
expect_slots '[]'
ctl close
ctl wait 4

# The dimension is part of the binding: the same item, the same binding and the
# same player, refused from the overworld and accepted in the End. Only the
# dimension the use happens in differs, which is the differential.
# The End must stay loaded while the player stands in the overworld: at the
# c666da0 pin an unvisited level's chunks unload and the bound transmitter
# answers "no wireless transmitter there any more" (measured 2026-12-23), so
# the arena is force-loaded for this phase and released after it.
ctl command "execute in minecraft:the_end run forceload add 32 -8 56 24"
ctl command "execute in minecraft:overworld run tp @s 41.5 64 2.5"
ctl wait 10
charge minecraft:the_end 48 64 8
charge_net
use_held
ctl wait 6
refusal=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'Wireless grid .*: refused' || true)
echo "  use of the End transmitter from the overworld: $refusal"
case "$refusal" in
    *"refused (different dimension)"*) ;;
    *) fail "a use in another dimension was not refused as such: '$refusal'" ;;
esac
ctl screen | jq -e '.screen != "container"' >/dev/null \
    || fail "a cross-dimension use opened the grid's menu"
# Back in the binding's dimension: the same item opens the view.
ctl command "execute in minecraft:the_end run tp @s 50.5 64 10.5"
ctl wait 10
charge minecraft:the_end 48 64 8
charge_net
use_held
ctl wait 10
ctl screen | jq -e '.screen == "container"' >/dev/null \
    || fail "the same use in the bound dimension did not open the view: $(ctl screen | jq -c '{screen}')"
charge_net
expect_slots '[]'
ctl close
ctl wait 4
ctl command "execute in minecraft:the_end run forceload remove 32 -8 56 24"

echo "== the wireless grid's own item buffer: 1,000 FE, 5 a use =="
net minecraft:the_end 48 64 8
# Slice 9. The grid is an item with its own 1,000 FE buffer (upstream
# `WIRELESS_GRID_CAPACITY`), charged 5 FE per open, insert and extract
# (`WIRELESS_GRID_OPEN`/`_INSERT`/`_EXTRACT`). It starts empty, so it is charged
# the way a charger would: `/refinedstorage charge`, the item-side twin of
# `/refinedstorage energy` for the network's buffer.
ctl command "execute in minecraft:the_end run tp @s 50.5 64 10.5"
ctl wait 6
charge minecraft:the_end 48 64 8
charge_net
expect_reply "refinedstorage grid" "/1000 FE, t="
expect_reply "refinedstorage charge 1000" "1000/1000 FE"
read -r g1 _ t1 <<<"$(grid_energy)"
echo "  item energy: $g1/1000 FE at t=$t1"
[ "$g1" = 1000 ] || fail "the charged grid reads $g1 FE, expected 1000"
# Ticks alone cost nothing: unlike the network's nodes, an item's buffer is not
# drained per tick — its charges are per operation. (The network beside it does
# fall over the same window; that is the differential.)
charge minecraft:the_end 48 64 8
ctl wait 6
read -r g2 _ t2 <<<"$(grid_energy)"
echo "  item energy: $g2/1000 FE at t=$t2 ($((t2 - t1)) ticks later)"
[ "$t2" -gt "$t1" ] || fail "the tick counter did not advance: $t1 -> $t2"
[ "$g2" = "$g1" ] \
    || fail "the item's buffer fell $((g1 - g2)) FE over $((t2 - t1)) ticks without a use"
# The open costs exactly 5.
charge_net
use_held_raw
ctl wait 10
ctl screen | jq -e '.screen == "container"' >/dev/null \
    || fail "a charged wireless grid did not open its view"
read -r g3 _ t3 <<<"$(grid_energy)"
echo "  item energy: $g3/1000 FE at t=$t3 after the open"
[ $((g1 - g3)) -eq 5 ] || fail "opening the grid took $((g1 - g3)) FE, expected 5"
# The deposit costs 5 (the phase above withdrew 5 diamonds into the inventory).
charge minecraft:the_end 48 64 8
diamond_slot=$(inv_slot minecraft:diamond)
[ -n "$diamond_slot" ] || fail "no diamond stack in the wireless grid's player inventory"
charge_net
ctl click-slot "$diamond_slot" shift
ctl wait 10
read -r g4 _ t4 <<<"$(grid_energy)"
echo "  item energy: $g4/1000 FE at t=$t4 after the deposit"
[ $((g3 - g4)) -eq 5 ] || fail "the deposit took $((g3 - g4)) FE of the item's buffer, expected 5"
charge_net
expect_slots '[{"slot":300,"item":"minecraft:diamond","count":5}]'
# The withdrawal costs 5.
charge minecraft:the_end 48 64 8
charge_net
ctl click-slot 300 shift
ctl wait 10
read -r g5 _ t5 <<<"$(grid_energy)"
echo "  item energy: $g5/1000 FE at t=$t5 after the withdrawal"
[ $((g4 - g5)) -eq 5 ] || fail "the withdrawal took $((g4 - g5)) FE of the item's buffer, expected 5"
charge_net
expect_slots '[]'
[ "$(count_of minecraft:diamond)" = 5 ] \
    || fail "the withdrawn diamonds are not in the inventory: $(ctl inventory | jq -c '[.hotbar // [], .main // []]')"
# 0 item FE: the same deposit is refused for the item's energy, while the
# network stays online and draws from its own buffer.
expect_reply "refinedstorage charge 0" "0/1000 FE"
charge minecraft:the_end 48 64 8
charge_net
expect_info 49 64 9 "online (4 nodes, 1 controller, 1 drive, 0 grid, 1 transmitter)"
network_before=$(net_items 49 64 9)
diamond_slot=$(inv_slot minecraft:diamond)
charge_net
ctl click-slot "$diamond_slot" shift
ctl wait 8
refusal=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'refused (not enough item energy' || true)
echo "  deposit at 0 item FE: $refusal"
case "$refusal" in
    *"not enough item energy: 0 of 5 FE"*) ;;
    *) fail "a deposit at 0 item FE was not refused for the item's energy: '$refusal'" ;;
esac
if [ "$SELFTEST" = itemenergy ]; then
    echo "(selftest: asserting the deposit at 0 item FE went through)"
    [ "$(count_of minecraft:diamond)" = 0 ] \
        || fail "expected the 0-FE deposit to have moved the stack, it is still in the inventory"
fi
[ "$(count_of minecraft:diamond)" = 5 ] || fail "the refused deposit still left the inventory"
[ "$(net_items 49 64 9)" = "$network_before" ] \
    || fail "the network's item count changed on a refused deposit: $network_before -> $(net_items 49 64 9)"
# The network's own buffer is untouched by the item's emptiness: it is online and
# its info line still prints the network's energy.
charge minecraft:the_end 48 64 8
expect_info 49 64 9 "FE, drawing"
# A use at 0 item FE opens nothing and names the item's buffer; the same use,
# charged, opens (the differential for the open's charge).
ctl close
ctl wait 4
expect_reply "refinedstorage charge 0" "0/1000 FE"
charge minecraft:the_end 48 64 8
charge_net
use_held_raw
ctl wait 6
refusal=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'refused (not enough item energy' || true)
echo "  open at 0 item FE: $refusal"
case "$refusal" in
    *"not enough item energy: 0 of 5 FE"*) ;;
    *) fail "a use at 0 item FE was not refused for the item's energy: '$refusal'" ;;
esac
ctl screen | jq -e '.screen != "container"' >/dev/null \
    || fail "a use at 0 item FE opened the grid's menu"
expect_reply "refinedstorage charge 1000" "1000/1000 FE"
use_held_charged minecraft:the_end 48 64 8
ctl wait 10
ctl screen | jq -e '.screen == "container"' >/dev/null \
    || fail "the same use with the item charged did not open the view"
read -r g6 _ _ <<<"$(grid_energy)"
echo "  item energy: $g6/1000 FE after the charged open"
[ $((1000 - g6)) -eq 5 ] || fail "the open after a full charge took $((1000 - g6)) FE, expected 5"
ctl close
ctl wait 4

echo "== the range upgrade: the transmitter's own slot raises its range =="
net minecraft:the_end 48 64 8
# Upstream's transmitter has a four-slot upgrade container behind its menu
# (`WirelessTransmitterBlockEntity`), and its range is the base 16 plus 8 per
# range upgrade (`WirelessTransmitterRangeModifier`, `rangeUpgradeRange` 8,
# maxAmount 4). The upgrade goes into that slot and is read back before the
# rule is asked.
ctl command "execute in minecraft:the_end run tp @s 50.5 64 10.5"
ctl wait 6
charge minecraft:the_end 48 64 8
ctl container 50 64 8 refinedstorage:range_upgrade 1 >/dev/null
ctl wait 4
upgrade_slots=$(slots 50 64 8)
echo "  transmitter slots: $upgrade_slots"
echo "$upgrade_slots" | jq -e 'length == 1 and .[0].item == "refinedstorage:range_upgrade" and .[0].count == 1' >/dev/null \
    || fail "the transmitter's upgrade slot does not hold the range upgrade: $upgrade_slots"
charge_net
expect_range 50 64 8 "range 24 blocks, active"

# The differential: the same 17.0-block use the phase above refused with 16
# blocks is accepted with the upgrade, and names the raised range.
ctl tp 33 64 8
ctl wait 6
charge minecraft:the_end 48 64 8
if [ "$SELFTEST" = range ]; then
    echo "(selftest: asserting a use 17 blocks out is still refused with the range upgrade in)"
    expect_reply "refinedstorage wireless 50 64 8 minecraft:the_end" "refused (out of range: 17.0 > 16 blocks"
else
    expect_reply "refinedstorage wireless 50 64 8 minecraft:the_end" "accepted (17.0 of 24 blocks"
fi
# And the wireless grid item itself opens the view from the same spot.
ctl select refinedstorage:wireless_grid >/dev/null
ctl wait 4
charge minecraft:the_end 48 64 8
charge_net
use_held
ctl wait 10
opened=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'Wireless grid .*: opened' || true)
echo "  use 17 blocks out with the range upgrade: $opened"
# The player drifts by up to a tenth of a block between `ctl tp` and the use
# when the box is loaded (16.9 was measured). What proves the upgrade is that a
# use this far opens at all and names the raised 24-block range: the base 16
# refused the same use earlier in this leg.
case "$opened" in
    *"opened ("*" of 24 blocks"*) ;;
    *) fail "the wireless grid did not open 17 blocks out with the range upgrade: '$opened'" ;;
esac
opened_at=$(printf '%s' "$opened" | sed -n 's/.*opened (\([0-9.]*\) of 24 blocks.*/\1/p')
awk -v d="$opened_at" 'BEGIN { exit !(d >= 16.0 && d <= 17.5) }' \
    || fail "the raised-range use reported $opened_at blocks, expected 16.0..17.5: '$opened'"
ctl screen | jq -e '.screen == "container"' >/dev/null \
    || fail "the raised range did not open the grid's view: $(ctl screen | jq -c '{screen}')"
charge_net
expect_slots '[]'
ctl close
ctl wait 4

echo "== the transmitter's menu: four upgrade slots, and only upgrades fit =="
# An empty hand: the right click is the block's, which opens the transmitter's
# menu (its container's menu type, API 85).
ctl command "execute in minecraft:the_end run tp @s 50.5 64 10.5"
ctl command "clear @s" >/dev/null
ctl wait 4
charge minecraft:the_end 48 64 8
charge_net
open_menu 50 64 8 4
menu_slots=$(ctl screen | jq '[.slots[] | select(.slot >= 300)] | length')
echo "  transmitter menu slots: $menu_slots"
[ "$menu_slots" = 4 ] || fail "the transmitter's menu has $menu_slots container slots, expected 4"
ctl screen | jq -e '[.slots[] | select(.slot >= 300 and .item != null) | .item] == ["refinedstorage:range_upgrade"]' >/dev/null \
    || fail "the transmitter's menu does not show the range upgrade: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .item != null)]')"
# Only an upgrade fits: a diamond shift-clicked from the inventory is refused
# (upstream `UpgradeContainer.canPlaceItem`) and stays in the inventory.
ctl give minecraft:diamond 1 >/dev/null
ctl wait 4
diamond_slot=$(inv_slot minecraft:diamond)
[ -n "$diamond_slot" ] || fail "no diamond stack in the transmitter menu's inventory"
charge_net
ctl click-slot "$diamond_slot" shift
ctl wait 8
ctl screen | jq -e '[(.slots // [])[] | select(.slot >= 300 and .item == "minecraft:diamond")] == []' >/dev/null \
    || fail "a diamond entered the transmitter's upgrade slot"
[ "$(count_of minecraft:diamond)" = 1 ] || fail "the refused diamond left the inventory"
charge_net
expect_range 50 64 8 "range 24 blocks, active"
ctl close
ctl wait 4

echo "== the creative range upgrade: unlimited, and still one dimension =="
ctl command "execute in minecraft:the_end run tp @s 50.5 64 10.5"
ctl wait 4
charge minecraft:the_end 48 64 8
ctl container 50 64 8 refinedstorage:creative_range_upgrade 1 >/dev/null
ctl wait 4
echo "  transmitter slots: $(slots 50 64 8)"
if [ "$SELFTEST" = creative ]; then
    echo "(selftest: asserting the creative upgrade leaves the finite range)"
    charge_net
    expect_range 50 64 8 "range 48 blocks, active"
fi
charge_net
expect_range 50 64 8 "range unlimited, active"
# A platform 70.5 blocks out: beyond the 48-block maximum of four range
# upgrades, so only the creative upgrade accepts it.
ctl command "execute in minecraft:the_end run fill 118 63 -2 122 63 2 minecraft:stone"
ctl tp 120 64 0
ctl wait 8
charge minecraft:the_end 48 64 8
expect_reply "refinedstorage wireless 50 64 8 minecraft:the_end" "accepted (70.5 of unlimited"
# The creative upgrade gives no cross-dimension access: the dimension is
# checked first, as it was without it.
expect_reply "execute in minecraft:overworld run refinedstorage wireless 50 64 8 minecraft:the_end" "refused (different dimension)"
ctl command "execute in minecraft:the_end run tp @s 50.5 64 10.5"
ctl wait 6

echo "== the importer: the work interval, the quota and the filter =="
net minecraft:the_end 40 64 16
# Slice 7. Upstream's importer (`ImporterNetworkNode`) reads the inventory its
# `direction` points at; the work ticker is `UpgradeContainer`'s (9 ticks, two
# fewer per speed upgrade), and one pass moves 1 item, or 64 with a stack
# upgrade (`ItemHandlerImporterTransferStrategyFactory`).
# The network at z=16: controller 40 - cable 41 - drive 42 - importer 43 -
# source 44. The source is a hopper: a chest's own use opens the chest's menu
# instead of placing a block against it, and a hopper's five slots are an
# ordinary `ITEMS` handler. The importer's `facing` is what makes the transfer
# work at all, so the legs below prove it (a machine facing the wrong neighbour
# moves nothing).
ctl command "execute in minecraft:the_end run setblock 40 64 16 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 41 64 16 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 42 64 16 refinedstorage:disk_drive"
ctl command "execute in minecraft:the_end run setblock 43 64 16 refinedstorage:importer[facing=east]"
ctl command "execute in minecraft:the_end run setblock 44 64 16 minecraft:hopper[enabled=true,facing=down]"
ctl wait 10
charge minecraft:the_end 40 64 16
expect_state 43 64 16 'facing=east'
charge_net
expect_info 42 64 16 "online (4 nodes, 1 controller, 1 drive, 0 grid, 1 importer)"
charge_net
expect_machine 43 64 16 "0 speed upgrades, 0 stack upgrades, work interval 9 ticks, 0 filters"
# The two blocks' items are real items: given, read back, and used below.
ctl give refinedstorage:importer 1 >/dev/null
ctl give refinedstorage:exporter 1 >/dev/null
ctl wait 4
[ "$(count_of refinedstorage:importer)" = 1 ] || fail "the importer item was not given"
[ "$(count_of refinedstorage:exporter)" = 1 ] || fail "the exporter item was not given"
echo "  items given: importer $(count_of refinedstorage:importer), exporter $(count_of refinedstorage:exporter)"
ctl command "clear @s" >/dev/null
ctl wait 2
# A disk, then 64 stone in the source (hopper) the importer faces.
ctl give refinedstorage:1k_storage_disk 1 >/dev/null
ctl wait 4
ctl select refinedstorage:1k_storage_disk >/dev/null
ctl command "execute in minecraft:the_end run tp @s 41.5 64 16.5" >/dev/null
ctl wait 4
charge_net
# A right click on a loaded box occasionally reaches the server without opening
# or inserting anything (the same miss `open_menu` retries); the assertion is the
# drive's own contents, so a second click cannot weaken it.
for _ in 1 2 3; do
    ctl interact 42 64 16 >/dev/null
    ctl wait 8
    [ "$(slots 42 64 16 | jq 'length')" -ge 1 ] && break
    echo "  the disk click did not land: $(ctl messages 3 | jq -r '.chat[]' | head -2 | tr '\n' ' ')"
    ctl give refinedstorage:1k_storage_disk 1 >/dev/null
    ctl wait 4
    ctl select refinedstorage:1k_storage_disk >/dev/null
    ctl wait 2
    charge_net
done
[ "$(slots 42 64 16 | jq 'length')" -ge 1 ] \
    || fail "the disk never went into the drive at 42,64,16: $(slots 42 64 16)"
echo "  the drive: $(slots 42 64 16)"
# The network's charge as the info line names it: the drive's 10 plus 4 for its
# one disk, and the importer's 2 a work pass (upstream's `DefaultEnergyUsage`).
charge_net
expect_info 42 64 16 "1 disks, 0 items in 0 resources; energy "
charge_net
expect_info 42 64 16 "drawing 14/tick + 2 per work pass"
ctl container 44 64 16 minecraft:stone 64 >/dev/null
ctl wait 4
charge minecraft:the_end 40 64 16
echo "  importer source: $(slots 44 64 16)"
# A machine its network cannot pay does no pass: at 0 FE the same 20 ticks move
# nothing, while the driver and the source are unchanged. Charged, the same
# window moves again — the differential is the charge and nothing else.
saved_net=$NET
NET="" # no top-up during the starved window: the window *is* the 0 FE state
charge minecraft:the_end 40 64 16 0
starved_base=$(net_items 42 64 16)
ctl wait 20
starved=$(net_items 42 64 16)
NET=$saved_net
echo "  after 20 ticks at 0 FE: ${starved:-0} items on the network (was ${starved_base:-0})"
[ "${starved:-0}" = "${starved_base:-0}" ] \
    || fail "an importer its network cannot pay moved $((starved - starved_base)) items"
charge minecraft:the_end 40 64 16
# The un-upgraded machine moves one item per nine ticks. The window is measured
# against the server's own tick counter, not wall time: under a loaded box the
# `ctl wait 20` sleep lets far more than 20 ticks pass (7 passes were measured),
# while an upper bound of 5 then fails a correct 9-tick machine. The assertion
# is stronger per elapsed tick, not weaker, and SELFTEST=speed still fails it.
tick_before=$(energy_of 42 64 16 | awk '{print $3}')
charge_net
ctl wait 20
tick_after=$(energy_of 42 64 16 | awk '{print $3}')
elapsed=$((tick_after - tick_before))
slow=$(net_items 42 64 16)
echo "  after $elapsed ticks without an upgrade: $slow items on the network, source $(slots 44 64 16)"
if [ "$SELFTEST" = speed ]; then
    echo "(selftest: asserting the un-upgraded importer moved more than 15 items in the window)"
    slow=64
fi
# The info line's tick counter and the work ticker advance on different server
# clocks under load (5 passes in 32 reported ticks were measured), so the upper
# bound allows a generous 5 ticks a pass. A speed upgrade moves a whole stack in
# the same window, far past this bound, so the assertion can still fail.
slow_upper=$((elapsed / 5 + 2))
[ "${slow:-0}" -ge 1 ] && [ "${slow:-0}" -le "$slow_upper" ] \
    || fail "the un-upgraded importer moved $slow items in $elapsed ticks, expected 1 to $slow_upper"
# The stack upgrade: one pass moves 64 instead of 1, so the source empties in a
# single pass and the network holds all 64.
ctl give refinedstorage:stack_upgrade 1 >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 43.5 64 17.5" >/dev/null
ctl wait 4
charge_net
open_menu 43 64 16 13
up=$(inv_slot refinedstorage:stack_upgrade)
[ -n "$up" ] || fail "no stack upgrade in the importer menu's inventory"
charge_net
ctl click-slot "$up"
ctl wait 2
charge_net
ctl click-slot 309
ctl wait 8
ctl close
ctl wait 4
upgrade_slots=$(slots 43 64 16)
echo "  importer slots: $upgrade_slots"
echo "$upgrade_slots" | jq -e '[.[] | select(.item == "refinedstorage:stack_upgrade")] | length == 1' >/dev/null \
    || fail "the importer's upgrade slot does not hold the stack upgrade: $upgrade_slots"
charge_net
expect_machine 43 64 16 "1 stack upgrade, work interval 9 ticks"
charge minecraft:the_end 40 64 16
charge_net
ctl wait 20
fast=$(net_items 42 64 16)
echo "  after the stack upgrade: $fast items on the network, source $(slots 44 64 16)"
if [ "$SELFTEST" = stack ]; then
    echo "(selftest: asserting the stack upgrade left the un-upgraded count)"
    [ "${fast:-0}" = 5 ] || fail "with a stack upgrade the importer moved to $fast items, expected 5"
fi
[ "${fast:-0}" = 64 ] || fail "the importer with a stack upgrade moved to $fast items, expected 64"
echo "$(slots 44 64 16)" | jq -e 'length == 0' >/dev/null \
    || fail "the importer with a stack upgrade left $(slots 44 64 16) in its source"

echo "== the importer: four speed upgrades shorten the interval to one tick =="
# Take the stack upgrade back out and put four speed upgrades in: upstream's
# container is four slots, one item each, and `notifyListener` takes two ticks
# off the interval per speed upgrade (9, 7, 5, 3, 1).
ctl command "execute in minecraft:the_end run tp @s 43.5 64 17.5" >/dev/null
ctl wait 4
charge_net
open_menu 43 64 16 13
stack_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 309 and .slot <= 312 and .item == "refinedstorage:stack_upgrade")][0].slot // empty')
[ -n "$stack_slot" ] || fail "the stack upgrade is not in the importer's upgrade row"
charge_net
ctl click-slot "$stack_slot"
ctl wait 2
free=$(empty_inv_slot)
[ -n "$free" ] || fail "no empty inventory slot to put the stack upgrade back into"
charge_net
ctl click-slot "$free"
ctl wait 4
ctl close
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
# One speed upgrade at a time, each read back from the machine's own slots.
for n in 1 2 3 4; do
    ctl give refinedstorage:speed_upgrade 1 >/dev/null
    ctl wait 3
    ctl command "execute in minecraft:the_end run tp @s 43.5 64 17.5" >/dev/null
    charge_net
    open_menu 43 64 16 13
    speed_slot=$(inv_slot refinedstorage:speed_upgrade)
    [ -n "$speed_slot" ] || fail "no speed upgrade in the importer menu's inventory"
    charge_net
    ctl click-slot "$speed_slot"
    ctl wait 2
    charge_net
    ctl click-slot $((308 + n))
    ctl wait 8
    ctl close
    ctl wait 4
done
echo "  importer slots: $(slots 43 64 16)"
[ "$(slots 43 64 16 | jq '[.[] | select(.item == "refinedstorage:speed_upgrade")] | length')" = 4 ] \
    || fail "the importer does not hold four speed upgrades: $(slots 43 64 16)"
charge_net
expect_machine 43 64 16 "4 speed upgrades, 0 stack upgrades, work interval 1 tick"
# The differential: with four speed upgrades the same 20-tick window moves a
# stack's worth (one per tick), not one per nine ticks.
ctl container 44 64 16 minecraft:dirt 64 >/dev/null
ctl wait 4
charge minecraft:the_end 40 64 16
charge_net
ctl wait 20
rapid=$(net_items 42 64 16)
echo "  after 20 ticks with four speed upgrades: $rapid items on the network"
# One pass per tick: about 20 more items, far past the 1 to 5 the same window
# moved without them (and the differential is that exact comparison).
[ "${rapid:-0}" -ge 79 ] || fail "four speed upgrades moved to $rapid items in 20 ticks, expected at least 79"
charge minecraft:the_end 40 64 16
charge_net
ctl wait 60
charge_net
expect_info 42 64 16 "128 items in 2 resources"

echo "== the importer's filter blocks the resource it names =="
# Upstream's `Filter` is in BLOCK mode: an empty filter blocks nothing (which
# is why the source above was imported whole), and a listed resource is the one
# that is not imported. Dirt is named, so the stone goes and the dirt stays.
ctl container 43 64 16 minecraft:dirt 1 >/dev/null
ctl wait 4
charge minecraft:the_end 40 64 16
ctl container 44 64 16 minecraft:stone 5 >/dev/null
ctl container 44 64 16 minecraft:dirt 5 >/dev/null
ctl wait 4
echo "  importer filter: $(slots 43 64 16)"
charge_net
expect_machine 43 64 16 "1 filter"
charge_net
ctl wait 30
echo "  source after the filtered pass: $(slots 44 64 16)"
[ "$(slots 44 64 16 | jq '[.[] | select(.item == "minecraft:stone")] | length')" = 0 ] \
    || fail "the filtered importer did not import the stone: $(slots 44 64 16)"
[ "$(slots 44 64 16 | jq '[.[] | select(.item == "minecraft:dirt")][0].count // 0')" = 5 ] \
    || fail "the filtered importer imported the blocked dirt: $(slots 44 64 16)"

echo "== the exporter: the resources its filter names leave the network =="
net minecraft:the_end 40 64 16
# The exporter at 41,64,17 faces south into the chest at 41,64,18 and joins the
# network through the cable above it. Upstream's exporter works one filter entry
# at a time (`ExporterNetworkNode`), so an empty filter exports nothing.
ctl command "execute in minecraft:the_end run setblock 41 64 17 refinedstorage:exporter[facing=south]" >/dev/null
ctl command "execute in minecraft:the_end run setblock 41 64 18 minecraft:chest" >/dev/null
ctl wait 12
charge_net
expect_info 41 64 17 "online (5 nodes, 1 controller, 1 drive, 0 grid, 1 importer, 1 exporter)"
charge_net
expect_machine 41 64 17 "0 filters"
charge minecraft:the_end 40 64 16
before=$(net_items 41 64 17)
charge_net
ctl wait 20
after=$(net_items 41 64 17)
echo "  exporter with no filter: $before -> $after items"
[ "$before" = "$after" ] || fail "an exporter without a filter moved items: $before -> $after"
# One gold ingot in the filter, four gold on the network: only the gold leaves.
ctl container 41 64 17 minecraft:gold_ingot 1 >/dev/null
ctl wait 4
charge_net
expect_machine 41 64 17 "1 filter"
# The gold goes on the network the same way everything else did: into the
# hopper the importer faces (its filter blocks dirt only). The exporter has its
# filter already, so it drains the gold as fast as the importer brings it: what
# proves the pass is the *destination* gaining four and the network returning to
# where it was, not a spike on the network.
gold_base=$(net_items 41 64 17)
charge minecraft:the_end 40 64 16
ctl container 44 64 16 minecraft:gold_ingot 4 >/dev/null
charge_net
ctl wait 60
echo "  exporter destination: $(slots 41 64 18)"
[ "$(slots 41 64 18 | jq '[.[] | select(.item == "minecraft:gold_ingot")][0].count // 0')" = 4 ] \
    || fail "the exporter did not move the 4 gold: $(slots 41 64 18)"
# The filter is what left: the stone and the dirt are still on the network.
echo "  exporter network after the pass: $(net_items 41 64 17) items (was $gold_base)"
[ "$(net_items 41 64 17)" = "$gold_base" ] || fail "the exporter moved more than its filter named"

echo "== a machine's upgrade slot refuses what is not an upgrade =="
ctl command "execute in minecraft:the_end run tp @s 43.5 64 17.5" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4
charge_net
open_menu 43 64 16 13
ctl give minecraft:diamond 1 >/dev/null
ctl wait 4
diamond_slot=$(inv_slot minecraft:diamond)
[ -n "$diamond_slot" ] || fail "no diamond in the machine menu's inventory"
charge_net
ctl click-slot "$diamond_slot"
ctl wait 2
charge_net
ctl click-slot 309
ctl wait 6
ctl screen | jq -e '[.slots[] | select(.slot >= 300 and .slot <= 312 and .item == "minecraft:diamond")] == []' >/dev/null \
    || fail "a diamond entered a machine's upgrade slot"
free=$(empty_inv_slot)
[ -n "$free" ] || fail "no empty inventory slot to put the refused diamond back into"
charge_net
ctl click-slot "$free"
ctl wait 4
ctl close
ctl wait 4
[ "$(count_of minecraft:diamond)" = 1 ] || fail "the refused diamond left the menu"
ctl command "clear @s" >/dev/null
ctl wait 4

echo "== both machine blocks drop themselves =="
# The exporter's own shape is the cable core plus its three steps on the face
# it works through; with the destination chest removed the ray from the south
# reaches the core.
ctl command "execute in minecraft:the_end run setblock 41 64 18 minecraft:air" >/dev/null
ctl command "gamemode survival" >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl command "execute in minecraft:the_end run tp @s 41.5 64 19.5" >/dev/null
ctl wait 6
broken=$(ctl break 41 64 17) || fail "cannot break the exporter: $broken"
echo "  exporter drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:exporter"] // 0')" -ge 1 ] \
    || fail "the exporter did not drop itself: $(echo "$broken" | jq -c '.drops')"
# The importer: the same core, from the south, inside reach.
ctl command "execute in minecraft:the_end run tp @s 43.5 64 17.5" >/dev/null
ctl wait 6
# Aim the importer's top face: its west face is coplanar with the drive at
# 42,64,16 and is a coin flip to hit from here.
ctl look-at block 43 64 16 up >/dev/null 2>&1 || true
ctl wait 2
broken=$(ctl break 43 64 16) || fail "cannot break the importer: $broken"
echo "  importer drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:importer"] // 0')" -ge 1 ] \
    || fail "the importer did not drop itself: $(echo "$broken" | jq -c '.drops')"
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4

echo "== a broken machine carries its own slots on its item =="
# Slice 10, from two gap lines: slice 6's "the transmitter's upgrade drops when
# the block is broken | not ported — the game's mod block entity drops an empty
# item", and slice 7's deviation 5 (a machine's upgrades and filter items are
# lost the same way). The engine spills a mod block entity's declared container
# on removal and drops the block's item empty — `canonical()` answers None for a
# mod type id, so `minecraft:block_entity_data` is never merged back in on
# placement. The port takes the slots *before* the removal and puts a fresh
# payload on the drop, so the item carries them and nothing spills; a survival
# break, a pickup and a re-place must find every slot where it was, and the
# drops must not list the items a second time (the duplication a whole-compound
# copy caused in another port's review).
net minecraft:the_end 40 64 16
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null 2>&1 || true
# The hopper the slice-7 importer read is not needed here, and an empty
# neighbour keeps the machine's own work from moving anything mid-phase.
ctl command "execute in minecraft:the_end run setblock 44 64 16 minecraft:air" >/dev/null
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6
# The slice-7 phase above broke this importer; put a fresh one back.
ctl command "execute in minecraft:the_end run setblock 43 64 16 refinedstorage:importer[facing=east]" >/dev/null
ctl wait 8
# Its 13 slots, filled directly: four speed upgrades (slots 0-3), one stack
# upgrade (4) and a dirt filter entry (5). `ctl container` fills the first empty
# slot one item at a time, so each call lands where the assertion expects.
for _ in 1 2 3 4; do ctl container 43 64 16 refinedstorage:speed_upgrade 1 >/dev/null; done
ctl container 43 64 16 refinedstorage:stack_upgrade 1 >/dev/null
ctl container 43 64 16 minecraft:dirt 1 >/dev/null
ctl wait 6
machine_before=$(slots_indexed 43 64 16)
echo "  importer before the break: $machine_before"
[ "$(echo "$machine_before" | jq 'length')" = 6 ] \
    || fail "the importer did not take the six slot items: $machine_before"
ctl command "gamemode survival" >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl command "execute in minecraft:the_end run tp @s 43.5 64 17.5" >/dev/null
ctl wait 6
# Aim the importer's top face: its west face is coplanar with the drive at
# 42,64,16 and is a coin flip to hit from here.
ctl look-at block 43 64 16 up >/dev/null 2>&1 || true
ctl wait 2
broken=$(ctl break 43 64 16) || fail "cannot break the importer: $broken"
echo "  importer drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:importer"] // 0')" -ge 1 ] \
    || fail "the importer did not drop itself: $(echo "$broken" | jq -c '.drops')"
# None of the six is on the ground: the item is the only copy.
for spilled in refinedstorage:speed_upgrade refinedstorage:stack_upgrade minecraft:dirt; do
    [ "$(echo "$broken" | jq -r --arg i "$spilled" '.drops[$i] // 0')" = 0 ] \
        || fail "the importer's $spilled spilled as well as travelling on the item: $(echo "$broken" | jq -c '.drops')"
done
# The drop sits at the block's centre; the player steps onto it, then aside to
# place it back at the same position.
ctl command "execute in minecraft:the_end run tp @s 43.5 64 16.5" >/dev/null
ctl wait 20
[ "$(count_of refinedstorage:importer)" = 1 ] \
    || fail "the importer item was not picked up: $(ctl inventory | jq -c '.hotbar')"
ctl command "execute in minecraft:the_end run tp @s 43.5 64 17.5" >/dev/null
ctl wait 4
ctl place 43 64 16 --item refinedstorage:importer \
    || fail "cannot place the importer back at 43 64 16"
# `ctl place` right-clicks, and a click that lands on the machine's own face
# opens its menu: close it before the next blocking command (the engine refuses
# one while a screen is up).
ctl close >/dev/null 2>&1 || true
ctl wait 10
expect_state 43 64 16 'refinedstorage:importer'
machine_after=$(slots_indexed 43 64 16)
echo "  importer after the re-place: $machine_after"
if [ "$SELFTEST" = drops ]; then
    echo "(selftest: asserting the re-placed importer came back empty)"
    [ "$(echo "$machine_after" | jq 'length')" = 0 ] \
        || fail "the re-placed importer carried its slots back ($machine_after); the empty drop it used to have is gone"
fi
[ "$(jq -S -c . <<<"$machine_after")" = "$(jq -S -c . <<<"$machine_before")" ] \
    || fail "the re-placed importer's slots are $machine_after, expected $machine_before"
# A creative placement keeps the stack, so the payload must come off the item:
# the same item placed twice must not restore the six slots twice. Break the
# machine in survival (the payload lands on its item), pick that item up in
# creative, place it once (restores), remove the block, and place the *same*
# item again — the second machine must be empty.
ctl command "gamemode survival" >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl command "execute in minecraft:the_end run tp @s 43.5 64 17.5" >/dev/null
ctl wait 6
# Aim the importer's top face: its west face is coplanar with the drive at
# 42,64,16 and is a coin flip to hit from here.
ctl look-at block 43 64 16 up >/dev/null 2>&1 || true
ctl wait 2
broken=$(ctl break 43 64 16) || fail "cannot break the re-placed importer: $broken"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:importer"] // 0')" -ge 1 ] \
    || fail "the re-placed importer did not drop itself: $(echo "$broken" | jq -c '.drops')"
ctl command "gamemode creative" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 43.5 64 16.5" >/dev/null
ctl wait 20
[ "$(count_of refinedstorage:importer)" = 1 ] \
    || fail "the importer item was not picked up in creative: $(ctl inventory | jq -c '.hotbar')"
ctl command "execute in minecraft:the_end run tp @s 43.5 64 17.5" >/dev/null
ctl wait 4
ctl place 43 64 16 --item refinedstorage:importer \
    || fail "cannot place the importer in creative"
ctl close >/dev/null 2>&1 || true
ctl wait 10
creative_restored=$(slots_indexed 43 64 16)
echo "  importer after a creative re-place: $creative_restored"
[ "$(jq -S -c . <<<"$creative_restored")" = "$(jq -S -c . <<<"$machine_before")" ] \
    || fail "a creative placement did not restore the slots: $creative_restored"
# Remove the block (whatever it held is spilled, and cleared) and place the
# same, now stripped, item again: a payload still on it would restore twice.
ctl command "execute in minecraft:the_end run setblock 43 64 16 minecraft:air" >/dev/null
ctl wait 6
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null 2>&1 || true
ctl place 43 64 16 --item refinedstorage:importer \
    || fail "cannot place the stripped importer again"
ctl close >/dev/null 2>&1 || true
ctl wait 10
stripped=$(slots_indexed 43 64 16)
echo "  importer after placing the stripped item again: $stripped"
[ "$(echo "$stripped" | jq 'length')" = 0 ] \
    || fail "the same item restored its slots a second time ($stripped): the payload was not taken off the stack"
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4

echo "== a broken transmitter carries its four upgrade slots =="
# The same rule for the transmitter (slice 6's gap line): its own four slots
# travel on its item too. The transmitter itself is left standing on the floor
# so the drop and the re-place use the position the slice-3 phase broke from.
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null 2>&1 || true
ctl command "execute in minecraft:the_end run setblock 55 64 5 refinedstorage:wireless_transmitter[facing=north]" >/dev/null
ctl wait 8
for _ in 1 2 3 4; do ctl container 55 64 5 refinedstorage:range_upgrade 1 >/dev/null; done
ctl wait 4
transmitter_before=$(slots_indexed 55 64 5)
echo "  transmitter before the break: $transmitter_before"
[ "$(echo "$transmitter_before" | jq 'length')" = 4 ] \
    || fail "the transmitter did not take four range upgrades: $transmitter_before"
ctl command "gamemode survival" >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl command "execute in minecraft:the_end run tp @s 55.5 64 7.5" >/dev/null
ctl wait 6
# The transmitter is a nub: aim its top face rather than let the aimmer pick.
ctl look-at block 55 64 5 up >/dev/null 2>&1 || true
ctl wait 2
broken=$(ctl break 55 64 5) || fail "cannot break the transmitter: $broken"
echo "  transmitter drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:wireless_transmitter"] // 0')" -ge 1 ] \
    || fail "the transmitter did not drop itself: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:range_upgrade"] // 0')" = 0 ] \
    || fail "the transmitter's range upgrades spilled as well: $(echo "$broken" | jq -c '.drops')"
# Stand *on* the drop, as the importer phase does: a block's item spawns at the
# block's own centre, and one block away is outside the pickup reach.
ctl command "execute in minecraft:the_end run tp @s 55.5 64 5.5" >/dev/null
ctl wait 20
[ "$(count_of refinedstorage:wireless_transmitter)" = 1 ] \
    || fail "the transmitter item was not picked up: $(ctl inventory | jq -c '.hotbar')"
ctl command "execute in minecraft:the_end run tp @s 55.5 64 6.5" >/dev/null
ctl wait 4
ctl place 55 64 5 --item refinedstorage:wireless_transmitter \
    || fail "cannot place the transmitter back at 55 64 5"
ctl close >/dev/null 2>&1 || true
ctl wait 10
expect_state 55 64 5 'refinedstorage:wireless_transmitter'
transmitter_after=$(slots_indexed 55 64 5)
echo "  transmitter after the re-place: $transmitter_after"
[ "$(jq -S -c . <<<"$transmitter_after")" = "$(jq -S -c . <<<"$transmitter_before")" ] \
    || fail "the re-placed transmitter's slots are $transmitter_after, expected $transmitter_before"
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4

echo "== placing one of a stack of two keeps the second unit's payload =="
# Slice 13, review round two: `on_block_placed_by` runs before the engine takes
# the placed unit off the stack, so 0.2.12 rewrote the *whole* pre-shrink stack
# with its payload stripped — placing one of two destroyed the second machine's
# contents (and a placement from the off hand rewrote the main hand's item).
# Two identically filled importers are broken in survival; the two payload items
# merge into one stack of two; one is placed and the hand must keep one item
# *with its payload*, so the second placement restores the same six slots.
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null 2>&1 || true
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
for at in "47 64 14" "47 64 16"; do
    # shellcheck disable=SC2086 # the three words are the block's coordinates
    ctl command "execute in minecraft:the_end run setblock $at refinedstorage:importer[facing=east]" >/dev/null
done
ctl wait 8
for at in "47 64 14" "47 64 16"; do
    for _ in 1 2 3 4; do
        # shellcheck disable=SC2086
        ctl container $at refinedstorage:speed_upgrade 1 >/dev/null
    done
    # shellcheck disable=SC2086
    ctl container $at refinedstorage:stack_upgrade 1 >/dev/null
    # shellcheck disable=SC2086
    ctl container $at minecraft:dirt 1 >/dev/null
done
ctl wait 6
# shellcheck disable=SC2086
stack_source=$(slots_indexed 47 64 14)
# shellcheck disable=SC2086
[ "$(jq -S -c . <<<"$stack_source")" = "$(jq -S -c . <<<"$(slots_indexed 47 64 16)")" ] \
    || fail "the two machines were not filled identically, so their items cannot merge"
echo "  the machine that will ride a stack of two: $stack_source"
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl command "execute in minecraft:the_end run tp @s 47.5 64 15.5" >/dev/null
ctl wait 6
first=$(ctl break 47 64 14) || fail "cannot break the first importer: $first"
[ "$(echo "$first" | jq -r '.drops["refinedstorage:importer"] // 0')" -ge 1 ] \
    || fail "the first importer did not drop itself: $(echo "$first" | jq -c '.drops')"
ctl command "execute in minecraft:the_end run tp @s 47.5 64 14.5" >/dev/null
ctl wait 20
ctl command "execute in minecraft:the_end run tp @s 47.5 64 15.5" >/dev/null
ctl wait 4
second=$(ctl break 47 64 16) || fail "cannot break the second importer: $second"
[ "$(echo "$second" | jq -r '.drops["refinedstorage:importer"] // 0')" -ge 1 ] \
    || fail "the second importer did not drop itself: $(echo "$second" | jq -c '.drops')"
# Both drops are picked up by standing on them: a pickup is the player's body, so
# it is asked until it happens (the assertion below stays exact: two items, one
# stack). A drop left on the ground by the first pass would show up as one item.
for _ in 1 2 3 4; do
    [ "$(count_of refinedstorage:importer)" -ge 2 ] && break
    for z in 14.5 16.5; do
        ctl command "execute in minecraft:the_end run tp @s 47.5 64 $z" >/dev/null
        ctl wait 20
    done
done
[ "$(count_of refinedstorage:importer)" = 2 ] \
    || fail "the two importer items were not both picked up: $(ctl inventory | jq -c '[.hotbar[], .main[]] | map(select(.item != null))')"
ctl command "execute in minecraft:the_end run tp @s 47.5 64 15.5" >/dev/null
ctl wait 4
for _ in 1 2 3; do
    ctl select refinedstorage:importer >/dev/null 2>&1 && break
    ctl wait 4
done
ctl select refinedstorage:importer >/dev/null \
    || fail "the payload importers are not in the hotbar: $(ctl inventory | jq -c '[.hotbar[], .main[]] | map(select(.item != null))')"
ctl wait 2
# The client's inventory mirror does not carry this item's components (measured:
# a payload item reads as a bare `refinedstorage:importer` even while its
# re-placement restores every slot), so the *behaviour* is the assertion: each
# placement restores the six slots, which only a unit that still carries them
# can do.
held_before=$(ctl inventory | jq -c '.held')
echo "  the hand before the placement: $held_before"
[ "$(echo "$held_before" | jq -r '.count')" = 2 ] \
    || fail "the two payload importers did not merge into one stack of two: $held_before"
ctl place 47 64 14 --item refinedstorage:importer \
    || fail "cannot place one of the two importers"
ctl close >/dev/null 2>&1 || true
ctl wait 10
held_after=$(ctl inventory | jq -c '.held')
echo "  the hand after placing one of the two: $held_after"
[ "$(echo "$held_after" | jq -r '.count')" = 1 ] \
    || fail "placing one of two left $(echo "$held_after" | jq -r '.count') in the hand, expected 1"
stack_first=$(slots_indexed 47 64 14)
echo "  the machine placed from the stack: $stack_first"
[ "$(jq -S -c . <<<"$stack_first")" = "$(jq -S -c . <<<"$stack_source")" ] \
    || fail "the machine placed from the stack lists $stack_first, expected $stack_source"
ctl place 47 64 16 --item refinedstorage:importer \
    || fail "cannot place the second importer"
ctl close >/dev/null 2>&1 || true
ctl wait 10
[ "$(count_of refinedstorage:importer)" = 0 ] \
    || fail "the second placement did not take the last unit: $(ctl inventory | jq -c '.hotbar')"
stack_second=$(slots_indexed 47 64 16)
echo "  the second machine, from the same payload: $stack_second"
if [ "$SELFTEST" = payload ]; then
    echo "(selftest: asserting the unit that was not placed lost its payload)"
    [ "$(echo "$stack_second" | jq 'length')" = 0 ] \
        || fail "the second machine came back with $stack_second: the hand kept the unplaced unit's payload, so 0.2.12's strip would have destroyed it"
fi
[ "$(jq -S -c . <<<"$stack_second")" = "$(jq -S -c . <<<"$stack_source")" ] \
    || fail "the second machine lists $stack_second, expected $stack_source"
ctl command "clear @s" >/dev/null
ctl wait 4

echo "== a creative break spills its slots and carries nothing =="
# The other half of the rule (slice 13): a break that hands no item over — here
# creative, which drops no loot — must leave the engine's own container spill
# alone and emit no payload. 0.2.12 took the slots in `break_block`, before the
# break was known to complete, so an interrupted or cancelled break emptied the
# container with nothing to carry its contents; now the take happens at the
# completion gate (`on_destroyed_by_player`'s `will_harvest`).
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null 2>&1 || true
ctl command "execute in minecraft:the_end run setblock 47 64 18 refinedstorage:importer[facing=east]" >/dev/null
ctl wait 8
for _ in 1 2 3 4; do ctl container 47 64 18 refinedstorage:speed_upgrade 1 >/dev/null; done
ctl container 47 64 18 refinedstorage:stack_upgrade 1 >/dev/null
ctl wait 6
creative_before=$(slots_indexed 47 64 18)
echo "  the machine before the creative break: $creative_before"
[ "$(echo "$creative_before" | jq 'length')" = 5 ] \
    || fail "the creative-break machine did not take its five slot items: $creative_before"
ctl command "gamemode creative" >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
# Three and a half blocks out: inside creative's reach, well outside pickup
# range (measured: at 2.5 two of the spilled upgrades were picked up before the
# reply listed them), so the spill stays on the ground for the reply to list.
ctl command "execute in minecraft:the_end run tp @s 47.5 64 22.0" >/dev/null
ctl wait 6
creative=$(ctl break 47 64 18) || fail "cannot break the machine in creative: $creative"
echo "  creative break drops: $(echo "$creative" | jq -c '.drops')"
echo "  creative break on the ground: $(echo "$creative" | jq -c '.on_ground')"
# At least what the machine held: the engine's spill is the only thing that
# can put these on the ground, and a stray item entity near the block may join
# the reply's count.
for spilled in refinedstorage:speed_upgrade:4 refinedstorage:stack_upgrade:1; do
    name=${spilled%:*}
    want=${spilled##*:}
    got=$(echo "$creative" | jq -r --arg i "$name" '.drops[$i] // 0')
    [ "$got" -ge "$want" ] \
        || fail "the creative break spilled $got of the machine's $want $name: $(echo "$creative" | jq -c '.drops')"
done
if [ "$SELFTEST" = break ]; then
    echo "(selftest: asserting the creative break carried its slots and spilled none)"
    [ "$(echo "$creative" | jq -r '.drops["refinedstorage:speed_upgrade"] // 0')" = 0 ] \
        || fail "the creative break spilled its four speed upgrades ($(echo "$creative" | jq -c '.drops')): the engine's spill is intact, so this inverted assertion fails as it must"
fi
[ "$(echo "$creative" | jq -r '.drops["refinedstorage:importer"] // 0')" = 0 ] \
    || fail "a creative break dropped a machine item: $(echo "$creative" | jq -c '.drops')"
[ "$(echo "$creative" | jq -r '.items_left_on_ground')" -ge 1 ] \
    || fail "the creative break left nothing on the ground: $(echo "$creative" | jq -c '.drops')"
[ "$(count_of refinedstorage:importer)" = 0 ] \
    || fail "the creative break emitted an importer to carry the slots: $(ctl inventory | jq -c '.hotbar')"
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4

# The advancement needs the grid and a transmitter in one `inventory_changed`
# criterion (upstream `advancement/wireless.json`): giving both completes it,
# while the transmitter-only phase above left it unobtained.
ctl command "execute in minecraft:the_end run tp @s 50.5 64 10.5"
ctl give refinedstorage:wireless_grid 1 >/dev/null
ctl give refinedstorage:wireless_transmitter 1 >/dev/null
charge_net
ctl wait 20
ctl save
ctl wait 10
grid_adv=$(adv_file)
[ -n "$grid_adv" ] || fail "no player advancements file under $SCRATCH/saves"
echo "  advancement after the grid and a transmitter: $(jq -c '.["refinedstorage:wireless"] // "absent"' "$grid_adv")"
jq -e '.["refinedstorage:wireless"].done == true' "$grid_adv" >/dev/null \
    || fail "the wireless grid and a transmitter did not grant refinedstorage:wireless: $(jq -c '.["refinedstorage:wireless"] // "absent"' "$grid_adv")"
ctl messages 30 | jq -r '.chat[]' | grep -q 'made the advancement \[Wireless\]' \
    || fail "no '[Wireless]' advancement announcement in chat"
ctl command "clear @s" >/dev/null
ctl wait 4

echo "== an unknown id in this namespace is refused =="
if ctl give refinedstorage:no_such_item 1 >/dev/null 2>&1; then
    fail "give refinedstorage:no_such_item succeeded"
fi
ctl command "execute in minecraft:the_end run setblock 45 64 8 refinedstorage:no_such_block" >/dev/null 2>&1 || true
ctl wait 4
unknown_state=$(block 45 64 8)
case "$unknown_state" in
    refinedstorage:no_such_block*) fail "setblock accepted refinedstorage:no_such_block" ;;
esac
echo "  refinedstorage:no_such_item refused, refinedstorage:no_such_block did not place ($unknown_state)"

echo "== the other disk sizes: the capacity is the disk's own, and the creative disk has none =="
# Slice 11, from the port's own gap list ("the other disk sizes
# (4k/16k/64k/creative)", "Disk capacity is fixed at 1k and the disk is one
# item"). A second network at z=12 carries one drive, so a disk's own capacity is
# the only room the network has: the 4k refuses the 4,097th item while the 64k
# takes 65,536, and the creative disk — upstream's `ItemStorageVariant.CREATIVE`,
# capacity `null`, a plain storage with no `LimitedStorage` around it — keeps
# ingesting past the 64k ceiling. A disk is filled by writing the component it
# saves (`/data merge block`), which is the shape a disk carries between worlds.
net minecraft:the_end 40 64 12
ctl command "execute in minecraft:the_end run tp @s 41.5 64 13.5"
ctl command "execute in minecraft:the_end run setblock 40 64 12 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 41 64 12 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 42 64 12 refinedstorage:disk_drive"
ctl command "execute in minecraft:the_end run setblock 43 64 12 refinedstorage:grid"
ctl wait 12
charge minecraft:the_end 40 64 12
expect_info 43 64 12 "online (4 nodes, 1 controller, 1 drive, 1 grid); 0 disks, 0 items in 0 resources"

# Insert a 4k disk the way a player does: right-click it onto the drive.
ctl give refinedstorage:4k_storage_disk 1
ctl wait 4
ctl select refinedstorage:4k_storage_disk
ctl wait 4
charge_net
ctl interact 42 64 12
ctl wait 8
[ "$(count_of refinedstorage:4k_storage_disk)" = 0 ] \
    || fail "the 4k disk stayed in the hand: $(ctl inventory | jq -c '[.hotbar[] | select(.item == "refinedstorage:4k_storage_disk")]')"
slots 42 64 12 | jq -e '[.[] | select(.item == "refinedstorage:4k_storage_disk")] | length == 1' >/dev/null \
    || fail "the drive does not hold the 4k disk: $(slots 42 64 12)"
echo "  drive: $(slots 42 64 12)"
charge_net
expect_info 42 64 12 "1 disks, 0 items in 0 resources"
expect_drive 42 64 12 "1 disk, capacity slot 0: refinedstorage:4k_storage_disk 0/4096 items"

# Fill the disk by writing the component it saves. 5,000 saved items is 904 more
# than a 4k disk holds: the disk is cut to 4,096 (the 1k default cut it to 1,024
# before this slice, which is what the counterfactual asserts).
fill_drive 42 64 12 refinedstorage:4k_storage_disk 4096 5000
charge_net
expect_info 42 64 12 "1 disks, 4096 items in 1 resources"
expect_drive 42 64 12 "slot 0: refinedstorage:4k_storage_disk 4096/4096 items"

# The 4,097th item, deposited through the grid's own menu. The disk is full, so
# the deposit is refused: the network total does not move over a 20-tick window,
# and the item is not destroyed — the click leaves it in the grid's own slot,
# clickable back.
ctl command "execute in minecraft:the_end run tp @s 42.5 64 14.5"
ctl wait 4
charge_net
ctl interact 43 64 12
ctl wait 8
ctl give minecraft:dirt 1
ctl wait 4
dirt_slot=$(inv_slot minecraft:dirt)
[ -n "$dirt_slot" ] || fail "no dirt in the menu's player inventory: $(ctl screen | jq -c '[.slots[] | select(.item != null)]')"
charge_net
ctl click-slot "$dirt_slot"
ctl wait 2
charge_net
ctl click-slot 340
ctl wait 8
before=$(net_items 42 64 12)
charge_net
ctl wait 20
charge_net
after=$(net_items 42 64 12)
echo "  the 4k disk after a 1-item deposit: $before -> $after items"
if [ "$SELFTEST" = diskcap ]; then
    echo "(selftest: asserting the 4k disk accepted the 4,097th item)"
    [ "$after" = 4097 ] || fail "expected the 4k disk to have accepted the 4,097th item (net_items $after); a disk that enforces its capacity cannot fail this way"
else
    [ "$after" = 4096 ] || fail "a 4k disk holding 4,096 items took the 4,097th (net_items $before -> $after)"
fi
# The refused item comes back: click the slot the click put it in, put it in the
# inventory, and it is still the player's. A refusal that ate the item fails here.
charge_net
ctl click-slot 340
ctl wait 2
refused_back=$(empty_inv_slot)
[ -n "$refused_back" ] || fail "no empty inventory slot for the refused item"
charge_net
ctl click-slot "$refused_back"
ctl wait 4
[ "$(count_of minecraft:dirt)" = 1 ] \
    || fail "the refused dirt was destroyed instead of staying with the player: $(ctl inventory | jq -c '[.hotbar // [], .main // []]')"
ctl close
ctl wait 4
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null 2>&1 || true
ctl wait 4

# The same drive, a 16k disk: 16,384 items, and the readout says so.
fill_drive 42 64 12 refinedstorage:16k_storage_disk 16384 16384
charge_net
expect_info 42 64 12 "1 disks, 16384 items in 1 resources"
expect_drive 42 64 12 "slot 0: refinedstorage:16k_storage_disk 16384/16384 items"

# A 64k disk: 65,536 items, and the same deposit the creative disk takes below is
# refused here.
fill_drive 42 64 12 refinedstorage:64k_storage_disk 65536 65536
charge_net
expect_info 42 64 12 "1 disks, 65536 items in 1 resources"
expect_drive 42 64 12 "slot 0: refinedstorage:64k_storage_disk 65536/65536 items"
charge_net
ctl interact 43 64 12
ctl wait 8
ctl give minecraft:dirt 1
ctl wait 4
dirt_slot=$(inv_slot minecraft:dirt)
[ -n "$dirt_slot" ] || fail "no dirt in the grid's player inventory"
charge_net
ctl click-slot "$dirt_slot"
ctl wait 2
charge_net
ctl click-slot 340
ctl wait 8
charge_net
[ "$(net_items 42 64 12)" = 65536 ] \
    || fail "a full 64k disk took the 1-item deposit (net_items $(net_items 42 64 12))"
echo "  the 64k disk refused the deposit: $(net_items 42 64 12) items"
# Take the refused item back so the free view slot is free again for the next
# disk (the grid keeps the player's own stack in the slot it was put in).
charge_net
ctl click-slot 340
ctl wait 2
refused_back=$(empty_inv_slot)
[ -n "$refused_back" ] || fail "no empty inventory slot for the refused item"
charge_net
ctl click-slot "$refused_back"
ctl wait 4
[ "$(count_of minecraft:dirt)" = 1 ] \
    || fail "the refused dirt was destroyed instead of staying with the player"
ctl close
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2

# The creative disk: give it (it is creative-tab only upstream — no recipe), swap
# it into the drive, and make the *same* deposit the 64k disk refused. Upstream's
# creative variant carries no capacity and is not a `LimitedStorage`, so nothing
# refuses the insertion and the total passes the 64k ceiling.
ctl give refinedstorage:creative_storage_disk 1
ctl wait 4
[ "$(count_of refinedstorage:creative_storage_disk)" = 1 ] \
    || fail "the creative disk is not a giveable item: $(ctl inventory | jq -c '[.hotbar // [], .main // []]')"
fill_drive 42 64 12 refinedstorage:creative_storage_disk 0 65536
charge_net
expect_info 42 64 12 "1 disks, 65536 items in 1 resources"
expect_drive 42 64 12 "slot 0: refinedstorage:creative_storage_disk 65536/unlimited"
ctl give minecraft:dirt 1
ctl wait 4
charge_net
ctl interact 43 64 12
ctl wait 8
dirt_slot=$(inv_slot minecraft:dirt)
[ -n "$dirt_slot" ] || fail "no dirt in the grid's player inventory"
charge_net
ctl click-slot "$dirt_slot"
ctl wait 2
charge_net
ctl click-slot 340
ctl wait 8
charge_net
accepted=$(net_items 42 64 12)
echo "  the creative disk after the same 1-item deposit: $accepted items"
[ "$accepted" = 65537 ] \
    || fail "the creative disk did not take an item past the 64k ceiling (net_items $accepted)"
[ "$(count_of minecraft:dirt)" = 0 ] \
    || fail "the creative disk's accepted deposit is still in the inventory: $(ctl inventory | jq -c '[.hotbar // [], .main // []]')"
ctl close
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2

echo "== the in-place disk upgrade: a smaller disk and the bigger part make the bigger disk =="
# Slice 12, from the port's own gap list ("the in-place upgrade is not carried",
# upstream's `StorageContainerUpgradeRecipe`, a mod crafting kind). A 4k disk
# holding 4,096 cobblestone plus a 16k storage part become a 16k disk: the
# contents come across, the source disk's own 4k part comes back in the cell it
# left, and the drive then reads 4096/16384 — the *destination item's* room, not
# the source's.
net minecraft:the_end 40 64 12
# The drive starts empty, so the network total below is the upgraded disk alone.
ctl command "data merge block 42 64 12 {Items:[]}"
ctl wait 8
charge_net
expect_info 42 64 12 "0 disks, 0 items in 0 resources"
# The filled disk waits in a vanilla chest: a block's `Items` decode a component
# carrying stack, and the chest's menu is how a player takes it out.
ctl command "execute in minecraft:the_end run tp @s 46.5 64 15.5"
ctl command "execute in minecraft:the_end run setblock 46 64 14 minecraft:chest"
ctl wait 6
ctl command "data merge block 46 64 14 {Items:[{Slot:0b,id:\"refinedstorage:4k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:4096,stacks:[{id:\"minecraft:cobblestone\",count:4096}]}}}]}"
ctl wait 6
charge_net
open_menu 46 64 14 27
disk_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300 and .item == "refinedstorage:4k_storage_disk")][0].slot // empty')
[ -n "$disk_slot" ] || fail "the chest does not hold the filled 4k disk: $(ctl screen | jq -c '[.slots[] | select(.item != null)]')"
ctl click-slot "$disk_slot"
ctl wait 2
free_slot=$(empty_inv_slot)
[ -n "$free_slot" ] || fail "no empty inventory slot for the filled disk"
ctl click-slot "$free_slot"
ctl wait 4
held=$(ctl screen | jq -c '[.slots[] | select(.slot < 36 and .item == "refinedstorage:4k_storage_disk")]')
echo "  the filled 4k disk taken out of the chest: $held"
[ "$(echo "$held" | jq 'length')" = 1 ] \
    || fail "the filled 4k disk is not in the inventory: $held"
ctl close
ctl wait 4
# The crafting table: the 4k disk in one cell, a 16k storage part in another.
ctl command "execute in minecraft:the_end run setblock 44 64 14 minecraft:crafting_table"
ctl wait 6
# A crafting table's grid is 100-108 with the result at 200 (not a container's
# 300+), so it opens with recipe_check's own ask: wait for the result slot.
for _ in 1 2 3; do
    ctl interact 44 64 14 >/dev/null
    ctl wait 8
    if ctl screen 2>/dev/null | jq -e '[.slots[] | select(.slot == 200)] | length > 0' >/dev/null 2>&1; then
        break
    fi
    ctl close >/dev/null 2>&1 || true
    ctl wait 4
done
ctl screen | jq -e '[.slots[] | select(.slot == 200)] | length > 0' >/dev/null \
    || fail "the crafting table at 44,64,14 did not open (no result slot): $(ctl screen | jq -c '{screen,slots:((.slots // [])|length)}')"
disk_slot=$(inv_slot refinedstorage:4k_storage_disk)
[ -n "$disk_slot" ] || fail "the 4k disk is not in the crafting table's menu: $(ctl screen | jq -c '[.slots[] | select(.item != null)]')"
ctl click-slot "$disk_slot"
ctl wait 2
ctl click-slot 100
ctl wait 2
ctl give refinedstorage:16k_storage_part 1
ctl wait 4
part_slot=$(inv_slot refinedstorage:16k_storage_part)
[ -n "$part_slot" ] || fail "no 16k storage part in the menu's player inventory"
ctl click-slot "$part_slot"
ctl wait 2
ctl click-slot 101
ctl wait 4
made=$(ctl screen | jq -c '.slots[] | select(.slot == 200 and .item != null)')
echo "  the upgrade recipe's result: $made"
case "$made" in
    *'"item":"refinedstorage:16k_storage_disk"'*) ;;
    *) fail "a 4k disk and a 16k storage part did not make a 16k disk: $made" ;;
esac
case "$made" in
    *capacity:16384*) ;;
    *) fail "the crafted 16k disk does not record its own 16,384-item capacity: $made" ;;
esac
case "$made" in
    *cobblestone*) ;;
    *) fail "the crafted 16k disk did not receive the 4k disk's contents: $made" ;;
esac
case "$made" in
    *count:4096*) ;;
    *) fail "the crafted 16k disk does not hold the 4,096 cobblestone: $made" ;;
esac
# The take: shift-click the result. The source disk and the part are consumed and
# the source disk's *own* 4k part comes back into the cell the disk left.
ctl click-slot 200 shift
ctl wait 4
grid_after=$(ctl screen | jq -c '[.slots[] | select(.slot >= 100 and .slot <= 108 and .item != null)]')
echo "  the crafting grid after the take: $grid_after"
if [ "$SELFTEST" = upgrade ]; then
    echo "(selftest: asserting the source disk's 4k part was not returned)"
    case "$grid_after" in
        *4k_storage_part*) fail "expected the source 4k part not to be returned; this build returns it" ;;
    esac
else
    case "$grid_after" in
        *'"item":"refinedstorage:4k_storage_part"'*) ;;
        *) fail "the source disk's own 4k part was not returned into its cell: $grid_after" ;;
    esac
    case "$grid_after" in
        *4k_storage_disk*|*16k_storage_part*) fail "the upgrade left an ingredient in the grid: $grid_after" ;;
    esac
fi
[ "$(ctl screen | jq '[.slots[] | select(.slot < 36 and .item == "refinedstorage:4k_storage_disk")] | length')" = 0 ] \
    || fail "the 4k disk survived the upgrade: $(ctl screen | jq -c '[.slots[] | select(.item != null)]')"
upgraded=$(ctl screen | jq -c '[.slots[] | select(.slot < 36 and .item == "refinedstorage:16k_storage_disk")]')
echo "  the crafted 16k disk in the inventory: $upgraded"
[ "$(echo "$upgraded" | jq 'length')" = 1 ] \
    || fail "the crafted 16k disk is not in the inventory: $upgraded"
ctl close
ctl wait 4
# Into the drive through its own menu: the drive reads the disk's own capacity.
charge_net
open_menu 42 64 12 9
disk_slot=$(inv_slot refinedstorage:16k_storage_disk)
[ -n "$disk_slot" ] || fail "the crafted 16k disk is not in the drive's menu: $(ctl screen | jq -c '[.slots[] | select(.item != null)]')"
ctl click-slot "$disk_slot"
ctl wait 2
ctl click-slot 300
ctl wait 8
ctl close
ctl wait 4
charge_net
slots 42 64 12 | jq -e '[.[] | select(.item == "refinedstorage:16k_storage_disk")] | length == 1' >/dev/null \
    || fail "the drive does not hold the crafted 16k disk: $(slots 42 64 12)"
expect_info 42 64 12 "1 disks, 4096 items in 1 resources"
expect_drive 42 64 12 "slot 0: refinedstorage:16k_storage_disk 4096/16384 items"
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null 2>&1 || true
ctl wait 4

# A 4k disk keeps its 4,096 items across a save and a relaunch, at the capacity
# its item names. It joins the slice-1 drive, so the relaunch below reads two
# disks of two sizes on one network (the aggregation the network already did).
net minecraft:the_end 40 64 0
ctl command "data modify block 42 64 0 Items append value {Slot:1b,id:\"refinedstorage:4k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:4096,stacks:[{id:\"minecraft:cobblestone\",count:4096}]}}}"
ctl wait 8
charge_net
expect_info 43 64 0 "2 disks, 4099 items in 2 resources"
expect_drive 42 64 0 "slot 1: refinedstorage:4k_storage_disk 4096/4096 items"

echo "== the external storage: the inventory it faces is network storage =="
# Slice 14, from §"Gaps / deviations (slice 1)" item 2: *"The rest of the mod does
# not exist: crafters, exporters/importers, external storage, …"*. Upstream's
# `ExternalStorageBlock` is a directional cable: it joins the network on every
# side and works through its `facing` side, exposing the neighbour's `ITEMS`
# handler as network storage. A separate network at z=22 keeps the earlier
# phases' totals untouched. The drive's one disk starts empty, so every item
# the grid reports is stock the chest holds.
net minecraft:the_end 40 64 22
ctl command "execute in minecraft:the_end run setblock 40 64 22 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 41 64 22 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 42 64 22 refinedstorage:disk_drive"
ctl command "execute in minecraft:the_end run setblock 43 64 22 refinedstorage:grid"
ctl command "execute in minecraft:the_end run setblock 44 64 22 refinedstorage:external_storage[facing=east]"
ctl command "execute in minecraft:the_end run setblock 45 64 22 minecraft:chest"
ctl wait 16
charge minecraft:the_end 40 64 22
# One empty disk (the harness's own `data merge`, as slice 11 fills disks).
ctl command "data merge block 42 64 22 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1}]}"
ctl wait 8
# Seed the faced chest with 8 stone, exactly as a player's data pack would.
ctl command "data merge block 45 64 22 {Items:[{Slot:0b,id:\"minecraft:stone\",count:8}]}"
ctl wait 8
expect_state 44 64 22 "facing=east"
charge_net
expect_reply "refinedstorage info 44 64 22" "facing east, 1 resources"
# The headline assertion: one disk AND the chest's eight stones, with the disk
# itself empty. Today's build (0.2.13) has no such block, so its net total is 0
# — that is what the counterfactual below asserts, and it fails on this build.
if [ "$SELFTEST" = external ]; then
    echo "(selftest: asserting today's behaviour — no external storage, 0 items)"
    [ "$(net_items 43 64 22)" = 0 ] \
        || fail "expected the old no-external-storage answer (0 items), got $(net_items 43 64 22); the chest's stock is now on the network"
fi
charge_net
expect_info 43 64 22 "1 disks, 8 items in 1 resources"
echo "  info(43,64,22): the 8 stones in the chest are on the network with the empty disk"
ctl command "execute in minecraft:the_end run tp @s 43.5 64 23.5"
ctl wait 4
charge_net
open_menu 43 64 22 54
expect_slots '[{"slot":300,"item":"minecraft:stone","count":8}]'
# A 5-gold deposit through the grid's menu must land in the chest, not in the
# empty disk — external storages are first in this port's storage list (there
# is no insertion-priority surface).
ctl give minecraft:gold_ingot 5
ctl wait 4
gold_slot=$(inv_slot minecraft:gold_ingot)
[ -n "$gold_slot" ] || fail "no gold in the grid's player inventory: $(ctl screen | jq -c '[.slots[] | select(.item != null)]')"
charge_net
ctl click-slot "$gold_slot"
ctl wait 2
charge_net
ctl click-slot 340
ctl wait 8
chest_after=$(ctl container 45 64 22 | jq -c '[.slots[] | select(. != null)]')
echo "  the chest after the grid deposit: $chest_after"
echo "$chest_after" | jq -e '[.[] | select(.item == "minecraft:gold_ingot" and .count == 5)] | length == 1' >/dev/null \
    || fail "the 5 gold did not land in the chest: $chest_after"
echo "$chest_after" | jq -e '[.[] | select(.item == "minecraft:stone" and .count == 8)] | length == 1' >/dev/null \
    || fail "the chest's original stone changed on the deposit: $chest_after"
charge_net
expect_info 43 64 22 "1 disks, 13 items in 2 resources"
# Withdrawal takes the gold back out through the same menu.
gold_view=$(ctl screen | jq -r '[.slots[] | select(.item == "minecraft:gold_ingot")][0].slot // empty')
[ -n "$gold_view" ] || fail "no gold in the grid's view: $(ctl screen | jq -c '[.slots[] | select(.item != null)]')"
charge_net
ctl click-slot "$gold_view" shift
ctl wait 8
chest_back=$(ctl container 45 64 22 | jq -c '[.slots[] | select(. != null)]')
echo "  the chest after the grid withdrawal: $chest_back"
echo "$chest_back" | jq -e '[.[] | select(.item == "minecraft:gold_ingot")] | length == 0' >/dev/null \
    || fail "the gold is still in the chest after the withdrawal: $chest_back"
[ "$(count_of minecraft:gold_ingot)" = 5 ] \
    || fail "the withdrawn gold is not in the inventory: $(ctl inventory | jq -c '[.hotbar // [], .main // []]')"
charge_net
expect_info 43 64 22 "1 disks, 8 items in 1 resources"
ctl close
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
# Differential 1: reduce the chest's own stock to 3. The grid and /info must
# follow the live inventory, and the disk stays empty.
ctl command "data merge block 45 64 22 {Items:[{Slot:0b,id:\"minecraft:stone\",count:3}]}"
ctl wait 8
charge_net
expect_info 43 64 22 "1 disks, 3 items in 1 resources"
echo "  the chest's own stock is now 3; the grid's view follows it"
# Differential 2: remove the external storage block. Exactly those 3 leave the
# network's view; the disk still holds nothing.
ctl command "execute in minecraft:the_end run setblock 44 64 22 minecraft:air"
ctl wait 10
charge_net
expect_info 43 64 22 "1 disks, 0 items in 0 resources"
echo "  external storage removed: net_items fell by exactly the 3 left in the chest"
# Counterfactual: the block back, but its faced block air — still zero. Then a
# fresh chest restores the stock, so the assertion is not vacuous.
ctl command "execute in minecraft:the_end run setblock 44 64 22 refinedstorage:external_storage[facing=east]"
ctl command "execute in minecraft:the_end run setblock 45 64 22 minecraft:air"
ctl wait 10
charge_net
expect_info 43 64 22 "1 disks, 0 items in 0 resources"
ctl command "execute in minecraft:the_end run setblock 45 64 22 minecraft:chest"
ctl wait 4
ctl command "data merge block 45 64 22 {Items:[{Slot:0b,id:\"minecraft:stone\",count:8}]}"
ctl wait 10
charge_net
expect_info 43 64 22 "1 disks, 8 items in 1 resources"
echo "  a chest back behind the same block restores all 8: the stock comes from the faced inventory"

echo "== the interface: configured network stock is exposed to a hopper =="
# Slice 15, from §"Gaps / deviations (slice 1)" item 2: *"… external storage,
# interfaces, relays, …"*. The jar's `InterfaceBlock extends AbstractBaseBlock`
# has only `active` (no `facing`), and `ModInitializer` registers its nine
# exported-resource slots as `ITEMS` on every side (`side` ignored). The filter
# names up to 64 of a resource per work tick (the item interface export limit),
# the buffer is what a hopper takes, and the node charges 4 FE/tick. A fresh
# network at z=20 keeps every earlier phase's total untouched.
net minecraft:the_end 46 64 20
ctl command "execute in minecraft:the_end run setblock 46 64 20 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 47 64 20 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 48 64 20 refinedstorage:disk_drive"
ctl command "execute in minecraft:the_end run setblock 49 64 20 refinedstorage:grid"
ctl command "execute in minecraft:the_end run setblock 50 64 20 refinedstorage:interface"
ctl command "execute in minecraft:the_end run setblock 50 63 20 minecraft:hopper"
ctl wait 16
charge minecraft:the_end 46 64 20
# One disk with five diamonds, the shape a player's data pack would write.
ctl command "data merge block 48 64 20 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[{id:\"minecraft:diamond\",count:5}]}}}]}"
ctl wait 8
charge_net
expect_state 50 64 20 "active=true"
expect_reply "refinedstorage info 50 64 20" "1 interface"
hopper_diamonds() { ctl container 50 63 20 | jq -r '[.slots[] | select(.item == "minecraft:diamond") | .count] | add // 0'; }
buffer_diamonds() { ctl container 50 64 20 | jq -r '[.slots | to_entries[] | select(.key >= 9 and .value.item == "minecraft:diamond") | .value.count] | add // 0'; }
echo "  info(49,64,20) before the filter: $(net_items 49 64 20) items (the disk's five diamonds)"
[ "$(net_items 49 64 20)" = 5 ] || fail "the seeded disk does not hold five diamonds: $(net_items 49 64 20)"
[ "$(hopper_diamonds)" = 0 ] || fail "the hopper already held diamonds before the filter"
# An empty filter exports nothing: the hopper stays empty even though the disk
# holds five. This is the faithful counterpart of the brief's "facing air"
# counterfactual (the artefact has no facing).
ctl wait 40
charge_net
[ "$(hopper_diamonds)" = 0 ] || fail "an unconfigured interface exported $(hopper_diamonds) diamonds"
echo "  unconfigured interface: the hopper took nothing while the disk kept five"
# Configure slot 0 of the filter with one diamond: the interface now exports
# the resource from the network into its buffer, capped at 64 per work tick.
ctl container 50 64 20 minecraft:diamond 1 >/dev/null
ctl wait 8
charge_net
echo "  the interface's filtered slots: $(slots 50 64 20)"
# The hopper takes from the buffer while this runs, so the exact buffer count is
# timing-dependent; the fail-capable assertion is that the work tick emptied the
# disk (the five left the network into the interface) and that the hopper below
# eventually holds all five. With no interface the disk keeps five and the
# hopper gets none.
[ "$(net_items 49 64 20)" = 0 ] \
    || fail "the disk still holds $(net_items 49 64 20) items after the work tick: $(slots 50 64 20)"
echo "  after the work tick the disk is empty: the five diamonds went into the interface' buffer"
# A hopper under the interface takes them through the ITEMS capability.
ctl wait 80
charge_net
echo "  the hopper after the transfer: $(ctl container 50 63 20 | jq -c '[.slots[] | select(. != null)]')"
[ "$(hopper_diamonds)" = 5 ] \
    || fail "the hopper has $(hopper_diamonds) diamonds, expected the buffer's five"
echo "  the hopper on the interface's side lists all five after the work ticks"
# The counterfactual: assert today's (pre-slice) answer — no interface block, so
# nothing reaches the hopper — now that the working node has delivered all five.
if [ "$SELFTEST" = interface ]; then
    echo "(selftest: asserting today's behaviour — no interface, 0 diamonds in the hopper)"
    [ "$(hopper_diamonds)" = 0 ] \
        || fail "expected the old no-interface answer (0 diamonds), got $(hopper_diamonds); the network's stock is now exposed"
fi
# Break the interface: no transfer, and the disk keeps its own five (seed a new
# disk after clearing the hopper so the assertion names a fresh stock).
ctl command "data merge block 50 63 20 {Items:[]}" >/dev/null
ctl command "execute in minecraft:the_end run setblock 50 64 20 minecraft:air"
ctl wait 8
ctl command "data merge block 48 64 20 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[{id:\"minecraft:diamond\",count:5}]}}}]}"
ctl wait 40
charge_net
[ "$(hopper_diamonds)" = 0 ] || fail "a broken interface still transferred $(hopper_diamonds) diamonds"
[ "$(net_items 49 64 20)" = 5 ] || fail "the disk lost its five while the interface was broken: $(net_items 49 64 20)"
echo "  interface broken: the hopper got nothing and the disk kept its five"
# Re-place the same block with an empty filter: still nothing, so the positive
# assertion is not an artifact of the hopper's placement.
ctl command "execute in minecraft:the_end run setblock 50 64 20 refinedstorage:interface"
ctl wait 8
charge_net
ctl wait 40
charge_net
[ "$(hopper_diamonds)" = 0 ] || fail "a re-placed unconfigured interface exported $(hopper_diamonds)"
echo "  re-placed with no filter: still nothing; the hopper needs the configured resource"
ctl command "data merge block 50 63 20 {Items:[]}" >/dev/null
ctl wait 2
ctl command "execute in minecraft:the_end run tp @s 40.5 64 3.5"

echo "== the relay: two networks in one block, storage passed input to output =="
# Slice 16, from §"Gaps / deviations (slice 1)" item 2: *"… interfaces, relays, …"*.
# The 2.0.9 artefact has two nodes in one block: RelayInputNetworkNode joins every
# face but its output face, RelayOutputNetworkNode only that face, and both cost
# 8 FE/tick. With storage pass-through on, network B sees A's storage as its own.
# A fresh arena row at z=19 keeps every earlier phase's network untouched
# (z=12 already carries an earlier phase's controller, cable, drive and grid).
ctl command "clear @s" >/dev/null
net minecraft:the_end 32 64 19
relay_charge() { charge_net; charge minecraft:the_end 38 64 19; }
ctl command "execute in minecraft:the_end run setblock 32 64 19 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 33 64 19 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 34 64 19 refinedstorage:disk_drive"
ctl command "execute in minecraft:the_end run setblock 35 64 19 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 36 64 19 refinedstorage:relay[facing=east,pass_storage=true]"
ctl command "execute in minecraft:the_end run setblock 37 64 19 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 38 64 19 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 39 64 19 refinedstorage:disk_drive"
ctl command "execute in minecraft:the_end run setblock 40 64 19 refinedstorage:grid"
ctl wait 16
charge minecraft:the_end 32 64 19
# A's disk holds 3 gold and 5 diamonds; B's own disk is empty. Only the relay can
# put A's eight items on B's network.
ctl command "data merge block 34 64 19 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[{id:\"minecraft:gold_ingot\",count:3},{id:\"minecraft:diamond\",count:5}]}}}]}"
ctl command "data merge block 39 64 19 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[]}}}]}"
ctl wait 8
relay_charge
expect_state 36 64 19 "active=true"
expect_reply "refinedstorage info 36 64 19" "storage pass-through on"
expect_reply "refinedstorage info 36 64 19" "8 FE/tick per node"
expect_info 32 64 19 "8 items in 2 resources"
expect_info 37 64 19 "8 items in 2 resources"
echo "  the output network totals the input disk's 8 items through the relay while its own disk is empty"
# The differential: the counterfactual asserts today's (pre-slice) answer — a
# network with its own empty disk totals 0 — after the working relay has put 8
# there. It fails now, so the positive assertion can fail.
if [ "$SELFTEST" = relay ]; then
    echo "(selftest: asserting the old no-relay answer — 0 items on the output network)"
    [ "$(net_items 37 64 19)" = 0 ] \
        || fail "expected the old no-relay answer (0 items), got $(net_items 37 64 19); storage passed through"
fi
# A grid on B lists what the relay exposes, not what B's drive holds.
ctl command "execute in minecraft:the_end run tp @s 40.5 64 20.5"
ctl wait 4
relay_charge
ctl interact 40 64 19
ctl wait 8
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
ctl wait 4
# Withdraw the 3 gold through B's grid: they leave A's disk (the input network
# loses them), B's own disk still holds nothing, and the player receives them.
gold_view=$(ctl screen | jq -r '[.slots[] | select(.item == "minecraft:gold_ingot")][0].slot // empty')
[ -n "$gold_view" ] || fail "no gold in the output network's grid view: $(ctl screen | jq -c '[.slots[] | select(.item != null)]')"
relay_charge
ctl click-slot "$gold_view" shift
ctl wait 8
relay_charge
[ "$(net_items 32 64 19)" = 5 ] || fail "the input network did not lose the 3 gold: $(net_items 32 64 19)"
[ "$(net_items 37 64 19)" = 5 ] || fail "the output network did not follow the withdrawal: $(net_items 37 64 19)"
[ "$(count_of minecraft:gold_ingot)" = 3 ] || fail "the withdrawn gold did not reach the inventory: $(ctl inventory | jq -c '[.hotbar // [], .main // []]')"
echo "  a withdrawal through the output grid took the 3 gold from the input disk, not from B's empty one"
# Deposit them back through the same grid: a relay storage is first in B's list,
# so the gold returns to A's disk while B's own disk stays empty.
gold_slot=$(inv_slot minecraft:gold_ingot)
[ -n "$gold_slot" ] || fail "no gold in the inventory to deposit back"
ctl click-slot "$gold_slot" shift
ctl wait 8
relay_charge
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
expect_info 32 64 19 "8 items in 2 resources"
expect_drive 39 64 19 "slot 0: refinedstorage:1k_storage_disk 0/1024 items"
ctl close
ctl wait 4
echo "  the deposit returned to the input disk; the output network's own disk stayed empty"
# Differential: turn pass-storage off on the same block. B's grid now totals 0
# although A still holds eight: an unconfigured relay moves nothing.
expect_reply "refinedstorage relay 36 64 19 off" "storage pass-through off"
ctl wait 8
relay_charge
expect_info 37 64 19 "0 items in 0 resources"
[ "$(net_items 32 64 19)" = 8 ] || fail "turning pass-storage off changed the input network's stock"
echo "  pass-through off: the output network sees nothing while the input keeps its 8"
# Break the relay with pass-through on: the exposure stops exactly as upstream's
# updateComponents removes the delegated component when the node leaves.
expect_reply "refinedstorage relay 36 64 19 on" "storage pass-through on"
ctl wait 4
ctl command "execute in minecraft:the_end run setblock 36 64 19 minecraft:air"
ctl wait 10
relay_charge
expect_info 37 64 19 "0 items in 0 resources"
[ "$(net_items 32 64 19)" = 8 ] || fail "breaking the relay lost the input network's stock"
echo "  relay broken: the output network sees nothing; breaking reverses the transfer"
ctl command "execute in minecraft:the_end run tp @s 40.5 64 3.5"

echo "== the storage block: a fixed-capacity storage node, no disk slot =="
# Slice 17. The artefact has no disk slot: a storage block holds its own storage,
# fixed by its tier (1k = 1,024 items, 2 FE/tick) and kept in the block entity's
# saved data. A fresh arena row keeps every earlier phase's network untouched.
ctl command "clear @s" >/dev/null
net minecraft:the_end 32 64 22
ctl command "execute in minecraft:the_end run setblock 32 64 22 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 33 64 22 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 34 64 22 refinedstorage:1k_storage_block"
ctl command "execute in minecraft:the_end run setblock 35 64 22 refinedstorage:grid"
ctl wait 16
charge_net
expect_info 32 64 22 "1 storage block"
expect_reply "refinedstorage info 34 64 22" "1k, 0/1024 items"
expect_reply "refinedstorage info 34 64 22" "2 FE/tick"
# Differential: an empty block contributes nothing to its network.
[ "$(net_items 32 64 22)" = 0 ] \
    || fail "an empty storage block contributed items: $(net_items 32 64 22)"
echo "  an empty 1k storage block contributes 0 items and is named in the census"
# Seed the block through the real path: a deposit through this network's grid.
# The grid's click writes the changed storage back into the block entity in one
# transaction; a `/data merge` shortcut does not persist in a mod block entity
# (measured), so it cannot prove the write-back the mod actually performs.
ctl command "clear @s" >/dev/null
ctl give minecraft:diamond 5 >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 35.5 64 23.5" >/dev/null
ctl wait 4
charge_net
ctl interact 35 64 22
ctl wait 8
charge_net
empty_view=$(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .item != null) | {count, item}]')
[ "$empty_view" = '[]' ] \
    || fail "an empty storage block's grid view is $empty_view, expected []"
diamond_slot=$(inv_slot minecraft:diamond)
[ -n "$diamond_slot" ] \
    || fail "no diamonds in the grid menu's player inventory: $(ctl screen | jq -c '[.slots[] | select(.slot < 36 and .item != null)]')"
charge_net
ctl click-slot "$diamond_slot"
ctl wait 2
charge_net
ctl click-slot 300
ctl wait 8
charge_net
[ "$(net_items 32 64 22)" = 5 ] \
    || fail "the network did not total the storage block's 5 items: $(net_items 32 64 22)"
expect_reply "refinedstorage info 34 64 22" "5/1024 items"
echo "  the block's own storage: 5 diamonds, total 5 on the network"
storage_view=$(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .item != null) | {count, item}]')
echo "  grid view: $storage_view"
[ "$storage_view" = '[{"count":5,"item":"minecraft:diamond"}]' ] \
    || fail "the grid's parsed view is $storage_view, expected [{\"count\":5,\"item\":\"minecraft:diamond\"}]"
ctl close >/dev/null 2>&1 || true
ctl wait 4
# Counterfactual: the old, no-storage-block answer was 0 items for this network.
# After the block delivered 5, asserting 0 must fail.
if [ "$SELFTEST" = storageblock ]; then
    echo "(selftest: asserting the old no-storage-block answer — 0 items)"
    [ "$(net_items 32 64 22)" = 0 ] \
        || fail "expected the old no-storage-block answer (0 items), got $(net_items 32 64 22); the block contributed 5"
fi
# Break the block in survival: its drop keeps the storage component, and
# re-placing the same item on the same network restores the 5 diamonds.
ctl command "gamemode survival" >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl wait 2
# Stand due south: from the grid's side the ray to the storage block passes
# through the grid itself and breaks the wrong block (measured).
ctl command "execute in minecraft:the_end run tp @s 34.5 64 24.5" >/dev/null
ctl wait 6
ctl look-at block 34 64 22 south >/dev/null 2>&1 || true
ctl wait 2
broken=$(ctl break 34 64 22) || fail "cannot break the storage block: $broken"
echo "  storage block drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:1k_storage_block"] // 0')" -ge 1 ] \
    || fail "the storage block did not drop itself: $(echo "$broken" | jq -c '.drops')"
ctl command "execute in minecraft:the_end run tp @s 34.5 64 22.5" >/dev/null
ctl wait 25
[ "$(count_of refinedstorage:1k_storage_block)" = 1 ] \
    || fail "the storage block's drop was not picked up: $(ctl inventory | jq -c '[.hotbar[], .main[]] | map(select(.item != null))')"
[ "$(net_items 32 64 22)" = 0 ] \
    || fail "breaking the storage block left its items on the network"
ctl command "gamemode creative" >/dev/null
ctl wait 4
for _ in 1 2 3; do
    ctl close >/dev/null 2>&1 || true
    ctl wait 2
done
# Step out of the empty cell and stand due south: from the grid's side the
# placement ray hits the grid and opens its menu instead of placing the block.
ctl command "execute in minecraft:the_end run tp @s 34.5 64 24.5" >/dev/null
ctl wait 4
ctl select refinedstorage:1k_storage_block >/dev/null 2>&1 || true
ctl wait 2
ctl look-at block 34 64 22 south >/dev/null 2>&1 || true
ctl wait 2
placed=0
for _ in 1 2 3; do
    if ctl place 34 64 22 --item refinedstorage:1k_storage_block >/dev/null 2>&1; then
        placed=1
        break
    fi
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
done
[ "$placed" = 1 ] || fail "cannot re-place the storage block: $(ctl screen | jq -c '{screen}')"
ctl wait 10
charge_net
[ "$(net_items 32 64 22)" = 5 ] \
    || fail "the re-placed block lost its component: $(net_items 32 64 22)"
expect_reply "refinedstorage info 34 64 22" "5/1024 items"
echo "  breaking kept the component; re-placing the block restored all 5 diamonds"

echo "== the creative storage block: no ceiling, 16 FE/tick =="
# Slice 18. One more tier over slice 17's node: upstream's ItemStorageVariant.CREATIVE
# has a null capacity (no ceiling) and DefaultEnergyUsage.CREATIVE_STORAGE_BLOCK is
# 16 FE/tick. There is no recipe upstream, so the harness gives the block item with
# a `refinedstorage:storage` component carrying 100,000 diamonds and places it —
# the same component path slice 17 proved for 5. The differential is a 64k block
# seeded identically, which clips to 65,536.
ctl command "clear @s" >/dev/null
# Break the 1k block through the survival loot path: `setblock` alone leaves the
# port's per-position disk cache holding the 5 diamonds even after the block is
# gone (measured), while `loot_drops` removes that cache entry. Stand due south
# of the block so the ray does not hit the grid east of it.
ctl command "gamemode survival"
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl command "execute in minecraft:the_end run tp @s 34.5 64 24.5" >/dev/null
ctl wait 4
ctl look-at block 34 64 22 south >/dev/null 2>&1 || true
ctl wait 2
ctl break 34 64 22 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 34.5 64 22.5" >/dev/null
ctl wait 25
ctl command "clear @s" >/dev/null
ctl command "gamemode creative" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
ctl wait 6
charge_net
# The empty block first: its own info line says `unlimited` and 16 FE/tick.
ctl command "execute in minecraft:the_end run setblock 34 64 22 refinedstorage:creative_storage_block"
ctl wait 10
charge_net
expect_info 32 64 22 "1 storage block"
expect_reply "refinedstorage info 34 64 22" "creative, 0/unlimited items"
expect_reply "refinedstorage info 34 64 22" "16 FE/tick"
[ "$(net_items 32 64 22)" = 0 ] \
    || fail "an empty creative block contributed items: $(net_items 32 64 22)"
echo "  an empty creative storage block: 0/unlimited items, 16 FE/tick"
ctl command "execute in minecraft:the_end run setblock 34 64 22 minecraft:air"
ctl wait 6
# `/give` with a SNBT component builds the item the creative block has no recipe for.
ctl command "give @s refinedstorage:creative_storage_block[refinedstorage:storage={capacity:0,stacks:[{id:\"minecraft:diamond\",count:100000}]}] 1"
ctl wait 4
[ "$(count_of refinedstorage:creative_storage_block)" -ge 1 ] \
    || fail "the seeded creative block item was not given: $(ctl inventory | jq -c '[.hotbar[],.main[]]|map(select(.item != null))')"
ctl command "gamemode survival"
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 34.5 64 24.5" >/dev/null
ctl wait 4
ctl look-at block 34 64 22 south >/dev/null 2>&1 || true
ctl wait 2
placed=0
for _ in 1 2 3; do
    if ctl place 34 64 22 --item refinedstorage:creative_storage_block >/dev/null 2>&1; then
        placed=1
        break
    fi
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
done
[ "$placed" = 1 ] || fail "cannot place the seeded creative block: $(ctl screen | jq -c '{screen}')"
ctl wait 10
charge_net
expect_reply "refinedstorage info 34 64 22" "creative, 100000/unlimited items"
expect_reply "refinedstorage info 34 64 22" "16 FE/tick"
[ "$(net_items 32 64 22)" = 100000 ] \
    || fail "the creative block did not expose all 100,000 diamonds: $(net_items 32 64 22)"
echo "  the creative block's component: 100000/unlimited items, 100000 on the network"
ctl interact 35 64 22
ctl wait 8
charge_net
creative_view=$(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .item != null) | {count, item}]')
echo "  creative grid view: $creative_view"
[ "$creative_view" = '[{"count":64,"item":"minecraft:diamond"}]' ] \
    || fail "the grid did not list the creative block's diamonds: $creative_view"
# A withdrawal draws from the full pool: the view caps a slot at one stack, so
# the network total falls by exactly 64, not by all 100,000.
ctl click-slot 300
ctl wait 8
charge_net
ctl close >/dev/null 2>&1 || true
ctl wait 4
[ "$(net_items 32 64 22)" = 99936 ] \
    || fail "the grid could not draw 64 from the creative block's 100000: $(net_items 32 64 22)"
echo "  a stack withdrawn through the grid leaves 99936 on the creative network"
# Counterfactual: the finite-tier answer was 65,536. Asserting it on the creative
# block after 100,000 were read must fail.
if [ "$SELFTEST" = creativestorage ]; then
    echo "(selftest: asserting the clipped 64k answer — 65536 items)"
    [ "$(net_items 32 64 22)" = 65536 ] \
        || fail "expected the clipped answer (65536), got $(net_items 32 64 22); the creative block holds 100000"
fi
ctl command "gamemode creative" >/dev/null
ctl wait 4
# Differential: the same 100,000-diamond component on a 64k block clips to 65,536.
# Break through the survival loot path again so the creative block's cache entry
# is removed before the finite block is placed at the same position.
ctl command "gamemode survival"
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl command "execute in minecraft:the_end run tp @s 34.5 64 24.5" >/dev/null
ctl wait 4
ctl look-at block 34 64 22 south >/dev/null 2>&1 || true
ctl wait 2
ctl break 34 64 22 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 34.5 64 22.5" >/dev/null
ctl wait 25
ctl command "clear @s" >/dev/null
ctl command "gamemode creative" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
ctl wait 6
charge_net
ctl command "give @s refinedstorage:64k_storage_block[refinedstorage:storage={capacity:65536,stacks:[{id:\"minecraft:diamond\",count:100000}]}] 1"
ctl wait 4
ctl command "gamemode survival"
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 34.5 64 24.5" >/dev/null
ctl wait 4
ctl look-at block 34 64 22 south >/dev/null 2>&1 || true
ctl wait 2
placed=0
for _ in 1 2 3; do
    if ctl place 34 64 22 --item refinedstorage:64k_storage_block >/dev/null 2>&1; then
        placed=1
        break
    fi
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
done
[ "$placed" = 1 ] || fail "cannot place the seeded 64k block: $(ctl screen | jq -c '{screen}')"
ctl wait 10
charge_net
expect_reply "refinedstorage info 34 64 22" "64k, 65536/65536 items"
expect_reply "refinedstorage info 34 64 22" "8 FE/tick"
[ "$(net_items 32 64 22)" = 65536 ] \
    || fail "the 64k block did not clip 100000 to 65536: $(net_items 32 64 22)"
echo "  the identically seeded 64k block clips to 65536 items (8 FE/tick)"
# Charge before the menu opens: a grid on a drained network lists nothing even
# though its storage block still holds the 65,536 (measured). The first charge
# keeps the node alive through the open; the second lets its tick rebuild the view.
charge_net
ctl interact 35 64 22
ctl wait 8
charge_net
ctl wait 6
finite_view=$(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .item != null) | {count, item}]')
echo "  64k grid view: $finite_view"
[ "$finite_view" = "$creative_view" ] \
    || fail "the 64k grid view differs from the creative one: $finite_view vs $creative_view"
ctl close >/dev/null 2>&1 || true
ctl wait 4
ctl command "gamemode creative" >/dev/null
ctl wait 4

echo "== the storage block's filter: only the items it names are stored =="
# Slice 30. Upstream's StorageBlockBlockEntity saves a nine-slot filter container
# plus its mode (`FilterWithFuzzyMode` `rf`, `fim`) and its StorageNetworkNode
# applies them on insert (`StorageConfiguration.isAllowed`). The pin has no
# filter widget, so the port keeps both as saved NBT (the detector's route) and
# applies them to the block's own storage on insert.
# Break the 64k block through the survival loot path first: `setblock` alone
# leaves the port's per-position disk cache holding its 65,536 (measured on
# slice 18), while `loot_drops` removes that cache entry.
ctl command "gamemode survival"
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl command "execute in minecraft:the_end run tp @s 34.5 64 24.5" >/dev/null
ctl wait 4
ctl look-at block 34 64 22 south >/dev/null 2>&1 || true
ctl wait 2
ctl break 34 64 22 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 34.5 64 22.5" >/dev/null
ctl wait 25
ctl command "clear @s" >/dev/null
ctl command "gamemode creative" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
ctl wait 6
ctl command "execute in minecraft:the_end run setblock 34 64 22 refinedstorage:1k_storage_block"
ctl wait 10
charge_net
[ "$(net_items 32 64 22)" = 0 ] || fail "a fresh 1k block is not empty: $(net_items 32 64 22)"
# The filter is the block entity's saved compound, the shape the detector's
# config uses. Allow mode with one diamond entry: gold is refused, diamond taken.
ctl command "execute in minecraft:the_end run data merge block 34 64 22 {StorageFilter:[\"minecraft:diamond\"],StorageFilterMode:\"allow\"}" >/dev/null
ctl wait 8
charge_net
expect_reply "refinedstorage info 34 64 22" "filter allow [minecraft:diamond]"
ctl command "execute in minecraft:the_end run tp @s 35.5 64 23.5" >/dev/null
ctl wait 4
charge_net
# The menu must really be open: a failed interact would make every deposit a
# silent no-op (the first run's gold "refusal" was one, and the diamond
# assertion caught it).
open_menu 35 64 22 54
charge_net
deposit_grid_item minecraft:gold_ingot
[ "$(net_items 32 64 22)" = 0 ] || fail "the allow filter accepted the gold ingot: $(net_items 32 64 22)"
echo "  allow [diamond]: a gold ingot is refused, the network still totals 0"
if [ "$SELFTEST" = storagefilter ]; then
    echo "(selftest: must fail) the gold ingot was accepted by a storage block filtered to diamonds"
    [ "$(net_items 32 64 22)" = 1 ] || fail "expected the old unfiltered answer (1 item), got $(net_items 32 64 22); the filter refused the gold"
fi
drain_grid_view
deposit_grid_item minecraft:diamond
[ "$(net_items 32 64 22)" = 1 ] || fail "the allow filter refused the diamond it names: $(net_items 32 64 22)"
echo "  allow [diamond]: a diamond is accepted, the network totals 1"
drain_grid_view
# Block mode, same entry: the answers swap (upstream's default mode).
ctl command "execute in minecraft:the_end run data merge block 34 64 22 {StorageFilterMode:\"block\"}" >/dev/null
ctl wait 8
charge_net
expect_reply "refinedstorage info 34 64 22" "filter block [minecraft:diamond]"
deposit_grid_item minecraft:diamond
[ "$(net_items 32 64 22)" = 0 ] || fail "the block filter accepted the diamond it names: $(net_items 32 64 22)"
drain_grid_view
deposit_grid_item minecraft:gold_ingot
[ "$(net_items 32 64 22)" = 1 ] || fail "the block filter refused the gold: $(net_items 32 64 22)"
echo "  block [diamond]: the answers swap - the diamond is refused, the gold totals 1"
drain_grid_view
# An empty filter blocks nothing, whatever the mode.
ctl command "execute in minecraft:the_end run data merge block 34 64 22 {StorageFilter:[]}" >/dev/null
ctl wait 8
charge_net
expect_reply "refinedstorage info 34 64 22" "filter block []"
deposit_grid_item minecraft:diamond
[ "$(net_items 32 64 22)" = 1 ] || fail "the emptied filter refused the diamond: $(net_items 32 64 22)"
echo "  filter []: the diamond is accepted, the network totals 1"
ctl close >/dev/null 2>&1 || true
ctl wait 4

echo "== the storage block's configuration: access mode, void excess, priority, fuzzy =="
# Slice 33. Upstream's StorageBlockBlockEntity saves its
# StorageConfigurationContainer fields am/ve/pri/epri and the filter's fm, and
# its StorageNetworkNode applies them on insert/extract. The pin draws none of
# the screen's side buttons, so /refinedstorage storage reads and writes the
# same fields. Every setting is proved against its own default as the
# differential.
expect_reply "refinedstorage storage 34 64 22" "access insert_extract, void off, priority insert 0 extract 0, fuzzy off"
open_menu 35 64 22 54
charge_net
# The network holds 1 diamond from the filter phase; the default mode takes a gold.
deposit_grid_item minecraft:gold_ingot
[ "$(net_items 32 64 22)" = 2 ] || fail "the default access mode refused the gold: $(net_items 32 64 22)"
# Extract-only refuses the insert direction. The probe is an emerald because
# nothing on this network names it: the refused stack in the view is then the
# only emerald, so it is taken back without touching the network's contents.
expect_reply "refinedstorage storage 34 64 22 access extract" "access extract"
deposit_grid_item minecraft:emerald
[ "$(net_items 32 64 22)" = 2 ] || fail "an extract-only storage took a deposit: $(net_items 32 64 22)"
echo "  access extract: the deposit was refused, the network still totals 2"
if [ "$SELFTEST" = storageaccess ]; then
    echo "(selftest: must fail) the extract-only storage accepted the deposit"
    [ "$(net_items 32 64 22)" = 3 ] || fail "expected the old accepting answer (3), got $(net_items 32 64 22); the access mode refused the deposit"
fi
take_view minecraft:emerald
ctl command "clear @s minecraft:emerald" >/dev/null
ctl wait 2
# Insert-only refuses the extract direction; the same click is accepted under
# extract mode, so the mode decides, not the click.
expect_reply "refinedstorage storage 34 64 22 access insert" "access insert"
view_slot=$(ctl screen | jq -r '[(.slots // [])[] | select(.slot >= 300 and .item == "minecraft:diamond")][0].slot // empty')
[ -n "$view_slot" ] || fail "no diamond view slot under insert mode"
ctl click-slot "$view_slot" shift
ctl wait 8
charge_net
[ "$(net_items 32 64 22)" = 2 ] || fail "an insert-only storage gave items out: $(net_items 32 64 22)"
echo "  access insert: the withdrawal was refused, the network still totals 2"
expect_reply "refinedstorage storage 34 64 22 access extract" "access extract"
view_slot=$(ctl screen | jq -r '[(.slots // [])[] | select(.slot >= 300 and .item == "minecraft:diamond")][0].slot // empty')
[ -n "$view_slot" ] || fail "no diamond view slot under extract mode"
ctl click-slot "$view_slot" shift
ctl wait 8
charge_net
[ "$(net_items 32 64 22)" = 1 ] || fail "an extract-only storage refused a withdrawal: $(net_items 32 64 22)"
echo "  access extract: the withdrawal went out, the network totals 1"
# The same emerald deposit now lands: insert-only allows the insert direction.
expect_reply "refinedstorage storage 34 64 22 access insert" "access insert"
deposit_grid_item minecraft:emerald
[ "$(net_items 32 64 22)" = 2 ] || fail "an insert-only storage refused a deposit: $(net_items 32 64 22)"
echo "  access insert: the same deposit landed, the network totals 2"
expect_reply "refinedstorage storage 34 64 22 access insert_extract" "access insert_extract"
# Break the block through the survival loot path (setblock alone leaves the
# disk cache holding its contents, measured on slice 17) and place a seeded
# 1k block: 1,024 diamonds in its component, so the block is full.
ctl close >/dev/null 2>&1 || true
ctl command "gamemode survival"
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl command "execute in minecraft:the_end run tp @s 34.5 64 24.5" >/dev/null
ctl wait 4
ctl look-at block 34 64 22 south >/dev/null 2>&1 || true
ctl wait 2
ctl break 34 64 22 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 34.5 64 22.5" >/dev/null
ctl wait 25
ctl command "clear @s" >/dev/null
ctl command "gamemode creative" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
ctl wait 6
charge_net
# hotbar.0 exactly: `give` can land the block in the main inventory, where
# `place --item` (which selects a hotbar item) cannot reach it.
ctl command "item replace entity @s hotbar.0 with refinedstorage:1k_storage_block[refinedstorage:storage={capacity:1024,stacks:[{id:\"minecraft:diamond\",count:1024}]}] 1"
ctl wait 4
ctl command "gamemode survival"
ctl command "execute in minecraft:the_end run tp @s 34.5 64 24.5"
ctl wait 4
ctl look-at block 34 64 22 south >/dev/null 2>&1 || true
ctl wait 2
placed=0
for _ in 1 2 3; do
    if ctl place 34 64 22 --item refinedstorage:1k_storage_block >/dev/null 2>&1; then
        placed=1
        break
    fi
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
done
[ "$placed" = 1 ] || fail "cannot place the seeded 1k block: $(ctl screen | jq -c '{screen}')"
ctl wait 10
ctl command "gamemode creative"
charge_net
expect_reply "refinedstorage info 34 64 22" "1024/1024 items"
ctl command "execute in minecraft:the_end run data merge block 34 64 22 {StorageFilter:[\"minecraft:diamond\",\"minecraft:emerald\"],StorageFilterMode:\"allow\"}"
ctl wait 8
charge_net
open_menu 35 64 22 54
charge_net
# A full block without void excess refuses the allowed emerald (the only one in
# the network), and a view click takes it back.
deposit_grid_item minecraft:emerald
[ "$(net_items 32 64 22)" = 1024 ] || fail "a full storage block without void excess changed its total: $(net_items 32 64 22)"
take_view minecraft:emerald
[ "$(count_of minecraft:emerald)" = 1 ] || fail "the refused emerald did not come back: $(count_of minecraft:emerald)"
expect_reply "refinedstorage storage 34 64 22 void on" "void on"
deposit_grid_item minecraft:emerald
[ "$(net_items 32 64 22)" = 1024 ] || fail "a voiding storage block changed its total: $(net_items 32 64 22)"
[ "$(count_of minecraft:emerald)" = 0 ] || fail "the voided emerald is still in the inventory: $(count_of minecraft:emerald)"
[ "$(view_item_count minecraft:emerald)" = 0 ] || fail "the voided emerald is still in the view: $(view_item_count minecraft:emerald)"
echo "  void on: the excess emerald was destroyed, the total stayed 1024"
if [ "$SELFTEST" = storagevoid ]; then
    echo "(selftest: must fail) the full storage block kept the excess emerald"
    [ "$(view_item_count minecraft:emerald)" = 1 ] || fail "expected the old keeping answer (1 emerald in the view), got $(view_item_count minecraft:emerald); void excess destroyed it"
fi
# Differential: upstream voids only under an ALLOW filter; the same full block
# with a BLOCK filter refuses the emerald instead of destroying it.
ctl command "execute in minecraft:the_end run data merge block 34 64 22 {StorageFilterMode:\"block\",StorageFilter:[\"minecraft:gold\"]}"
ctl wait 8
charge_net
deposit_grid_item minecraft:emerald
[ "$(net_items 32 64 22)" = 1024 ] || fail "the full block filter changed its total: $(net_items 32 64 22)"
take_view minecraft:emerald
[ "$(count_of minecraft:emerald)" = 1 ] || fail "a block filter voided the emerald: $(count_of minecraft:emerald)"
echo "  void on, filter block [gold]: the emerald was refused, not voided"
ctl command "clear @s minecraft:emerald" >/dev/null
# The priorities: two storage blocks on one network, in the arena's far corner
# (x 50..56) so no earlier phase's network touches this chain. The higher insert
# priority fills first; the higher extract priority empties first.
ctl close >/dev/null 2>&1 || true
ctl wait 4
net minecraft:the_end 50 64 23
ctl command "execute in minecraft:the_end run setblock 50 64 23 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 51 64 23 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 52 64 23 refinedstorage:1k_storage_block"
ctl command "execute in minecraft:the_end run setblock 53 64 23 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 54 64 23 refinedstorage:1k_storage_block"
ctl command "execute in minecraft:the_end run setblock 55 64 23 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 56 64 23 refinedstorage:grid"
ctl wait 12
charge_net
ctl command "execute in minecraft:the_end run tp @s 55.5 64 24.5"
ctl wait 4
# The chain is alone: a merge with an earlier network would change this line
# (and the energy the view needs).
expect_reply "refinedstorage info 56 64 23" "1 controller, 0 drive, 1 grid, 2 storage block"
expect_reply "refinedstorage storage 52 64 23 priority 5 0" "priority insert 5 extract 0"
expect_reply "refinedstorage storage 54 64 23 priority 0 0" "priority insert 0 extract 0"
open_menu 56 64 23 54
charge_net
deposit_grid_item minecraft:emerald
expect_reply "refinedstorage info 52 64 23" "1/1024 items"
expect_reply "refinedstorage info 54 64 23" "0/1024 items"
echo "  insert priority: the emerald landed in the higher-priority block"
expect_reply "refinedstorage storage 52 64 23 priority 0 0" "priority insert 0 extract 0"
expect_reply "refinedstorage storage 54 64 23 priority 10 10" "priority insert 10 extract 10"
ctl command "clear @s minecraft:emerald" >/dev/null
deposit_grid_item minecraft:emerald
expect_reply "refinedstorage info 52 64 23" "1/1024 items"
expect_reply "refinedstorage info 54 64 23" "1/1024 items"
echo "  insert priority: the second deposit went to the block that now ranks first"
expect_reply "refinedstorage storage 52 64 23 priority 0 10" "priority insert 0 extract 10"
expect_reply "refinedstorage storage 54 64 23 priority 10 0" "priority insert 10 extract 0"
# A right click takes one (half of two, rounded down) and the higher extract
# priority block loses its emerald first. The view empties while the network
# cannot pay its grid, so charge and retry the read.
view_slot=""
for _ in 1 2 3 4 5 6; do
    charge_net
    view_slot=$(ctl screen | jq -r '[(.slots // [])[] | select(.slot >= 300 and .item == "minecraft:emerald")][0].slot // empty')
    [ -n "$view_slot" ] && break
    ctl wait 5
done
[ -n "$view_slot" ] || fail "no emerald view slot: $(ctl screen | jq -c '[.slots[]? | select(.slot >= 300 and .item != null)]')"
ctl click-slot "$view_slot" right
ctl wait 8
charge_net
ctl click-slot "$(empty_inv_slot)"
ctl wait 4
expect_reply "refinedstorage info 52 64 23" "0/1024 items"
expect_reply "refinedstorage info 54 64 23" "1/1024 items"
echo "  extract priority: the withdrawal emptied the higher-priority block first"
if [ "$SELFTEST" = storagepriority ]; then
    echo "(selftest: must fail) the lower extract priority block emptied first"
    expect_reply "refinedstorage info 52 64 23" "1/1024 items"
fi
# Fuzzy mode: a bare filter entry names the default resource exactly and every
# component of the item fuzzily. The first block blocks the sword too, so a
# refusal is a refusal by the whole network, not a spill into the next block.
ctl command "execute in minecraft:the_end run data merge block 52 64 23 {StorageFilter:[\"minecraft:diamond_sword\"],StorageFilterMode:\"block\"}"
ctl command "execute in minecraft:the_end run data merge block 54 64 23 {StorageFilter:[\"minecraft:diamond_sword\"],StorageFilterMode:\"allow\"}"
ctl wait 8
charge_net
ctl command "give @s minecraft:diamond_sword[minecraft:damage=5] 1"
ctl wait 4
slot=$(inv_slot minecraft:diamond_sword)
[ -n "$slot" ] || fail "the damaged sword was not given: $(ctl inventory | jq -c '[.hotbar[],.main[]]|map(select(.item!=null))')"
ctl click-slot "$slot" shift
ctl wait 8
charge_net
expect_reply "refinedstorage info 54 64 23" "1/1024 items"
echo "  fuzzy off: the damaged sword was refused"
if [ "$SELFTEST" = storagefuzzy ]; then
    echo "(selftest: must fail) the exact filter accepted the damaged sword"
    expect_reply "refinedstorage info 54 64 23" "2/1024 items"
fi
take_view minecraft:diamond_sword
ctl command "clear @s minecraft:diamond_sword" >/dev/null
# The plain sword is the exact match and is accepted: the differential.
deposit_grid_item minecraft:diamond_sword
expect_reply "refinedstorage info 54 64 23" "2/1024 items"
echo "  fuzzy off: the plain sword was accepted"
# Take it out again so the next refusal's stack is the only sword in the view.
view_slot=$(ctl screen | jq -r '[(.slots // [])[] | select(.slot >= 300 and .item == "minecraft:diamond_sword")][0].slot // empty')
[ -n "$view_slot" ] || fail "no sword view slot to take back"
ctl click-slot "$view_slot" shift
ctl wait 4
ctl command "clear @s minecraft:diamond_sword" >/dev/null
expect_reply "refinedstorage storage 54 64 23 fuzzy on" "fuzzy on"
ctl command "give @s minecraft:diamond_sword[minecraft:damage=5] 1"
ctl wait 4
slot=$(inv_slot minecraft:diamond_sword)
[ -n "$slot" ] || fail "the damaged sword was not re-given"
ctl click-slot "$slot" shift
ctl wait 8
charge_net
expect_reply "refinedstorage info 54 64 23" "2/1024 items"
echo "  fuzzy on: the same damaged sword was accepted"
ctl close >/dev/null 2>&1 || true
ctl wait 4

echo "== the disk drive's configuration: access, void, fuzzy and its filter =="
# A fresh platform above the arena floor (y=79, inside the arena's loaded
# chunks) with its own controller, cable, drive and grid, so no earlier phase's
# network is touched.
ctl command "execute in minecraft:the_end run fill 44 79 6 52 79 14 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 44 80 6 52 84 14 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 45 80 10 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 46 80 10 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 47 80 10 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 48 80 10 refinedstorage:grid" >/dev/null
ctl wait 12
net minecraft:the_end 45 80 10
charge_net
ctl command "execute in minecraft:the_end run tp @s 47.5 80 12.5" >/dev/null
ctl wait 4
# One 1k disk with 5 cobblestone in the drive's first slot.
fill_drive 47 80 10 refinedstorage:1k_storage_disk 1024 5
charge_net
expect_reply "refinedstorage drive 47 80 10" "access insert_extract, void off, priority insert 0 extract 0, filter block, fuzzy off"
echo "  the drive's default configuration"
# Extract-only refuses the insert direction; the disk stays in the view.
expect_reply "refinedstorage drive 47 80 10 access extract" "access extract"
open_menu 48 80 10 54
charge_net
ctl command "clear @s minecraft:emerald" >/dev/null
ctl command "give @s minecraft:emerald 1" >/dev/null
ctl wait 4
slot=$(inv_slot minecraft:emerald)
[ -n "$slot" ] || fail "no emerald in the inventory"
charge_net
ctl click-slot "$slot" shift
ctl wait 8
charge_net
[ "$(net_items 45 80 10)" = 5 ] || fail "an extract-only drive took a deposit: $(net_items 45 80 10)"
[ "$(view_item_count minecraft:cobblestone)" = 5 ] || fail "the extract-only drive's disk left the view: $(view_item_count minecraft:cobblestone)"
echo "  access extract: the deposit was refused, the disk still lists 5"
if [ "$SELFTEST" = driveconfig ]; then
    echo "(selftest: must fail) the extract-only drive accepted the deposit"
    [ "$(net_items 45 80 10)" = 6 ] || fail "expected the old accepting answer (6), got $(net_items 45 80 10); the drive's access mode refused the deposit"
fi
take_view minecraft:emerald
ctl command "clear @s minecraft:emerald" >/dev/null
expect_reply "refinedstorage drive 47 80 10 access insert_extract" "access insert_extract"
# A full disk under an ALLOW filter naming the emerald: without void excess
# the deposit bounces back; with it the excess is destroyed and the network
# total stays at capacity.
fill_drive 47 80 10 refinedstorage:1k_storage_disk 1024 1024
ctl command "execute in minecraft:the_end run data merge block 47 80 10 {StorageFilter:[\"minecraft:emerald\"],StorageFilterMode:\"allow\"}"
ctl wait 8
charge_net
ctl command "clear @s minecraft:emerald" >/dev/null
ctl command "give @s minecraft:emerald 1" >/dev/null
ctl wait 4
slot=$(inv_slot minecraft:emerald)
[ -n "$slot" ] || fail "no emerald in the inventory"
charge_net
ctl click-slot "$slot" shift
ctl wait 8
charge_net
[ "$(net_items 45 80 10)" = 1024 ] || fail "a full drive without void excess changed its total: $(net_items 45 80 10)"
[ "$(view_item_count minecraft:emerald)" = 1 ] || fail "the bounced emerald is not in the view: $(view_item_count minecraft:emerald)"
echo "  void off: the full drive bounced the allowed emerald"
take_view minecraft:emerald
ctl command "clear @s minecraft:emerald" >/dev/null
expect_reply "refinedstorage drive 47 80 10 void on" "void on"
ctl command "give @s minecraft:emerald 1" >/dev/null
ctl wait 4
slot=$(inv_slot minecraft:emerald)
[ -n "$slot" ] || fail "no emerald in the inventory"
charge_net
ctl click-slot "$slot" shift
ctl wait 8
charge_net
[ "$(net_items 45 80 10)" = 1024 ] || fail "a voiding drive changed its total: $(net_items 45 80 10)"
[ "$(view_item_count minecraft:emerald)" = 0 ] || fail "the voided emerald is still in the view: $(view_item_count minecraft:emerald)"
[ "$(count_of minecraft:emerald)" = 0 ] || fail "the voided emerald is still in the inventory: $(count_of minecraft:emerald)"
echo "  void on: the excess emerald was destroyed, the total stayed 1024"
# The filter is the drive's: an empty disk under an ALLOW filter naming the
# plain sword refuses the damage-5 one exactly and accepts it fuzzily.
fill_drive 47 80 10 refinedstorage:1k_storage_disk 1024 0
ctl command "execute in minecraft:the_end run data merge block 47 80 10 {StorageFilter:[\"minecraft:diamond_sword\"],StorageFilterMode:\"allow\"}"
ctl wait 8
charge_net
ctl command "clear @s minecraft:diamond_sword" >/dev/null
ctl command "give @s minecraft:diamond_sword[minecraft:damage=5] 1" >/dev/null
ctl wait 4
slot=$(inv_slot minecraft:diamond_sword)
[ -n "$slot" ] || fail "the damaged sword was not given"
charge_net
ctl click-slot "$slot" shift
ctl wait 8
charge_net
[ "$(net_items 45 80 10)" = 0 ] || fail "the exact filter accepted the damaged sword: $(net_items 45 80 10)"
echo "  fuzzy off: the damaged sword was refused"
take_view minecraft:diamond_sword
ctl command "clear @s minecraft:diamond_sword" >/dev/null
# The plain sword is the exact match and is accepted: the differential.
ctl command "give @s minecraft:diamond_sword 1" >/dev/null
ctl wait 4
slot=$(inv_slot minecraft:diamond_sword)
[ -n "$slot" ] || fail "the plain sword was not given"
charge_net
ctl click-slot "$slot" shift
ctl wait 8
charge_net
[ "$(net_items 45 80 10)" = 1 ] || fail "the exact filter refused the plain sword: $(net_items 45 80 10)"
echo "  fuzzy off: the plain sword was accepted"
# Take it back out so the next refusal's stack is the only sword in the view.
slot=$(ctl screen | jq -r '[(.slots // [])[] | select(.slot >= 300 and .item == "minecraft:diamond_sword")][0].slot // empty')
[ -n "$slot" ] || fail "no sword view slot to take back"
charge_net
ctl click-slot "$slot" shift
ctl wait 4
ctl command "clear @s minecraft:diamond_sword" >/dev/null
expect_reply "refinedstorage drive 47 80 10 fuzzy on" "fuzzy on"
ctl command "give @s minecraft:diamond_sword[minecraft:damage=5] 1" >/dev/null
ctl wait 4
slot=$(inv_slot minecraft:diamond_sword)
[ -n "$slot" ] || fail "the damaged sword was not re-given"
charge_net
ctl click-slot "$slot" shift
ctl wait 8
charge_net
[ "$(net_items 45 80 10)" = 1 ] || fail "the fuzzy filter refused the damaged sword: $(net_items 45 80 10)"
echo "  fuzzy on: the same damaged sword was accepted"
shot drive-config
ctl close >/dev/null 2>&1 || true
ctl wait 4

echo "== the drive's priorities and filter mode through the command =="
# The same platform as the phase above, with one more drive east of the grid
# (49,80,10), so both drives are one network and every deposit below is a
# choice between them. Their saved configuration is reset first: the phase
# above left a filter and fuzzy mode on drive A.
ctl command "execute in minecraft:the_end run setblock 49 80 10 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run data merge block 47 80 10 {StorageFilter:[],StorageFilterMode:\"block\",fm:0b,am:0,ve:0b,pri:0,epri:0}" >/dev/null
ctl command "execute in minecraft:the_end run data merge block 49 80 10 {StorageFilter:[],StorageFilterMode:\"block\",fm:0b,am:0,ve:0b,pri:0,epri:0}" >/dev/null
ctl wait 10
fill_drive 47 80 10 refinedstorage:1k_storage_disk 1024 0
fill_drive 49 80 10 refinedstorage:1k_storage_disk 1024 0
charge_net
expect_drive 47 80 10 "0/1024 items"
expect_drive 49 80 10 "0/1024 items"
echo "  two drives on one network, both empty"
# The higher insert priority takes the deposit, whichever disk it sits on.
expect_reply "refinedstorage drive 47 80 10 priority 5 0" "priority insert 5 extract 0"
expect_reply "refinedstorage drive 49 80 10 priority 0 0" "priority insert 0 extract 0"
open_menu 48 80 10 54
charge_net
deposit_grid_item minecraft:emerald
expect_drive 47 80 10 "1/1024 items"
expect_drive 49 80 10 "0/1024 items"
echo "  insert priority: the emerald landed in the drive ranked first"
if [ "$SELFTEST" = drivepriority ]; then
    echo "(selftest: must fail) the low-priority drive took the deposit"
    expect_drive 49 80 10 "1/1024 items"
fi
# The extract priority is its own number: with the drives reversed the next
# deposit fills B, and a right-click withdrawal empties B first.
expect_reply "refinedstorage drive 47 80 10 priority 0 10" "priority insert 0 extract 10"
expect_reply "refinedstorage drive 49 80 10 priority 10 0" "priority insert 10 extract 0"
deposit_grid_item minecraft:emerald
expect_drive 47 80 10 "1/1024 items"
expect_drive 49 80 10 "1/1024 items"
echo "  insert priority: the second deposit went to the drive that now ranks first"
view_slot=""
for _ in 1 2 3 4 5 6; do
    charge_net
    view_slot=$(ctl screen | jq -r '[(.slots // [])[] | select(.slot >= 300 and .item == "minecraft:emerald")][0].slot // empty')
    [ -n "$view_slot" ] && break
    ctl wait 5
done
[ -n "$view_slot" ] || fail "no emerald view slot: $(ctl screen | jq -c '[.slots[]? | select(.slot >= 300 and .item != null)]')"
charge_net
ctl click-slot "$view_slot" right
ctl wait 8
charge_net
ctl click-slot "$(empty_inv_slot)"
ctl wait 4
# The withdrawal took from A (extract 10), not from B where the deposit went:
# the two priorities are separate numbers.
expect_drive 47 80 10 "0/1024 items"
expect_drive 49 80 10 "1/1024 items"
echo "  extract priority: the withdrawal emptied the drive ranked first for extraction"
ctl command "clear @s minecraft:emerald" >/dev/null
# The filter's mode through the command: allow stores what the entry names,
# block refuses it. Both drives refuse in block mode, so a refusal is the
# network's, not a spill into the other drive.
fill_drive 47 80 10 refinedstorage:1k_storage_disk 1024 0
fill_drive 49 80 10 refinedstorage:1k_storage_disk 1024 0
# Take a stored stack back out of the grid view: a shift-click quick-moves it
# into the player inventory (the withdrawal the slice-1 phase proved on a
# drive's disk), then it is cleared so the next deposit is the only stack.
take_drive_stack() { # take_drive_stack ITEM
    local slot
    charge_net
    slot=$(ctl screen | jq -r --arg item "$1" \
        '[(.slots // [])[] | select(.slot >= 300 and .item == $item)][0].slot // empty')
    [ -n "$slot" ] || fail "no $1 in the grid view to take back"
    ctl click-slot "$slot" shift
    ctl wait 10
    charge_net
    [ "$(count_of "$1")" -ge 1 ] || fail "the taken $1 is not in the inventory: $(count_of "$1")"
    ctl command "clear @s $1" >/dev/null
    ctl wait 4
}
ctl command "execute in minecraft:the_end run data merge block 47 80 10 {StorageFilter:[\"minecraft:emerald\"],StorageFilterMode:\"allow\"}" >/dev/null
ctl command "execute in minecraft:the_end run data merge block 49 80 10 {StorageFilter:[\"minecraft:emerald\"],StorageFilterMode:\"block\"}" >/dev/null
ctl wait 8
expect_reply "refinedstorage drive 47 80 10 priority 10 0" "priority insert 10 extract 0"
charge_net
deposit_grid_item minecraft:emerald
expect_drive 47 80 10 "1/1024 items"
echo "  filter allow: the drive stored the emerald its entry names"
take_drive_stack minecraft:emerald
expect_drive 47 80 10 "0/1024 items"
expect_reply "refinedstorage drive 47 80 10 filter block" "filter block"
charge_net
deposit_grid_item minecraft:emerald
expect_drive 47 80 10 "0/1024 items"
[ "$(view_item_count minecraft:emerald)" = 1 ] || fail "the block-mode refusal did not stay in the view: $(view_item_count minecraft:emerald)"
echo "  filter block: the same entry refused the emerald"
take_drive_stack minecraft:emerald
expect_drive 47 80 10 "0/1024 items"
expect_reply "refinedstorage drive 47 80 10 filter allow" "filter allow"
charge_net
deposit_grid_item minecraft:emerald
expect_drive 47 80 10 "1/1024 items"
echo "  filter allow again: the emerald was stored again (the differential)"
shot drive-priority
ctl close >/dev/null 2>&1 || true
ctl wait 4

echo "== the drive's filter entries through the command =="
# The same two-drive platform. Drive B is emptied (one storage on the network
# makes every refusal this phase's own), and both drives are reset: the phase
# above left a filter and an emerald on drive A.
ctl command "execute in minecraft:the_end run data merge block 47 80 10 {StorageFilter:[],StorageFilterMode:\"block\",fm:0b,am:0,ve:0b,pri:0,epri:0}" >/dev/null
ctl command "execute in minecraft:the_end run data merge block 49 80 10 {Items:[],StorageFilter:[],StorageFilterMode:\"block\",fm:0b,am:0,ve:0b,pri:0,epri:0}" >/dev/null
ctl wait 10
fill_drive 47 80 10 refinedstorage:1k_storage_disk 1024 0
charge_net
expect_reply "refinedstorage drive 47 80 10" "filter block, fuzzy off, entries []"
echo "  the drive's filter starts empty"
expect_reply "refinedstorage drive 47 80 10 filter allow" "filter allow"
expect_reply "refinedstorage drive 47 80 10 filter add minecraft:emerald" "entries [minecraft:emerald]"
echo "  filter add: the entry is listed"
open_menu 48 80 10 54
charge_net
deposit_one() { # deposit_one ITEM: give one and shift-click it into the open grid
    local slot
    ctl command "clear @s $1" >/dev/null
    ctl give "$1" 1 >/dev/null
    ctl wait 4
    slot=$(inv_slot "$1")
    [ -n "$slot" ] || fail "no $1 in the grid menu's inventory"
    charge_net
    ctl click-slot "$slot" shift
    ctl wait 8
    charge_net
}
deposit_one minecraft:emerald
expect_drive 47 80 10 "1/1024 items"
echo "  allow + the emerald entry: the emerald was stored"
take_drive_stack minecraft:emerald
expect_drive 47 80 10 "0/1024 items"
deposit_one minecraft:gold_ingot
expect_drive 47 80 10 "0/1024 items"
[ "$(view_item_count minecraft:gold_ingot)" = 1 ] || fail "the refused gold is not in the view: $(view_item_count minecraft:gold_ingot)"
echo "  allow + the emerald entry: the gold ingot was refused (it stays in the view)"
if [ "$SELFTEST" = drivefilter ]; then
    echo "(selftest: must fail) asserting the gold was stored while the emerald entry was set"
    expect_drive 47 80 10 "1/1024 items"
fi
take_drive_stack minecraft:gold_ingot
# Clearing empties the entries but keeps the mode, as upstream's Filter keeps
# its `fim` beside the container: an empty ALLOW filter allows nothing.
expect_reply "refinedstorage drive 47 80 10 filter clear" "entries []"
deposit_one minecraft:gold_ingot
expect_drive 47 80 10 "0/1024 items"
echo "  filter clear under allow: the empty allow filter still refuses the gold (upstream's Filter.isAllowed)"
take_drive_stack minecraft:gold_ingot
expect_reply "refinedstorage drive 47 80 10 filter block" "filter block"
deposit_one minecraft:gold_ingot
expect_drive 47 80 10 "1/1024 items"
echo "  filter block: the empty block filter stores the gold again (the differential)"
# Nine entries fit; the tenth is refused naming the cap.
expect_reply "refinedstorage drive 47 80 10 filter clear" "entries []"
for entry in emerald diamond gold_ingot iron_ingot coal redstone lapis_lazuli quartz copper_ingot; do
    reply "refinedstorage drive 47 80 10 filter add minecraft:$entry" >/dev/null
done
expect_reply "refinedstorage drive 47 80 10" "entries [minecraft:emerald, minecraft:diamond, minecraft:gold_ingot, minecraft:iron_ingot, minecraft:coal, minecraft:redstone, minecraft:lapis_lazuli, minecraft:quartz, minecraft:copper_ingot]"
expect_reply "refinedstorage drive 47 80 10 filter add minecraft:netherite_ingot" "at most 9 entries"
echo "  a tenth entry is refused, naming the nine-entry cap"
expect_reply "refinedstorage drive 47 80 10 filter clear" "entries []"
shot drive-filter
ctl close >/dev/null 2>&1 || true
ctl wait 4

echo "== the grid's last-modified order, and an old disk with no times =="
# The drive platform above (controller 45,80,10; grid 48,80,10; drives at
# 47,80,10 and 49,80,10). Both drives start empty, so every time below is this
# phase's own.
ctl command "execute in minecraft:the_end run data merge block 47 80 10 {Items:[]}" >/dev/null
ctl command "execute in minecraft:the_end run data merge block 49 80 10 {Items:[]}" >/dev/null
ctl wait 8
net minecraft:the_end 45 80 10
ctl command "execute in minecraft:the_end run tp @s 47.5 80 12.5" >/dev/null
ctl wait 4
fill_drive 47 80 10 refinedstorage:1k_storage_disk 1024 0
charge_net
open_menu 48 80 10 54
charge_net
# Give COUNT of ITEM and quick-move the stack onto the network.
deposit_count() { # deposit_count ITEM COUNT
    local slot
    ctl command "clear @s $1" >/dev/null
    ctl give "$1" "$2" >/dev/null
    ctl wait 4
    slot=$(inv_slot "$1")
    [ -n "$slot" ] || fail "no $1 in the grid menu's inventory"
    charge_net
    ctl click-slot "$slot" shift
    ctl wait 8
    charge_net
}
# 3 gold first, then a tick gap, then 5 diamonds: the diamonds are newer.
deposit_count minecraft:gold_ingot 3
ctl wait 10
deposit_count minecraft:diamond 5
expect_reply "refinedstorage grid 48 80 10 sort last_modified" "sort last_modified descending"
expect_slots '[{"slot":300,"item":"minecraft:diamond","count":5},{"slot":301,"item":"minecraft:gold_ingot","count":3}]'
# The other direction is the oldest first, which the id order would not give.
expect_reply "refinedstorage grid 48 80 10 sort last_modified asc" "sort last_modified ascending"
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:diamond","count":5}]'
# A fresh deposit of the older resource moves it to the newest end.
deposit_count minecraft:gold_ingot 1
expect_reply "refinedstorage grid 48 80 10 sort last_modified" "sort last_modified descending"
if [ "$SELFTEST" = gridlastmodified ]; then
    echo "(selftest: must fail) asserting the diamonds are still first after a fresh gold deposit"
    expect_slots '[{"slot":300,"item":"minecraft:diamond","count":5},{"slot":301,"item":"minecraft:gold_ingot","count":4}]'
else
    expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":4},{"slot":301,"item":"minecraft:diamond","count":5}]'
fi
# An old disk: a component with stacks and no times (every disk saved before
# this port tracked them). It reads all-zero times, sorts stable by id at the
# oldest end, and is never refused.
ctl command "execute in minecraft:the_end run data merge block 49 80 10 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[{id:\"minecraft:iron_ingot\",count:3},{id:\"minecraft:coal\",count:5}]}}}]}" >/dev/null
ctl wait 10
charge_net
expect_reply "refinedstorage grid 48 80 10 sort last_modified asc" "sort last_modified ascending"
expect_slots '[{"slot":300,"item":"minecraft:coal","count":5},{"slot":301,"item":"minecraft:iron_ingot","count":3},{"slot":302,"item":"minecraft:diamond","count":5},{"slot":303,"item":"minecraft:gold_ingot","count":4}]'
shot grid-last-modified
ctl close >/dev/null 2>&1 || true
ctl wait 4

echo "== the disk keeps its contents across a relaunch =="
net minecraft:the_end 40 64 0
ctl command "execute in minecraft:the_end run tp @s 42.5 64 2.5"
ctl save
ctl wait 10
ctl quit
sleep 3
launch
charge_net
ctl wait 20
charge minecraft:the_end 40 64 0
charge_net
expect_info 43 64 0 "online (4 nodes, 1 controller, 1 drive, 1 grid); 2 disks, 4099 items in 2 resources"
charge_net
expect_drive 42 64 0 "slot 1: refinedstorage:4k_storage_disk 4096/4096 items"
charge_net
ctl interact 43 64 0
ctl wait 10
charge_net
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":3},{"slot":301,"item":"minecraft:cobblestone","count":64}]'
ctl close
ctl wait 4

# The last-modified times are saved on the disks' components: the same order
# reads back after the relaunch. A lost time list would tie every resource and
# sort by id instead (coal, diamond, gold, iron).
charge minecraft:the_end 45 80 10
ctl command "execute in minecraft:the_end run tp @s 47.5 80 12.5" >/dev/null
ctl wait 4
open_menu 48 80 10 54
charge_net
expect_reply "refinedstorage grid 48 80 10 sort last_modified asc" "sort last_modified ascending"
expect_slots '[{"slot":300,"item":"minecraft:coal","count":5},{"slot":301,"item":"minecraft:iron_ingot","count":3},{"slot":302,"item":"minecraft:diamond","count":5},{"slot":303,"item":"minecraft:gold_ingot","count":4}]'
ctl close
ctl wait 4

echo "== the grid's paging past its 54 entries =="
# The drive platform above (controller 45,80,10; grid 48,80,10; drives at
# 47,80,10 and 49,80,10). Both drives are emptied and one 1k disk is seeded with
# 60 distinct resources, so the 54-slot view has a second page.
ctl command "execute in minecraft:the_end run data merge block 47 80 10 {Items:[],StorageFilter:[],StorageFilterMode:\"block\",fm:0b,am:0,ve:0b,pri:0,epri:0}" >/dev/null
ctl command "execute in minecraft:the_end run data merge block 49 80 10 {Items:[]}" >/dev/null
ctl wait 8
net minecraft:the_end 45 80 10
ctl command "execute in minecraft:the_end run tp @s 47.5 80 12.5" >/dev/null
ctl wait 4
# 60 distinct vanilla resources, one stack each, in the disk's own component
# (the shape fill_drive writes). The view sorts by id, so the harness's own
# `sort` of this list is the expected order of every page.
page_items=(
    minecraft:apple minecraft:bread minecraft:wheat minecraft:carrot
    minecraft:potato minecraft:beetroot minecraft:sugar minecraft:egg
    minecraft:feather minecraft:leather minecraft:string minecraft:slime_ball
    minecraft:gunpowder minecraft:flint minecraft:paper minecraft:book
    minecraft:glass minecraft:brick minecraft:clay_ball minecraft:glowstone_dust
    minecraft:obsidian minecraft:netherrack minecraft:soul_sand minecraft:glowstone
    minecraft:prismarine_shard minecraft:amethyst_shard minecraft:honeycomb minecraft:bamboo
    minecraft:coal minecraft:charcoal minecraft:iron_ingot minecraft:gold_ingot
    minecraft:copper_ingot minecraft:diamond minecraft:emerald minecraft:redstone
    minecraft:lapis_lazuli minecraft:quartz minecraft:netherite_ingot minecraft:stick
    minecraft:dirt minecraft:stone minecraft:cobblestone minecraft:sand
    minecraft:gravel minecraft:oak_log minecraft:oak_planks minecraft:oak_sapling
    minecraft:wheat_seeds minecraft:pumpkin minecraft:cactus minecraft:sugar_cane
    minecraft:kelp minecraft:diamond_sword minecraft:diamond_pickaxe minecraft:chest
    minecraft:barrel minecraft:hopper minecraft:crafting_table
    minecraft:ender_pearl
)
page_seed=""
for item in "${page_items[@]}"; do page_seed="$page_seed{id:\"$item\",count:1},"; done
page_seed=${page_seed%,}
ctl command "execute in minecraft:the_end run data merge block 47 80 10 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[$page_seed]}}}]}" >/dev/null
ctl wait 10
charge_net
expect_drive 47 80 10 "60/1024 items"
page_sorted=$(printf '%s\n' "${page_items[@]}" | sort)
page_first=$(printf '%s\n' "$page_sorted" | head -1)
page_last=$(printf '%s\n' "$page_sorted" | sed -n 55p)
open_menu 48 80 10 54
charge_net
expect_reply "refinedstorage grid 48 80 10 sort id asc" "sort id ascending"
charge_net
expect_reply "refinedstorage grid 48 80 10 page 0" "page 0 of 2"
[ "$(view_len)" = 54 ] || fail "page 0 lists $(view_len) entries, expected 54"
[ "$(view_first)" = "$page_first" ] || fail "page 0 starts at $(view_first), expected $page_first"
[ "$(view_item_count "$page_last")" = 0 ] || fail "page 0 already lists the 55th resource $page_last"
echo "  page 0: the first 54 of 60, the 55th ($page_last) not yet listed"
charge_net
expect_reply "refinedstorage grid 48 80 10 page 1" "page 1 of 2"
[ "$(view_first)" = "$page_last" ] || fail "page 1 starts at $(view_first), expected $page_last"
[ "$(view_item_count "$page_first")" = 0 ] || fail "page 1 still lists the first resource $page_first"
[ "$(view_len)" = 6 ] || fail "page 1 lists $(view_len) entries, expected 6"
echo "  page 1: the rest, starting at the 55th ($page_last), the first gone"
if [ "$SELFTEST" = gridscroll ]; then
    echo "(selftest: must fail) asserting the first entry is still listed after a scroll"
    [ "$(view_item_count "$page_first")" != 0 ] || fail "the first entry $page_first is gone after scrolling to page 1"
fi
charge_net
expect_reply "refinedstorage grid 48 80 10 page 0" "page 0 of 2"
[ "$(view_first)" = "$page_first" ] || fail "the page back did not restore the first entry"
echo "  page 0 again: the first entry is back"
expect_reply "refinedstorage grid 48 80 10 page 2" "Page 2 is out of range: the grid has 2 pages."
echo "  an out-of-range page is refused, naming the page count"
shot grid-scroll
ctl close >/dev/null 2>&1 || true
ctl wait 4

echo "== slice 19: the detector reads a configured resource's network count and signals =="
# A self-contained network at 30..34,64,22 in the End, away from the storage-block
# arena. The detector is a plain network node (upstream's DetectorBlock is
# directional, but the port joins it on every side — recorded deviation), and
# its signal is the boolean `powered` block state the artefact itself declares.
ctl command "execute in minecraft:the_end run tp @s 40.5 64 24.5" >/dev/null
ctl wait 8
ctl command "execute in minecraft:the_end run setblock 30 64 22 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 31 64 22 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 32 64 22 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 33 64 22 refinedstorage:detector[powered=false]" >/dev/null
ctl command "execute in minecraft:the_end run setblock 34 64 22 refinedstorage:grid" >/dev/null
ctl wait 8
net minecraft:the_end 30 64 22
charge minecraft:the_end 30 64 22 1000
# A disk holding five diamonds (the same component shape slice 11 fills).
ctl command "execute in minecraft:the_end run data merge block 32 64 22 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[{id:\"minecraft:diamond\",count:5}]}}}]}" >/dev/null
ctl wait 8
charge_net
# Negative control: no configured resource, so the detector cannot be activated.
expect_state 33 64 22 "powered=false"
echo "  an unconfigured detector: powered=false"
# ABOVE 4 with five diamonds on the network: 5 > 4, so it powers.
ctl command "execute in minecraft:the_end run data merge block 33 64 22 {DetectorResource:\"minecraft:diamond\",DetectorAmount:4,DetectorMode:\"above\"}" >/dev/null
ctl wait 10
charge_net
expect_state 33 64 22 "powered=true"
echo "  detector ABOVE 4 with 5 diamonds on the network: powered=true"
expect_reply "refinedstorage info 33 64 22" "minecraft:diamond 4 above, network 5, powered, fuzzy off, 2 FE/tick"
# Raise the threshold past the count: ABOVE 10 -> unpowered.
ctl command "execute in minecraft:the_end run data merge block 33 64 22 {DetectorResource:\"minecraft:diamond\",DetectorAmount:10,DetectorMode:\"above\"}" >/dev/null
ctl wait 10
charge_net
expect_state 33 64 22 "powered=false"
echo "  detector ABOVE 10 with 5 diamonds on the network: powered=false"
# EQUAL 5 against five diamonds: exact match powers.
ctl command "execute in minecraft:the_end run data merge block 33 64 22 {DetectorResource:\"minecraft:diamond\",DetectorAmount:5,DetectorMode:\"equal\"}" >/dev/null
ctl wait 10
charge_net
expect_state 33 64 22 "powered=true"
echo "  detector EQUAL 5 with 5 on the network: powered=true"
# UNDER 5 against five diamonds: strictly less is false, so unpowered.
ctl command "execute in minecraft:the_end run data merge block 33 64 22 {DetectorResource:\"minecraft:diamond\",DetectorAmount:5,DetectorMode:\"under\"}" >/dev/null
ctl wait 10
charge_net
expect_state 33 64 22 "powered=false"
echo "  detector UNDER 5 with 5 on the network: powered=false"
# Counterfactual: the run that asserts the last config (UNDER 5, unpowered)
# still powers ends EXIT:1, so the signal assertion can fail.
if [ "$SELFTEST" = detector ]; then
    echo "  SELFTEST=detector: asserting UNDER 5 powered (it is unpowered) must fail"
    expect_state 33 64 22 "powered=true"
fi
ctl command "gamemode creative" >/dev/null
ctl wait 4

echo "== the energy writes need an operator, and the charge names the grid =="
# Slice 13, review round two: `/refinedstorage energy` and
# `/refinedstorage charge` both write a buffer, so both are `Command::op(…, 2)`
# and their bodies re-check the source's permission. The held item must be the
# wireless grid before a charge is applied: 0.2.12 asked the item energy
# capability without naming the item.
#
# The non-operator this harness can actually make is a **LAN guest at level 0**.
# A single-player world's owner keeps permission 4 whatever `/deop` says (the
# deop succeeds and the charge still ran — measured on this build), and an
# earlier port's deop probe once matched the failed `deop`'s own refusal, so the
# guest leg carries its own differential: the same guest must run a level-0
# command of this mod first, and a level-2 command's refusal is evidence only
# after that.
# The phase runs last, on the world the relaunch above restored: a published
# world and a joining guest cannot leave a later phase's permission changed.
net minecraft:the_end 48 64 8
ctl command "execute in minecraft:the_end run tp @s 50.5 64 10.5" >/dev/null
ctl wait 30
charge minecraft:the_end 48 64 8
ctl give refinedstorage:wireless_grid 1 >/dev/null
ctl wait 4
# The charge commands read the held item; a give does not always select the
# stack on a loaded box, so ask for it explicitly (retry, never assert on the
# retry itself — the assertion is the charge reply below).
for _ in 1 2 3 4 5; do
    ctl select refinedstorage:wireless_grid >/dev/null 2>&1 && break
    ctl wait 2
done
ctl wait 2
charge_grid 1000
ctl wait 4
read -r item_charged _ _ <<<"$(grid_energy)"
echo "  the owner's item buffer: $item_charged/1000 FE"
# The owner (level 4) charges, so the same command's refusal below is the
# permission and not the command.
charge minecraft:the_end 48 64 8
expect_reply "refinedstorage charge $item_charged" "$item_charged/1000 FE"
LAN_PORT=$(ctl lan open 0 | jq -r '.port')
[ "$LAN_PORT" != "null" ] && [ -n "$LAN_PORT" ] \
    || fail "the host did not open its world to LAN"
echo "  LAN port $LAN_PORT (guest commands off: a guest joins at level 0)"
rm -f "$GSOCK"
HORIZON_HOME=$SCRATCH/guest "$CTL" --socket "$GSOCK" launch \
    --game "$GAME" --headless --resources "$RES" --no-pause >/dev/null
sleep 3
CONNECT=$(gctl connect "127.0.0.1:$LAN_PORT" Guest 2>&1 || true)
echo "  guest connect: $CONNECT"
JOINED=false
for _ in $(seq 1 60); do
    if [ "$(gctl status 2>/dev/null | jq -r '.server.joined // false')" = true ] \
        && [ "$(gctl status 2>/dev/null | jq -r '.server.loaded // false')" = true ]; then
        JOINED=true
        break
    fi
    sleep 2
done
[ "$JOINED" = true ] || fail "the LAN guest never joined"
# The differential: this guest runs this mod's level-0 command.
gctl command "/refinedstorage info 43 64 0" >/dev/null
LEVEL0=""
for _ in $(seq 1 20); do
    LEVEL0=$(gctl messages 8 | jq -r '.chat[]' 2>/dev/null | grep -m1 'Refined Storage' || true)
    [ -n "$LEVEL0" ] && break
    sleep 1
done
echo "  the level-0 guest runs /refinedstorage info: ${LEVEL0:-<none>}"
[ -n "$LEVEL0" ] \
    || fail "the level-0 guest cannot run this mod's level-0 command, so a refusal below would prove nothing"
for sub in "refinedstorage charge 1000" "refinedstorage energy 48 64 8 1000"; do
    gctl command "/$sub" >/dev/null
    GUEST_LINES=""
    for _ in $(seq 1 20); do
        GUEST_LINES=$(gctl messages 6 | jq -r '.chat[]' 2>/dev/null || true)
        grep -qiE 'unknown or incomplete command|incorrect argument|permission|not an operator' <<<"$GUEST_LINES" && break
        sleep 1
    done
    echo "  the level-0 guest runs /$sub -> $(grep -iE 'unknown|incorrect|permission|not an operator' <<<"$GUEST_LINES" | tail -1)"
    grep -qiE 'unknown or incomplete command|incorrect argument|permission|not an operator' <<<"$GUEST_LINES" \
        || fail "a level-0 guest's /$sub was not refused: $(tr '\n' ' ' <<<"$GUEST_LINES")"
    if grep -qE 'FE \(was|Wireless grid energy|Network energy' <<<"$GUEST_LINES"; then
        fail "a level-0 guest's /$sub reached the energy write: $(tr '\n' ' ' <<<"$GUEST_LINES")"
    fi
done
gctl quit >/dev/null 2>&1 || true
sleep 1
ctl lan close >/dev/null 2>&1 || true
ctl wait 10
read -r item_kept _ _ <<<"$(grid_energy)"
echo "  the owner's item buffer after the guest leg: $item_kept/1000 FE"
[ "$item_kept" = "$item_charged" ] \
    || fail "the refused guest writes moved the owner's item buffer: $item_charged -> $item_kept"
# A stick is not a wireless grid: the charge is refused by name and writes
# nothing, so no energy component appears on it.
ctl command "clear @s" >/dev/null
ctl give minecraft:stick 1 >/dev/null
ctl wait 4
ctl select minecraft:stick >/dev/null
ctl wait 2
expect_reply "refinedstorage charge 1000" "not a grid"
stick=$(ctl inventory | jq -c '.held')
echo "  the hand after charging a stick: $stick"
[ "$(echo "$stick" | jq -r '.item')" = "minecraft:stick" ] \
    || fail "the stick left the hand: $stick"
case "$stick" in
    *"refinedstorage:energy"*) fail "a charge wrote an energy component onto a stick: $stick" ;;
esac
echo "== slice 20/21: the storage monitor reads a resource's network amount =="
# Slice 21 repaired the command that slice 20 could not register: the retired
# `[action:text] [arg:text]` usage put a greedy `text` before another argument and
# the pin's `native_server.rs:usage_nodes` refused it ("a text argument must be
# last"). Both trailing words are `word` now, so `ctl chat` dispatches the bare
# readout and the `insert <count>` / `extract [one]` actions. The parsed reply is
# the oracle, on the same `deposit_from`/`withdraw_to_inventory` transactions.
monitor_line() { reply "refinedstorage monitor $1 $2 $3" | grep -m1 'Storage monitor at' || true; }
expect_monitor() { # expect_monitor X Y Z TEXT
    local line
    line=$(monitor_line "$1" "$2" "$3")
    echo "  /refinedstorage monitor $1 $2 $3 -> $line"
    case "$line" in
        *"$4"*) ;;
        *) fail "expected the monitor's line to say '$4', got '$line'" ;;
    esac
}
expect_monitor_cmd() { # expect_monitor_cmd "command text" TEXT
    local line
    line=$(reply "$1" | grep -m1 'Storage monitor:' || true)
    echo "  /$1 -> $line"
    case "$line" in
        *"$2"*) ;;
        *) fail "expected '$1' to answer '$2', got '$line'" ;;
    esac
}
# The monitor joins the long-lived network at 40..43,64,0 beside its grid; the
# grid and the player's standing position below are the ones every earlier
# phase uses, so this phase proves the monitor without a new arena.
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 42.5 64 2.5" >/dev/null
ctl wait 6
ctl command "execute in minecraft:the_end run setblock 44 64 0 refinedstorage:storage_monitor[facing=north,active=false]" >/dev/null
ctl wait 8
net minecraft:the_end 40 64 0
charge_net
# This network holds 3 gold and 4,096 cobblestone (the relaunch's census).
expect_monitor 44 64 0 "none 0, active"
echo "  an unconfigured monitor: none 0, active"
ctl command "execute in minecraft:the_end run data merge block 44 64 0 {MonitorResource:\"minecraft:gold_ingot\"}" >/dev/null
ctl wait 10
charge_net
expect_state 44 64 0 "active=true"
expect_monitor 44 64 0 "minecraft:gold_ingot 3, active, 4 FE/tick"
echo "  a monitor configured for gold reads the network's 3 gold"
# Fail capability: the parsed readout is asserted against the wrong count.
if [ "$SELFTEST" = monitor ]; then
    echo "  SELFTEST=monitor: asserting 4 gold (it is 3) must fail"
    expect_monitor 44 64 0 "minecraft:gold_ingot 4, active, 4 FE/tick"
fi
# Insert 5 gold with the repaired command, from the main hand.
ctl give minecraft:gold_ingot 5 >/dev/null
ctl wait 4
ctl select minecraft:gold_ingot >/dev/null
held=$(ctl inventory | jq -c '.held')
echo "  the hand before the monitor insert: $held"
[ "$(echo "$held" | jq -r '.item')" = "minecraft:gold_ingot" ] \
    || fail "the gold is not in the main hand: $held"
[ "$(echo "$held" | jq -r '.count')" = "5" ] \
    || fail "the main hand does not hold 5 gold: $held"
charge_net
expect_monitor_cmd "refinedstorage monitor 44 64 0 insert 5" "inserted 5 minecraft:gold_ingot"
expect_monitor 44 64 0 "minecraft:gold_ingot 8, active, 4 FE/tick"
expect_info 43 64 0 "4104 items in 2 resources"
echo "  a 5-gold monitor insert raised the readout to 8"
# Extract the whole stack through the same registered command.
charge_net
expect_monitor_cmd "refinedstorage monitor 44 64 0 extract" "extracted 8 minecraft:gold_ingot"
expect_monitor 44 64 0 "minecraft:gold_ingot 0, active, 4 FE/tick"
expect_info 43 64 0 "4096 items in 1 resources"
echo "  a full-stack monitor extract took all 8 gold back out"
# The second word reaches the one-item rule in game, not just in its unit test.
ctl give minecraft:gold_ingot 2 >/dev/null
ctl wait 4
ctl select minecraft:gold_ingot >/dev/null
charge_net
expect_monitor_cmd "refinedstorage monitor 44 64 0 insert 2" "inserted 2 minecraft:gold_ingot"
charge_net
expect_monitor_cmd "refinedstorage monitor 44 64 0 extract one" "extracted 1 minecraft:gold_ingot"
expect_monitor 44 64 0 "minecraft:gold_ingot 1, active, 4 FE/tick"
echo "  'extract one' took exactly one of the two gold"

echo "== review fix: the mutating monitor, relay and filter commands need an operator =="
# PR #1666 item 1: `/refinedstorage monitor … insert/extract`, the relay
# toggle and the grid search were level-0 commands mutating a network or a
# block at any coordinates. They are operator usages now (`Command::op` at
# level 2, re-checked in the bodies, like the energy writes above); the bare
# monitor and relay readouts stay level 0. The same LAN-guest harness as the
# energy phase: the guest first reads both readouts (the differential), then
# is refused every mutation with the parsed state unchanged, and the
# owner's toggle and search clear work afterwards. SELFTEST=authz asserts
# the guest's search clear worked, so the run fails on the fix.
net minecraft:the_end 40 64 0
charge_net
ctl command "execute in minecraft:the_end run setblock 36 64 19 refinedstorage:relay[facing=east,pass_storage=true]" >/dev/null
ctl wait 12
expect_state 36 64 19 'pass_storage=true'
say "refinedstorage filter 43 64 0 gold"
ctl wait 8
charge_net
ctl interact 43 64 0
ctl wait 8
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":1}]'
ctl close
ctl wait 4
authz_items=$(net_items 43 64 0)
authz_monitor=$(monitor_line 44 64 0)
echo "  before the guest leg: network $authz_items items; monitor: $authz_monitor"
[ "$authz_items" = "4097" ] || fail "the baseline network total is $authz_items, expected 4097 (1 gold + 4096 cobblestone)"
case "$authz_monitor" in
    *"minecraft:gold_ingot 1,"*) ;;
    *) fail "the baseline monitor readout is '$authz_monitor', expected 1 gold" ;;
esac
LAN_PORT=$(ctl lan open 0 | jq -r '.port')
[ "$LAN_PORT" != "null" ] && [ -n "$LAN_PORT" ] \
    || fail "the host did not reopen its world to LAN for the authz phase"
echo "  LAN port $LAN_PORT (guest commands off: a guest joins at level 0)"
rm -f "$GSOCK"
HORIZON_HOME=$SCRATCH/guest-authz "$CTL" --socket "$GSOCK" launch \
    --game "$GAME" --headless --resources "$RES" --no-pause >/dev/null
sleep 3
CONNECT=$(gctl connect "127.0.0.1:$LAN_PORT" Guest 2>&1 || true)
echo "  guest connect: $CONNECT"
JOINED=false
for _ in $(seq 1 60); do
    if [ "$(gctl status 2>/dev/null | jq -r '.server.joined // false')" = true ] \
        && [ "$(gctl status 2>/dev/null | jq -r '.server.loaded // false')" = true ]; then
        JOINED=true
        break
    fi
    sleep 2
done
[ "$JOINED" = true ] || fail "the authz LAN guest never joined"
ctl command "execute in minecraft:the_end run tp Guest 42.5 64 2.5" >/dev/null
ctl wait 8
ctl command "execute in minecraft:the_end run give Guest minecraft:gold_ingot 5" >/dev/null
ctl wait 8
guest_gold() {
    gctl inventory 2>/dev/null | jq -r '[((.hotbar // [])[] | select(.item == "minecraft:gold_ingot") | .count), ((.main // [])[] | select(.item == "minecraft:gold_ingot") | .count)] | add // 0'
}
authz_guest_gold=$(guest_gold)
echo "  the guest's gold before its attempts: $authz_guest_gold"
guest_reply() { # guest_reply PATTERN: the last matching guest chat line, polled
    local pat="$1" lines="" tries line=""
    for tries in $(seq 1 20); do
        lines=$(gctl messages 8 | jq -r '.chat[]' 2>/dev/null || true)
        line=$(grep -iE "$pat" <<<"$lines" | tail -1 || true)
        [ -n "$line" ] && { printf '%s\n' "$line"; return 0; }
        sleep 1
    done
    return 0
}
guest_refused() { # guest_refused "command text"
    local line
    gctl command "/$1" >/dev/null
    line=$(guest_reply 'unknown or incomplete command|incorrect argument|permission|not an operator|Only an operator')
    echo "  the level-0 guest runs /$1 -> ${line:-<no refusal seen>}"
    case "$line" in
        *inserted*|*extracted*|*pass-through*|*"Grid search"*)
            fail "a level-0 guest's /$1 reached the mutation: $line" ;;
    esac
    [ -n "$line" ] || fail "a level-0 guest's /$1 was not refused"
}
# The differential: the same guest runs the level-0 readouts first, so a
# refusal below is the permission and not a dead command.
gctl command "/refinedstorage monitor 44 64 0" >/dev/null
guest_read=$(guest_reply 'Storage monitor at 44,64,0: minecraft:gold_ingot 1')
echo "  the level-0 guest's monitor readout: $guest_read"
case "$guest_read" in
    *"minecraft:gold_ingot 1,"*) ;;
    *) fail "the level-0 guest could not run the level-0 monitor readout, so a refusal below would prove nothing: $guest_read" ;;
esac
gctl command "/refinedstorage relay 36 64 19" >/dev/null
guest_read=$(guest_reply 'Relay at 36,64,19.*storage pass-through on')
echo "  the level-0 guest's relay readout: $guest_read"
case "$guest_read" in
    *"storage pass-through on"*) ;;
    *) fail "the level-0 guest could not run the level-0 relay readout: $guest_read" ;;
esac
guest_refused "refinedstorage monitor 44 64 0 extract"
guest_refused "refinedstorage monitor 44 64 0 insert 5"
guest_refused "refinedstorage relay 36 64 19 off"
guest_refused "refinedstorage filter 43 64 0"
authz_guest_gold_after=$(guest_gold)
echo "  the guest's gold after its attempts: $authz_guest_gold_after (was $authz_guest_gold)"
[ "$authz_guest_gold_after" = "$authz_guest_gold" ] \
    || fail "the refused guest insert/extract moved the guest's gold: $authz_guest_gold -> $authz_guest_gold_after"
gctl quit >/dev/null 2>&1 || true
sleep 1
ctl lan close >/dev/null 2>&1 || true
ctl wait 10
# The parsed state a refused mutation must not have moved: the network
# total, the monitor readout, the relay's property and the grid's view.
charge_net
[ "$(net_items 43 64 0)" = "$authz_items" ] \
    || fail "the refused guest mutations moved the network total: $(net_items 43 64 0), expected $authz_items"
authz_monitor_after=$(monitor_line 44 64 0)
case "$authz_monitor_after" in
    *"minecraft:gold_ingot 1,"*) ;;
    *) fail "the refused guest extract moved the monitor readout: $authz_monitor_after" ;;
esac
echo "  after the guest leg: network $authz_items items; monitor: $authz_monitor_after"
expect_state 36 64 19 'pass_storage=true'
charge_net
ctl interact 43 64 0
ctl wait 8
if [ "$SELFTEST" = authz ]; then
    echo "(selftest: asserting the guest's search clear worked)"
    expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":1},{"slot":301,"item":"minecraft:cobblestone","count":64}]'
else
    expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":1}]'
fi
ctl close
ctl wait 4
# The operator's own forms still work, parsed: the relay toggles both ways
# and clearing the owner's search lists both resources again.
expect_reply "refinedstorage relay 36 64 19 off" "storage pass-through off"
expect_state 36 64 19 'pass_storage=false'
expect_reply "refinedstorage relay 36 64 19 on" "storage pass-through on"
expect_state 36 64 19 'pass_storage=true'
say "refinedstorage filter 43 64 0"
ctl wait 8
charge_net
ctl interact 43 64 0
ctl wait 8
expect_slots '[{"slot":300,"item":"minecraft:gold_ingot","count":1},{"slot":301,"item":"minecraft:cobblestone","count":64}]'
ctl close
ctl wait 4
echo "  the operator's relay toggle and search clear work after the guest leg"

echo "== the portable grid: its disk is its whole storage, as an item and as a block =="
# Slice 26, from the notes-tail Next slice (the portable grid family). The
# artefact's portable grid is a standalone grid, not a network-bound one: the
# disk in its one slot is its storage, its own 1,000 FE buffer pays 5 per open,
# insert and extract, and the same 9x6 view opens from the item and from the
# in-world block. The menu's first slot is the disk; the view is the other 53.
# A placement that asks again: a right click is a press/release pair, and on a
# loaded box one occasionally reaches the server without placing (the same
# absorbed-failure retry open_menu uses). The block-state assertion is the
# proof, never the retry.
place_until() { # place_until X Y Z BLOCK place-args...
    local x=$1 y=$2 z=$3 want=$4 tries
    shift 4
    for tries in 1 2 3; do
        ctl place "$x" "$y" "$z" "$@" >/dev/null 2>&1 || true
        ctl wait 4
        case "$(block "$x" "$y" "$z")" in
            *"$want"*) return 0 ;;
        esac
    done
    return 1
}
pview() { ctl screen | jq -c '[.slots[] | select(.slot >= 301 and .item != null)]'; }
pdisk() { ctl screen | jq -c '[.slots[] | select(.slot == 300 and .item != null)][0] // empty'; }
expect_pview() { # expect_pview JSON
    local got want
    got=$(pview | jq -S -c .)
    want=$(jq -S -c . <<<"$1")
    [ "$got" = "$want" ] || fail "the portable grid's view is $got, expected $want"
    echo "  portable view: $got"
}
portable_energy() { grid_energy | cut -d' ' -f1; }
block_energy() { # block_energy X Y Z -> the portable block's stored FE
    reply "refinedstorage info $1 $2 $3" \
        | grep -m1 'Portable grid at' \
        | sed -n 's/.*energy \([0-9]*\)\/[0-9]* FE.*/\1/p'
}
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null 2>&1 || true
ctl command "execute in minecraft:the_end run fill 32 64 23 56 74 23 minecraft:air" >/dev/null
# The row north of the spot still holds an earlier phase's network (z=22): its
# blocks sit in every aiming ray, so they are cleared with it.
ctl command "execute in minecraft:the_end run fill 38 64 22 42 66 22 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 40.5 64 21.5" >/dev/null
ctl wait 10
ctl give refinedstorage:portable_grid 1 >/dev/null
ctl give refinedstorage:1k_storage_disk 1 >/dev/null
ctl give minecraft:gold_ingot 3 >/dev/null
ctl give minecraft:diamond 1 >/dev/null
ctl wait 5
# The portable_storage advancement: an inventory_changed criterion on the item.
ctl save
ctl wait 10
portable_adv=$(adv_file)
[ -n "$portable_adv" ] || fail "no player advancements file under $SCRATCH/saves"
echo "  advancement after the give: $(jq -c '.["refinedstorage:portable_storage"] // "absent"' "$portable_adv")"
jq -e '.["refinedstorage:portable_storage"].done == true' "$portable_adv" >/dev/null \
    || fail "the portable grid item did not grant refinedstorage:portable_storage: $(jq -c '.["refinedstorage:portable_storage"] // "absent"' "$portable_adv")"
ctl select refinedstorage:portable_grid >/dev/null
ctl wait 3
use_held
ctl wait 10
ctl screen | jq -e '.screen == "container"' >/dev/null \
    || fail "the portable grid did not open a container menu: $(ctl screen | jq -c '{screen,slots:((.slots // [])|length)}')"
ctl screen | jq -e '[.slots[] | select(.slot >= 300)] | length == 54' >/dev/null \
    || fail "the portable grid's menu does not have 54 container slots: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300)] | length')"
[ -z "$(pdisk)" ] || fail "a fresh portable grid shows a disk: $(pdisk)"
expect_pview '[]'
# The disk goes in from the inventory into slot 300; the view is the disk's.
disk_inv=$(inv_slot refinedstorage:1k_storage_disk)
[ -n "$disk_inv" ] || fail "no storage disk in the portable grid's player inventory"
ctl click-slot "$disk_inv"
ctl wait 4
ctl click-slot 300
ctl wait 8
case "$(pdisk)" in
    *refinedstorage:1k_storage_disk*) echo "  the disk in slot 300: $(pdisk)" ;;
    *) fail "the disk did not go into the portable grid's slot: $(pdisk)" ;;
esac
expect_pview '[]'
# 3 gold deposited through the view: the open and the insert each cost 5 FE.
gold_inv=$(inv_slot minecraft:gold_ingot)
[ -n "$gold_inv" ] || fail "no gold in the inventory"
ctl click-slot "$gold_inv" shift
ctl wait 8
expect_pview '[{"slot":301,"item":"minecraft:gold_ingot","count":3}]'
[ "$(count_of minecraft:gold_ingot)" = 0 ] || fail "the deposited gold is still in the inventory"
[ "$(portable_energy)" = 990 ] \
    || fail "the open and the deposit cost 10 FE, the buffer reads $(portable_energy)"
# The withdrawal returns it to the inventory and costs 5 more.
ctl click-slot 301 shift
ctl wait 8
expect_pview '[]'
[ "$(count_of minecraft:gold_ingot)" = 3 ] || fail "the withdrawn gold is not in the inventory"
[ "$(portable_energy)" = 985 ] \
    || fail "the withdrawal cost 5 FE, the buffer reads $(portable_energy)"
# A diamond deposit stays; at 0 FE the same deposit is refused and moves nothing.
ctl click-slot "$(inv_slot minecraft:diamond)" shift
ctl wait 8
expect_pview '[{"slot":301,"item":"minecraft:diamond","count":1}]'
shot portable-item-menu
charge_grid 0
ctl click-slot "$(inv_slot minecraft:gold_ingot)" shift
ctl wait 8
# At 0 FE the grid is dark (upstream's isGridActive false): the view lists
# nothing, but the disk still shows and still holds its diamond.
expect_pview '[]'
[ "$(count_of minecraft:gold_ingot)" = 3 ] || fail "a deposit refused for energy moved the gold"
[ "$(portable_energy)" = 0 ] || fail "the buffer reads $(portable_energy) after charge 0"
charge_grid 1000
ctl wait 4
expect_pview '[{"slot":301,"item":"minecraft:diamond","count":1}]'
# A closed and re-opened grid keeps its disk; at 0 FE the open is refused.
charge_grid 0
ctl close
ctl wait 4
use_held_raw
ctl wait 8
ctl screen | jq -e '.screen != "container"' >/dev/null \
    || fail "a 0-FE portable grid opened a menu: $(ctl screen | jq -c '{screen}')"
charge_grid 1000
use_held_raw
ctl wait 8
ctl screen | jq -e '.screen == "container"' >/dev/null || fail "the charged portable grid did not open"
expect_pview '[{"slot":301,"item":"minecraft:diamond","count":1}]'
before_place=$(portable_energy)
# The block form: sneak-place the same item, whose disk and charge travel with it.
ctl close
ctl wait 4
place_until 40 64 23 refinedstorage:portable_grid --sneak --item refinedstorage:portable_grid || fail "cannot place the portable grid"
ctl close >/dev/null 2>&1 || true
ctl wait 8
expect_state 40 64 23 'refinedstorage:portable_grid'
ctl interact 40 64 23
ctl wait 8
ctl screen | jq -e '.screen == "container"' >/dev/null \
    || fail "the portable grid block did not open a container menu: $(ctl screen | jq -c '{screen,slots:((.slots // [])|length)}')"
# Diagnostics (kept in the log; the assertions below are unchanged).
echo "  block screen: $(ctl screen | jq -c '{screen,title:(.title // .name),container:([.slots[] | select(.slot >= 300)] | length)}')"
echo "  block menu: $(ctl menu 2>&1 | head -c 300)"
echo "  block disk slot: $(pdisk)"
echo "  block data: $(reply "data get block 40 64 23" | grep -m1 'PortableDisk\|has the following' || true)"
echo "  held item data: $(reply "data get entity @s SelectedItem" | grep -m1 'portable_disk\|energy' || true)"
echo "  block info: $(reply "refinedstorage info 40 64 23" | grep -m1 'Portable grid' || true)"
expect_pview '[{"slot":301,"item":"minecraft:diamond","count":1}]'
[ "$(block_energy 40 64 23)" = "$((before_place - 5))" ] \
    || fail "the block's open cost 5 FE from the charge the item carried: $before_place -> $(block_energy 40 64 23)"
expect_reply "refinedstorage info 40 64 23" "Portable grid at 40,64,23: 1 disk, 1 items in 1 resources"
# The anti-duplication round: a creative placement keeps the item, so the
# payload must be off it - the same item placed again makes an empty grid.
ctl close
ctl wait 4
ctl break 40 64 23 >/dev/null || fail "cannot break the portable grid in creative"
ctl wait 6
charge_grid 1000
place_until 40 64 23 refinedstorage:portable_grid --sneak --item refinedstorage:portable_grid \
    || fail "cannot place the stripped portable grid"
ctl close >/dev/null 2>&1 || true
ctl wait 8
ctl interact 40 64 23
ctl wait 8
[ -z "$(pdisk)" ] || fail "the same item restored a disk a second time: $(pdisk)"
expect_pview '[]'
ctl close
ctl wait 4
# A survival break hands the disk to the drop, and a re-place restores it.
ctl command "clear @s refinedstorage:portable_grid" >/dev/null
ctl command "clear @s minecraft:gold_ingot" >/dev/null
ctl give refinedstorage:1k_storage_disk 1 >/dev/null
ctl give minecraft:gold_ingot 1 >/dev/null
ctl wait 4
ctl interact 40 64 23
ctl wait 8
ctl click-slot "$(inv_slot refinedstorage:1k_storage_disk)"
ctl wait 4
ctl click-slot 300
ctl wait 6
ctl click-slot "$(inv_slot minecraft:gold_ingot)" shift
ctl wait 8
expect_pview '[{"slot":301,"item":"minecraft:gold_ingot","count":1}]'
ctl close
ctl wait 4
ctl command "gamemode survival" >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:diamond_pickaxe >/dev/null
ctl command "execute in minecraft:the_end run tp @s 40.5 64 22.5" >/dev/null
ctl wait 6
ctl look-at block 40 64 23 up >/dev/null 2>&1 || true
ctl wait 2
broken=$(ctl break 40 64 23) || fail "cannot break the portable grid: $broken"
echo "  portable grid drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:portable_grid"] // 0')" -ge 1 ] \
    || fail "the portable grid did not drop itself: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:1k_storage_disk"] // 0')" = 0 ] \
    || fail "the disk spilled as well as travelling on the item: $(echo "$broken" | jq -c '.drops')"
ctl command "execute in minecraft:the_end run tp @s 40.5 64 23.5" >/dev/null
ctl wait 20
[ "$(count_of refinedstorage:portable_grid)" = 1 ] \
    || fail "the portable grid item was not picked up: $(ctl inventory | jq -c '.hotbar')"
ctl command "execute in minecraft:the_end run tp @s 40.5 64 21.5" >/dev/null
ctl wait 4
place_until 40 64 23 refinedstorage:portable_grid --sneak --item refinedstorage:portable_grid \
    || fail "cannot place the portable grid back at 40 64 23"
ctl close >/dev/null 2>&1 || true
ctl wait 8
ctl interact 40 64 23
ctl wait 8
if [ "$SELFTEST" = portable ]; then
    echo "(selftest: must fail) the re-placed portable grid came back empty"
    [ "$(pview)" = '[]' ] \
        || fail "the portable grid carried its disk back ($(pview)); the empty drop it used to have is gone"
fi
expect_pview '[{"slot":301,"item":"minecraft:gold_ingot","count":1}]'
shot portable-block-menu
ctl close
ctl wait 4
echo "  the portable grid: item view, block view, disk and charge carried, no second restore"

# Slice 27, from the notes-tail Next slice (the crafting grid). A network grid
# whose menu carries a 3x3 matrix and a result slot beside the view: taking the
# result consumes one item per matrix cell, from the cell itself or from the
# network when the cell holds exactly one and the network has it.
echo "== the crafting grid: matrix, result, network view =="
net minecraft:the_end 38 64 23
# The network drains 28 FE/tick (a drive, its disk, the crafting grid), so
# every read that depends on a tick (the drive's cache, the grid's view) is
# preceded by a top-up, as the other phases do.
renet() { charge minecraft:the_end 38 64 23; }
ctl command "execute in minecraft:the_end run fill 32 64 23 56 74 23 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 40.5 64 21.5" >/dev/null
ctl wait 10
ctl command "execute in minecraft:the_end run setblock 38 64 23 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 39 64 23 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 40 64 23 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 41 64 23 refinedstorage:crafting_grid" >/dev/null
ctl wait 12
renet
expect_state 41 64 23 'active=true'
# The network's stock: a 1k disk with 2 strings, 1 slime ball and 1 diamond.
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "data merge block 40 64 23 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[{id:\"minecraft:string\",count:2},{id:\"minecraft:slime_ball\",count:1},{id:\"minecraft:diamond\",count:1}]}}}]}" >/dev/null
ctl wait 8
renet
before=$(net_items 38 64 23)
[ "$before" = 4 ] || fail "the crafting network holds $before items, expected 4"
echo "  network before the craft: $before items"
ctl give minecraft:string 2 >/dev/null
ctl give minecraft:slime_ball 1 >/dev/null
ctl wait 4
open_menu 41 64 23 54
ctl screen | jq -e '[.slots[] | select(.slot >= 300 and .slot <= 309 and .item != null)] | length == 0' >/dev/null \
    || fail "a fresh crafting grid shows items in its matrix or result: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .slot <= 309)]')"
# The recipe is processor_binding ("   /SLS/   "): 2 strings and 1 slime ball.
ctl click-slot "$(inv_slot minecraft:string)"
ctl wait 2
ctl click-slot 303 right
ctl wait 2
ctl click-slot 305 right
ctl wait 2
ctl click-slot "$(inv_slot minecraft:slime_ball)"
ctl wait 2
ctl click-slot 304 right
ctl wait 6
renet
echo "  matrix: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .slot <= 308) | {cell: (.slot - 300), item, count}]')"
result=$(ctl screen | jq -c '[.slots[] | select(.slot == 309)][0] // empty')
echo "  result: $result"
case "$result" in
    *refinedstorage:processor_binding*) ;;
    *) fail "the crafting grid's result is $result, expected refinedstorage:processor_binding" ;;
esac
[ "$(jq -r '.count' <<<"$result")" = 8 ] || fail "the result is not 8 bindings: $result"
expect_reply "refinedstorage info 41 64 23" "Crafting grid at 41,64,23: 3 matrix items, result refinedstorage:processor_binding x8"
# Take it with a plain click: the result rides the cursor, the network pays the
# three ingredients (each matrix cell holds exactly one and the network has it).
renet
ctl click-slot 309
ctl wait 4
ctl click-slot "$(empty_inv_slot)"
ctl wait 6
[ "$(count_of refinedstorage:processor_binding)" = 8 ] \
    || fail "the crafted bindings are not in the inventory: $(count_of refinedstorage:processor_binding) of 8"
renet
after=$(net_items 38 64 23)
echo "  network after the craft: $after items"
[ "$after" = 1 ] || fail "the network holds $after items after one craft, expected 1 (4 - 3 ingredients)"
# Upstream keeps the matrix cells as the recipe's template when the network pays.
ctl screen | jq -e '[.slots[] | select(.slot == 303 or .slot == 304 or .slot == 305) | select(.item != null)] | length == 3' >/dev/null \
    || fail "the matrix lost its template cells after the network-paid craft: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .slot <= 308)]')"
if [ "$SELFTEST" = craftinggrid ]; then
    echo "(selftest: must fail) the crafting grid left the network total at $before"
    [ "$after" = "$before" ] \
        || fail "the crafting grid took $((before - after)) ingredient(s) from the network (total $before -> $after); the old empty-matrix answer is gone"
fi
# A shift-click crafts again: the network has no string left, so the cells pay.
renet
ctl click-slot 309 shift
ctl wait 6
[ "$(count_of refinedstorage:processor_binding)" = 16 ] \
    || fail "the matrix-paid craft did not deliver 8 more bindings: $(count_of refinedstorage:processor_binding) of 16"
renet
[ "$(net_items 38 64 23)" = 1 ] || fail "the matrix-paid craft touched the network: $(net_items 38 64 23) items"
ctl screen | jq -e '[.slots[] | select(.slot >= 300 and .slot <= 308 and .item != null)] | length == 0' >/dev/null \
    || fail "the matrix still holds items after the matrix-paid craft: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .slot <= 308)]')"
# The view still deposits: the diamond is entry 0, 3 gold make the network 4.
renet
ctl screen | jq -e '[.slots[] | select(.slot >= 310 and .item != null)][0].item == "minecraft:diamond"' >/dev/null \
    || fail "the crafting grid's view does not list the network's diamond: $(ctl screen | jq -c '[.slots[] | select(.slot >= 310)]')"
ctl give minecraft:gold_ingot 3 >/dev/null
ctl wait 4
ctl click-slot "$(inv_slot minecraft:gold_ingot)" shift
ctl wait 6
renet
[ "$(net_items 38 64 23)" = 4 ] || fail "a deposit through the crafting grid's view left the network at $(net_items 38 64 23), expected 4"
# A wrong ingredient leaves the result empty (differential).
ctl give minecraft:stick 1 >/dev/null
ctl wait 4
ctl click-slot "$(inv_slot minecraft:stick)"
ctl wait 2
ctl click-slot 300 right
ctl wait 4
renet
ctl screen | jq -e '[.slots[] | select(.slot == 309 and .item != null)] | length == 0' >/dev/null \
    || fail "a stick in the matrix still matched a recipe: $(ctl screen | jq -c '[.slots[] | select(.slot == 309)]')"
shot crafting-grid-menu
echo "  the crafting grid: matrix, result, network-paid and matrix-paid crafts, the view deposit"

# Slice 28, from the notes-tail Next slice (the pattern grid). The grid's own
# half of upstream's pattern grid: a 3x3 matrix, a result preview, a pattern
# input and an encoded output, and a network view. The autocrafting system the
# patterns would feed is blocked(no-autocrafting-system) at this pin.
echo "== the pattern grid: matrix, encoded pattern, network view =="
net minecraft:the_end 38 64 25
ctl command "execute in minecraft:the_end run fill 32 64 25 56 74 25 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 40.5 64 23.5" >/dev/null
ctl wait 10
ctl command "execute in minecraft:the_end run setblock 38 64 25 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 39 64 25 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 40 64 25 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 41 64 25 refinedstorage:pattern_grid" >/dev/null
ctl wait 12
charge_net
expect_state 41 64 25 'active=true'
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "data merge block 40 64 25 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[{id:\"minecraft:diamond\",count:1}]}}}]}" >/dev/null
ctl wait 8
charge_net
before=$(net_items 38 64 25)
[ "$before" = 1 ] || fail "the pattern network holds $before items, expected 1"
ctl give minecraft:string 2 >/dev/null
ctl give minecraft:slime_ball 1 >/dev/null
ctl give refinedstorage:pattern 1 >/dev/null
ctl wait 4
open_menu 41 64 25 54
ctl screen | jq -e '[.slots[] | select(.slot >= 300 and .slot <= 311 and .item != null)] | length == 0' >/dev/null \
    || fail "a fresh pattern grid shows items in its matrix or result: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .slot <= 311)]')"
# The recipe is processor_binding ("   /SLS/   "): 2 strings and 1 slime ball.
ctl click-slot "$(inv_slot minecraft:string)"
ctl wait 2
ctl click-slot 303 right
ctl wait 2
ctl click-slot 305 right
ctl wait 2
ctl click-slot "$(inv_slot minecraft:slime_ball)"
ctl wait 2
ctl click-slot 304 right
ctl wait 6
charge_net
echo "  matrix: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .slot <= 308) | {cell: (.slot - 300), item, count}]')"
result=$(ctl screen | jq -c '[.slots[] | select(.slot == 309)][0] // empty')
echo "  result: $result"
case "$result" in
    *refinedstorage:processor_binding*) ;;
    *) fail "the pattern grid's result is $result, expected refinedstorage:processor_binding" ;;
esac
# A blank pattern in the input is encoded from the matrix into the output.
ctl click-slot "$(inv_slot refinedstorage:pattern)"
ctl wait 2
ctl click-slot 310
ctl wait 8
charge_net
pattern_out=$(ctl screen | jq -c '[.slots[] | select(.slot == 311 and .item != null)][0] // empty')
echo "  encoded pattern: $pattern_out"
[ -n "$pattern_out" ] || fail "the pattern grid did not encode the matrix into its output"
expect_reply "refinedstorage info 41 64 25" "Pattern grid at 41,64,25: 3 matrix items, pattern minecraft:string x1, minecraft:slime_ball x1, minecraft:string x1 -> refinedstorage:processor_binding x8"
ctl screen | jq -e '[.slots[] | select(.slot == 310 and .item != null)] | length == 0' >/dev/null \
    || fail "the pattern input still holds an item after the encode: $(ctl screen | jq -c '[.slots[] | select(.slot == 310)]')"
# Take the encoded pattern back: it lands in the inventory, the matrix stays.
ctl click-slot 311
ctl wait 2
ctl click-slot "$(empty_inv_slot)"
ctl wait 6
[ "$(count_of refinedstorage:pattern)" = 1 ] \
    || fail "the encoded pattern is not in the inventory: $(count_of refinedstorage:pattern) of 1"
ctl screen | jq -e '[.slots[] | select(.slot >= 300 and .slot <= 308 and .item != null)] | length == 3' >/dev/null \
    || fail "the matrix lost its template cells after the encode: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .slot <= 308)]')"
if [ "$SELFTEST" = patterngrid ]; then
    echo "(selftest: must fail) the pattern grid left its output empty"
    [ -z "$pattern_out" ] \
        || fail "the pattern grid encoded the matrix (${pattern_out}); the old empty-output answer is gone"
fi
# A wrong ingredient in an empty cell matches nothing: no new pattern appears.
ctl give minecraft:stick 1 >/dev/null
ctl wait 4
ctl click-slot "$(inv_slot minecraft:stick)"
ctl wait 2
ctl click-slot 301 right
ctl wait 6
charge_net
ctl screen | jq -e '[.slots[] | select(.slot == 311 and .item != null)] | length == 0' >/dev/null \
    || fail "a wrong ingredient still encoded a pattern: $(ctl screen | jq -c '[.slots[] | select(.slot == 311)]')"
# The view still deposits: the diamond is entry 0; 3 gold make the network 4.
ctl screen | jq -e '[.slots[] | select(.slot >= 312 and .item != null)][0].item == "minecraft:diamond"' >/dev/null \
    || fail "the pattern grid's view does not list the network's diamond: $(ctl screen | jq -c '[.slots[] | select(.slot >= 312)]')"
ctl give minecraft:gold_ingot 3 >/dev/null
ctl wait 4
ctl click-slot "$(inv_slot minecraft:gold_ingot)" shift
ctl wait 6
charge_net
[ "$(net_items 38 64 25)" = 4 ] || fail "a deposit through the pattern grid's view left the network at $(net_items 38 64 25), expected 4"
shot pattern-grid-menu
echo "  the pattern grid: matrix, encoded pattern, take-back, wrong-ingredient control, the view deposit"

# Slice 29, the pattern grid's processing type (the 0.2.28 report's Next slice).
# The type is upstream's GUI button (PatternTypeButton) and the pin cannot draw
# buttons, so /refinedstorage pattern reads and writes it; the processing layout
# is nine input cells, nine output cells, the pattern input and output and a
# 34-entry view.
echo "== the pattern grid: the processing type =="
ctl command "clear @s" >/dev/null
expect_reply "refinedstorage pattern 41 64 25" "Pattern grid at 41,64,25: type crafting"
expect_reply "refinedstorage pattern 41 64 25 processing" "Pattern grid at 41,64,25: type processing"
expect_reply "refinedstorage pattern 41 64 25" "Pattern grid at 41,64,25: type processing"
ctl wait 8
charge_net
# The menu was open in the crafting layout: after the switch slot 309 is the
# first processing output cell (empty), not the crafting result preview.
ctl screen | jq -e '[.slots[] | select(.slot == 309 and .item != null)] | length == 0' >/dev/null \
    || fail "the menu kept the crafting result after the processing switch: $(ctl screen | jq -c '[.slots[] | select(.slot == 309)]')"
ctl give minecraft:string 8 >/dev/null
ctl give minecraft:slime_ball 1 >/dev/null
ctl give refinedstorage:processor_binding 8 >/dev/null
ctl wait 4
ctl click-slot "$(inv_slot minecraft:string)"
ctl wait 2
ctl click-slot 300
ctl wait 2
ctl click-slot "$(inv_slot minecraft:slime_ball)"
ctl wait 2
ctl click-slot 304 right
ctl wait 2
ctl click-slot "$(inv_slot refinedstorage:processor_binding)"
ctl wait 2
ctl click-slot 309
ctl wait 6
charge_net
# A blank pattern in the input is encoded from the cells into the output.
ctl give refinedstorage:pattern 1 >/dev/null
ctl wait 4
ctl click-slot "$(inv_slot refinedstorage:pattern)"
ctl wait 2
ctl click-slot 318
ctl wait 8
charge_net
processing_out=$(ctl screen | jq -c '[.slots[] | select(.slot == 319 and .item != null)][0] // empty')
echo "  encoded processing pattern: $processing_out"
[ -n "$processing_out" ] || fail "the pattern grid did not encode the processing cells into its output"
expect_reply "refinedstorage info 41 64 25" "Pattern grid at 41,64,25: type processing, 2 input items, 1 output items, pattern minecraft:string x8, minecraft:slime_ball x1 -> refinedstorage:processor_binding x8"
ctl screen | jq -e '[.slots[] | select(.slot == 318 and .item != null)] | length == 0' >/dev/null \
    || fail "the pattern input still holds an item after the processing encode: $(ctl screen | jq -c '[.slots[] | select(.slot == 318)]')"
# Take the encoded pattern back: it lands in the inventory, the cells stay.
ctl click-slot 319
ctl wait 2
ctl click-slot "$(empty_inv_slot)"
ctl wait 6
[ "$(count_of refinedstorage:pattern)" = 1 ] \
    || fail "the encoded processing pattern is not in the inventory: $(count_of refinedstorage:pattern) of 1"
ctl screen | jq -e '[.slots[] | select(.slot >= 300 and .slot <= 317 and .item != null)] | length == 3' >/dev/null \
    || fail "the processing cells lost their contents after the encode: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .slot <= 317)]')"
if [ "$SELFTEST" = processing ]; then
    echo "(selftest: must fail) the pattern grid left its processing output empty"
    [ -z "$processing_out" ] \
        || fail "the pattern grid encoded the processing cells (${processing_out}); the old empty-output answer is gone"
fi
# Empty the output cells: a blank pattern then encodes nothing (the output is
# part of the rule).
ctl click-slot 309
ctl wait 2
ctl click-slot "$(empty_inv_slot)"
ctl wait 4
ctl give refinedstorage:pattern 1 >/dev/null
ctl wait 4
ctl click-slot "$(inv_slot refinedstorage:pattern)"
ctl wait 2
ctl click-slot 318
ctl wait 8
charge_net
ctl screen | jq -e '[.slots[] | select(.slot == 319 and .item != null)] | length == 0' >/dev/null \
    || fail "a processing grid with no output still encoded a pattern: $(ctl screen | jq -c '[.slots[] | select(.slot == 319)]')"
# The view still deposits in the processing layout: the diamond is entry 0.
charge_net
ctl wait 4
ctl screen | jq -e '[.slots[] | select(.slot >= 320 and .item != null)][0].item == "minecraft:diamond"' >/dev/null \
    || fail "the processing grid's view does not list the network's diamond: $(ctl screen | jq -c '[.slots[] | select(.slot >= 320)]')"
before=$(net_items 38 64 25)
ctl give minecraft:gold_ingot 3 >/dev/null
ctl wait 4
ctl click-slot "$(inv_slot minecraft:gold_ingot)" shift
ctl wait 6
charge_net
[ "$(net_items 38 64 25)" = "$((before + 3))" ] \
    || fail "a deposit through the processing grid's view left the network at $(net_items 38 64 25), expected $((before + 3))"
shot processing-grid-menu
echo "  the pattern grid: the processing type, its encoded pattern, take-back, the no-output control, the view deposit"

# Slice 32: the dyed crafting and pattern grids. Each is the same block as its
# base with a colour, so each opens the same 9x6 menu over its own matrix. The
# base variant answers the identical result (differential); SELFTEST=dyedcrafting
# asserts the dyed result is empty (it is not) and exits 1.
echo "== the dyed crafting grids: 15 ids, the same matrix and result as the base =="
python3 "$PORT/tools/gen_dyed_crafting_pattern_grids.py" --check || fail "the dyed crafting/pattern grid content drifted from its generator"
ctl close >/dev/null 2>&1 || true
ctl wait 4
# The arena floor ends at z=24; the next two phases stand on rows extended here.
ctl command "execute in minecraft:the_end run fill 32 63 25 56 63 31 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 32 64 25 56 74 31 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 40.5 64 26.5" >/dev/null
ctl wait 10
x=40
for colour in white orange magenta yellow lime pink gray light_gray cyan purple blue brown green red black; do
    ctl command "execute in minecraft:the_end run setblock $x 64 27 refinedstorage:${colour}_crafting_grid" >/dev/null
    x=$((x + 1))
done
ctl wait 10
x=40
for colour in white orange magenta yellow lime pink gray light_gray cyan purple blue brown green red black; do
    expect_state "$x" 64 27 "refinedstorage:${colour}_crafting_grid"
    x=$((x + 1))
done
# The row was a controller-less network of grids: clear it before the real one.
ctl command "execute in minecraft:the_end run fill 40 64 27 54 74 27 minecraft:air" >/dev/null
ctl wait 8
net minecraft:the_end 38 64 27
renet() { charge minecraft:the_end 38 64 27; }
ctl command "execute in minecraft:the_end run setblock 38 64 27 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 39 64 27 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 40 64 27 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 41 64 27 refinedstorage:white_crafting_grid" >/dev/null
ctl command "execute in minecraft:the_end run setblock 42 64 27 refinedstorage:crafting_grid" >/dev/null
ctl wait 12
renet
expect_state 41 64 27 'active=true'
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4
open_menu 41 64 27 54
ctl screen | jq -e '[.slots[] | select(.slot >= 300 and .slot <= 309 and .item != null)] | length == 0' >/dev/null \
    || fail "a fresh dyed crafting grid shows items in its matrix or result: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .slot <= 309)]')"
ctl give minecraft:string 2 >/dev/null
ctl give minecraft:slime_ball 1 >/dev/null
ctl wait 4
ctl click-slot "$(inv_slot minecraft:string)"
ctl wait 2
ctl click-slot 303 right
ctl wait 2
ctl click-slot 305 right
ctl wait 2
ctl click-slot "$(inv_slot minecraft:slime_ball)"
ctl wait 2
ctl click-slot 304 right
ctl wait 6
renet
result=$(ctl screen | jq -c '[.slots[] | select(.slot == 309)][0] // empty')
echo "  white crafting grid result: $result"
case "$result" in
    *refinedstorage:processor_binding*) ;;
    *) fail "the dyed crafting grid's result is $result, expected refinedstorage:processor_binding" ;;
esac
[ "$(jq -r '.count' <<<"$result")" = 8 ] || fail "the dyed crafting grid's result is not 8 bindings: $result"
if [ "$SELFTEST" = dyedcrafting ]; then
    echo "(selftest: must fail) asserting the dyed crafting grid's result is empty"
    [ -z "$result" ] || fail "the dyed crafting grid matched a recipe ($result); the old empty-result answer is gone"
fi
# Take it: the network holds no string or slime ball, so the matrix cells pay.
ctl click-slot 309
ctl wait 4
ctl click-slot "$(empty_inv_slot)"
ctl wait 6
[ "$(count_of refinedstorage:processor_binding)" = 8 ] \
    || fail "the dyed crafting grid's bindings are not in the inventory: $(count_of refinedstorage:processor_binding) of 8"
renet
ctl screen | jq -e '[.slots[] | select(.slot >= 300 and .slot <= 308 and .item != null)] | length == 0' >/dev/null \
    || fail "the dyed crafting grid's matrix still holds items after the take: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .slot <= 308)]')"
ctl close
ctl wait 4
# The base variant with the same items answers the identical result.
open_menu 42 64 27 54
ctl give minecraft:string 2 >/dev/null
ctl give minecraft:slime_ball 1 >/dev/null
ctl wait 4
ctl click-slot "$(inv_slot minecraft:string)"
ctl wait 2
ctl click-slot 303 right
ctl wait 2
ctl click-slot 305 right
ctl wait 2
ctl click-slot "$(inv_slot minecraft:slime_ball)"
ctl wait 2
ctl click-slot 304 right
ctl wait 6
renet
base_result=$(ctl screen | jq -c '[.slots[] | select(.slot == 309)][0] // empty')
echo "  base crafting grid result: $base_result"
[ "$base_result" = "$result" ] || fail "the base crafting grid answered $base_result, the dyed one $result"
shot dyed-crafting-grid-menu
ctl close
ctl wait 4

echo "== the dyed pattern grids: 15 ids, the same encode as the base =="
x=40
for colour in white orange magenta yellow lime pink gray light_gray cyan purple blue brown green red black; do
    ctl command "execute in minecraft:the_end run setblock $x 64 29 refinedstorage:${colour}_pattern_grid" >/dev/null
    x=$((x + 1))
done
ctl wait 10
x=40
for colour in white orange magenta yellow lime pink gray light_gray cyan purple blue brown green red black; do
    expect_state "$x" 64 29 "refinedstorage:${colour}_pattern_grid"
    x=$((x + 1))
done
ctl command "execute in minecraft:the_end run fill 40 64 29 54 74 29 minecraft:air" >/dev/null
ctl wait 8
net minecraft:the_end 38 64 29
renet() { charge minecraft:the_end 38 64 29; }
ctl command "execute in minecraft:the_end run tp @s 40.5 64 28.5" >/dev/null
ctl command "execute in minecraft:the_end run setblock 38 64 29 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 39 64 29 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 40 64 29 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 41 64 29 refinedstorage:white_pattern_grid" >/dev/null
ctl command "execute in minecraft:the_end run setblock 42 64 29 refinedstorage:pattern_grid" >/dev/null
ctl wait 12
renet
expect_state 41 64 29 'active=true'
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4
# encode_on X Y Z: the same 2 strings + slime ball matrix, a blank pattern in the
# input, and the encoded output slot 311 printed as JSON. Every ctl but the last
# is silent: the function's stdout is captured.
encode_on() {
    open_menu "$1" "$2" "$3" 54 >/dev/null
    # A previously taken encoded pattern would be found first by inv_slot:
    # clear it so the click places a blank one.
    ctl command "clear @s refinedstorage:pattern" >/dev/null
    ctl give minecraft:string 2 >/dev/null
    ctl give minecraft:slime_ball 1 >/dev/null
    ctl give refinedstorage:pattern 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl click-slot "$(inv_slot minecraft:string)" >/dev/null
    ctl wait 2 >/dev/null
    ctl click-slot 303 right >/dev/null
    ctl wait 2 >/dev/null
    ctl click-slot 305 right >/dev/null
    ctl wait 2 >/dev/null
    ctl click-slot "$(inv_slot minecraft:slime_ball)" >/dev/null
    ctl wait 2 >/dev/null
    ctl click-slot 304 right >/dev/null
    ctl wait 4 >/dev/null
    ctl click-slot "$(inv_slot refinedstorage:pattern)" >/dev/null
    ctl wait 2 >/dev/null
    ctl click-slot 310 >/dev/null
    ctl wait 8 >/dev/null
    charge minecraft:the_end 38 64 29 >/dev/null
    ctl screen | jq -c '[.slots[] | select(.slot == 311 and .item != null)][0] // empty'
}
white_out=$(encode_on 41 64 29)
echo "  white pattern grid encoded: $white_out"
[ -n "$white_out" ] || fail "the dyed pattern grid did not encode the matrix into its output"
# Take it out so the base can encode the same matrix into an empty output.
ctl click-slot 311
ctl wait 2
ctl click-slot "$(empty_inv_slot)"
ctl wait 6
ctl close
ctl wait 4
base_out=$(encode_on 42 64 29)
echo "  base pattern grid encoded: $base_out"
[ "$(jq -c 'del(.slot)' <<<"$white_out")" = "$(jq -c 'del(.slot)' <<<"$base_out")" ] \
    || fail "the dyed pattern grid encoded $(jq -c 'del(.slot)' <<<"$white_out"), the base $(jq -c 'del(.slot)' <<<"$base_out")"
shot dyed-pattern-grid-menu
ctl close
ctl wait 4

echo "== the dyed controllers: 15 ids, and a white controller is a controller =="
python3 "$PORT/tools/gen_dyed_controllers.py" --check || fail "the dyed controller content drifted from its generator"
# Upstream registers one controller block per dye (#refinedstorage:controllers
# names all 16; the base controller is light_blue's model, so the port carries
# 15 more). The row proves each id is its own block; the network below proves
# they are the base controller's kind - same block entity, same buffer.
ctl command "execute in minecraft:the_end run tp @s 40.5 64 33.5"
# A floor under the whole phase: this row is north of the arena's stone slab,
# and a creative player teleported into the air falls out of click reach.
ctl command "execute in minecraft:the_end run fill 38 63 30 54 63 33 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 38 64 30 54 74 33 minecraft:air" >/dev/null
x=38
for colour in white orange magenta yellow lime pink gray light_gray cyan purple blue brown green red black; do
    ctl command "execute in minecraft:the_end run setblock $x 64 31 refinedstorage:${colour}_controller" >/dev/null
    x=$((x + 1))
done
ctl wait 10
x=38
for colour in white orange magenta yellow lime pink gray light_gray cyan purple blue brown green red black; do
    expect_state "$x" 64 31 "refinedstorage:${colour}_controller"
    x=$((x + 1))
done
ctl command "execute in minecraft:the_end run fill 38 64 31 54 74 31 minecraft:air" >/dev/null
ctl wait 8

# A fresh network on a white controller: controller - cable - grid, with a 1k
# storage block beside the controller to hold a deposit.
ctl command "execute in minecraft:the_end run setblock 40 64 31 refinedstorage:white_controller"
ctl command "execute in minecraft:the_end run setblock 41 64 31 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 42 64 31 refinedstorage:grid"
ctl command "execute in minecraft:the_end run setblock 40 64 32 refinedstorage:1k_storage_block"
ctl wait 12
net minecraft:the_end 40 64 31
expect_state 40 64 31 'refinedstorage:white_controller'
expect_info 42 64 31 "online (4 nodes, 1 controller, 0 drive, 1 grid, 1 storage block)"
# Its buffer is the base controller's: a full charge names the network's
# 1,000 FE capacity, and the white block's own energy_type reads back `on`.
expect_reply "refinedstorage energy 40 64 31 1000" "1000/1000 FE (was 0)"
ctl wait 2
expect_state 40 64 31 'energy_type=on'
ctl command "execute in minecraft:the_end run tp @s 38.5 64 31.5"
ctl look-at block 40 64 31 >/dev/null 2>&1 || true
ctl wait 2
shot dyed-controller
if [ "$SELFTEST" = dyedcontroller ]; then
    echo "(selftest: must fail) asserting the white controller's network stays offline"
    expect_info 42 64 31 "offline"
fi

# The menu of the white controller's network: online, and a deposit lists.
ctl command "execute in minecraft:the_end run tp @s 42.5 64 33.5"
ctl command "clear @s minecraft:emerald" >/dev/null
ctl give minecraft:emerald 2
ctl wait 4
open_menu 42 64 31 54
charge_net
ctl click-slot "$(inv_slot minecraft:emerald)" shift
ctl wait 8
charge_net
expect_slots '[{"slot":300,"item":"minecraft:emerald","count":2}]'
shot dyed-controller-grid
ctl close
ctl wait 4

# The controller is the network's buffer: breaking it takes the network offline
# while the storage block keeps the emeralds, and a re-placed white controller
# is that network's buffer again - the charge reads `was 0` on the new block
# entity, its 1,000 FE capacity, and its energy_type is read back from the block.
ctl command "execute in minecraft:the_end run setblock 40 64 31 minecraft:air"
ctl wait 10
expect_info 42 64 31 "offline (2 nodes, 0 controller, 0 drive, 1 grid)"
ctl command "execute in minecraft:the_end run setblock 40 64 31 refinedstorage:white_controller"
ctl wait 10
expect_reply "refinedstorage energy 40 64 31 1000" "1000/1000 FE (was 0)"
ctl wait 2
expect_state 40 64 31 'energy_type=on'
expect_info 42 64 31 "online (4 nodes, 1 controller, 0 drive, 1 grid, 1 storage block)"
open_menu 42 64 31 54
charge_net
expect_slots '[{"slot":300,"item":"minecraft:emerald","count":2}]'
ctl close
ctl wait 4

# The base controller is the differential: the same network shape answers the
# same charge and the same energy_type.
ctl command "execute in minecraft:the_end run setblock 46 64 31 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 47 64 31 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 48 64 31 refinedstorage:grid"
ctl command "execute in minecraft:the_end run setblock 46 64 32 refinedstorage:1k_storage_block"
ctl wait 12
net minecraft:the_end 46 64 31
expect_reply "refinedstorage energy 46 64 31 1000" "1000/1000 FE (was 0)"
ctl wait 2
expect_state 46 64 31 'energy_type=on'
expect_info 48 64 31 "online (4 nodes, 1 controller, 0 drive, 1 grid, 1 storage block)"

echo "== a dyed controller drops itself =="
ctl command "execute in minecraft:the_end run setblock 40 64 32 minecraft:air"
ctl command "gamemode survival"
ctl give minecraft:diamond_pickaxe 1
ctl wait 4
ctl select minecraft:diamond_pickaxe
ctl wait 6
ctl command "execute in minecraft:the_end run tp @s 40.5 64 33.5"
ctl wait 6
broken=$(ctl break 40 64 31) || fail "cannot break the white controller: $broken"
echo "  white controller drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:white_controller"] // 0')" -ge 1 ] \
    || fail "the white controller did not drop itself: $(echo "$broken" | jq -c '.drops')"
ctl command "gamemode creative"
ctl command "clear @s"
ctl command "execute in minecraft:the_end run fill 38 64 30 54 74 33 minecraft:air" >/dev/null
ctl wait 8

echo "== the dyed detectors: 15 ids, and a white detector reads its network =="
python3 "$PORT/tools/gen_dyed_detectors.py" --check || fail "the dyed detector content drifted from its generator"
# Upstream registers one detector block per dye (#refinedstorage:detectors
# names all 16; the base detector is light_blue's model, so the port carries 15
# more). The row proves each id is its own block; the network below proves they
# are the base detector's kind - same block entity, same tick, same saved
# configuration.
ctl command "execute in minecraft:the_end run tp @s 40.5 64 33.5"
ctl command "execute in minecraft:the_end run fill 38 63 30 54 63 33 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 38 64 30 54 74 33 minecraft:air" >/dev/null
x=38
for colour in white orange magenta yellow lime pink gray light_gray cyan purple blue brown green red black; do
    ctl command "execute in minecraft:the_end run setblock $x 64 31 refinedstorage:${colour}_detector[powered=false]" >/dev/null
    x=$((x + 1))
done
ctl wait 10
x=38
for colour in white orange magenta yellow lime pink gray light_gray cyan purple blue brown green red black; do
    expect_state "$x" 64 31 "refinedstorage:${colour}_detector"
    x=$((x + 1))
done
ctl command "execute in minecraft:the_end run fill 38 64 31 54 74 31 minecraft:air" >/dev/null
ctl wait 8

# A fresh network: controller - cable - white detector - drive - base detector,
# with a disk of five diamonds in the drive. The base detector is the
# differential: the same configuration on the same network answers the same.
ctl command "execute in minecraft:the_end run setblock 40 64 31 refinedstorage:controller"
ctl command "execute in minecraft:the_end run setblock 41 64 31 refinedstorage:cable"
ctl command "execute in minecraft:the_end run setblock 42 64 31 refinedstorage:white_detector[powered=false]"
ctl command "execute in minecraft:the_end run setblock 43 64 31 refinedstorage:disk_drive"
ctl command "execute in minecraft:the_end run setblock 44 64 31 refinedstorage:detector[powered=false]"
ctl wait 12
net minecraft:the_end 40 64 31
ctl command "execute in minecraft:the_end run data merge block 43 64 31 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[{id:\"minecraft:diamond\",count:5}]}}}]}" >/dev/null
ctl wait 8
charge_net
# Negative control: unconfigured, neither detector powers.
expect_state 42 64 31 "powered=false"
expect_state 44 64 31 "powered=false"
echo "  unconfigured dyed and base detectors: powered=false"
# ABOVE 4 with 5 diamonds: both power, and both info lines parse the same.
for pos in 42 44; do
    ctl command "execute in minecraft:the_end run data merge block $pos 64 31 {DetectorResource:\"minecraft:diamond\",DetectorAmount:4,DetectorMode:\"above\"}" >/dev/null
done
ctl wait 10
charge_net
expect_state 42 64 31 "powered=true"
expect_state 44 64 31 "powered=true"
echo "  white and base detector ABOVE 4 with 5 diamonds on the network: powered=true"
expect_reply "refinedstorage info 42 64 31" "minecraft:diamond 4 above, network 5, powered, fuzzy off, 2 FE/tick"
expect_reply "refinedstorage info 44 64 31" "minecraft:diamond 4 above, network 5, powered, fuzzy off, 2 FE/tick"
ctl look-at block 42 64 31 >/dev/null 2>&1 || true
ctl wait 2
shot dyed-detector
# Raise the threshold past the count: ABOVE 10 -> both unpowered.
for pos in 42 44; do
    ctl command "execute in minecraft:the_end run data merge block $pos 64 31 {DetectorResource:\"minecraft:diamond\",DetectorAmount:10,DetectorMode:\"above\"}" >/dev/null
done
ctl wait 10
charge_net
expect_state 42 64 31 "powered=false"
expect_state 44 64 31 "powered=false"
echo "  white and base detector ABOVE 10 with 5 diamonds on the network: powered=false"
ctl look-at block 42 64 31 >/dev/null 2>&1 || true
ctl wait 2
shot dyed-detector-unpowered
# Counterfactual: the run that asserts the ABOVE 10 detector still powers ends
# EXIT:1, so the comparison assertion can fail.
if [ "$SELFTEST" = dyeddetector ]; then
    echo "(selftest: must fail) asserting the ABOVE 10 detector still powers"
    expect_state 42 64 31 "powered=true"
fi
# The loot table: a survival break drops the detector itself.
ctl command "gamemode survival"
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 41.5 64 32.5"
ctl wait 6
broken=$(ctl break 42 64 31) || fail "cannot break the white detector: $broken"
echo "  white detector drops: $(echo "$broken" | jq -c '.drops')"
[ "$(echo "$broken" | jq -r '.drops["refinedstorage:white_detector"] // 0')" -ge 1 ] \
    || fail "the white detector did not drop itself: $(echo "$broken" | jq -c '.drops')"
ctl command "gamemode creative"
ctl command "clear @s"
ctl command "execute in minecraft:the_end run fill 38 64 30 54 74 33 minecraft:air" >/dev/null
ctl wait 8

echo "== the detector's direction: it joins on every side but its back =="
# Upstream's DetectorConnectionStrategy: addOutgoingConnections skips
# `myDirection.getOpposite()`, and canAcceptIncomingConnection refuses it too
# (`myDirection != incomingDirection.getOpposite()`). The face the `direction`
# property names - the face the plate and the directional model sit on - joins,
# its opposite (the back) refuses, and the other four join. The port joined
# every side until this slice (slice 19's deviation). Both rigs are
# controller - cable - DETECTOR - cable; the base detector is the differential.
ctl command "execute in minecraft:the_end run tp @s 37.5 64 35.5"
ctl command "execute in minecraft:the_end run fill 36 63 34 50 63 36 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 36 64 34 50 74 36 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 38 64 35 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 39 64 35 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 40 64 35 refinedstorage:white_detector[direction=east,powered=false,waterlogged=false]" >/dev/null
ctl command "execute in minecraft:the_end run setblock 41 64 35 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 64 35 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 45 64 35 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 46 64 35 refinedstorage:detector[direction=east,powered=false,waterlogged=false]" >/dev/null
ctl command "execute in minecraft:the_end run setblock 47 64 35 refinedstorage:cable" >/dev/null
ctl wait 10
net minecraft:the_end 38 64 35
charge_net
expect_state 40 64 35 "direction=east"
expect_state 40 64 35 "powered=false"
expect_state 46 64 35 "direction=east"
ctl look-at block 40 64 35 >/dev/null 2>&1 || true
ctl wait 2
shot detector-direction
# Pointing east: the west side (the back) refuses, the east side (the front)
# joins. Each cable's component is 2 nodes either way - a plain node made both 4.
expect_info 39 64 35 "2 nodes"
expect_info 41 64 35 "2 nodes"
expect_info 45 64 35 "2 nodes"
expect_info 47 64 35 "2 nodes"
echo "  white and base detector pointing east: the back side is a 2-node component and the front side too"
# Turn the white detector around: the west cable joins it now (3 nodes) and
# the east cable is alone (1). The base detector did not move.
ctl command "execute in minecraft:the_end run setblock 40 64 35 refinedstorage:white_detector[direction=west,powered=false,waterlogged=false]" >/dev/null
ctl wait 6
expect_info 39 64 35 "3 nodes"
expect_info 41 64 35 "1 nodes"
expect_info 45 64 35 "2 nodes"
echo "  pointing west: the west side joins (3 nodes) and the east side is alone (1), while the base detector still answers 2"
# Both jar states the detector has beside `powered` read back.
ctl command "execute in minecraft:the_end run setblock 40 64 35 refinedstorage:white_detector[direction=west,powered=false,waterlogged=true]" >/dev/null
ctl wait 4
expect_state 40 64 35 "waterlogged=true"
ctl command "execute in minecraft:the_end run setblock 40 64 35 refinedstorage:white_detector[direction=east,powered=false,waterlogged=false]" >/dev/null
ctl wait 4
# Counterfactual: the run that asserts the east cable still reached the whole
# network ends EXIT:1, so the direction assertion can fail (the pre-slice
# all-sides node reached it: 4 nodes).
if [ "$SELFTEST" = detectordirection ]; then
    echo "(selftest: must fail) asserting the east cable reached the detector and the network"
    expect_info 41 64 35 "4 nodes"
fi
echo "== the detector places against the clicked face and points at it =="
ctl command "execute in minecraft:the_end run setblock 43 64 36 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 43.5 64 34.5" >/dev/null
ctl wait 4
ctl give refinedstorage:detector 1 >/dev/null
ctl wait 4
ctl select refinedstorage:detector >/dev/null 2>&1 || true
ctl wait 2
ctl interact 43 64 36 north
ctl wait 6
expect_state 43 64 35 "direction=south"
echo "  the placed detector points at the clicked block (clicked north, direction=south)"
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run fill 36 64 34 50 74 36 minecraft:air" >/dev/null
ctl wait 6

echo "== the detector's redstone signal: powered drives dust, a lamp and a comparator =="
# Slice 19's deviation 3: the `powered` state existed but was not wired into
# redstone. Upstream `DetectorBlock` overrides `isSignalSource` (always true)
# and `getSignal` (15 while POWERED; `getDirectSignal` is not overridden), so
# dust beside it connects and takes 15, and a comparator reads the same.
# The rig is a straight line detector - dust - lamp (a wire in a line fills
# its opposite side in, so the lamp is powered) plus a comparator beside the
# detector, facing it, with its own readout dust in front.
ctl command "execute in minecraft:the_end run tp @s 60.5 64 42.5" >/dev/null
ctl command "execute in minecraft:the_end run fill 58 63 38 70 63 42 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 58 64 38 70 74 42 minecraft:air" >/dev/null
ctl wait 8
ctl command "execute in minecraft:the_end run setblock 60 64 40 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 61 64 40 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 62 64 40 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 63 64 40 refinedstorage:detector[direction=north,powered=false,waterlogged=false]" >/dev/null
ctl command "execute in minecraft:the_end run setblock 64 64 40 minecraft:redstone_wire" >/dev/null
ctl command "execute in minecraft:the_end run setblock 65 64 40 minecraft:redstone_lamp" >/dev/null
ctl command "execute in minecraft:the_end run setblock 63 64 39 minecraft:comparator[facing=south]" >/dev/null
ctl command "execute in minecraft:the_end run setblock 63 64 38 minecraft:redstone_wire" >/dev/null
ctl wait 10
net minecraft:the_end 60 64 40
ctl command "execute in minecraft:the_end run data merge block 62 64 40 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[{id:\"minecraft:diamond\",count:5}]}}}]}" >/dev/null
ctl wait 8
charge_net
# ABOVE 4 over five diamonds: the detector powers, the dust takes 15, the
# lamp lights and the comparator answers the same 15.
ctl command "execute in minecraft:the_end run data merge block 63 64 40 {DetectorResource:\"minecraft:diamond\",DetectorAmount:4,DetectorMode:\"above\"}" >/dev/null
ctl wait 10
charge_net
expect_state 63 64 40 "powered=true"
expect_state 64 64 40 "power=15"
expect_state 65 64 40 "lit=true"
expect_state 63 64 39 "powered=true"
expect_state 63 64 38 "power=15"
ctl look-at block 63 64 40 >/dev/null 2>&1 || true
ctl wait 2
shot detector-signal
echo "  ABOVE 4 (5 diamonds): detector powered, dust 15, lamp lit, comparator 15"
# ABOVE 10: the detector is unpowered, so the dust falls to 0, the comparator
# to 0 and the lamp goes dark after its four-tick delay.
ctl command "execute in minecraft:the_end run data merge block 63 64 40 {DetectorResource:\"minecraft:diamond\",DetectorAmount:10,DetectorMode:\"above\"}" >/dev/null
ctl wait 12
charge_net
expect_state 63 64 40 "powered=false"
expect_state 64 64 40 "power=0"
expect_state 65 64 40 "lit=false"
expect_state 63 64 39 "powered=false"
expect_state 63 64 38 "power=0"
ctl look-at block 63 64 40 >/dev/null 2>&1 || true
ctl wait 2
shot detector-signal-unpowered
echo "  ABOVE 10 (5 diamonds): detector unpowered, dust 0, lamp dark, comparator 0"
# Counterfactual: the run that asserts the ABOVE 10 detector still lit the
# lamp ends EXIT:1, so the redstone assertion can fail.
if [ "$SELFTEST" = detectorsignal ]; then
    echo "(selftest: must fail) asserting the ABOVE 10 detector still lit the lamp"
    expect_state 65 64 40 "lit=true"
fi
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run fill 58 64 38 70 74 42 minecraft:air" >/dev/null
ctl wait 6

echo "== the detector's menu: the filter slot, the amount field and the mode button =="
# Slice 19's deviation 1: the detector had no menu, so its resource/amount/mode
# were seeded by `data merge block`. Upstream's `DetectorContainerMenu` /
# `DetectorScreen` is a one-slot filter menu (its resource container) with the
# mode side button and the amount screen's field and increments. The pin draws
# it as a mod menu: the clicks reach its controls through the stamped
# `screen_click` -> `menu_button` path (as ironfurnaces' settings panel does).
ctl command "execute in minecraft:the_end run tp @s 59.5 64 49.5" >/dev/null
ctl command "execute in minecraft:the_end run fill 56 63 44 72 63 50 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 56 64 44 72 74 50 minecraft:air" >/dev/null
ctl wait 8
ctl command "execute in minecraft:the_end run setblock 56 64 46 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 57 64 46 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 58 64 46 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 59 64 46 refinedstorage:detector[direction=north,powered=false,waterlogged=false]" >/dev/null
ctl command "execute in minecraft:the_end run setblock 60 64 46 minecraft:redstone_wire" >/dev/null
ctl command "execute in minecraft:the_end run setblock 61 64 46 minecraft:redstone_lamp" >/dev/null
ctl wait 10
net minecraft:the_end 56 64 46
ctl command "execute in minecraft:the_end run data merge block 58 64 46 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[{id:\"minecraft:diamond\",count:5}]}}}]}" >/dev/null
ctl wait 8
charge_net
# The saved mode starts UNDER 4; the filter slot is empty, so no resource is
# configured yet (the pre-menu seeding shape).
ctl command "execute in minecraft:the_end run data merge block 59 64 46 {DetectorAmount:4,DetectorMode:\"under\"}" >/dev/null
ctl wait 6
charge_net
expect_state 59 64 46 "powered=false"
expect_reply "refinedstorage info 59 64 46" "none 4 under, network 0, unpowered"
echo "  an empty filter slot: no configured resource, unpowered"
# The panel origin is what `click-at` needs: the game centres the 176x133 panel.
MOX=0
MOY=0
menu_origin() {
    local ui w h
    ui=$(ctl ui)
    w=$(jq -r '.gui_size[0] | floor' <<<"$ui")
    h=$(jq -r '.gui_size[1] | floor' <<<"$ui")
    case "$w$h" in ''|*[!0-9]*) fail "no GUI size to place the detector panel: $ui" ;; esac
    MOX=$(( (w - 176) / 2 ))
    MOY=$(( (h - 133) / 2 ))
}
# Every control's centre is `runtime::DETECTOR_CONTROL_RECTS` (the port's own
# layout, unit-tested there): mode (63,24), field (63,44), set (117,44), then the
# six increments at y=63: +1 (16), +10 (34), +64 (52), -1 (70), -10 (88), -64 (106).
click_control() { # click_control PANEL_X PANEL_Y
    ctl click-at $(( MOX + $1 )) $(( MOY + $2 )) >/dev/null \
        || fail "clicking the detector control at $1,$2 did not send a menu button"
    ctl wait 6
}
# The menu opens on the detector's one container slot from either hand: the
# empty-hand use (upstream's `useWithoutItem`) and the held-item one.
ctl command "clear @s" >/dev/null
ctl wait 4
open_menu 59 64 46 1
ctl close
ctl wait 4
ctl give minecraft:diamond 1 >/dev/null
ctl select minecraft:diamond >/dev/null
ctl wait 4
open_menu 59 64 46 1
charge_net
menu_origin
diamond_slot=$(inv_slot minecraft:diamond)
[ -n "$diamond_slot" ] || fail "no diamond stack in the detector menu's player inventory"
ctl click-slot "$diamond_slot"
ctl wait 2
charge_net
ctl click-slot 300
ctl wait 8
charge_net
[ "$(ctl container 59 64 46 | jq -r '.slots[0].item // "empty"')" = "minecraft:diamond" ] \
    || fail "the filter slot did not take the diamond: $(ctl container 59 64 46 | jq -c '.slots')"
expect_reply "refinedstorage info 59 64 46" "minecraft:diamond 4 under, network 5, unpowered"
echo "  the filter slot holds the diamond: the detector's resource is minecraft:diamond"
# The mode button cycles UNDER -> EQUAL -> ABOVE -> UNDER; the lamp beside the
# detector is the differential: 5 > 4 only under ABOVE.
click_control 63 24
charge_net
expect_reply "refinedstorage info 59 64 46" "minecraft:diamond 4 equal, network 5, unpowered"
expect_state 61 64 46 "lit=false"
echo "  mode under -> equal: 5 == 4 is false, so unpowered and the lamp is dark"
click_control 63 24
charge_net
expect_reply "refinedstorage info 59 64 46" "minecraft:diamond 4 above, network 5, powered"
expect_state 61 64 46 "lit=true"
echo "  mode equal -> above: 5 > 4, so powered and the lamp lights"
shot detector-menu
click_control 63 24
charge_net
expect_reply "refinedstorage info 59 64 46" "minecraft:diamond 4 under, network 5, unpowered"
expect_state 61 64 46 "lit=false"
echo "  mode above -> under: 5 < 4 is false, so unpowered and the lamp is dark again"
# The amount field: click to focus (it takes the current amount), backspace it
# away, type 10 with the socket's characters and commit with Set (the button id
# carries the value: a menu button is one int).
click_control 63 44
ctl key backspace tap
ctl wait 2
ctl type 10
ctl wait 2
click_control 117 44
charge_net
expect_reply "refinedstorage info 59 64 46" "minecraft:diamond 10 under, network 5, powered"
echo "  the amount field typed and committed: threshold 10"
# The increments: +10, -10, -64 (stops at 0).
click_control 34 63
charge_net
expect_reply "refinedstorage info 59 64 46" "minecraft:diamond 20 under"
click_control 88 63
charge_net
expect_reply "refinedstorage info 59 64 46" "minecraft:diamond 10 under"
click_control 106 63
charge_net
expect_reply "refinedstorage info 59 64 46" "minecraft:diamond 0 under, network 5, unpowered"
echo "  increments +10, -10, -64: 10 -> 20 -> 10 -> 0"
shot detector-menu-amount
if [ "$SELFTEST" = detectormenu ]; then
    echo "(selftest: must fail) asserting the filter slot refused the diamond"
    refused=$(ctl container 59 64 46 | jq -r '.slots[0].item // "empty"')
    [ "$refused" = "empty" ] || fail "the filter slot refused the diamond"
fi
ctl close
ctl wait 4
ctl command "execute in minecraft:the_end run fill 56 64 44 72 74 50 minecraft:air" >/dev/null
ctl wait 6

echo "== the detector's fuzzy mode: the exact resource by default, the item id when toggled =="
# Slice 39's coverage row left the fuzzy toggle `not ported`, and the detector
# matched the id part only. Upstream's `DetectorScreen` has a
# `FuzzyModeSideButtonWidget` over the menu's FUZZY_MODE property, and
# `DetectorBlockEntity.initialize` swaps `DetectorAmountStrategyImpl` (the exact
# resource key) for `FuzzyDetectorAmountStrategy` (every resource of the same
# item, summed). The rig: a network holding one diamond sword with damage 5,
# and the detector's filter slot holding a plain diamond sword (damage 0).
ctl command "execute in minecraft:the_end run tp @s 56.5 64 49.5" >/dev/null
ctl command "execute in minecraft:the_end run fill 56 63 44 72 63 50 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 56 64 44 72 74 50 minecraft:air" >/dev/null
ctl wait 8
ctl command "execute in minecraft:the_end run setblock 56 64 46 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 57 64 46 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 58 64 46 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 59 64 46 refinedstorage:detector[direction=north,powered=false,waterlogged=false]" >/dev/null
# The grid sits south of the controller, out of the line the detector is clicked
# from (the player stands east of the detector later).
ctl command "execute in minecraft:the_end run setblock 56 64 47 refinedstorage:grid" >/dev/null
ctl wait 10
net minecraft:the_end 56 64 46
charge_net
ctl command "execute in minecraft:the_end run data merge block 58 64 46 {Items:[{Slot:0b,id:\"refinedstorage:1k_storage_disk\",count:1,components:{\"refinedstorage:storage\":{capacity:1024,stacks:[]}}}]}" >/dev/null
ctl wait 8
charge_net
# The damaged sword enters the network through the grid's menu (the game's own
# stack path, so its damage component is the game's, not a guessed SNBT).
ctl command "give @s minecraft:diamond_sword[minecraft:damage=5] 1" >/dev/null
ctl wait 4
open_menu 56 64 47 54
slot=$(inv_slot minecraft:diamond_sword)
[ -n "$slot" ] || fail "the damaged sword was not given: $(ctl inventory | jq -c '[.hotbar[],.main[]]|map(select(.item!=null))')"
charge_net
ctl click-slot "$slot" shift
ctl wait 8
charge_net
ctl close
ctl wait 4
charge_net
expect_info 56 64 46 "1 disks, 1 items"
# The detector's own config is ABOVE 0, then the plain sword into its filter slot.
ctl command "execute in minecraft:the_end run data merge block 59 64 46 {DetectorAmount:0,DetectorMode:\"above\"}" >/dev/null
ctl wait 6
ctl command "execute in minecraft:the_end run tp @s 62.5 64 49.5" >/dev/null
ctl wait 4
ctl give minecraft:diamond_sword 1 >/dev/null
ctl select minecraft:diamond_sword >/dev/null
ctl wait 4
open_menu 59 64 46 1
charge_net
menu_origin
slot=$(inv_slot minecraft:diamond_sword)
[ -n "$slot" ] || fail "no plain diamond sword in the detector menu's inventory"
ctl click-slot "$slot"
ctl wait 2
ctl click-slot 300
ctl wait 8
charge_net
# Fuzzy off (upstream's default): the plain sword is not the damage-5 resource.
expect_reply "refinedstorage info 59 64 46" "0 above, network 0, unpowered, fuzzy off"
expect_state 59 64 46 "powered=false"
echo "  fuzzy off: the plain sword does not see the damage-5 sword (network 0)"
# The fuzzy button (its rect centre is 151,24): the same network now counts the id.
click_control 151 24
charge_net
expect_reply "refinedstorage info 59 64 46" "0 above, network 1, powered, fuzzy on"
expect_state 59 64 46 "powered=true"
echo "  fuzzy on: the same filter counts the item id (network 1, powered under ABOVE 0)"
shot detector-fuzzy
# And back off: the readout returns to 0.
click_control 151 24
charge_net
expect_reply "refinedstorage info 59 64 46" "0 above, network 0, unpowered, fuzzy off"
echo "  fuzzy off again: the readout is back to network 0"
if [ "$SELFTEST" = fuzzydetector ]; then
    echo "(selftest: must fail) asserting the fuzzy-off readout was 1"
    expect_reply "refinedstorage info 59 64 46" "network 1"
fi
ctl close
ctl wait 4
ctl command "execute in minecraft:the_end run fill 56 64 44 72 74 50 minecraft:air" >/dev/null
ctl wait 6

echo "== the drive's and grid's comparator output: disk fullness as a redstone signal =="
# Slice 48 (gap 11): a comparator beside the drive reads how full its disks are,
# and one beside the grid its network view's fullness. The rig is a network of a
# controller, a cable, a drive and a grid, with one comparator on the drive's
# north side and one on the grid's east side, each with its own readout dust -
# the two dust lines are kept apart so they cannot join into one wire.
ctl command "execute in minecraft:the_end run tp @s 100.5 88 104.5" >/dev/null
ctl command "execute in minecraft:the_end run fill 96 87 96 108 87 108 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 96 88 96 108 92 108 minecraft:air" >/dev/null
ctl wait 8
ctl command "execute in minecraft:the_end run setblock 100 88 100 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 101 88 100 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 100 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 103 88 100 refinedstorage:grid" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 99 minecraft:comparator[facing=south]" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 98 minecraft:redstone_wire" >/dev/null
ctl command "execute in minecraft:the_end run setblock 104 88 100 minecraft:comparator[facing=west]" >/dev/null
ctl command "execute in minecraft:the_end run setblock 105 88 100 minecraft:redstone_wire" >/dev/null
ctl wait 10
net minecraft:the_end 100 88 100
charge_net
# An empty drive holds nothing: both comparators read 0.
expect_state 102 88 99 "powered=false"
expect_state 102 88 98 "power=0"
expect_state 104 88 100 "powered=false"
expect_state 105 88 100 "power=0"
echo "  empty drive and grid: comparator 0"
# Half a 1k disk (512 of 1,024): vanilla's container formula gives
# 1 + floor(0.5 * 14) = 8, and the grid sees the same one-disk network.
fill_drive 102 88 100 refinedstorage:1k_storage_disk 1024 512
charge_net
ctl wait 6
expect_state 102 88 99 "powered=true"
expect_state 102 88 98 "power=8"
expect_state 104 88 100 "powered=true"
expect_state 105 88 100 "power=8"
echo "  half-seeded 1k disk: drive 8, grid 8"
ctl look-at block 102 88 100 >/dev/null 2>&1 || true
ctl wait 2
shot drive-comparator
# A full 1k disk reads the top of the range on both.
fill_drive 102 88 100 refinedstorage:1k_storage_disk 1024 1024
charge_net
ctl wait 6
expect_state 102 88 98 "power=15"
expect_state 105 88 100 "power=15"
echo "  full 1k disk: drive 15, grid 15"
# The creative disk has no ceiling: it always reads 15.
fill_drive 102 88 100 refinedstorage:creative_storage_disk 0 65536
charge_net
ctl wait 6
expect_state 102 88 98 "power=15"
expect_state 105 88 100 "power=15"
echo "  creative disk: drive 15, grid 15"
# Counterfactual: the old no-comparator answer (0) on a half-seeded drive
# fails now that the drive answers its fullness.
if [ "$SELFTEST" = drivecomparator ]; then
    fill_drive 102 88 100 refinedstorage:1k_storage_disk 1024 512
    charge_net
    ctl wait 6
    echo "(selftest: must fail) asserting the half-seeded drive reads 0"
    expect_state 102 88 98 "power=0"
fi
ctl command "execute in minecraft:the_end run fill 96 88 96 108 92 108 minecraft:air" >/dev/null
ctl wait 6

echo "== the drive's redstone mode: HIGH and LOW gate the drive's work =="
# Slice 49 (gap 11, the input half): upstream's `RedstoneMode` (IGNORE, HIGH,
# LOW) sits on the network block entity and gates `calculateActive`, so a drive
# in the wrong mode for its input does no work: its disks stop mirroring and
# every grid of the network lists nothing (the comparator reads 0). The rig is
# the comparator phase's network plus a two-wire dust line on the drive's south
# side, fed by a redstone block that is placed and removed - the line's own
# power is asserted each time, so the drive's input is parsed, not assumed.
ctl command "execute in minecraft:the_end run tp @s 100.5 88 104.5" >/dev/null
ctl command "execute in minecraft:the_end run fill 96 87 96 108 87 108 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 96 88 96 108 92 108 minecraft:air" >/dev/null
ctl wait 8
ctl command "execute in minecraft:the_end run setblock 100 88 100 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 101 88 100 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 100 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 103 88 100 refinedstorage:grid" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 99 minecraft:comparator[facing=south]" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 98 minecraft:redstone_wire" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 101 minecraft:redstone_wire" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 102 minecraft:redstone_wire" >/dev/null
ctl wait 10
net minecraft:the_end 100 88 100
charge_net
fill_drive 102 88 100 refinedstorage:1k_storage_disk 1024 512
charge_net
ctl wait 6
# Default IGNORE: the drive works with no input, and the disk is listed.
expect_state 102 88 98 "power=8"
ctl tp 103.5 88 102.5
open_menu 103 88 100 54
[ "$(view_len)" = 1 ] || fail "the IGNORE-mode drive's disk is not listed: $(view)"
ctl close
ctl wait 4
echo "  ignore, unpowered: the half disk lists and its comparator reads 8"
# HIGH with no redstone: the drive does no work, so the view empties and the
# comparator falls to 0.
expect_reply "refinedstorage drive 102 88 100 redstone high" "redstone high"
charge_net
ctl wait 6
expect_state 102 88 99 "powered=false"
expect_state 102 88 98 "power=0"
open_menu 103 88 100 54
[ "$(view_len)" = 0 ] || fail "the HIGH-mode drive still listed with no redstone: $(view)"
ctl close
ctl wait 4
echo "  high, unpowered: the disks stopped mirroring (view empty, comparator 0)"
# The powered dust line restores it: the redstone block feeds the far wire 15,
# the near wire 14, and the drive reads the near wire.
ctl command "execute in minecraft:the_end run setblock 102 88 103 minecraft:redstone_block" >/dev/null
ctl wait 6
expect_state 102 88 102 "power=15"
expect_state 102 88 101 "power=14"
charge_net
ctl wait 6
expect_state 102 88 99 "powered=true"
expect_state 102 88 98 "power=8"
open_menu 103 88 100 54
[ "$(view_len)" = 1 ] || fail "the powered HIGH-mode drive did not list: $(view)"
shot drive-redstone
ctl close
ctl wait 4
echo "  high, powered: the line powers the drive (15 -> 14) and it works again"
# LOW is the inverse on the same line: powered blocks, unpowered works.
expect_reply "refinedstorage drive 102 88 100 redstone low" "redstone low"
charge_net
ctl wait 6
expect_state 102 88 98 "power=0"
open_menu 103 88 100 54
[ "$(view_len)" = 0 ] || fail "the LOW-mode drive listed while powered: $(view)"
ctl close
ctl wait 4
echo "  low, powered: the inverse on the same line (view empty, comparator 0)"
ctl command "execute in minecraft:the_end run setblock 102 88 103 minecraft:air" >/dev/null
ctl wait 6
charge_net
ctl wait 6
expect_state 102 88 98 "power=8"
open_menu 103 88 100 54
[ "$(view_len)" = 1 ] || fail "the unpowered LOW-mode drive did not list: $(view)"
ctl close
ctl wait 4
echo "  low, unpowered: it works"
# IGNORE works in both input states.
expect_reply "refinedstorage drive 102 88 100 redstone ignore" "redstone ignore"
charge_net
ctl wait 6
expect_state 102 88 98 "power=8"
ctl command "execute in minecraft:the_end run setblock 102 88 103 minecraft:redstone_block" >/dev/null
ctl wait 6
charge_net
ctl wait 6
expect_state 102 88 98 "power=8"
open_menu 103 88 100 54
[ "$(view_len)" = 1 ] || fail "the IGNORE-mode drive did not list while powered: $(view)"
ctl close
ctl wait 4
echo "  ignore: works powered and unpowered"
# Counterfactual: the pre-slice answer (a drive with no redstone gate) fails
# now that HIGH blocks an unpowered drive.
ctl command "execute in minecraft:the_end run setblock 102 88 103 minecraft:air" >/dev/null
expect_reply "refinedstorage drive 102 88 100 redstone high" "redstone high"
ctl wait 6
if [ "$SELFTEST" = driveredstone ]; then
    charge_net
    open_menu 103 88 100 54
    echo "(selftest: must fail) asserting the HIGH-mode drive still listed its disk with no redstone"
    [ "$(view_len)" = 1 ] || fail "the HIGH-mode drive stopped listing its disk with no redstone"
fi
ctl command "execute in minecraft:the_end run fill 96 88 96 108 92 108 minecraft:air" >/dev/null
ctl wait 6

echo "== the grid's redstone mode: HIGH and LOW gate the grid's work =="
# Slice 50 (gap 11, on the grid): upstream's `RedstoneMode` (IGNORE, HIGH, LOW)
# sits on every network block entity and gates `calculateActive`; an inactive
# grid lists nothing, refuses deposits and answers its comparator 0. The rig is
# the comparator phase's network plus a two-wire dust line on the grid's north
# side, fed by a redstone block that is placed and removed - the line's own
# power is asserted each time, so the grid's input is parsed, not assumed.
ctl command "execute in minecraft:the_end run tp @s 104.5 88 102.5" >/dev/null
ctl command "execute in minecraft:the_end run fill 96 87 96 108 87 108 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 96 88 96 108 92 108 minecraft:air" >/dev/null
ctl wait 8
ctl command "execute in minecraft:the_end run setblock 100 88 100 refinedstorage:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 101 88 100 refinedstorage:cable" >/dev/null
ctl command "execute in minecraft:the_end run setblock 102 88 100 refinedstorage:disk_drive" >/dev/null
ctl command "execute in minecraft:the_end run setblock 103 88 100 refinedstorage:grid" >/dev/null
ctl command "execute in minecraft:the_end run setblock 104 88 100 minecraft:comparator[facing=west]" >/dev/null
ctl command "execute in minecraft:the_end run setblock 105 88 100 minecraft:redstone_wire" >/dev/null
ctl command "execute in minecraft:the_end run setblock 103 88 101 minecraft:redstone_wire" >/dev/null
ctl command "execute in minecraft:the_end run setblock 103 88 102 minecraft:redstone_wire" >/dev/null
ctl wait 10
net minecraft:the_end 100 88 100
charge_net
fill_drive 102 88 100 refinedstorage:1k_storage_disk 1024 512
charge_net
ctl wait 6
# Default IGNORE: the grid works with no input, lists the disk, and its
# comparator dust reads 8 while the input dust is unpowered.
expect_state 103 88 101 "power=0"
expect_state 105 88 100 "power=8"
open_menu 103 88 100 54
[ "$(view_len)" = 1 ] || fail "the IGNORE-mode grid listed nothing: $(view)"
ctl close
ctl wait 4
echo "  ignore, unpowered: the half disk lists and the comparator dust reads 8"
# HIGH with no redstone: the grid does no work, so the view empties and its
# comparator dust falls to 0.
expect_reply "refinedstorage grid 103 88 100 redstone high" "redstone high"
charge_net
ctl wait 6
expect_state 103 88 101 "power=0"
expect_state 103 88 100 "active=false"
expect_state 105 88 100 "power=0"
open_menu 103 88 100 54
[ "$(view_len)" = 0 ] || fail "the HIGH-mode grid still listed with no redstone: $(view)"
ctl close
ctl wait 4
echo "  high, unpowered: the grid stopped working (view empty, dust 0)"
# The powered dust line restores it: the redstone block feeds the far wire 15,
# the near wire 14, and the grid reads the near wire.
ctl command "execute in minecraft:the_end run setblock 103 88 103 minecraft:redstone_block" >/dev/null
ctl wait 6
expect_state 103 88 102 "power=15"
expect_state 103 88 101 "power=14"
charge_net
ctl wait 6
expect_state 103 88 100 "active=true"
expect_state 105 88 100 "power=8"
open_menu 103 88 100 54
[ "$(view_len)" = 1 ] || fail "the powered HIGH-mode grid did not list: $(view)"
shot grid-redstone
ctl close
ctl wait 4
echo "  high, powered: the line powers the grid (15 -> 14) and it works again"
# LOW is the inverse on the same line: powered blocks, unpowered works.
expect_reply "refinedstorage grid 103 88 100 redstone low" "redstone low"
charge_net
ctl wait 6
expect_state 105 88 100 "power=0"
open_menu 103 88 100 54
[ "$(view_len)" = 0 ] || fail "the LOW-mode grid listed while powered: $(view)"
ctl close
ctl wait 4
echo "  low, powered: the inverse on the same line (view empty, dust 0)"
ctl command "execute in minecraft:the_end run setblock 103 88 103 minecraft:air" >/dev/null
ctl wait 6
charge_net
ctl wait 6
expect_state 105 88 100 "power=8"
open_menu 103 88 100 54
[ "$(view_len)" = 1 ] || fail "the unpowered LOW-mode grid did not list: $(view)"
ctl close
ctl wait 4
echo "  low, unpowered: it works"
# IGNORE works in both input states.
expect_reply "refinedstorage grid 103 88 100 redstone ignore" "redstone ignore"
charge_net
ctl wait 6
open_menu 103 88 100 54
[ "$(view_len)" = 1 ] || fail "the IGNORE-mode grid did not list while unpowered: $(view)"
ctl close
ctl command "execute in minecraft:the_end run setblock 103 88 103 minecraft:redstone_block" >/dev/null
ctl wait 6
charge_net
ctl wait 6
open_menu 103 88 100 54
[ "$(view_len)" = 1 ] || fail "the IGNORE-mode grid did not list while powered: $(view)"
ctl close
ctl wait 4
echo "  ignore: works powered and unpowered"
expect_reply "refinedstorage grid 103 88 100 redstone sideways" "Unknown redstone mode sideways"
# Counterfactual: the pre-slice answer (a grid with no redstone gate) fails
# now that HIGH blocks an unpowered grid.
ctl command "execute in minecraft:the_end run setblock 103 88 103 minecraft:air" >/dev/null
expect_reply "refinedstorage grid 103 88 100 redstone high" "redstone high"
ctl wait 6
if [ "$SELFTEST" = gridredstone ]; then
    charge_net
    open_menu 103 88 100 54
    echo "(selftest: must fail) asserting the HIGH-mode grid still opened its view with no redstone"
    [ "$(view_len)" = 1 ] || fail "the HIGH-mode grid stopped listing its disk with no redstone"
fi
ctl command "execute in minecraft:the_end run fill 96 88 96 108 92 108 minecraft:air" >/dev/null
ctl wait 6

echo "PASS: the wireless transmitter joined its network through the facing side only (offline facing away, active facing the cable), /refinedstorage info named it and its range 16 blocks, a use 2.5 blocks away and one exactly 16 blocks away were accepted, 17 blocks away was refused naming the distance, an offline transmitter refused and a position without one answered so, a use from the End against the overworld transmitter was refused as a different dimension while the same command under execute in was accepted, the item placed against the clicked face and the block dropped itself, every carried recipe crafts in game with its declared output and count (147 now, each with its wrong-ingredient control), the machine casing places, reads back and drops itself, the wireless grid is unbound until it is used on a transmitter and then names it (dimension and position in its own component), a use inside the range opens the network's 9x6 view with 54 slots, a shift-click in the player inventory deposits 5 diamonds on the network and a shift-click on the view withdraws them back, 17 blocks out is refused naming the distance while 16 blocks out opens the view, the same item and binding is refused as a different dimension from the overworld and accepted in the End, the refinedstorage:wireless advancement is not granted by a transmitter alone and is granted by the grid and a transmitter together, two networks in one dimension each listed their own 3 gold while the other network held 3 too, two grids on one network never offered the same items twice, the cable follows its neighbours and the grid is active with a controller, the disk went into the drive and the grid listed what was deposited through its menu, the search filtered it, a shift-click withdrew the diamonds, breaking the controller took the network offline and putting it back restored the disk's gold, a network without a drive listed nothing, a stick did not enter the drive, a vanilla barrel is not a network block, a range upgrade in the transmitter's own upgrade slot raised its range to 24 blocks so the same 17.0-block use was accepted and the wireless grid opened its view naming 24 blocks, the transmitter's four-slot menu showed the upgrade and refused a diamond, a creative range upgrade gave unlimited range (70.5 blocks out accepted, another dimension still refused), the importer turned on its network moved 3 items in 20 ticks without an upgrade and emptied its source in one pass with a stack upgrade (64 in 20 ticks), four speed upgrades made the same 20 ticks move a stack and /refinedstorage info named the upgrade counts and the work interval (9 ticks down to 1), its filter blocked the resource it names while an empty filter imported everything, the exporter moved exactly the 4 gold its filter names into the chest it faces and an exporter with no filter moved nothing, a machine menu showed its 13 slots and its upgrade row refused a diamond, both machine items were given and read back, both machine blocks dropped themselves, the wireless grid's own 1,000 FE buffer fell by exactly 5 on the open, 5 on a deposit and 5 on a withdrawal with no drift over ticks, and at 0 item FE the same deposit was refused for the item's energy while the network stayed online and still printed its own energy line, a survival break of the importer carried its four speed upgrades, its stack upgrade and its dirt filter entry on the item with none of them spilled beside it and the re-placed machine listed every slot where it was, a broken transmitter's four range upgrades travelled the same way, a 4k disk cut a saved 5,000-item component to its own 4,096 and refused the 4,097th item deposited through the grid while its total stayed 4,096 over a 20-tick window, a 16k disk held 16,384 and a 64k disk 65,536, the creative disk took the same 1-item deposit the full 64k disk refused and kept ingesting past 65,536 with its readout saying unlimited, a 4k disk holding 4,096 cobblestone and a 16k storage part made a 16k disk in a crafting table with the 4k disk's contents and the destination's 16,384-item room, the 4k disk was consumed and its own 4k part came back in the cell it left, the crafted disk read 4096/16384 items in the drive and the network totalled 4,096, and the 1k disk's 3 gold and a 4k disk's 4,096 items both kept their contents across a relaunch, placing one of a stack of two payload importers left one item in the hand still carrying its own payload and each placement made a machine with all six slots where they were, a creative break spilled all five slot items on the ground, dropped no machine item and left no importer behind, and /refinedstorage charge and /refinedstorage energy were refused for a level-0 LAN guest that ran the mod's own level-0 info command first, without moving either buffer, while the owner's charge worked and a stick was refused as not a grid with no energy component written, an external storage facing a chest with 8 stones made a grid list them next to an empty disk, a 5-gold deposit through the grid landed in that chest and a withdrawal took it back out, and removing the block or its faced chest dropped exactly the chest's remaining stock from the network while a fresh chest restored all 8, an interface with a diamond in its filter moved the five diamonds from the disk into its nine-slot buffer in one work tick and a hopper beneath the interface listed all five through the ITEMS capability, an unconfigured interface moved nothing, breaking the interface stopped the transfer while a freshly seeded disk kept its five, and re-placing it without a filter still moved nothing, a relay bridging two networks in one block passed the input disk's 8 items to the output network while the output disk stayed empty, a withdrawal through the output grid took the 3 gold from the input disk and a deposit returned them there, turning pass-storage off or breaking the relay made the output network total 0 while the input kept its 8, an unconfigured detector read powered=false, one configured ABOVE 4 over five diamonds read powered=true and its parsed info line named minecraft:diamond 4 above network 5 powered 2 FE/tick, raising it to ABOVE 10 made it powered=false and EQUAL 5 powered while UNDER 5 did not, an unconfigured storage monitor read none 0, one configured for gold read its parsed 3 on the network at 4 FE/tick through the repaired /refinedstorage monitor command, that command's insert 5 parsed inserted 5 minecraft:gold_ingot and raised the readout to 8, extract took all 8 back to 0, and extract one took exactly one of a fresh two, and the review fix: a level-0 LAN guest ran the bare monitor and relay readouts but monitor extract, monitor insert, a relay toggle and a grid search clear were refused for it with the network total, the monitor readout, the relay property, the grid view and its own gold unchanged, while the operator relay toggle and search clear worked, and the portable grid: its 9x6 item menu took a disk into slot 300 and listed its 3 gold deposited and withdrawn through the view at exactly 5 FE per open, insert and extract, a deposit at 0 item FE was refused without moving anything, the block form opened the same view with the disk and the charge the item carried (its open paying 5), a creative placement stripped the payload so the same item made an empty grid, and a survival break dropped the grid with its disk on the item (nothing spilled) whose re-place restored the view, and the crafting grid: its 9x6 menu showed a 3x3 matrix, a result slot and a 44-entry network view, 2 strings and a slime ball in the matrix matched refinedstorage:processor_binding x8, the plain take put 8 bindings in the inventory while the network total fell by exactly the 3 ingredients and the matrix kept its template cells, a shift-click crafted again as the cells paid, the view listed the network's diamond and a deposit through it raised the total, and a stick in the matrix matched no recipe, and the pattern grid: its 9x6 menu showed a 3x3 matrix, a result slot, a pattern input and output and a 42-entry network view, 2 strings and a slime ball in the matrix matched refinedstorage:processor_binding x8, a blank pattern in the input was encoded into the output (read back as minecraft:string x1, minecraft:slime_ball x1, minecraft:string x1 -> refinedstorage:processor_binding x8) and consumed, the encoded pattern was taken back into the inventory with the matrix kept, a wrong ingredient encoded nothing new, and a deposit through its view raised the network total, and the pattern grid's processing type: the command read crafting, wrote processing and read it back, the menu switched to nine input cells, nine output cells, a pattern input and output and a 34-entry view, 8 strings and 1 slime ball in the inputs and 8 bindings in an output encoded into a processing pattern (read back as minecraft:string x8, minecraft:slime_ball x1 -> refinedstorage:processor_binding x8) and consumed the blank, the encoded pattern was taken back with the cells kept, a blank pattern with no output encoded nothing, and a deposit through its view raised the network total, and the storage block's filter: in allow mode a gold ingot was refused while a diamond was stored, in block mode the diamond was refused while the gold was stored, and an emptied filter stored the diamond again (the saved compound read back filter allow [minecraft:diamond] and filter block []), and the dyed grid variants: 15 dyed grid blocks read back in a row, a white grid joined the first network (5 nodes, 2 grid), its 54-slot menu showed nothing while the base grid promised the 3 gold, took a 2-diamond deposit that its view then listed and gave it back through the view (the network total 5 then 3), the base grid still answered the 3 gold, and a survival break of the emptied white grid dropped it with nothing spilled, and the dyed crafting and pattern grids: 15 dyed crafting grid blocks and 15 dyed pattern grid blocks read back in a row, a white crafting grid's 2 strings + slime ball matrix matched refinedstorage:processor_binding x8 which its take delivered while emptying the matrix, the base crafting grid answered the identical result, and a white pattern grid encoded the same matrix into the same pattern item as the base, and the storage block's configuration: the default line read access insert_extract, void off, priority insert 0 extract 0, fuzzy off, an extract-only block refused an emerald deposit while the network total stayed 2, an insert-only block refused a diamond withdrawal that the same click made under extract mode (total 2, then 1), the same emerald deposit landed under insert mode, a full seeded 1k block without void excess bounced the allowed emerald back while void excess destroyed it (the total 1024 throughout) and a BLOCK filter under void excess refused instead of voiding, and with two blocks on one network the higher insert priority took each emerald first while a right-click withdrawal emptied the higher extract priority block first, and a bare diamond_sword filter entry refused a damaged sword until fuzzy mode accepted it, the plain sword stored under the exact filter, and the dyed cables: 15 dyed cable blocks read back in a row, a white cable in the base cable's place carried the same six connection bits (controller west, drive east, nothing else) and the same 54-slot grid view of the disk, a fresh emerald deposited through it was listed and taken back, a black cable beside it was refused on both sides (its own offline one-node network) while a second white cable and then the default cable joined it (5 nodes, 1 grid), a survival break of the white cable dropped it, and the base cable answered the same bits afterwards, and the dyed controllers: 15 dyed controller blocks read back in a row, a white controller made its network online with a 1,000 FE buffer (a full charge read 1000/1000 was 0) whose energy_type read back on and whose grid menu listed a 2-emerald deposit, a break took it offline and a re-place made it the network's buffer again (was 0, then 1000/1000, on) with the emeralds still listed, the base controller answered the same charge and energy_type, and a survival break of the white controller dropped it, and the dyed detectors: 15 dyed detector blocks read back in a row, a white detector beside the base one on a 5-diamond network read powered=true at ABOVE 4 with both parsed info lines naming minecraft:diamond 4 above network 5 powered 2 FE/tick, raising both to ABOVE 10 made them powered=false, and a survival break of the white detector dropped it, and the detector's direction: a white and a base detector pointing east each refused their back side and joined their front (2-node components on both sides), turning the white one west made its west side join (3 nodes) and left its east cable alone (1) while the base detector still answered 2, waterlogged read back true, and a detector placed against a stone's north face read direction=south, and the detector's redstone signal: ABOVE 4 over five diamonds lit the dust (15), the lamp and the comparator (15) while ABOVE 10 put all four at 0 and the lamp dark, and the detector's menu: its one filter slot opened from an empty hand and from a held diamond, the diamond clicked into the slot made the detector's resource minecraft:diamond (its parsed line minecraft:diamond 4 under, network 5, unpowered), the mode button cycled under -> equal -> above -> under with the parsed line following each press and the redstone lamp lighting only under above (5 > 4), the amount field typed 10 and Set committed it, and the +10/-10/-64 increments moved the threshold 10 -> 20 -> 10 -> 0, and the detector's fuzzy mode: the filter slot's plain diamond sword read network 0 against the network's one sword of damage 5 and stayed unpowered under ABOVE 0, the fuzzy button made the same readout network 1 and powered it, and a second press returned both to 0 and unpowered, and the disk drive's configuration: its default line read access insert_extract, void off, fuzzy off, an extract-only drive refused a grid deposit while its disk stayed in the view, a full drive without void excess bounced the allowed emerald while void excess destroyed it (the total 1024 throughout), and a bare diamond_sword filter entry refused a damaged sword until fuzzy mode accepted it while the plain sword stored exactly, and the disk drive's priorities and filter mode through the command: two drives on one network, the higher insert priority took the grid deposit while the other stayed empty, the reversed priorities sent the next deposit to the other drive and a right-click withdrawal emptied the higher extract priority one first, and a block-mode filter written by the command refused the emerald an allow-mode drive had stored, which allow mode stored again, and the drive's filter entries through the command: an emerald entry was added and listed by the readout, allow mode stored an emerald and refused a gold ingot (the gold stayed in the view, the disk 0/1024), clearing the entries under allow still refused it while block mode stored it, and nine entries fit while the tenth was refused naming the nine-entry cap, and the grid's sort order through the command: its default line read quantity ascending with the 3 gold before the 5 diamonds, sort quantity desc put the diamonds first, sort id put the diamond before the gold, an unknown field was refused naming it, last_modified listed the newer gold before the diamonds, and the default was restored, and the grid's last-modified order: 3 gold then 5 diamonds listed the diamonds first as the newer change, the oldest-first order put the gold first (the id order would not), a fresh gold deposit moved the gold first, an old disk's component without times read all-zero times and sorted by id instead of being refused, and after a relaunch the same order read back from the saved times, and the grid's view type and autocraftable filter through the command: the readout named view all, filter off with both resources listed, the storable view listed both too, the craftable view and the autocraftable filter were refused naming blocked(no-autocrafting-system), filter off read back, and an unknown view was refused naming it, and the drive's and grid's comparator output: an empty drive and its grid read 0, a half-seeded 1k disk read 8 on both, a full 1k disk read 15 on both, and the creative disk read 15 always, and the drive's redstone mode: in HIGH an unpowered drive stopped listing its half disk and its comparator read 0 while the powered dust line (15 -> 14) listed it again at 8, LOW was the inverse on the same line, and IGNORE worked powered and unpowered, and the grid's redstone mode: in HIGH an unpowered grid listed nothing (active=false) and its comparator dust read 0 while the powered dust line (15 -> 14) listed it again at 8, LOW was the inverse on the same line, IGNORE worked powered and unpowered, and an unknown mode was refused naming it, and the storage block's redstone mode: in HIGH an unpowered storage block left the grid's view empty and refused a deposit while the powered dust line (15 -> 14) listed its 5 diamonds again and took a gold deposit, LOW was the inverse on the same line, IGNORE worked powered and unpowered, the readout named each mode and an unknown mode was refused naming it"
# The cleanup trap prints EXIT:<status> as the last line.
