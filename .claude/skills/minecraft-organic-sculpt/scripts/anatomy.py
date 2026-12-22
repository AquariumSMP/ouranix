"""Anatomia parametrica sobre un sdf.Field: patas digitigradas, cabeza, alas de membrana y de plumas, pliegues, placas.

Todo entra en el MISMO campo con una region por parte; paint.py decide el color despues. Coordenadas de rejilla,
y arriba, la criatura mira a +z. Ver references/anatomia.md para proporciones.
"""
import numpy as np

import rig
import voxlib as vl
from rig import V, unit

# regiones (paint.py pinta por region)
(BODY, LIMB, MEMBRANE, WINGBONE, HORN, CLAW, TOOTH, EYE, PUPIL, MOUTH, PLATE, FEATHER_P, FEATHER_S, FEATHER_C,
 ROBE, TRIM, SKIN, ROCK, PLINTH, LEAF, METAL, GLOW, HAIR, HOOD, CRYSTAL, BLOOM, RUIN,
 HEAD, BROW, LIP, WOOD, FERN) = range(1, 33)


def cone(f, ctrl, r0, r1, region, n=14, rings=0.0):
    """Cono curvo (cuerno, garra, diente, pincho) por los puntos de control; rings ondula el radio."""
    pts = rig.spline(ctrl, n)
    radii = np.linspace(r0, r1, n) * (1 + rings * np.sin(np.arange(n) * 2.1))
    f.spine(pts, np.maximum(radii, 0.62), 0, region)


def toes(f, ball, forward, size, spread=34.0, back=True):
    """Dedos con nudillo alto y garra curva que toca el suelo. ball = almohadilla del pie (y ~ suelo + size*0.3)."""
    yaw = np.degrees(np.arctan2(forward[0], forward[2]))
    dirs = [(yaw - spread, 1.0), (yaw, 1.15), (yaw + spread, 1.0)] + ([(yaw + 180, 0.65)] if back else [])
    drop = size * 0.3
    for a, ln in dirs:
        d = rig.direction(a, 0)
        knuckle = ball + d * size * 0.75 * ln + V(0, size * 0.18, 0)
        tip = ball + d * size * 1.4 * ln - V(0, drop * 0.4, 0)
        f.spine(rig.spline([ball, knuckle, tip], 8), np.linspace(size * 0.34, size * 0.19, 8), 1.2, LIMB)
        cone(f, [tip, tip + d * size * 0.45 + V(0, size * 0.05, 0), tip + d * size * 0.7 - V(0, drop, 0)],
             size * 0.2, 0.3, CLAW, 8)


def leg(f, hip, ball, thigh, shin, meta, r, forward=(0, 0, 1), toe=6.0):
    """Pata digitigrada: cadera -> rodilla (adelante) -> corvejon (atras y alto) -> almohadilla -> dedos."""
    fwd = unit(forward)
    ankle = ball + unit(V(0, 1, 0) - fwd * 0.55) * meta
    knee, ankle = rig.ik2(hip, ankle, thigh, shin, fwd + V(0, 0.2, 0))
    f.limb(hip, knee, r * 1.0, r * 1.22, r * 0.55, at=0.3, off=-fwd * r * 0.3, k=3, region=LIMB)
    f.limb(knee, ankle, r * 0.6, r * 0.75, r * 0.34, at=0.28, off=-fwd * r * 0.3, k=2.5, region=LIMB)
    f.limb(ankle, ball, r * 0.4, r * 0.42, r * 0.45, at=0.5, k=1.5, region=LIMB)
    f.ellipsoid(knee, r * 0.62, 2, LIMB)
    f.ellipsoid(ball, (r * 0.62, r * 0.42, r * 0.7), 1.5, LIMB)
    toes(f, ball, fwd, toe)
    cone(f, [ankle, ankle - fwd * r * 0.7 + V(0, r * 0.25, 0), ankle - fwd * r * 1.0 - V(0, r * 0.2, 0)],
         r * 0.18, 0.3, CLAW, 8)


def head(f, base, yaw, pitch, L, gape=28.0, horn=1.0):
    """Craneo en cuna (plano arriba, hocico estrecho), ceja en visera, ojo saliente con anillo oscuro y pupila en
    rendija, labio claro, mandibula abierta con dientes separados y cuernos. Regiones propias (HEAD, BROW, LIP) para
    pintarlo limpio. L >= 36 para que los rasgos se lean. base = nuca. Devuelve el marco local at(lado, arriba, adelante)."""
    fw = rig.direction(yaw, pitch)
    rt = unit(np.cross(V(0, 1, 0), fw))
    up = np.cross(fw, rt)

    def at(x, y, z):
        return np.asarray(base, float) + rt * x * L + up * y * L + fw * z * L

    def bar(pts, radii, region, n=16, **kw):
        f.spine(rig.spline(pts, n), rig.profile(n, radii), kw.pop("k", 0.8), region, **kw)

    bar([at(0, 0, -0.02), at(0, 0.02, 0.2), at(0, 0.0, 0.45)], [(0, 0.13 * L), (0.45, 0.17 * L), (1, 0.105 * L)], HEAD,
        squash=(1.2, 0.8))                                                              # caja craneal
    bar([at(0, -0.005, 0.4), at(0, -0.02, 0.7), at(0, -0.01, 0.97)], [(0, 0.105 * L), (0.6, 0.075 * L), (1, 0.062 * L)],
        HEAD, squash=(1.05, 0.92))                                                      # hocico
    bar([at(0, 0.09, 0.55), at(0, 0.055, 0.78), at(0, 0.06, 0.94)], [(0, 0.035 * L), (1, 0.028 * L)], BROW, k=1.5)
    for s in (-1, 1):
        bar([at(s * 0.06, -0.075, 0.95), at(s * 0.1, -0.08, 0.6), at(s * 0.175, -0.07, 0.3), at(s * 0.16, -0.05, 0.08)],
            [(0, 0.022 * L), (1, 0.035 * L)], LIP, k=0.6)
        f.ellipsoid(at(s * 0.13, -0.035, 0.13), (0.085 * L, 0.095 * L, 0.1 * L), 1.5, HEAD)     # masetero
        f.carve(at(s * 0.225, 0.04, 0.37), 0.12 * L, 1.0)                                       # cuenca
        eye = at(s * 0.125, 0.04, 0.37)
        f.ellipsoid(eye, 0.085 * L, 0, EYE)
        for dy in np.linspace(-0.055, 0.055, 9):                                                # rendija vertical
            f.stamp(at(s * (0.125 + np.sqrt(max(0.085 ** 2 - dy ** 2, 0))), 0.04 + dy, 0.375), 1.15, PUPIL)
        bar([at(s * 0.07, 0.085, 0.56), at(s * 0.2, 0.155, 0.42), at(s * 0.215, 0.135, 0.24), at(s * 0.17, 0.13, 0.04)],
            [(0, 0.028 * L), (0.35, 0.058 * L), (1, 0.03 * L)], BROW)                            # ceja en visera
        bar([at(s * 0.19, -0.02, 0.5), at(s * 0.21, -0.03, 0.34), at(s * 0.2, 0.0, 0.14)], [(0, 0.02 * L), (1, 0.04 * L)],
            BROW)                                                                                # arco cigomatico
        f.ellipsoid(at(s * 0.05, 0.045, 0.93), 0.042 * L, 0.8, HEAD)                             # narina
        f.stamp(at(s * 0.085, 0.06, 0.965), 0.032 * L, PUPIL)
    hinge = at(0, -0.09, 0.14)
    g = np.radians(gape)
    jf, ju = fw * np.cos(g) - up * np.sin(g), up * np.cos(g) + fw * np.sin(g)

    def jaw(x, y, z):
        return hinge + rt * x * L + ju * y * L + jf * z * L

    bar([jaw(0, -0.01, -0.03), jaw(0, -0.035, 0.3), jaw(0, -0.02, 0.76)], [(0, 0.085 * L), (0.4, 0.065 * L), (1, 0.038 * L)],
        LIP, squash=(1.3, 0.68))
    for t in np.linspace(0.12, 0.62, 6):                                    # fauces: suelo y paladar rojos
        f.stamp(jaw(0, 0.02, t), 0.07 * L, MOUTH)
        f.stamp(at(0, -0.1, 0.2 + t * 0.8), 0.058 * L, MOUTH)
    bar([jaw(0, 0.02, 0.1), jaw(0, 0.055, 0.42), jaw(0, 0.02, 0.68)], [(0, 0.035 * L), (1, 0.028 * L)], MOUTH, n=8, k=0,
        squash=(1.4, 0.6))
    for s in (-1, 1):
        for i, (z, long) in enumerate(((0.92, 0.8), (0.79, 1.3), (0.62, 0.65), (0.46, 0.65))):       # pocos y separados
            w = 0.06 + (1 - z) * 0.1
            cone(f, [at(s * w, -0.075, z), at(s * (w + 0.012), -0.075 - 0.085 * long, z + 0.012)], 0.033 * L, 0.3, TOOTH, 6)
        for z, long in ((0.7, 1.1), (0.52, 0.6)):
            cone(f, [jaw(s * (0.045 + (1 - z) * 0.06), 0.0, z), jaw(s * (0.055 + (1 - z) * 0.06), 0.085 * long, z)],
                 0.028 * L, 0.3, TOOTH, 6)
        h = horn
        cone(f, [at(s * 0.12, 0.13, 0.12), at(s * 0.21, 0.24, -0.14 * h), at(s * 0.28, 0.27, -0.48 * h),
                 at(s * 0.27, 0.39, -0.74 * h)], 0.078 * L, 0.4, HORN, 30, rings=0.1)
        cone(f, [at(s * 0.17, 0.02, 0.06), at(s * 0.31, 0.03, -0.17 * h), at(s * 0.38, 0.11, -0.35 * h)], 0.045 * L, 0.4, HORN, 14)
        for i, (y, z) in enumerate(((-0.07, 0.1), (-0.14, 0.18))):                                  # barbas
            cone(f, [at(s * 0.14, y, z), at(s * 0.23, y - 0.05, z - 0.15 - i * 0.02)], 0.03 * L, 0.35, HORN, 7)
    cone(f, [at(0, 0.1, 0.9), at(0, 0.18, 0.86), at(0, 0.2, 0.79)], 0.032 * L, 0.4, HORN, 7)
    return at


def bat_wing(f, shoulder, elbow, wrist, tips, anchor, normal, r=3.4, scallop=0.3, billow=5.0, sag=4.0):
    """Ala de murcielago: humero, antebrazo, pulgar, len(tips) dedos curvos y membrana con vientre y borde festoneado.
    anchor = punto del flanco donde muere la membrana; normal = hacia donde se abomba. u = 0 (muneca) .. 1 (borde)."""
    sh, el, wr, an = (np.asarray(p, float) for p in (shoulder, elbow, wrist, anchor))
    n = unit(normal)
    nt, nw = 14, 9

    def finger(a, b, bow):
        mid = a + (b - a) * 0.5 + n * bow + V(0, sag, 0)
        return rig.spline([a, mid, b], nt)

    curves = [finger(wr, np.asarray(t, float), billow * 0.45) for t in tips]
    curves.append(rig.spline([wr, el + (an - el) * 0.25, an], nt))       # borde interno hasta el flanco
    for i, (a, b) in enumerate(zip(curves, curves[1:])):
        last = i == len(curves) - 2
        t = np.linspace(0, 1, nt)[:, None, None]
        w = np.linspace(0, 1, nw)[None, :, None]
        p = a[:, None] * (1 - w) + b[:, None] * w
        arch = np.sin(np.pi * w)
        p = p - (p - wr) * (scallop * (0.6 if last else 1) * arch * t ** 2.5)      # festones entre puntas
        p = p + n * (billow * (1.3 if last else 1) * arch * np.sin(np.pi * t * 0.85))
        tris, uv = [], []
        for x in range(nt - 1):
            for y in range(nw - 1):
                q = p[x, y], p[x + 1, y], p[x + 1, y + 1], p[x, y + 1]
                for tri in ((q[0], q[1], q[2]), (q[0], q[2], q[3])):
                    tris.append(tri)
                    uv.append(((x + 0.5) / (nt - 1), (y + 0.5) / (nw - 1)))
        f.triangles(tris, 0.9, MEMBRANE, uv)
    mid = (sh + wr) / 2 + (el - (sh + wr) / 2) * 0.35                         # propatagio delantero
    f.triangles([(sh, el, mid), (el, wr, mid)], 0.9, MEMBRANE, [(0.35, 0.5), (0.3, 0.5)])
    f.limb(sh, el, r * 1.35, r * 1.65, r * 0.7, at=0.25, k=4, region=LIMB)
    f.limb(el, wr, r * 0.75, r * 0.85, r * 0.5, at=0.25, k=1.5, region=LIMB, u0=30)
    f.ellipsoid(el, r * 0.72, 1.5, LIMB)
    f.ellipsoid(wr, r * 0.7, 1, LIMB)
    for c in curves[:-1]:
        f.spine(c, rig.profile(nt, [(0, r * 0.45), (0.35, r * 0.3), (0.4, r * 0.36), (1, 0.62)]), 0, WINGBONE)
        d = unit(c[-1] - c[-3])
        cone(f, [c[-1], c[-1] + d * 2.5 - V(0, 0.8, 0), c[-1] + d * 3 - V(0, 3, 0)], 0.75, 0.4, CLAW, 7)
    out = unit(wr - el)
    cone(f, [wr, wr + out * r + V(0, r * 1.4, 0), wr + out * r * 2.3 + V(0, r * 0.9, 0)], r * 0.36, 0.4, CLAW, 10)


def feather_wing(f, shoulder, elbow, wrist, tip, normal, length, r=2.2, primaries=11, secondaries=10):
    """Ala de plumas por capas: primarias (mano), secundarias (antebrazo) y dos filas de coberteras, escalonadas
    a lo largo de `normal` (cara visible del ala). length = largo de las primarias mayores."""
    sh, el, wr, tp = (np.asarray(p, float) for p in (shoulder, elbow, wrist, tip))
    n = unit(normal)

    def down(span):
        d = np.cross(n, unit(span))
        return d if d[1] < 0 else -d

    d_in, out = down(wr - el), unit(tp - wr)
    d_hand = down(tp - wr)
    w = length * 0.085
    rng = np.random.default_rng(int(abs(tp).sum() * 7))

    def feather(root, direction, ln, width, layer, region, idx, bend=0.14):
        ln *= rng.uniform(0.86, 1.1) * (1.1 if idx % 3 == 1 else 0.94)          # mechones de tres
        d = unit(unit(direction) + rng.uniform(-0.06, 0.06, 3))
        a = root + n * (layer + rng.uniform(-0.25, 0.25))
        curl = unit(out - (out @ d) * d)                                         # la punta se curva hacia fuera
        mid = a + d * ln * 0.55 - n * 0.2
        end = a + d * ln + curl * ln * bend * rng.uniform(0.6, 1.4) - n * rng.uniform(0.2, 1.2)
        pts = rig.spline([a, mid, end], 7)
        for i in range(6):                                                       # la hoja sigue la curva
            f.leaf(pts[i], pts[i + 1], width * (0.6, 0.95, 1.0, 0.95, 0.75, 0.4)[i], n, region, thick=0.7, v=idx,
                   urange=(i / 6, (i + 1) / 6), taper=False)

    for i in range(primaries):
        t = i / (primaries - 1)
        root = wr + (tp - wr) * t * 0.96
        direction = d_hand * (1 - t ** 0.9) + out * (0.12 + 0.88 * t ** 0.9) + unit(wr - el) * 0.08
        feather(root, direction, length * (0.78 + 0.3 * np.sin(np.pi * min(t * 0.75 + 0.15, 1))), w, (i % 2) * 0.45,
                FEATHER_P, i, 0.2)
    for i in range(secondaries):
        t = i / secondaries
        root = el + (wr - el) * t
        feather(root, d_in + out * 0.12 * t, length * (0.62 + 0.14 * t), w * 1.1, 0.9 + (i % 2) * 0.45, FEATHER_S, i)
    for i in range(5):                                                       # escapulares: unen ala y cuerpo
        t = i / 5
        feather(sh + (el - sh) * t, down(el - sh) + out * 0.1 * t, length * (0.34 + 0.24 * t), w * 1.15, 1.2, FEATHER_S, i)
    lead = rig.spline([sh, el, wr, wr + (tp - wr) * 0.55, tp], 44)
    for row, (ln, layer) in enumerate(((0.36, 1.9), (0.2, 2.8))):
        for i in range(1 + row, 42, 3 - row):
            t = i / 43
            d = d_in * (1 - t) + d_hand * t + out * max(t - 0.55, 0) * 1.4
            feather(lead[i] + V(0, 0.6, 0), d, length * ln * (1.0 - 0.35 * max(t - 0.7, 0) / 0.3), w * 0.85, layer,
                    FEATHER_C, i)
    f.spine(lead, rig.profile(44, [(0, r * 1.25), (0.3, r), (0.75, r * 0.7), (1, 0.7)]) , 1.0, FEATHER_C)


# cara humana como pixel art (9 de ancho, filas de arriba abajo): se lee a distancia, un elipsoide pintado no
FACE = ("HHHHHHHHH",
        "HHHS.SHHH",
        "HHS...SHH",
        "HS.....SH",
        "H.BB.BB.H",
        "H.WE.EW.H",
        "H...n...H",
        "H...n...H",
        "H..LLL..H",
        "HS..l..SH",
        " HS...SH ",
        "  HS.SH  ")
FACE_KEY = {".": "white_terracotta", "S": "brown_terracotta", "H": "brown_terracotta", "B": "terracotta",
            "W": "calcite", "E": "blue_terracotta", "n": "white_terracotta", "L": "red_terracotta", "l": "pink_terracotta"}


def face(f, center, depth):
    """Rostro plano en z = center.z + depth, centrado en `center` (coordenadas enteras), con nariz de 1 bloque."""
    cx, cy, cz = (int(round(v)) for v in center)
    z = cz + depth

    def decal(grid, field):
        for r, row in enumerate(FACE):
            for i, ch in enumerate(row):
                if ch == " ":
                    continue
                x, y = cx + i - 4, cy + 5 - r
                grid.blocks[x, y, z + 1:z + 4] = 0
                grid.owner[x, y, z + 1:z + 4] = 0
                for dz in (-1, 0):
                    grid.put("body", x, y, z + dz, vl.B(FACE_KEY[ch]))
        for y in (cy - 1, cy - 2):
            grid.put("body", cx, y, z + 1, vl.B(FACE_KEY["n"]))

    f.posts.append(decal)


def plates(f, pts, radii, every, height, region=PLATE, lean=0.7, width=None, squash_v=1.0, up=(0, 1, 0)):
    """Cresta de placas/pinchos aplanados sobre el lomo de una espina (pts, radii), inclinadas hacia la cola."""
    tan, nor, side = rig.frames(pts, up)
    s = rig.arclen(pts)
    for i, d in enumerate(np.arange(every * 0.5, s[-1] - every * 0.5, every)):
        j = int(np.searchsorted(s, d))
        r = np.broadcast_to(radii, len(pts))[j] * squash_v
        h = height(d / s[-1]) if callable(height) else height
        if h < 1:
            continue
        back = -tan[j] if tan[j][2] >= 0 or abs(tan[j][1]) > 0.7 else tan[j]
        a = pts[j] + nor[j] * r * 0.8
        f.leaf(a, a + unit(nor[j] + back * lean) * (h + r * 0.2), width or every * 0.5, side[j], region, thick=0.7, v=i)
