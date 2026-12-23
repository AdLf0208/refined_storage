#!/usr/bin/env python3
"""Carry the dyed cable variants (slice 34) from the Refined Storage jar.

Upstream registers one cable block per dye (`#refinedstorage:cables` names all
16). The base `cable` is gray's own model - there is no `gray_cable` - and it is
the default colour, which connects to every dye; two dyed cables join only when
their colours match.

    gen_dyed_cables.py --jar <refinedstorage-neoforge-2.0.9.jar>   # write
    gen_dyed_cables.py --check                                    # verify

The blockstate is the port's own six-bit multipart, pointed at the colour's
core/extension models; those models are the port's own elements with the
colour's texture, and the texture itself is the jar's. The loot table is the
base one with the id swapped; the recipe is vanilla shapeless (upstream's
`refinedstorage:recoloring` type is not carried - the same recorded deviation
as the dyed grids). `--check` needs no jar: it re-derives every JSON file and
asserts the jar-only texture files exist, plus the shared tag/creative-tab/lang
entries.
"""
import argparse
import json
import pathlib
import sys
import zipfile

# The 15 dyed cables. The base `cable` is gray's model, so gray is not here.
COLOURS = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
]

# The 16 recoloring recipes: every dye, gray recolouring the base cable.
DYES = COLOURS + ["gray"]

PORT = pathlib.Path(__file__).resolve().parent.parent
JAR_NS = "assets/refinedstorage"


def generated_files():
    """(relative path, bytes) for every file that can be derived without the jar."""
    out = []
    base_state = (PORT / "assets/refinedstorage/blockstates/cable.json").read_text()
    base_core = (PORT / "assets/refinedstorage/models/block/cable/core.json").read_text()
    base_extension = (PORT / "assets/refinedstorage/models/block/cable/extension.json").read_text()
    base_decl = (PORT / "data/refinedstorage/horizon/block/cable.json").read_text()
    base_loot = (PORT / "data/refinedstorage/loot_table/blocks/cable.json").read_text()
    for colour in COLOURS:
        block = f"refinedstorage:{colour}_cable"
        model = f"refinedstorage:block/cable/{colour}"
        out.append(
            (
                f"assets/refinedstorage/blockstates/{colour}_cable.json",
                base_state.replace(
                    "refinedstorage:block/cable/core", f"refinedstorage:block/cable/core/{colour}"
                ).replace(
                    "refinedstorage:block/cable/extension",
                    f"refinedstorage:block/cable/extension/{colour}",
                ).encode(),
            )
        )
        for part, base in (("core", base_core), ("extension", base_extension)):
            out.append(
                (
                    f"assets/refinedstorage/models/block/cable/{part}/{colour}.json",
                    base.replace("refinedstorage:block/cable/gray", model).encode(),
                )
            )
        out.append(
            (
                f"assets/refinedstorage/models/item/{colour}_cable.json",
                (
                    json.dumps(
                        {
                            "parent": "refinedstorage:item/cable/base",
                            "textures": {"cable": model},
                        },
                        indent=2,
                    )
                    + "\n"
                ).encode(),
            )
        )
        out.append(
            (
                f"assets/refinedstorage/items/{colour}_cable.json",
                (
                    json.dumps(
                        {
                            "model": {
                                "model": f"refinedstorage:item/{colour}_cable",
                                "type": "minecraft:model",
                            }
                        },
                        indent=2,
                    )
                    + "\n"
                ).encode(),
            )
        )
        out.append((f"data/refinedstorage/horizon/block/{colour}_cable.json", base_decl.encode()))
        out.append(
            (
                f"data/refinedstorage/loot_table/blocks/{colour}_cable.json",
                base_loot.replace('"refinedstorage:cable"', f'"{block}"')
                .replace(
                    '"refinedstorage:blocks/cable"',
                    f'"refinedstorage:blocks/{colour}_cable"',
                )
                .encode(),
            )
        )
    for colour in DYES:
        result = "refinedstorage:cable" if colour == "gray" else f"refinedstorage:{colour}_cable"
        out.append(
            (
                f"data/refinedstorage/recipe/coloring/{colour}_cable.json",
                (
                    json.dumps(
                        {
                            "type": "minecraft:crafting_shapeless",
                            "ingredients": ["#refinedstorage:cables", f"#c:dyes/{colour}"],
                            "result": {"id": result},
                        },
                        indent=2,
                    )
                    + "\n"
                ).encode(),
            )
        )
    out.append(
        (
            "data/refinedstorage/tags/item/cables.json",
            (
                json.dumps(
                    {
                        "values": ["refinedstorage:cable"]
                        + [f"refinedstorage:{colour}_cable" for colour in COLOURS]
                    },
                    indent=2,
                )
                + "\n"
            ).encode(),
        )
    )
    return out


def jar_files(jar):
    """(relative path, bytes) for the jar-only cable textures."""
    out = []
    with zipfile.ZipFile(jar) as archive:
        names = set(archive.namelist())
        for colour in COLOURS:
            source = f"{JAR_NS}/textures/block/cable/{colour}.png"
            if source not in names:
                raise SystemExit(f"the jar has no {source}")
            out.append((f"assets/refinedstorage/textures/block/cable/{colour}.png", archive.read(source)))
    return out


def check_shared():
    """The hand-kept shared files name every dyed cable."""
    problems = []
    tab = json.loads(
        (PORT / "data/refinedstorage/horizon/creative_tab/refinedstorage.json").read_text()
    )["items"]
    lang = json.loads((PORT / "assets/refinedstorage/lang/en_us.json").read_text())
    for colour in COLOURS:
        block = f"refinedstorage:{colour}_cable"
        if block not in tab:
            problems.append(f"the creative tab does not name {block}")
        key = f"block.refinedstorage.{colour}_cable"
        if key not in lang:
            problems.append(f"the lang has no {key}")
    for colour in DYES:
        tag = PORT / f"data/c/tags/item/dyes/{colour}.json"
        if not tag.exists():
            problems.append(f"the c:dyes/{colour} tag is missing")
    return problems


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--jar", help="the carried Refined Storage jar (to copy the cable textures)")
    parser.add_argument("--check", action="store_true", help="verify the tree, write nothing")
    args = parser.parse_args()

    wanted = generated_files()
    if args.jar:
        wanted += jar_files(args.jar)
    elif not args.check:
        raise SystemExit("--jar is required to write the cable texture files")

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
            f"the dyed cables are carried: {len(wanted)} files match, "
            f"the shared files name all {len(COLOURS)}"
        )
    else:
        print(f"wrote {len(wanted)} files ({len(COLOURS)} dyed cables)")


if __name__ == "__main__":
    main()
