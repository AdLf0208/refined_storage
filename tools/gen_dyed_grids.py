#!/usr/bin/env python3
"""Carry the dyed grid variants (slice 31) from the Refined Storage jar.

Upstream registers one grid block per dye (`Blocks.getGrid()` over the 16
`GridBlock`s; `#refinedstorage:grids` names every one). `light_blue` is the base
`grid`'s own model, so the port carries the other 15 as separate blocks.

    gen_dyed_grids.py --jar <refinedstorage-neoforge-2.0.9.jar>   # write
    gen_dyed_grids.py --check                                    # verify

The blockstate is the port's own state shape (the base `grid.json` with the
`active=true` model pointed at the colour), not the jar's 1.21.1 `direction`
shape; the block model and its cutout texture are the jar's; the loot table is
the base one with the id swapped; the recipe is vanilla shapeless (upstream's
`refinedstorage:recoloring` type is not carried - a recorded deviation).
`--check` needs no jar: it re-derives every JSON file and asserts the jar-only
files (model, texture) exist, plus the shared tag/creative-tab/lang entries.
"""
import argparse
import json
import pathlib
import sys
import zipfile

# The 15 dyed grids, in upstream's `grids` tag order (light_blue is the base).
COLOURS = [
    "white",
    "orange",
    "magenta",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
]

# Upstream's 16 recoloring recipes: every dye, light_blue recolouring the base.
DYES = COLOURS + ["light_blue"]

PORT = pathlib.Path(__file__).resolve().parent.parent
JAR_NS = "assets/refinedstorage"


def generated_files():
    """(relative path, bytes) for every file that can be derived without the jar."""
    out = []
    base_state = (PORT / "assets/refinedstorage/blockstates/grid.json").read_text()
    base_decl = (PORT / "data/refinedstorage/horizon/block/grid.json").read_text()
    base_loot = (PORT / "data/refinedstorage/loot_table/blocks/grid.json").read_text()
    for colour in COLOURS:
        block = f"refinedstorage:{colour}_grid"
        out.append(
            (
                f"assets/refinedstorage/blockstates/{colour}_grid.json",
                base_state.replace(
                    "refinedstorage:block/grid/light_blue",
                    f"refinedstorage:block/grid/{colour}",
                ).encode(),
            )
        )
        out.append(
            (
                f"assets/refinedstorage/models/item/{colour}_grid.json",
                (json.dumps({"parent": f"refinedstorage:block/grid/{colour}"}, indent=2) + "\n").encode(),
            )
        )
        out.append(
            (
                f"assets/refinedstorage/items/{colour}_grid.json",
                (
                    json.dumps(
                        {
                            "model": {
                                "model": f"refinedstorage:item/{colour}_grid",
                                "type": "minecraft:model",
                            }
                        },
                        indent=2,
                    )
                    + "\n"
                ).encode(),
            )
        )
        out.append((f"data/refinedstorage/horizon/block/{colour}_grid.json", base_decl.encode()))
        out.append(
            (
                f"data/refinedstorage/loot_table/blocks/{colour}_grid.json",
                base_loot.replace("refinedstorage:grid", block).encode(),
            )
        )
    for colour in DYES:
        dye = "refinedstorage:grid" if colour == "light_blue" else f"refinedstorage:{colour}_grid"
        out.append(
            (
                f"data/refinedstorage/recipe/coloring/{colour}_grid.json",
                (
                    json.dumps(
                        {
                            "type": "minecraft:crafting_shapeless",
                            "ingredients": ["#refinedstorage:grids", f"#c:dyes/{colour}"],
                            "result": {"id": dye},
                        },
                        indent=2,
                    )
                    + "\n"
                ).encode(),
            )
        )
        out.append(
            (
                f"data/c/tags/item/dyes/{colour}.json",
                (
                    json.dumps(
                        {"replace": False, "values": [f"minecraft:{colour}_dye"]},
                        indent=2,
                    )
                    + "\n"
                ).encode(),
            )
        )
    return out


def jar_files(jar):
    """(relative path, bytes) for the jar-only model and cutout texture files."""
    out = []
    with zipfile.ZipFile(jar) as archive:
        names = set(archive.namelist())
        for colour in COLOURS:
            for source, target in (
                (f"{JAR_NS}/models/block/grid/{colour}.json", f"assets/refinedstorage/models/block/grid/{colour}.json"),
                (
                    f"{JAR_NS}/textures/block/grid/cutouts/{colour}.png",
                    f"assets/refinedstorage/textures/block/grid/cutouts/{colour}.png",
                ),
            ):
                if source not in names:
                    raise SystemExit(f"the jar has no {source}")
                out.append((target, archive.read(source)))
    return out


def check_shared():
    """The four hand-kept shared files name every dyed grid."""
    problems = []
    tag = json.loads((PORT / "data/refinedstorage/tags/item/grids.json").read_text())["values"]
    tab = json.loads(
        (PORT / "data/refinedstorage/horizon/creative_tab/refinedstorage.json").read_text()
    )["items"]
    lang = json.loads((PORT / "assets/refinedstorage/lang/en_us.json").read_text())
    # `requires_tool: true` on the declaration: without this tag the game's
    # `correct_for_drops` answers false for a pickaxe and a survival break
    # drops no loot at all (the in-game drop assertion is what caught it).
    pickaxe = json.loads(
        (PORT / "data/minecraft/tags/block/mineable/pickaxe.json").read_text()
    )["values"]
    for colour in COLOURS:
        block = f"refinedstorage:{colour}_grid"
        if block not in tag:
            problems.append(f"the grids tag does not name {block}")
        if block not in tab:
            problems.append(f"the creative tab does not name {block}")
        if block not in pickaxe:
            problems.append(f"the pickaxe tag does not name {block}")
        key = f"block.refinedstorage.{colour}_grid"
        if key not in lang:
            problems.append(f"the lang has no {key}")
    return problems


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--jar", help="the carried Refined Storage jar (to copy models/textures)")
    parser.add_argument("--check", action="store_true", help="verify the tree, write nothing")
    args = parser.parse_args()

    wanted = generated_files()
    if args.jar:
        wanted += jar_files(args.jar)
    elif not args.check:
        raise SystemExit("--jar is required to write the model and texture files")

    problems = []
    for relative, content in wanted:
        path = PORT / relative
        if args.check:
            if not path.exists():
                problems.append(f"missing {relative}")
            elif path.read_bytes() != content:
                problems.append(f"{relative} differs from its carried bytes")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
    if args.check:
        problems += check_shared()
        if problems:
            print("\n".join(problems), file=sys.stderr)
            raise SystemExit(1)
        print(f"the dyed grids are carried: {len(wanted)} files match, the shared files name all 15")
    else:
        print(f"wrote {len(wanted)} files ({len(COLOURS)} dyed grids)")


if __name__ == "__main__":
    main()
