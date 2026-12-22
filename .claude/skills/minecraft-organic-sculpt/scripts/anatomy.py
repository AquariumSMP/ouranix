"""Anatomia parametrica sobre un sdf.Field: patas digitigradas, cabeza, alas de membrana y de plumas, pliegues, placas.

Todo entra en el MISMO campo con una region por parte; paint.py decide el color despues. Coordenadas de rejilla,
y arriba, la criatura mira a +z. Ver references/anatomia.md para proporciones.
"""
import numpy as np

import rig
from rig import V, unit

# regiones (paint.py pinta por region)
(BODY, LIMB, MEMBRANE, WINGBONE, HORN, CLAW, TOOTH, EYE, PUPIL, MOUTH, PLATE, FEATHER_P, FEATHER_S, FEATHER_C,
 ROBE, TRIM, SKIN, ROCK, PLINTH, LEAF, METAL, GLOW, HAIR, HOOD, CRYSTAL, BLOOM, RUIN) = range(1, 28)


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
    f.limb(hip, knee, r * 1.05, r * 1.6, r * 0.55, at=0.3, off=-fwd * r * 0.3, k=3, region=LIMB)
    f.limb(knee, ankle, r * 0.6, r * 0.75, r * 0.34, at=0.28, off=-fwd * r * 0.3, k=2.5, region=LIMB)
    f.limb(ankle, ball, r * 0.4, r * 0.42, r * 0.45, at=0.5, k=1.5, region=LIMB)
    f.ellipsoid(knee, r * 0.62, 2, LIMB)
    f.ellipsoid(ball, (r * 0.62, r * 0.42, r * 0.7), 1.5, LIMB)
    toes(f, ball, fwd, toe)
    cone(f, [ankle, ankle - fwd * r * 0.7 + V(0, r * 0.25, 0), ankle - fwd * r * 1.0 - V(0, r * 0.2, 0)],
         r * 0.18, 0.3, CLAW, 8)


def head(f, base, yaw, pitch, L, gape=28.0, horn=1.0):
    """Craneo en cuna con cejas, cuencas con ojo y pupila, mandibula abierta con bisagra, dientes y cuernos.
    base = nuca; L = largo craneo-hocico. Devuelve el marco local at(lado, arriba, adelante)."""
    fw = rig.direction(yaw, pitch)
    rt = unit(np.cross(V(0, 1, 0), fw))
    up = np.cross(fw, rt)

    def at(x, y, z):
        return np.asarray(base, float) + rt * x * L + up * y * L + fw * z * L

    skull = rig.spline([at(0, 0, -0.02), at(0, 0.035, 0.22), at(0, 0.0, 0.5), at(0, -0.035, 0.76), at(0, -0.02, 0.98)], 30)
    f.spine(skull, rig.profile(30, [(0, 0.15 * L), (0.22, 0.19 * L), (0.5, 0.12 * L), (0.8, 0.095 * L), (1, 0.065 * L)]),
            1.5, BODY, squash=(1.12, 0.82))
    for s in (-1, 1):
        f.spine(rig.spline([at(s * 0.08, 0.1, 0.56), at(s * 0.17, 0.165, 0.38), at(s * 0.2, 0.15, 0.2), at(s * 0.18, 0.13, 0.02)], 14),
                rig.profile(14, [(0, 0.03 * L), (0.35, 0.065 * L), (1, 0.035 * L)]), 1.0, LIMB)
        f.ellipsoid(at(s * 0.13, -0.05, 0.12), (0.09 * L, 0.11 * L, 0.11 * L), 1.5, BODY)     # masetero
        f.carve(at(s * 0.225, 0.065, 0.37), 0.11 * L, 0.8)
        eye = at(s * 0.135, 0.065, 0.37)
        f.stamp(eye, 0.095 * L, PUPIL)                                     # cuenca oscura: enmarca el ojo
        f.ellipsoid(eye, 0.062 * L, 0, EYE)
        for dy in (-0.018, 0.018):                                        # pupila en rendija
            f.stamp(at(s * 0.195, 0.065 + dy, 0.385), 0.75, PUPIL)
        f.ellipsoid(at(s * 0.06, 0.06, 0.9), 0.045 * L, 0.8, BODY)                           # narina
        f.carve(at(s * 0.085, 0.085, 0.96), 0.03 * L)
    hinge = at(0, -0.075, 0.14)
    g = np.radians(gape)
    jf, ju = fw * np.cos(g) - up * np.sin(g), up * np.cos(g) + fw * np.sin(g)

    def jaw(x, y, z):
        return hinge + rt * x * L + ju * y * L + jf * z * L

    pts = rig.spline([jaw(0, 0, -0.03), jaw(0, -0.045, 0.3), jaw(0, -0.035, 0.75)], 18)
    f.spine(pts, rig.profile(18, [(0, 0.085 * L), (0.4, 0.075 * L), (1, 0.04 * L)]), 0.8, BODY, squash=(1.25, 0.72))
    for t in np.linspace(0.15, 0.7, 5):                                    # paladar y lengua
        f.stamp(jaw(0, 0.02, t), 0.065 * L, MOUTH)
        f.stamp(at(0, -0.095, 0.3 + t * 0.8), 0.06 * L, MOUTH)
    f.spine(rig.spline([jaw(0, 0.01, 0.1), jaw(0, 0.04, 0.4), jaw(0, 0.01, 0.66)], 8), 0.035 * L, 0, MOUTH, squash=(1.4, 0.6))
    for s in (-1, 1):
        for i, z in enumerate((0.93, 0.8, 0.66, 0.52, 0.42)):                 # dientes
            fang = 1.6 if i == 1 else 1.0 - i * 0.08
            w = 0.055 + (1 - z) * 0.09
            cone(f, [at(s * w, -0.07, z), at(s * (w + 0.008), -0.07 - 0.11 * fang, z + 0.012)], 0.026 * L, 0.35, TOOTH, 5)
            if i < 4:
                zz = 0.72 - i * 0.13
                cone(f, [jaw(s * (0.05 + (1 - zz) * 0.05), 0.0, zz), jaw(s * (0.055 + (1 - zz) * 0.05), 0.085 * fang, zz)],
                     0.022 * L, 0.35, TOOTH, 5)
        h = horn
        cone(f, [at(s * 0.13, 0.14, 0.14), at(s * 0.24, 0.3, -0.12 * h), at(s * 0.3, 0.36, -0.46 * h),
                 at(s * 0.27, 0.48, -0.78 * h)], 0.085 * L, 0.4, HORN, 26, rings=0.1)
        cone(f, [at(s * 0.17, 0.03, 0.06), at(s * 0.34, 0.05, -0.18 * h), at(s * 0.43, 0.14, -0.38 * h)], 0.055 * L, 0.4, HORN, 14)
        for i, (y, z) in enumerate(((-0.06, 0.1), (-0.13, 0.17))):           # pinchos de la mejilla
            cone(f, [at(s * 0.16, y, z), at(s * 0.27, y - 0.04, z - 0.16 - i * 0.02)], 0.035 * L, 0.35, HORN, 7)
    cone(f, [at(0, 0.08, 0.86), at(0, 0.17, 0.82), at(0, 0.2, 0.75)], 0.035 * L, 0.4, HORN, 7)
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
    f.limb(sh, el, r, r * 1.3, r * 0.65, at=0.3, k=2.5, region=LIMB)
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

    def feather(root, direction, ln, width, layer, region, idx):
        a = root + n * layer
        b = a + unit(direction) * ln - n * 0.6
        f.leaf(a, b, width, n, region, thick=0.75, camber=ln * 0.04, v=idx)

    for i in range(primaries):
        t = i / (primaries - 1)
        root = wr + (tp - wr) * t * 0.96
        direction = d_hand * (1 - t ** 0.9) + out * (0.12 + 0.88 * t ** 0.9) + unit(wr - el) * 0.08
        feather(root, direction, length * (0.78 + 0.3 * np.sin(np.pi * min(t * 0.75 + 0.15, 1))), w, (i % 2) * 0.45,
                FEATHER_P, i)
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
