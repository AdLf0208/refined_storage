#!/usr/bin/env python3
"""Carry the detector family's derived JSON from the port's own base detector.

Upstream registers one detector block per dye (`#refinedstorage:detectors`
names all 16; the base `detector` is `light_blue`'s own model, so the port
carries the other 15 as separate blocks). Every one is the base detector's
block entity, tick and saved configuration, and since slice 37 every one is
also the base detector's directional node: the `direction` property, the
directional shapes and the jar's 24-variant blockstate (direction x powered x
waterlogged, with the jar's x/y rotations). The blockstate, item model, item
definition, block declaration and loot table are all derived from the base
detector's.

    gen_dyed_detectors.py            # write
    gen_dyed_detectors.py --check    # verify

The recipe is vanilla shapeless (upstream's `refinedstorage:recoloring` type is
not carried - the same recorded deviation as the dyed grids, cables and
controllers). `--check` re-derives every JSON file, checks the shared
tag/creative-tab/lang entries and that the carried detector models and textures
are present.
"""
import argparse
import json
import pathlib
import sys

# The 15 dyed detectors, in the order of the other dyed families.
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

# The jar's blockstate rotations, direction -> the variant's extra keys, read
# from assets/refinedstorage/blockstates/detector.json of refinedstorage 2.0.9.
ROTATIONS = {
    "down": {},
    "east": {"x": 90, "y": 270},
    "north": {"x": 90, "y": 180},
    "south": {"x": 90},
    "up": {"x": 180},
    "west": {"x": 90, "y": 90},
}

PORT = pathlib.Path(__file__).resolve().parent.parent


def pretty(value):
    return (json.dumps(value, indent=2) + "\n").encode()


def blockstate(colour):
    """The 24 directional variants of one detector colour."""
    variants = {}
    for direction, rotation in ROTATIONS.items():
        for powered in (False, True):
            for waterlogged in (False, True):
                model = (
                    f"refinedstorage:block/detector/{colour}"
                    if powered
                    else "refinedstorage:block/detector/unpowered"
                )
                key = (
                    f"direction={direction},powered={str(powered).lower()},"
                    f"waterlogged={str(waterlogged).lower()}"
                )
                variants[key] = {"model": model, **rotation}
    return {"variants": variants}


def names(colour):
    """(block id, file stem) of one detector colour; light_blue is the base."""
    if colour == "light_blue":
        return "refinedstorage:detector", "detector"
    return f"refinedstorage:{colour}_detector", f"{colour}_detector"


def generated_files():
    """(relative path, bytes) for every file that can be derived without the jar."""
    out = []
    base_item = (PORT / "assets/refinedstorage/items/detector.json").read_text()
    base_decl = (PORT / "data/refinedstorage/horizon/block/detector.json").read_text()
    base_loot = (PORT / "data/refinedstorage/loot_table/blocks/detector.json").read_text()
    for colour in DYES:
        block, stem = names(colour)
        out.append(
            (
                f"assets/refinedstorage/blockstates/{stem}.json",
                pretty(blockstate(colour)),
            )
        )
        out.append(
            (
                f"assets/refinedstorage/models/item/{stem}.json",
                pretty({"parent": f"refinedstorage:block/detector/{colour}"}),
            )
        )
        if colour != "light_blue":
            # The base detector is light_blue's item; the other 15 are items.
            out.append(
                (
                    f"assets/refinedstorage/items/{stem}.json",
                    base_item.replace(
                        "refinedstorage:item/detector",
                        f"refinedstorage:item/{stem}",
                    ).encode(),
                )
            )
            out.append(
                (f"data/refinedstorage/horizon/block/{stem}.json", base_decl.encode())
            )
        out.append(
            (
                f"data/refinedstorage/loot_table/blocks/{stem}.json",
                base_loot.replace("refinedstorage:detector", block).encode(),
            )
        )
    for colour in DYES:
        detector, _ = names(colour)
        out.append(
            (
                f"data/refinedstorage/recipe/coloring/{colour}_detector.json",
                pretty(
                    {
                        "type": "minecraft:crafting_shapeless",
                        "ingredients": ["#refinedstorage:detectors", f"#c:dyes/{colour}"],
                        "result": {"id": detector},
                    }
                ),
            )
        )
    out.append(
        (
            "data/refinedstorage/tags/item/detectors.json",
            pretty(
                {
                    "values": ["refinedstorage:detector"]
                    + [f"refinedstorage:{colour}_detector" for colour in COLOURS],
                }
            ),
        )
    )
    return out


def check_shared():
    """The hand-kept shared files name every dyed detector, and the jar's
    detector models and textures are all carried."""
    problems = []
    tab = json.loads(
        (PORT / "data/refinedstorage/horizon/creative_tab/refinedstorage.json").read_text()
    )["items"]
    lang = json.loads((PORT / "assets/refinedstorage/lang/en_us.json").read_text())
    for colour in COLOURS:
        block = f"refinedstorage:{colour}_detector"
        if block not in tab:
            problems.append(f"the creative tab does not name {block}")
        key = f"block.refinedstorage.{colour}_detector"
        if key not in lang:
            problems.append(f"the lang has no {key}")
    for colour in DYES:
        tag = PORT / f"data/c/tags/item/dyes/{colour}.json"
        if not tag.exists():
            problems.append(f"the c:dyes/{colour} tag is missing")
    models = PORT / "assets/refinedstorage/models/block/detector"
    textures = PORT / "assets/refinedstorage/textures/block/detector"
    for name in ["unpowered", "powered", *DYES]:
        if not (models / f"{name}.json").exists():
            problems.append(f"the detector model {name}.json is not carried")
    for name in ["side", "top", "bottom", "cutouts/unpowered", *[f"cutouts/{c}" for c in DYES]]:
        if not (textures / f"{name}.png").exists():
            problems.append(f"the detector texture {name}.png is not carried")
    return problems


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true", help="verify the tree, write nothing")
    args = parser.parse_args()

    wanted = generated_files()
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
            f"the detector family is carried: {len(wanted)} files match, "
            f"the shared files name all {len(COLOURS)}, and the jar's models and "
            f"textures are present"
        )
    else:
        print(f"wrote {len(wanted)} files ({len(COLOURS)} dyed detectors)")


if __name__ == "__main__":
    main()
