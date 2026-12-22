"""Ejemplo: wyvern de jade y brasa sobre una pena. Diseno original generado solo con codigo.

Uso:  python example_wyvern.py [--out DIR] [--no-smooth] [--spawnproof]
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import anatomy as an  # noqa: E402
import base  # noqa: E402
import diorama  # noqa: E402
import rig  # noqa: E402
import sdf  # noqa: E402

CX = 90


def P(x, y, z):
    return np.array((CX + x, y, z), float)


def build():
    f = sdf.Field((0, 0, 0), (179, 126, 154))
    # --- base
    top = base.plinth(f, CX, 70, 41)
    base.rock(f, CX, 68, 36, 38, top, 17, seed=4, lumps=70)
    for x, z, h, r in ((-32, 54, 36, 7), (-25, 42, 24, 5), (31, 93, 20, 6), (-27, 96, 14, 4), (24, 38, 13, 4), (34, 62, 10, 4)):
        base.spire(f, CX + x, z, top - 2, h, r)
    feet = (P(15, 24, 78), P(-16, 23, 62))
    for i, p in enumerate(feet):
        f.ellipsoid(p - (0, 9, -2), (10, 9, 12), 2, an.ROCK)
    base.bushes(f, lambda x, z: base.ground(f, x, z),
                [(CX - 27, 82), (CX + 24, 48), (CX - 20, 42), (CX + 28, 90), (CX - 4, 101), (CX - 33, 68),
                 (CX + 33, 70), (CX + 8, 36), (CX + 14, 99), (CX - 18, 98)], size=(3.0, 5.2))

    base.crystals(f, [(CX - 27, 62), (CX + 30, 78), (CX + 16, 38), (CX - 12, 104), (CX + 2, 98)], size=9)

    base.pool(f, CX + 19, 91, 11, 10)
    base.tree(f, CX - 30, 84, 30, lean=(-0.5, 0, 0.4), seed=3)
    base.tree(f, CX + 33, 50, 22, lean=(0.6, 0, -0.3), seed=5)
    base.ferns(f, [(CX - 17, 99), (CX - 34, 62), (CX + 30, 62), (CX + 6, 34), (CX - 24, 36), (CX + 2, 101),
                   (CX - 8, 98), (CX + 35, 80)], size=8)
    base.reeds(f, [(CX + 30, 96), (CX + 8, 99), (CX + 32, 83)], height=9)
    base.blooms(f, [(CX - 22, 92), (CX + 25, 56), (CX + 6, 104), (CX - 33, 60), (CX + 31, 88), (CX - 8, 34)])

    # --- gesto: una sola linea de la punta de la cola a la nuca
    torso = rig.spline([P(0, 42, 52), P(0, 44, 62), P(0, 44, 72), P(0, 50, 82), P(-1, 57, 88)], 30)
    f.spine(torso, rig.profile(30, [(0, 7.5), (0.25, 10), (0.45, 8.5), (0.75, 12), (1, 8.5)]), 3, an.BODY, squash=(0.92, 1.06))
    neck = rig.spline([P(0, 52, 84), P(-3, 64, 93), P(-3, 76, 93), P(1, 83, 97), P(6, 83, 104)], 34)
    nr = rig.profile(34, [(0, 8.8), (0.3, 6.2), (0.7, 4.9), (1, 4.6)])
    f.spine(neck, nr, 4, an.BODY, squash=(0.9, 1.05), up=(0, 0, -1), u0=40)
    tail = rig.spline([P(0, 43, 55), P(1, 36, 39), P(12, 27, 24), P(33, 22, 25), P(44, 23, 47), P(40, 30, 66),
                       P(47, 40, 75), P(55, 44, 71)], 70)
    tr = rig.profile(70, [(0, 8.5), (0.2, 6), (0.5, 3.8), (0.85, 1.9), (1, 0.9)])
    f.spine(tail, tr, 3, an.BODY, u0=90)
    f.ellipsoid(P(0, 52, 80), (10, 10, 9), 5, an.BODY)                     # quilla del pecho
    for s in (-1, 1):
        f.ellipsoid(P(7 * s, 55, 79), (6.2, 7.5, 9), 4, an.LIMB)           # musculo del ala
        f.limb(P(3 * s, 49, 84), P(10 * s, 58, 77), 4, 5.5, 3.5, k=3, region=an.LIMB)       # pectoral -> humero
        an.leg(f, P(8 * s, 43, 61), feet[0 if s > 0 else 1], 17, 16, 11, 8.4, toe=9.5)
    f.displace(0.7, 3.5, 2, stretch=None, regions=(an.BODY, an.LIMB))
    an.head(f, P(3, 82, 102), 72, -14, 42, gape=30, horn=0.95)          # despues del ruido: queda limpia

    # --- alas asimetricas: una alzada, otra medio abierta barriendo hacia delante
    an.bat_wing(f, P(8, 57, 79), P(27, 83, 68), P(43, 98, 74),
                [P(79, 117, 82), P(84, 90, 58), P(70, 67, 42), P(48, 52, 38)], P(7, 48, 58), (0.15, -0.3, -1), billow=9, r=4.6)
    an.bat_wing(f, P(-8, 57, 79), P(-31, 72, 67), P(-50, 72, 87),
                [P(-84, 94, 92), P(-85, 62, 66), P(-68, 42, 50), P(-44, 36, 42)], P(-7, 46, 58), (-0.1, -0.25, -1), billow=9, r=4.6)

    # --- cresta dorsal
    an.plates(f, torso, rig.profile(30, [(0, 7.5), (0.25, 10), (0.45, 8.5), (0.75, 12), (1, 8.5)]), 5.0, 5.5, squash_v=1.06)
    an.plates(f, neck, nr, 4.2, lambda t: 5.5 - 2 * t, squash_v=1.05, up=(0, 0, -1))
    an.plates(f, tail, tr, 4.6, lambda t: 5.5 * (1 - t) + 1)
    end = tail[-1]
    d = rig.unit(tail[-1] - tail[-6])
    for s in (-1, 1):                                                       # aleta de la cola
        side = rig.unit(np.cross(d, (0, 1, 0))) * s
        f.leaf(end - d * 3, end + d * 7 + side * 7, 3.0, np.cross(d, side), an.PLATE)
    f.leaf(end - d * 2, end + d * 12, 2.6, np.cross(d, (1, 0, 0)), an.PLATE)
    return f


JADE = ("blackstone", "gray_concrete", "dark_prismarine", "warped_planks", "warped_wart_block", "oxidized_copper",
        "prismarine_bricks")
CREAM = ("brown_terracotta", "terracotta", "yellow_terracotta", "raw_gold_block", "smooth_sandstone", "bone_block")
EMBER = ("red_nether_bricks", "nether_wart_block", "red_concrete", "red_terracotta", "orange_terracotta", "orange_concrete",
         "honeycomb_block", "yellow_concrete")
HORN = ("brown_terracotta", "terracotta", "white_terracotta", "smooth_sandstone", "bone_block", "calcite")

SCALE = ("blackstone", "dark_prismarine", "warped_planks", "oxidized_copper", "prismarine_bricks")

LOOK = {
    an.BODY: dict(style="scales", base=0.6, period=7.0, scale=0.4, cols=10, dither=0.0, ramp=SCALE, belly=CREAM,
                  belly_base=0.62, dorsal=0.08),
    an.LIMB: dict(style="scales", base=0.52, period=5.5, scale=0.34, cols=6, dither=0.0, ramp=SCALE, dorsal=0.0),
    an.HEAD: dict(base=0.56, dither=0.2, ramp=("dark_prismarine", "warped_planks", "oxidized_copper", "prismarine_bricks")),
    an.BROW: dict(base=0.4, dither=0.2, ramp=("black_concrete", "blackstone", "dark_prismarine", "warped_planks")),
    an.LIP: dict(base=0.5, dither=0.2, ramp=("brown_terracotta", "terracotta", "yellow_terracotta", "smooth_sandstone")),
    an.PLATE: dict(style="feather", base=0.3, gain=0.5, ramp=EMBER),
    an.MEMBRANE: dict(style="membrane", base=0.12, gain=0.76, ramp=EMBER),
    an.WINGBONE: dict(base=0.42, ramp=JADE),
    an.HORN: dict(style="horn", base=0.25, length=18, ramp=HORN),
    an.CLAW: dict(base=0.55, ramp=("black_concrete", "polished_blackstone", "polished_deepslate", "light_gray_terracotta")),
    an.TOOTH: dict(base=0.8, dither=0, ramp=("bone_block", "calcite", "white_concrete")),
    an.EYE: dict(base=0.75, dither=0, ramp=("orange_concrete", "yellow_concrete", "ochre_froglight")),
    an.CRYSTAL: dict(style="horn", base=0.3, length=9, dither=0.4,
                     ramp=("red_terracotta", "orange_concrete", "honeycomb_block", "shroomlight", "ochre_froglight")),
    an.BLOOM: dict(base=0.55, dither=1.6, ramp=("green_terracotta", "red_terracotta", "orange_terracotta", "orange_concrete",
                                                "honeycomb_block", "yellow_concrete")),
    an.PUPIL: dict(base=0.0, dither=0, ramp=("black_concrete",)),
    an.MOUTH: dict(base=0.45, dither=0, ramp=("red_nether_bricks", "nether_wart_block", "red_terracotta", "pink_terracotta")),
}
LOOK[an.MEMBRANE]["dither"] = 0.6

if __name__ == "__main__":
    diorama.run("wyvern", build, LOOK)
