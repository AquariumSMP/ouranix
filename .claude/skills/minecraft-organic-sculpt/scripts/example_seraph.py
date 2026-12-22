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
    f = sdf.Field((0, 0, 0), (112, 116, 80))
    top = base.plinth(f, CX, CZ, 24)
    base.rock(f, CX, CZ, 19, 18, top, 16, seed=8, lumps=46)
    for x, z, h, r in ((-18, -6, 26, 4.2), (-14, -13, 17, 3.4), (19, -9, 14, 3.4), (16, 12, 8, 2.8)):
        base.spire(f, CX + x, CZ + z, top - 2, h, r)
    base.bushes(f, lambda x, z: base.ground(f, x, z),
                [(CX - 16, CZ + 8), (CX + 17, CZ - 4), (CX - 10, CZ - 14), (CX + 18, CZ + 5), (CX - 19, CZ - 2)],
                size=(2.0, 3.6))
    f.ellipsoid(P(0, 7, -1), (12, 8, 10), 3, an.ROCK)                        # pena bajo los pies
    base.pool(f, CX + 7, CZ + 14, 8, 6)
    base.column(f, CX - 17, CZ + 3, 19)
    base.column(f, CX + 15, CZ - 10, 30)
    base.column(f, CX + 19, CZ + 6, 7)
    base.tree(f, CX - 17, CZ - 9, 27, lean=(-0.5, 0, -0.1), r=2.4, seed=11)
    base.crystals(f, [(CX - 14, CZ + 9), (CX + 17, CZ + 10), (CX + 9, CZ - 13)], size=8)
    base.ferns(f, [(CX - 9, CZ + 16), (CX + 18, CZ - 2), (CX - 19, CZ + 2), (CX + 14, CZ - 13), (CX - 4, CZ - 17)], size=6.5)
    base.reeds(f, [(CX + 15, CZ + 14), (CX - 2, CZ + 18)], height=8)
    base.blooms(f, [(CX - 11, CZ + 14), (CX + 18, CZ + 12), (CX - 18, CZ - 7), (CX - 3, CZ + 17), (CX + 20, CZ - 2),
                    (CX + 2, CZ - 17)])

    # --- contrapposto: peso en la pierna derecha (+x), cadera alta a ese lado, hombros al reves, rodilla izquierda suelta
    skirt = rig.spline([P(3, 45, 0), P(5, 36, 0), P(3.5, 27, -1), P(-2, 19, -4), P(-12, 13, -8), P(-20, 14, -9)], 40)
    f.spine(skirt, rig.profile(40, [(0, 3.8), (0.15, 5.8), (0.5, 7.0), (0.75, 9.5), (1, 4.0)]), 0, an.ROBE, squash=(1.1, 0.9),
            up=(0, 0, 1), fold=(0.32, 9, 0.1))
    f.spine(rig.spline([P(4.5, 43, 1), P(5.5, 30, 2), P(6, 19, 3), P(7, 12, 5)], 20),
            rig.profile(20, [(0, 3.4), (0.5, 3.0), (1, 4.6)]), 2, an.ROBE, up=(0, 0, 1), fold=(0.3, 7, 0.1))   # pierna de apoyo
    f.limb(P(0.5, 42, 1), P(-3.5, 29, 8), 3.4, 3.2, 2.5, k=2.5, region=an.ROBE)              # rodilla adelantada
    f.limb(P(-3.5, 29, 8), P(-5, 17, 5), 2.5, 2.4, 2.0, k=2, region=an.ROBE)
    torso = rig.spline([P(3, 44, 0), P(0.5, 50, 0.6), P(-1.2, 56, 0)], 14)
    f.spine(torso, rig.profile(14, [(0, 3.8), (0.55, 4.2), (1, 5.2)]), 2, an.ROBE, squash=(1.15, 0.82), up=(0, 0, 1))
    for s in (-1, 1):
        f.ellipsoid(P(5.4 * s - 0.8, 56 - s * 1.2, 0), (3.2, 2.6, 3.0), 2.5, an.ROBE)        # hombros inclinados
        f.ellipsoid(P(2.0 * s - 0.3, 52.5, 2.6), 2.0, 2, an.ROBE)                             # busto
    f.spine(ring(P(2.8, 45.5, 0), 4.5, (1, 0.2, 0), (0, 0, 0.9)), 0.9, 0, an.TRIM)            # cinto ladeado
    for width, pts in ((4.5, [P(-5, 56, -4), P(-11, 44, -10), P(-18, 34, -11), P(-28, 30, -7)]),     # manto al viento
                       (3.5, [P(3, 54, -4), P(6, 40, -9), P(1, 28, -13), P(-8, 24, -15)])):
        f.spine(rig.spline(pts, 30), rig.profile(30, [(0, 2.5), (0.6, width), (1, 0.8)]), 1.0, an.HOOD, squash=(1.0, 0.3),
                up=(0, 0, 1), fold=(0.3, 5, 0.25))
    for pts in ([P(3, 45, 4), P(2, 36, 9), P(-4, 27, 11), P(-12, 24, 9), P(-20, 27, 7)],
                [P(4, 45, 4), P(9, 37, 7), P(10, 27, 8), P(14, 18, 9)]):                       # fajas
        f.spine(rig.spline(pts, 30), rig.profile(30, [(0, 1.0), (0.6, 1.5), (1, 0.6)]), 0, an.TRIM,
                squash=(1.0, 0.45), up=(0, 0, 1))

    # --- cabeza y capucha
    f.spine(rig.spline([P(-1.2, 56, 0), P(-2, 59, 0.8), P(-2, 62, 1.4)], 6), 2.0, 1.2, an.SKIN)
    head = P(-2, 66, 2)
    f.ellipsoid(head + (0, 1.0, -2.2), (6.8, 7.8, 5.8), 0.8, an.HOOD)
    f.spine(rig.spline([head + (0, 4, -5), head + (-1, -2, -7), head + (-3, -10, -7)], 10), np.linspace(3.8, 1.0, 10), 2,
            an.HOOD)                                                                           # punta de la capucha
    f.carve(head + (0, -0.6, 4.4), (5.4, 7.0, 4.6))
    f.ellipsoid(head + (0, -0.4, -0.3), (4.4, 6.0, 4.0), 0, an.SKIN)
    an.face(f, head, 4)
    for s in (-1, 1):                                                                          # mechones
        f.spine(rig.spline([head + (4.2 * s, 2.5, 1.5), head + (5.2 * s, -4, 2), head + (4.2 * s, -11, 3.4),
                            head + (6 * s - 1.5, -17, 2.6)], 20), np.linspace(1.5, 0.7, 20), 0.5, an.HAIR)
    f.spine(ring(head + (0, -0.4, 1.6), 6.6, (0.95, 0, 0), (0, 1.12, 0)), 0.7, 0, an.TRIM)    # ribete de la capucha
    halo = head + (0, 3, -7)
    f.spine(ring(halo, 11.0, (1, 0, 0), (0, 0.97, -0.22)), 0.85, 0, an.GLOW)
    for a in np.linspace(-1.25, 1.25, 7):
        d = np.array((np.sin(a), np.cos(a) * 0.97, -0.22 * np.cos(a)))
        f.leaf(halo + d * 11.5, halo + d * (15.0 + 2 * np.cos(3 * a)), 0.9, (0, 0.22, 1), an.METAL)

    # --- brazos: derecho extiende el baculo-farol lejos de la cara, izquierdo ofrece la mano abajo
    hand = P(19, 54, 8)
    for sh, el, hd in ((P(5.0, 55, 0), P(12.5, 49, 2), hand), (P(-6.6, 57, 0), P(-12, 49.5, 3), P(-17, 45, 10))):
        f.limb(sh, el, 2.2, 2.3, 1.6, k=1.5, region=an.ROBE)
        f.limb(el, hd, 1.5, 1.6, 1.0, at=0.25, k=0.8, region=an.SKIN)
        mouth = el + (hd - el) * 0.6
        drop = el + np.array((0, -11.0, -1.5))
        f.spine(rig.spline([el, (el + mouth) / 2, mouth], 10), np.linspace(1.9, 2.8, 10), 0.8, an.ROBE)      # manga
        f.triangles([(el, mouth, drop), (sh * 0.4 + el * 0.6, el, drop)], 0.9, an.ROBE)
        f.spine(np.array([el + (hd - el) * 0.56, el + (hd - el) * 0.64]), 2.7, 0, an.TRIM)
        f.ellipsoid(hd, (1.5, 1.5, 1.5), 0.6, an.SKIN)
        fwd = rig.unit(hd - el)
        for dx in (-1.2, 0, 1.2):
            f.spine(np.array([hd, hd + fwd * 2.6 + (dx, 0.3 - abs(dx) * 0.3, 0), hd + fwd * 3.8 + (dx * 1.3, 1.2, 0)]),
                    0.65, 0, an.SKIN)
    staff = [P(17, 12, 10), hand, P(23, 68, 6)]
    f.spine(rig.spline(staff, 40), 0.75, 0, an.METAL)
    lamp = P(24, 73, 5.5)
    f.spine(ring(lamp, 4.6, (1, 0, 0), (0, 1, 0)), 0.8, 0, an.METAL)
    f.ellipsoid(lamp, (2.0, 2.6, 2.0), 0, an.GLOW)
    for d in ((0, 1, 0), (0.7, 0.7, 0), (-0.7, 0.7, 0)):
        f.spine(np.array([lamp + np.array(d) * 4.6, lamp + np.array(d) * 8]), np.array([0.9, 0.62]), 0, an.METAL)

    # --- cuatro alas: par superior en V, par inferior barrido hacia abajo
    for s in (-1, 1):
        el, wr, tip = ((15, 68, -12), (26, 78, -9), (37, 92, 9)) if s > 0 else ((-16, 62, -12), (-30, 66, -8), (-44, 72, 11))
        an.feather_wing(f, P(3.5 * s, 55, -4), P(*el), P(*wr), P(*tip),
                        (-0.45 * s, -0.1, 1), 23, r=1.9, primaries=10, secondaries=9)
        an.feather_wing(f, P(3.5 * s, 49, -4), P(14 * s, 46, -10), P(25 * s, 40 - s, -9), P(33 * s, 27 - s * 2, 10),
                        (-0.45 * s, 0.1, 1), 17, r=1.5, primaries=8, secondaries=7)
    return f


NIGHT = ("blue_terracotta", "blue_concrete", "blue_concrete", "lapis_block")
PLUME = ("blue_terracotta", "purple_concrete", "amethyst_block", "purpur_block", "purpur_pillar",
         "diorite", "calcite", "white_concrete")
GOLD = ("brown_terracotta", "orange_terracotta", "yellow_terracotta", "raw_gold_block", "gold_block", "ochre_froglight")

LOOK = {
    an.ROBE: dict(style="cloth", base=0.55, ramp=NIGHT, trim=GOLD, folds=(9, 0.1, 0.3), dither=0.15),
    an.TRIM: dict(base=0.55, ramp=GOLD),
    an.BLOOM: dict(base=0.55, dither=1.6, ramp=("green_terracotta", "magenta_terracotta", "purpur_block", "pink_terracotta",
                                                "pearlescent_froglight")),
    an.CRYSTAL: dict(style="horn", base=0.35, length=8, dither=0.4,
                     ramp=("purple_concrete", "amethyst_block", "purpur_block", "pearlescent_froglight")),
    an.HOOD: dict(style="cloth", base=0.5, folds=(5, 0.25, 0.18), dither=0.3, ramp=("purple_terracotta", "purple_concrete", "amethyst_block", "purpur_block")),
    an.SKIN: dict(base=0.8, dither=0.2, ramp=("terracotta", "white_terracotta", "white_terracotta")),
    an.HAIR: dict(base=0.5, dither=0.4, ramp=("black_terracotta", "brown_terracotta", "brown_concrete", "orange_terracotta")),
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
