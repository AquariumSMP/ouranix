"""Pintado por region: rampas de 6-8 bloques, escamas en coordenadas de la curva, tramado Bayer, luz y oclusion.

look = {region: dict(ramp=(...oscuro -> claro), style="scales|membrane|feather|horn|cloth|rock|flat", base=0.55, ...)}
shell(field, grid, look, piece_of) pinta la piel hueca de grosor 2 del campo en la rejilla.
"""
import numpy as np

import voxlib as vl

KEY = np.array((0.35, 0.8, 0.5)) / np.linalg.norm((0.35, 0.8, 0.5))
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0 + 1 / 32


def occupancy(solid, cells, radius):
    """Fraccion de solido en un cubo (2r+1)^3 alrededor de cada celda."""
    r = radius
    s = np.pad(solid.astype(np.int32), ((r + 1, r),) * 3).cumsum(0).cumsum(1).cumsum(2)
    i, j, k = cells
    w = 2 * r + 1
    total = 0
    for dx, sx in ((w, 1), (0, -1)):
        for dy, sy in ((w, 1), (0, -1)):
            for dz, sz in ((w, 1), (0, -1)):
                total = total + sx * sy * sz * s[i + dx, j + dy, k + dz]
    return total / w ** 3


def _pick(value, ramp, x, y, z, dither):
    ids = vl.Bs(*ramp)
    th = BAYER[(x + 2 * y) % 4, (z + y) % 4]
    idx = np.clip(np.floor(value * (len(ids) - 1) + 0.5 + (th - 0.5) * dither), 0, len(ids) - 1)
    return ids[idx.astype(int)]


def _style(spec, light, u, v, nrm, x, y, z):
    """(valor 0..1, mascaras de rampa alternativa [(mascara, rampa, valor)])."""
    style, base = spec.get("style", "flat"), spec.get("base", 0.55)
    val = base + light
    alt = []
    if style == "scales":
        p, size = spec.get("period", 5.0), spec.get("scale", 0.22)
        row = np.floor(u / p)
        col = v / (2 * np.pi) * spec.get("cols", 14) + np.mod(row, 2) * 0.5        # filas al tresbolillo
        d = u / p - row + 0.45 * (2 * np.abs(col - np.floor(col) - 0.5)) ** 2        # borde en arco
        val = val - light * 0.75 + np.where(d < 0.3, -size, 0) + np.where((d > 0.3) & (d < 0.62), size * 0.6, 0)
        val = val - spec.get("dorsal", 0.14) * np.clip(1 - np.abs(v) / 1.1, 0, 1)
        if "belly" in spec:
            m = np.abs(v) > spec.get("belly_from", 2.25)
            band = np.where(np.mod(u, 3.0) < 1.0, -0.22, 0.05)
            alt.append((m, spec["belly"], spec.get("belly_base", 0.65) + light + band))
        if "back" in spec:
            m = np.abs(v) < 0.55 + 0.35 * np.abs(np.mod(u / 7.0, 1.0) - 0.5)
            alt.append((m, spec["back"], base + light))
    elif style == "membrane":
        val = base + u * spec.get("gain", 0.68) + light * 0.1
        vein = np.abs(np.mod(v * 2.0 + u * 0.9, 1.0) - 0.5) < 0.04
        val = val - np.where(vein & (u > 0.25) & (u < 0.9), 0.13, 0) - np.where((v < 0.07) | (v > 0.93), 0.11, 0)
        val = np.where(u > 0.94, val - 0.35, val)
    elif style == "feather":
        side = (v - np.rint(v)) * 10
        idx = np.rint(v).astype(int)
        val = base + light * 0.45 + u * spec.get("gain", 0.3)
        val = val - np.where(np.abs(side) > 0.66, 0.2, 0) + np.where(np.abs(side) < 0.16, 0.13, 0)
        val = val + np.where(idx % 2 == 0, 0.035, -0.035)
        if "tip" in spec:
            alt.append((u > spec.get("tip_from", 0.74), spec["tip"], 0.25 + (u - 0.74) * 2.4 + light * 0.4))
    elif style == "horn":
        length = spec.get("length", 18)
        val = base + np.clip(u / length, 0, 1) * 0.6 + light * 0.6 - np.where(np.mod(u, 3.0) < 1.0, 0.16, 0)
    elif style == "cloth":
        val = base + light * 1.35
        if "folds" in spec:                                             # mismas crestas que fold= en la geometria
            n, turn, amp = spec["folds"]
            val = val + amp * np.cos(n * v + turn * u)
        if "trim" in spec:
            m = (u > spec.get("hem", 1e9)) | (np.abs(np.abs(v) - 0.28) < spec.get("stripe", -1))
            alt.append((m, spec["trim"], 0.55 + light))
    elif style == "rock":
        band = vl.fbm(x, y * 3.5, z, 9, 11) - 0.5
        val = base + light + band * 0.7
        if "top" in spec:
            m = (nrm[:, 1] > 0.45) & (vl.fbm(x, y, z, 7, 23) > spec.get("moss", 0.38))
            alt.append((m, spec["top"], 0.45 + light + (vl.fbm(x, y, z, 4, 5) - 0.5) * 0.8))
    return val, alt


def shell(field, grid, look, piece_of=lambda region: "body", thick=2.0, default=None):
    """Pinta la capa exterior del campo. Luz principal + oclusion a dos escalas + oscurecido de grietas."""
    solid = field.d <= 0
    cells = np.nonzero(solid & (field.d >= -thick))
    grads = np.gradient(field.d)
    nrm = np.stack([g[cells] for g in grads], 1)
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-6)
    near, far = occupancy(solid, cells, 2), occupancy(solid, cells, 6)
    light = 0.24 * (nrm @ KEY) - 0.42 * (near - 0.45) - 0.28 * np.clip(far - 0.3, -0.25, 0.6) - 0.02
    x, y, z = (c + o for c, o in zip(cells, field.lo))
    reg, u, v = field.reg[cells], field.u[cells].astype(float), field.v[cells].astype(float)
    ids = np.zeros(len(x), np.uint16)
    piece = np.empty(len(x), object)
    for region in np.unique(reg):
        m = reg == region
        spec = look.get(int(region), default)
        assert spec, f"region {region} sin look"
        args = [a[m] for a in (light, u, v, nrm, x, y, z)]
        val, alt = _style(spec, *args)
        xm, ym, zm = x[m], y[m], z[m]
        dither = spec.get("dither", 0.75)
        out = _pick(val, spec["ramp"], xm, ym, zm, dither)
        for am, ramp, aval in alt:
            out = np.where(am, _pick(aval, ramp, xm, ym, zm, dither), out)
        ids[m] = out
        piece[m] = piece_of(int(region))
    for name in dict.fromkeys(piece):
        m = piece == name
        grid.put(name, x[m], y[m], z[m], ids[m])
