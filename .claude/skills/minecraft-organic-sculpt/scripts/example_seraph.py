"""Ejemplo: la Vigia del Farol, figura encapuchada de cuatro alas. Diseno original generado solo con codigo.

Uso:  python example_seraph.py [--out DIR] [--no-smooth] [--spawnproof]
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

CX, CZ = 56, 40
LIFT = 5  # la figura se apoya sobre la pena, no dentro de ella


def P(x, y, z):
    return np.array((CX + x, y + LIFT, CZ + z), float)


def ring(c, r, u, v, n=40):
    a = np.linspace(0, 2 * np.pi, n)[:, None]
    return np.asarray(c) + r * (np.cos(a) * np.asarray(u, float) + np.sin(a) * np.asarray(v, float))


def build():
    f = sdf.Field((0, 0, 0), (112, 112, 80))
    top = base.plinth(f, CX, CZ, 24)
    base.rock(f, CX, CZ, 19, 18, top, 16, seed=8, lumps=46)
    for x, z, h, r in ((-18, -6, 26, 4.2), (-14, -13, 17, 3.4), (19, -9, 14, 3.4), (16, 12, 8, 2.8)):
        base.spire(f, CX + x, CZ + z, top - 2, h, r)
    base.bushes(f, lambda x, z: base.ground(f, x, z),
                [(CX - 16, CZ + 8), (CX + 17, CZ - 4), (CX + 8, CZ + 15), (CX - 10, CZ - 14), (CX - 6, CZ + 17), (CX + 18, CZ + 5), (CX - 19, CZ - 2)], size=(2.0, 3.6))

    base.crystals(f, [(CX - 14, CZ + 9), (CX + 14, CZ + 7), (CX + 9, CZ - 13), (CX - 8, CZ + 15)], size=8)

    base.column(f, CX - 17, CZ + 3, 17)
    base.column(f, CX + 15, CZ - 10, 26)
    base.column(f, CX + 17, CZ + 9, 7)
    base.blooms(f, [(CX - 11, CZ + 14), (CX + 13, CZ + 13), (CX - 18, CZ - 7), (CX + 3, CZ + 18), (CX + 20, CZ - 2)])

    # --- tunica: cae desde la cintura con pliegues y cola hacia atras; contrapposto
    skirt = rig.spline([P(2, 44, 0), P(4.5, 35, 0.8), P(2, 26, 0), P(-3, 19, -3), P(-9, 13, -7)], 30)
    f.spine(skirt, rig.profile(30, [(0, 3.8), (0.2, 5.6), (0.6, 7.2), (1, 11.5)]), 0, an.ROBE, squash=(1.05, 0.9),
            up=(0, 0, 1), fold=(0.3, 9, 0.12))
    f.limb(P(3, 41, 1), P(4.5, 28, 7), 3.6, 3.6, 2.6, k=2.5, region=an.ROBE)          # rodilla adelantada
    f.limb(P(4.5, 28, 7), P(3.5, 17, 5), 2.6, 2.6, 2.0, k=2, region=an.ROBE)
    torso = rig.spline([P(2, 43, 0), P(0.3, 49, 0.4), P(-1.6, 55, 0)], 14)
    f.spine(torso, rig.profile(14, [(0, 3.7), (0.55, 4.2), (1, 5.0)]), 2, an.ROBE, squash=(1.15, 0.82), up=(0, 0, 1))
    for s in (-1, 1):
        f.ellipsoid(P(5.2 * s - 0.8, 55.5 + s * 0.6, 0), (3.0, 2.4, 2.8), 2.5, an.ROBE)     # hombros
        f.ellipsoid(P(2.0 * s - 0.5, 52, 2.6), 2.0, 2, an.ROBE)                              # busto
    f.spine(ring(P(1.8, 44.5, 0), 4.4, (1.1, 0.1, 0), (0, 0, 0.9)), 0.9, 0, an.TRIM)          # cinto
    for x0, pts in ((1, [P(2, 44, 4), P(5, 36, 8.5), P(8, 26, 9), P(13, 20, 7)]),
                    (-1, [P(-2, 44, 3.5), P(-6, 37, 7), P(-11, 32, 6), P(-18, 30, 2)])):      # fajas al viento
        f.spine(rig.spline(pts, 26), rig.profile(26, [(0, 1.0), (0.6, 1.6), (1, 0.6)]), 0, an.TRIM,
                squash=(1.0, 0.45), up=(0, 0, 1))

    # --- cabeza y capucha
    f.spine(rig.spline([P(-1.6, 55, 0), P(-2.6, 59, 0.6), P(-2.9, 62, 1.4)], 6), 1.9, 1.2, an.SKIN)
    head = P(-3.0, 65, 2.0)
    f.ellipsoid(head + (0, 1.2, -1.8), (6.0, 6.8, 5.6), 0.8, an.HOOD)
    f.spine(rig.spline([head + (0, 4, -5), head + (1, -2, -6.5), head + (2, -10, -6)], 10), np.linspace(3.5, 1.0, 10), 2,
            an.HOOD)                                                                           # punta de la capucha
    f.carve(head + (0, -0.8, 4.6), (4.6, 5.8, 4.8))
    f.ellipsoid(head, (3.9, 4.8, 3.6), 0, an.SKIN)
    for s in (-1, 1):
        f.stamp(head + (1.7 * s, 0.3, 3.2), 0.8, an.PUPIL)                                     # ojos entornados
        f.spine(rig.spline([head + (3.8 * s, 2.5, 1.4), head + (4.8 * s, -5, 1.6), head + (3.8 * s, -11, 3.2),
                            head + (5.4 * s, -16, 2.6)], 20), np.linspace(1.3, 0.7, 20), 0.5, an.HAIR)
    f.stamp(head + (0, -2.4, 3.1), 0.6, an.MOUTH)
    f.capsule(head + (0, 0.6, 3.4), head + (0, -0.9, 4.1), 0.62, 0.7, 0, an.SKIN)               # nariz
    f.spine(ring(head + (0, -0.6, 2.0), 5.4, (1, 0, 0), (0, 1.1, 0)), 0.7, 0, an.TRIM)          # ribete de la capucha
    f.spine(ring(head + (0, 2.5, -5.5), 10.0, (1, 0, 0), (0, 0.97, -0.22)), 0.85, 0, an.GLOW)      # halo
    for a in np.linspace(-1.15, 1.15, 7):
        d = np.array((np.sin(a), np.cos(a) * 0.97, -0.22 * np.cos(a)))
        f.leaf(head + (0, 2.5, -5.5) + d * 10.5, head + (0, 2.5, -5.5) + d * (14.0 + 2 * np.cos(3 * a)), 0.9,
               (0, 0.22, 1), an.METAL)

    # --- brazos: derecho sostiene el baculo-farol, izquierdo ofrece la mano
    for sh, el, hd in ((P(5.0, 56, 0), P(13.0, 52, 2.5), P(17, 61, 7)), (P(-6.4, 55, 0), P(-11, 47.5, 3), P(-15.5, 47, 9.5))):
        f.limb(sh, el, 2.1, 2.2, 1.6, k=1.5, region=an.ROBE)
        f.limb(el, hd, 1.5, 1.6, 0.95, at=0.25, k=0.8, region=an.SKIN)
        mouth = el + (hd - el) * 0.62
        drop = el + np.array((0, -9.0, -1.5))
        f.spine(rig.spline([el, (el + mouth) / 2, mouth], 10), np.linspace(1.9, 2.6, 10), 0.8, an.ROBE)      # manga
        f.triangles([(el, mouth, drop), (sh * 0.4 + el * 0.6, el, drop)], 0.9, an.ROBE)
        f.spine(np.array([el + (hd - el) * 0.58, el + (hd - el) * 0.66]), 2.7, 0, an.TRIM)
        f.ellipsoid(hd, (1.4, 1.4, 1.4), 0.6, an.SKIN)
        for i, dx in enumerate((-1.1, 0, 1.1)):
            fwd = rig.unit(hd - el)
            f.spine(np.array([hd, hd + fwd * 2.4 + (dx, 0.3 - abs(dx) * 0.3, 0), hd + fwd * 3.4 + (dx * 1.3, 1.2, 0)]),
                    0.65, 0, an.SKIN)
    hand = P(17, 61, 7)
    staff = [P(20, 12, 9), hand, P(16, 72, 6)]
    f.spine(rig.spline(staff, 40), 0.75, 0, an.METAL)
    lamp = P(16, 78, 6)
    f.spine(ring(lamp, 5.2, (1, 0, 0), (0, 1, 0)), 0.8, 0, an.METAL)
    f.ellipsoid(lamp, (2.2, 2.8, 2.2), 0, an.GLOW)
    for d in ((0, 1, 0), (0.7, 0.7, 0), (-0.7, 0.7, 0)):
        f.spine(np.array([lamp + np.array(d) * 5.2, lamp + np.array(d) * 9]), np.array([0.9, 0.62]), 0, an.METAL)

    # --- cuatro alas: par superior en V, par inferior barrido hacia abajo
    for s in (-1, 1):
        el, wr, tip = ((15, 68, -11), (25, 78, -10), (38, 92, -1)) if s > 0 else ((-16, 62, -11), (-29, 66, -10), (-47, 72, -1))
        an.feather_wing(f, P(3.5 * s, 55, -4), P(*el), P(*wr), P(*tip),
                        (-0.28 * s, -0.1, 1), 23, r=1.9, primaries=10, secondaries=9)
        an.feather_wing(f, P(3.5 * s, 49, -4), P(14 * s, 46, -10), P(25 * s, 40 - s, -9), P(36 * s, 27 - s * 2, -2),
                        (-0.3 * s, 0.1, 1), 17, r=1.5, primaries=8, secondaries=7)
    return f


NIGHT = ("blue_terracotta", "blue_concrete", "blue_concrete", "lapis_block", "light_blue_terracotta",
         "light_blue_concrete")
PLUME = ("blue_terracotta", "purple_concrete", "amethyst_block", "purpur_block", "purpur_pillar",
         "diorite", "calcite", "white_concrete")
GOLD = ("brown_terracotta", "orange_terracotta", "yellow_terracotta", "raw_gold_block", "gold_block", "ochre_froglight")

LOOK = {
    an.ROBE: dict(style="cloth", base=0.55, ramp=NIGHT, trim=GOLD, stripe=0.09),
    an.TRIM: dict(base=0.55, ramp=GOLD),
    an.BLOOM: dict(base=0.55, dither=1.6, ramp=("green_terracotta", "magenta_terracotta", "purpur_block", "pink_terracotta",
                                                "pearlescent_froglight")),
    an.CRYSTAL: dict(style="horn", base=0.35, length=8, dither=0.4,
                     ramp=("purple_concrete", "amethyst_block", "purpur_block", "pearlescent_froglight")),
    an.HOOD: dict(style="cloth", base=0.55, ramp=("black_terracotta", "blue_terracotta", "blue_concrete", "lapis_block", "light_blue_terracotta")),
    an.SKIN: dict(base=0.66, dither=0.35, ramp=("brown_terracotta", "terracotta", "white_terracotta", "smooth_sandstone", "bone_block")),
    an.HAIR: dict(base=0.45, ramp=("black_terracotta", "blue_terracotta", "purple_terracotta", "light_blue_terracotta", "light_gray_terracotta")),
    an.PUPIL: dict(base=0.0, dither=0, ramp=("brown_terracotta",)),
    an.MOUTH: dict(base=0.5, dither=0, ramp=("pink_terracotta",)),
    an.METAL: dict(base=0.6, ramp=GOLD),
    an.GLOW: dict(base=0.85, dither=0.5, ramp=("shroomlight", "ochre_froglight", "pearlescent_froglight")),
    an.FEATHER_C: dict(style="feather", base=0.82, gain=0.06, dither=0.4, ramp=PLUME),
    an.FEATHER_S: dict(style="feather", base=0.56, gain=0.28, dither=0.4, ramp=PLUME),
    an.FEATHER_P: dict(style="feather", base=0.22, gain=0.36, ramp=PLUME, tip=GOLD, tip_from=0.78),
}

if __name__ == "__main__":
    diorama.run("seraph", build, LOOK)
