"""Suavizado opcional: ocupacion a 2x (trilineal sobre el SDF) -> losas, escaleras y muros con estados 1.20.1.

apply(grid, field) solo toca celdas de superficie cuyo material tiene familia de losa/escalera; el resto queda como
bloque completo. Los estados se validan con voxlib.B. Se aplica DESPUES de pintar y antes de exportar.
"""
import numpy as np

import voxlib as vl

# materiales sin familia propia -> familia de color casi igual
ALIAS = {"calcite": "diorite", "white_concrete": "smooth_quartz", "light_gray_concrete": "andesite",
         "bone_block": "smooth_sandstone", "gray_concrete": "polished_deepslate", "moss_block": "mossy_cobblestone"}


def family(name):
    """(losa, escalera, muro) del bloque o None en cada hueco."""
    base = ALIAS.get(name, name)
    cands = (base, base.removesuffix("s"), base.removesuffix("_block"), base.removesuffix("_planks"))
    return tuple(next((c + k for c in cands if c + k in vl.REGISTRY), None) for k in ("_slab", "_stairs", "_wall"))


def _sample(d, idx, off):
    """SDF interpolado en los puntos idx + off (trilineal)."""
    p = np.clip(np.stack(idx, 1) + off, 0, np.array(d.shape) - 1.001)
    i = p.astype(int)
    f = p - i
    out = 0
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                w = (f[:, 0] if dx else 1 - f[:, 0]) * (f[:, 1] if dy else 1 - f[:, 1]) * (f[:, 2] if dz else 1 - f[:, 2])
                out = out + w * d[i[:, 0] + dx, i[:, 1] + dy, i[:, 2] + dz]
    return out


def classify(bits):
    """bits[n, 2(y), 2(x), 2(z)] -> lista de (tipo, mitad, facing) o None (dejar como esta)."""
    out = []
    for b in bits:
        low, high = b[0].sum(), b[1].sum()
        shape = None
        if low + high < 7:
            for half, main, other, o in (("bottom", low, high, 1), ("top", high, low, 0)):
                if main >= 3 and other <= 1:
                    shape = ("slab", half, None)
                elif main >= 3 and other == 2:
                    lay = b[o]
                    for facing, sel in (("west", lay[0, :]), ("east", lay[1, :]), ("north", lay[:, 0]), ("south", lay[:, 1])):
                        if sel.all():
                            shape = ("stair", half, facing)
        out.append(shape)
    return out


def apply(grid, field):
    """Devuelve cuantas celdas se convirtieron en losa, escalera o muro."""
    assert tuple(field.n) == grid.shape and not field.lo.any(), "field y grid deben compartir coordenadas"
    idx = np.nonzero((grid.blocks != 0) & (field.d > -0.75) & (field.d <= 0))
    bits = np.zeros((len(idx[0]), 2, 2, 2), bool)
    for iy, dy in enumerate((-0.25, 0.25)):
        for ix, dx in enumerate((-0.25, 0.25)):
            for iz, dz in enumerate((-0.25, 0.25)):
                bits[:, iy, ix, iz] = _sample(field.d, idx, (dx, dy, dz)) <= 0
    return apply_bits(grid, idx, bits)


def apply_bits(grid, idx, bits):
    """idx = (x, y, z) de celdas de superficie; bits[n, y, x, z] = ocupacion a 2x de cada una."""
    fams = {i: family(vl.palette[i][0].removeprefix("minecraft:")) for i in np.unique(grid.blocks[idx])}
    n = 0
    for x, y, z, shape in zip(*idx, classify(bits)):
        cur = grid.blocks[x, y, z]
        slab, stair, wall = fams.get(cur, (None, None, None))
        if shape:
            kind, half, facing = shape
            if kind == "slab" and slab:
                grid.blocks[x, y, z] = vl.B(slab, type=half)
                n += 1
            elif kind == "stair" and stair:
                grid.blocks[x, y, z] = vl.B(stair, half=half, facing=facing)
                n += 1
    # puntas finas verticales -> muro
    solid = grid.blocks != 0
    p = np.pad(solid, 1)
    side = p[:-2, 1:-1, 1:-1] | p[2:, 1:-1, 1:-1] | p[1:-1, 1:-1, :-2] | p[1:-1, 1:-1, 2:]
    tip = solid & ~side & p[1:-1, :-2, 1:-1] & ~p[1:-1, 2:, 1:-1]
    for x, y, z in zip(*np.nonzero(tip)):
        wall = family(vl.palette[grid.blocks[x, y, z]][0].removeprefix("minecraft:"))[2]
        if wall:
            grid.blocks[x, y, z] = vl.B(wall)
            n += 1
    return n


if __name__ == "__main__":
    b = np.zeros((3, 2, 2, 2), bool)
    b[0, 0] = True                      # mitad baja -> losa inferior
    b[1, 0] = True
    b[1, 1, :, 0] = True                # + escalon al norte (z-)
    b[2] = True
    assert classify(b) == [("slab", "bottom", None), ("stair", "bottom", "north"), None]
    assert family("prismarine_bricks")[:2] == ("prismarine_brick_slab", "prismarine_brick_stairs")
    print("smooth OK")
