#!/usr/bin/env python3
"""Carry the dyed controller variants (slice 35) from the Refined Storage jar.

Upstream registers one controller block per dye (`#refinedstorage:controllers`
names all 16; the base `controller` is `light_blue`'s own model, so the port
carries the other 15 as separate blocks). Every one is the base controller's
block entity and energy model; only the block id and the `on` model's cutout
texture differ.

    gen_dyed_controllers.py --jar <refinedstorage-neoforge-2.0.9.jar>   # write
    gen_dyed_controllers.py --check                                    # verify

The blockstate is the port's own state shape (the base `controller.json` with
the `energy_type=on` model pointed at the colour), the block model and its
cutout texture are the jar's, the loot table is the base one with the id
swapped, and the recipe is vanilla shapeless (upstream's
`refinedstorage:recoloring` type is not carried - the same recorded deviation as
the dyed grids and cables). `--check` needs no jar: it re-derives every JSON
file, asserts the jar-only model/texture files exist, and checks the shared
tag/creative-tab/pickaxe/lang entries.
"""
import argparse
import json
import pathlib
import sys
import zipfile

# The 15 dyed controllers, in upstream's `controllers` tag order (light_blue is
# the base controller's own model).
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


def pretty(value):
    return (json.dumps(value, indent=2) + "\n").encode()


def generated_files():
    """(relative path, bytes) for every file that can be derived without the jar."""
    out = []
    base_state = (PORT / "assets/refinedstorage/blockstates/controller.json").read_text()
    base_item_model = (PORT / "assets/refinedstorage/models/item/controller.json").read_text()
    base_item = (PORT / "assets/refinedstorage/items/controller.json").read_text()
    base_decl = (PORT / "data/refinedstorage/horizon/block/controller.json").read_text()
    base_loot = (PORT / "data/refinedstorage/loot_table/blocks/controller.json").read_text()
    for colour in COLOURS:
        block = f"refinedstorage:{colour}_controller"
        out.append(
            (
                f"assets/refinedstorage/blockstates/{colour}_controller.json",
                base_state.replace(
                    "refinedstorage:block/controller/light_blue",
                    f"refinedstorage:block/controller/{colour}",
                ).encode(),
            )
        )
        out.append(
            (
                f"assets/refinedstorage/models/item/{colour}_controller.json",
                pretty({"parent": f"refinedstorage:block/controller/{colour}"}),
            )
        )
        out.append(
            (
                f"assets/refinedstorage/items/{colour}_controller.json",
                base_item.replace(
                    "refinedstorage:item/controller",
                    f"refinedstorage:item/{colour}_controller",
                ).encode(),
            )
        )
        out.append((f"data/refinedstorage/horizon/block/{colour}_controller.json", base_decl.encode()))
        out.append(
            (
                f"data/refinedstorage/loot_table/blocks/{colour}_controller.json",
                base_loot.replace("refinedstorage:controller", block).encode(),
            )
        )
    for colour in DYES:
        controller = (
            "refinedstorage:controller"
            if colour == "light_blue"
            else f"refinedstorage:{colour}_controller"
        )
        out.append(
            (
                f"data/refinedstorage/recipe/coloring/{colour}_controller.json",
                pretty(
                    {
                        "type": "minecraft:crafting_shapeless",
                        "ingredients": ["#refinedstorage:controllers", f"#c:dyes/{colour}"],
                        "result": {"id": controller},
                    }
                ),
            )
        )
    out.append(
        (
            "data/refinedstorage/tags/item/controllers.json",
            pretty(
                {
                    "replace": False,
                    "values": ["refinedstorage:controller"]
                    + [f"refinedstorage:{colour}_controller" for colour in COLOURS],
                }
            ),
        )
    )
    return out


def jar_files(jar):
    """(relative path, bytes) for the jar-only controller models and cutout textures."""
    out = []
    with zipfile.ZipFile(jar) as archive:
        names = set(archive.namelist())
        for colour in COLOURS:
            for source, target in (
                (
                    f"{JAR_NS}/models/block/controller/{colour}.json",
                    f"assets/refinedstorage/models/block/controller/{colour}.json",
                ),
                (
                    f"{JAR_NS}/textures/block/controller/cutouts/{colour}.png",
                    f"assets/refinedstorage/textures/block/controller/cutouts/{colour}.png",
                ),
            ):
                if source not in names:
                    raise SystemExit(f"the jar has no {source}")
                out.append((target, archive.read(source)))
    return out


def check_shared():
    """The hand-kept shared files name every dyed controller."""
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
    for colour in COLOURS:
        block = f"refinedstorage:{colour}_controller"
        if block not in tab:
            problems.append(f"the creative tab does not name {block}")
        if block not in pickaxe:
            problems.append(f"the pickaxe tag does not name {block}")
        key = f"block.refinedstorage.{colour}_controller"
        if key not in lang:
            problems.append(f"the lang has no {key}")
    for colour in DYES:
        tag = PORT / f"data/c/tags/item/dyes/{colour}.json"
        if not tag.exists():
            problems.append(f"the c:dyes/{colour} tag is missing")
    return problems


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--jar", help="the carried Refined Storage jar (to copy models and textures)")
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
            f"the dyed controllers are carried: {len(wanted)} files match, "
            f"the shared files name all {len(COLOURS)}"
        )
    else:
        print(f"wrote {len(wanted)} files ({len(COLOURS)} dyed controllers)")


if __name__ == "__main__":
    main()
