"""Lo comun de los ejemplos: pintar, suavizar, plantar, exportar por piezas."""
import argparse
import time
from pathlib import Path

import base
import litematic_io as lio
import paint
import smooth
import spawnproof
import voxlib as vl
from anatomy import BLOOM, CRYSTAL, FERN, LEAF, PLINTH, ROCK, RUIN, WOOD

ROCK_LOOK = {
    ROCK: dict(style="rock", base=0.5, ramp=("deepslate", "cobbled_deepslate", "tuff", "cobblestone", "stone", "andesite"),
               top=("green_terracotta", "moss_block", "moss_block", "lime_terracotta"), moss=0.43),
    PLINTH: dict(style="rock", base=0.45, top=("moss_block", "moss_block", "lime_terracotta"), moss=0.55,
                 ramp=("polished_blackstone", "deepslate_tiles", "deepslate_bricks", "tuff", "stone_bricks", "stone")),
    RUIN: dict(style="rock", base=0.6, top=("moss_block", "moss_block", "lime_terracotta"), moss=0.6,
               ramp=("light_gray_concrete", "andesite", "polished_andesite", "diorite", "calcite", "smooth_quartz")),
    WOOD: dict(style="horn", base=0.3, length=14, ramp=("dark_oak_wood", "spruce_wood", "stripped_spruce_wood", "stripped_oak_wood")),
    FERN: dict(base=0.55, dither=1.0, ramp=("green_terracotta", "green_concrete", "moss_block", "lime_terracotta", "lime_concrete")),
    LEAF: dict(base=0.55, dither=1.4, ramp=("dark_oak_leaves", "spruce_leaves", "oak_leaves", "azalea_leaves", "flowering_azalea_leaves")),
}


def piece_of(region):
    from anatomy import FEATHER_C, FEATHER_P, FEATHER_S, MEMBRANE, WINGBONE
    if region in (ROCK, PLINTH, LEAF, CRYSTAL, BLOOM, RUIN, WOOD, FERN):
        return "base"
    return "wings" if region in (MEMBRANE, WINGBONE, FEATHER_P, FEATHER_S, FEATHER_C) else "body"


def run(name, build, look):
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=f"out_{name}")
    ap.add_argument("--no-smooth", action="store_true", help="solo bloques completos")
    ap.add_argument("--spawnproof", action="store_true", help="losas/botones anti-spawn (para el Nether)")
    a = ap.parse_args()
    t0 = time.time()
    f = build()
    g = vl.Grid(tuple(f.n))
    paint.shell(f, g, {**ROCK_LOOK, **look}, piece_of)
    for i, (bname, props) in enumerate(vl.palette):       # hojas persistentes o se pudren al pegar
        if bname.endswith("_leaves"):
            g.blocks[g.blocks == i] = vl.B(bname, persistent="true")
    n_smooth = 0 if a.no_smooth else smooth.apply(g, f)
    base.sprinkle(g, "base", f, n=900)
    for post in f.posts:
        post(g, f)
    n_proof = spawnproof.apply(g) if a.spawnproof else 0
    man = lio.export_pieces(a.out, name, g)
    mats = lio.material_list_md(man, Path(a.out) / "materiales.md")
    lo, hi = g.bbox()
    print(f"tamano {[h - l + 1 for l, h in zip(lo, hi)]} (x, y, z), {sum(m['blocks'] for m in man.values()):,} bloques, "
          f"{len(mats)} materiales, {n_smooth:,} losas/escaleras/muros, anti-spawn {n_proof:,}, {time.time() - t0:.0f}s")
