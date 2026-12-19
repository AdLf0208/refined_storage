#!/usr/bin/env python3
"""Carry the dyed crafting and pattern grid variants (slice 32) from the Refined Storage jar.

Upstream registers one crafting grid and one pattern grid per dye
(`Blocks.getCraftingGrid()`/`getPatternGrid()`; `#refinedstorage:crafting_grids`
and `#refinedstorage:pattern_grids` name every one). `light_blue` is the base
block's own model, so the port carries the other 15 of each as separate blocks.

    gen_dyed_crafting_pattern_grids.py --jar <refinedstorage-neoforge-2.0.9.jar>   # write
    gen_dyed_crafting_pattern_grids.py --check                                    # verify

The blockstate is the port's own state shape (the base blockstate with the
`active=true` model pointed at the colour), not the jar's 1.21.1 `direction`
shape; the block model and its cutout texture are the jar's; the loot table is
the base one with the id swapped; the recipes are vanilla shapeless (upstream's
`refinedstorage:recoloring` type is not carried - a recorded deviation, the same
as the dyed grids'). `--check` needs no jar: it re-derives every JSON file and
asserts the jar-only files (model, texture) exist, plus the shared tag/creative-
tab/lang/pickaxe entries.
"""
import argparse
import json
import pathlib
import sys
import zipfile

# The 15 dyed variants of each family, in upstream's tag order (light_blue is
# the base block).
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

# Upstream's 16 recoloring recipes per family: every dye, light_blue
# recolouring the base block.
DYES = COLOURS + ["light_blue"]

# (family, the item tag its recipes consume, the base block id)
FAMILIES = [
    ("crafting_grid", "crafting_grids", "refinedstorage:crafting_grid"),
    ("pattern_grid", "pattern_grids", "refinedstorage:pattern_grid"),
]

PORT = pathlib.Path(__file__).resolve().parent.parent
JAR_NS = "assets/refinedstorage"


def generated_files():
    """(relative path, bytes) for every file that can be derived without the jar."""
    out = []
    for family, _tag, _base in FAMILIES:
        base_state = (PORT / f"assets/refinedstorage/blockstates/{family}.json").read_text()
        base_decl = (PORT / f"data/refinedstorage/horizon/block/{family}.json").read_bytes()
        base_loot = (PORT / f"data/refinedstorage/loot_table/blocks/{family}.json").read_text()
        for colour in COLOURS:
            block = f"refinedstorage:{colour}_{family}"
            out.append(
                (
                    f"assets/refinedstorage/blockstates/{colour}_{family}.json",
                    base_state.replace(
                        f"refinedstorage:block/{family}/light_blue",
                        f"refinedstorage:block/{family}/{colour}",
                    ).encode(),
                )
            )
            out.append(
                (
                    f"assets/refinedstorage/models/item/{colour}_{family}.json",
                    (
                        json.dumps(
                            {"parent": f"refinedstorage:block/{family}/{colour}"}, indent=2
                        )
                        + "\n"
                    ).encode(),
                )
            )
            out.append(
                (
                    f"assets/refinedstorage/items/{colour}_{family}.json",
                    (
                        json.dumps(
                            {
                                "model": {
                                    "model": f"refinedstorage:item/{colour}_{family}",
                                    "type": "minecraft:model",
                                }
                            },
                            indent=2,
                        )
                        + "\n"
                    ).encode(),
                )
            )
            out.append((f"data/refinedstorage/horizon/block/{colour}_{family}.json", base_decl))
            out.append(
                (
                    f"data/refinedstorage/loot_table/blocks/{colour}_{family}.json",
                    base_loot.replace(f"refinedstorage:{family}", block).encode(),
                )
            )
    for family, tag, base in FAMILIES:
        for colour in DYES:
            result = base if colour == "light_blue" else f"refinedstorage:{colour}_{family}"
            out.append(
                (
                    f"data/refinedstorage/recipe/coloring/{colour}_{family}.json",
                    (
                        json.dumps(
                            {
                                "type": "minecraft:crafting_shapeless",
                                "ingredients": [f"#refinedstorage:{tag}", f"#c:dyes/{colour}"],
                                "result": {"id": result},
                            },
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
        for family, _tag, _base in FAMILIES:
            for colour in COLOURS:
                for source, target in (
                    (
                        f"{JAR_NS}/models/block/{family}/{colour}.json",
                        f"assets/refinedstorage/models/block/{family}/{colour}.json",
                    ),
                    (
                        f"{JAR_NS}/textures/block/{family}/cutouts/{colour}.png",
                        f"assets/refinedstorage/textures/block/{family}/cutouts/{colour}.png",
                    ),
                ):
                    if source not in names:
                        raise SystemExit(f"the jar has no {source}")
                    out.append((target, archive.read(source)))
    return out


def check_shared():
    """The hand-kept shared files name every dyed variant."""
    problems = []
    tab = json.loads(
        (PORT / "data/refinedstorage/horizon/creative_tab/refinedstorage.json").read_text()
    )["items"]
    lang = json.loads((PORT / "assets/refinedstorage/lang/en_us.json").read_text())
    # `requires_tool: true` on the declaration: without this tag the game's
    # `correct_for_drops` answers false for a pickaxe and a survival break
    # drops no loot at all.
    pickaxe = json.loads(
        (PORT / "data/minecraft/tags/block/mineable/pickaxe.json").read_text()
    )["values"]
    for family, tag, base in FAMILIES:
        values = json.loads(
            (PORT / f"data/refinedstorage/tags/item/{tag}.json").read_text()
        )["values"]
        if base not in values:
            problems.append(f"the {tag} tag does not name {base}")
        for colour in COLOURS:
            block = f"refinedstorage:{colour}_{family}"
            if block not in values:
                problems.append(f"the {tag} tag does not name {block}")
            if block not in tab:
                problems.append(f"the creative tab does not name {block}")
            if block not in pickaxe:
                problems.append(f"the pickaxe tag does not name {block}")
            key = f"block.refinedstorage.{colour}_{family}"
            if key not in lang:
                problems.append(f"the lang has no {key}")
    # The dye tags are the dyed-grid generator's files; both families consume them.
    for colour in DYES:
        if not (PORT / f"data/c/tags/item/dyes/{colour}.json").exists():
            problems.append(f"the c:dyes/{colour} tag is missing")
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
        print(
            f"the dyed crafting and pattern grids are carried: {len(wanted)} files match, "
            f"the shared files name all {len(COLOURS)} of each"
        )
    else:
        print(f"wrote {len(wanted)} files ({len(COLOURS)} dyed crafting + {len(COLOURS)} dyed pattern grids)")


if __name__ == "__main__":
    main()
