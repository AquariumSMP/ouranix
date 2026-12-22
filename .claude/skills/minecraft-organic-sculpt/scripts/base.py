"""Base de diorama: isla/pena de roca con estratos, musgo, arbustos y plinto escalonado."""
import numpy as np

import rig
import voxlib as vl
from anatomy import BLOOM, CRYSTAL, FERN, LEAF, PLINTH, ROCK, RUIN, WOOD


def plinth(f, cx, cz, r, y0=0, steps=((1.0, 2), (0.92, 1), (0.96, 2))):
    """Peana circular escalonada: steps = [(factor de radio, alto)] de abajo arriba. Devuelve la y superior."""
    y = y0
    for factor, h in steps:
        sl, (x, yy, z) = f._sub((cx - r - 2, y - 2, cz - r - 2), (cx + r + 2, y + h + 2, cz + r + 2))
        radial = np.hypot(x - cx, z - cz) - r * factor
        d = np.maximum(radial, np.abs(yy - (y + (h - 1) / 2)) - h / 2)
        f._merge(sl, d, 0, PLINTH, yy - y, 0.0)
        y += h
    return y


def rock(f, cx, cz, rx, rz, y0, height, seed=3, lumps=34):
    """Pena: masa central mas bloques redondeados alrededor, mas altos hacia el centro."""
    rng = np.random.default_rng(seed)
    f.ellipsoid((cx, y0, cz), (rx * 0.8, height * 0.55, rz * 0.8), 0, ROCK)
    for _ in range(lumps):
        a, q = rng.uniform(0, 2 * np.pi), np.sqrt(rng.uniform(0, 1))
        c = (cx + np.cos(a) * rx * q * 0.85, y0 + rng.uniform(0, 1) * height * (1 - q * 0.8),
             cz + np.sin(a) * rz * q * 0.85)
        s = rng.uniform(0.14, 0.3) * min(rx, rz) * (1.15 - q * 0.5)
        f.ellipsoid(c, (s, s * rng.uniform(0.55, 1.0), s * rng.uniform(0.7, 1.2)), 1.2, ROCK)
    f.displace(1.8, 5, seed, regions=(ROCK,))


def spire(f, cx, cz, y0, height, r, seed=2):
    """Aguja de roca: escalones desplazados que se afinan (rompe la silueta plana de la base)."""
    rng = np.random.default_rng(int(seed + cx * 7 + cz))
    n = 7
    pts = np.array([(cx, y0 + height * i / (n - 1), cz) for i in range(n)], float)
    pts[1:, [0, 2]] += rng.uniform(-1.6, 1.6, (n - 1, 2))
    f.spine(pts, np.linspace(r, 1.0, n) * rng.uniform(0.8, 1.2, n), 1.0, ROCK)


def crystals(f, centers, size=7.0, seed=6):
    """Racimos de cristal sobre la roca (acento de color que repite el de la criatura): centers = [(x, z)]."""
    rng = np.random.default_rng(seed)
    for x, z in centers:
        y = ground(f, x, z)
        if y is None:
            continue
        for i in range(5):
            d = rig.unit((rng.uniform(-0.6, 0.6), 1, rng.uniform(-0.6, 0.6)))
            a = np.array((x + rng.uniform(-2, 2), y - 1, z + rng.uniform(-2, 2)))
            f.spine(np.array([a, a + d * size * rng.uniform(0.45, 1.0 if i else 1.3)]), np.array([1.5, 0.6]), 0, CRYSTAL)


def column(f, x, z, height, r=2.6):
    """Columna rota con basa y capitel partido (ruina de diorama)."""
    y = ground(f, x, z)
    if y is None:
        return
    f.spine(np.array([(x, y - 2, z), (x, y + height, z)], float), r, 0, RUIN, up=(0, 0, 1))
    for h, rr in ((0, r + 1.2), (height, r + 1.0)):
        f.spine(np.array([(x, y + h - 0.5, z), (x, y + h + 0.5, z)], float), rr, 0, RUIN, up=(0, 0, 1))
    f.carve((x + r, y + height + 2.5, z), (r + 1.5, 3.5, r + 2))


def blooms(f, centers, seed=12, size=2.6):
    """Matas de flor de color (bloques macizos, no plantas): centers = [(x, z)]."""
    rng = np.random.default_rng(seed)
    for x, z in centers:
        y = ground(f, x, z)
        if y is None:
            continue
        for _ in range(4):
            s = rng.uniform(0.55, 1.0) * size
            f.ellipsoid((x + rng.uniform(-3, 3), y + s * 0.3, z + rng.uniform(-3, 3)), (s, s * 0.6, s), 0, BLOOM)


def bushes(f, grid_top, centers, seed=5, size=(2.5, 4.5)):
    """Arbustos de hojas sobre la roca: centers = [(x, z)]; grid_top(x, z) -> altura del suelo."""
    rng = np.random.default_rng(seed)
    for x, z in centers:
        y = grid_top(x, z)
        if y is None:
            continue
        for _ in range(3):
            s = rng.uniform(*size) * 0.7
            f.ellipsoid((x + rng.uniform(-2, 2), y + s * 0.5, z + rng.uniform(-2, 2)), (s, s * 0.75, s), 0, LEAF)


def ground(f, x, z):
    """Altura del suelo de roca en (x, z), o None."""
    col = np.nonzero((f.d[int(x), :, int(z)] <= 0) & np.isin(f.reg[int(x), :, int(z)], (ROCK, PLINTH)))[0]
    return int(col.max()) if len(col) else None


def pool(f, x, z, rx, rz):
    """Poza estanca: fondo y brocal de roca, hueco de 2 y agua puesta tras pintar (f.posts)."""
    tops = [ground(f, x + np.cos(a) * rx, z + np.sin(a) * rz) for a in np.linspace(0, 2 * np.pi, 16)]
    tops = [t for t in tops if t is not None]
    assert tops, "la poza queda fuera de la roca"
    level = int(np.percentile(tops, 35))
    sl, (gx, gy, gz) = f._sub((x - rx - 4, level - 6, z - rz - 4), (x + rx + 4, level + 14, z + rz + 4))
    r = min(rx, rz)
    q = np.sqrt(((gx - x) / rx) ** 2 + ((gz - z) / rz) ** 2) * r
    f._merge(sl, np.maximum(q - r - 2.0, np.maximum(gy - level, level - 5 - gy)), 0, ROCK)
    cut = np.minimum(r - q, gy - (level - 1.5))             # resta CSG: el fondo y las paredes conservan piel
    f.d[sl] = np.maximum(f.d[sl], cut)

    def fill(grid, field):
        wid, stone = vl.B("water"), vl.B("mossy_cobblestone")
        water = []
        for i in range(int(x - rx), int(x + rx) + 1):
            for k in range(int(z - rz), int(z + rz) + 1):
                if ((i - x) / rx) ** 2 + ((k - z) / rz) ** 2 > 1:
                    continue
                for y in (level - 1, level):
                    if grid.blocks[i, y, k] == 0:
                        grid.put("base", i, y, k, wid)
                        if grid.blocks[i, y, k] == wid:
                            water.append((i, y, k))
        around = ((1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, -1, 0))
        for i, y, k in water:                                 # cada cara lateral e inferior: agua o bloque entero
            for dx, dy, dz in around:
                n = (i + dx, y + dy, k + dz)
                name = vl.palette[grid.blocks[n]][0]
                if grid.blocks[n] == 0 or name.endswith(("_slab", "_stairs", "_wall", "_button")):
                    grid.blocks[n], grid.owner[n] = stone, grid.pid("base")

    f.posts.append(fill)


def tree(f, x, z, height, lean=(1, 0, 0), r=2.6, seed=1, leaves=True):
    """Arbol retorcido: tronco en S, tres ramas y copas irregulares."""
    y = ground(f, x, z)
    if y is None:
        return
    rng = np.random.default_rng(seed)
    a, ln = np.array((x, y - 2, z), float), np.array(lean, float)
    up = np.array((0, 1, 0), float)
    top = a + up * height + ln * height * 0.45
    trunk = rig.spline([a, a + up * height * 0.35 - ln * height * 0.08, a + up * height * 0.7 + ln * height * 0.2, top], 16)
    f.spine(trunk, np.linspace(r, 0.9, 16), 1.5, WOOD)
    tips = [top]
    for t in (0.45, 0.65, 0.8):
        s = trunk[int(t * 15)]
        ang = rng.uniform(0, 2 * np.pi)
        tip = s + np.array((np.cos(ang), 0.55, np.sin(ang))) * height * rng.uniform(0.3, 0.45)
        f.spine(rig.spline([s, (s + tip) / 2 + up * height * 0.1, tip], 8), np.linspace(r * 0.5, 0.65, 8), 0.8, WOOD)
        tips.append(tip)
    for tip in tips if leaves else ():
        for _ in range(4):
            s = rng.uniform(0.13, 0.2) * height
            f.ellipsoid(tip + rng.uniform(-1, 1, 3) * s, (s, s * 0.55, s), 0, LEAF)


def ferns(f, centers, size=8.0, seed=4):
    """Helechos: hojas arqueadas que salen de un punto (bloques macizos): centers = [(x, z)]."""
    rng = np.random.default_rng(seed)
    for x, z in centers:
        y = ground(f, x, z)
        if y is None:
            continue
        a = np.array((x, y, z), float)
        for i, ang in enumerate(np.linspace(0, 2 * np.pi, 7)[:-1] + rng.uniform(0, 1)):
            ln = size * rng.uniform(0.6, 1.15)
            d = np.array((np.cos(ang), 0, np.sin(ang)))
            pts = rig.spline([a, a + d * ln * 0.4 + (0, ln * 0.75, 0), a + d * ln + (0, ln * 0.35, 0)], 8)
            f.spine(pts, np.linspace(0.95, 0.62, 8), 0, FERN, u0=i * 3)


def reeds(f, centers, height=9.0, seed=8):
    """Juncos con espiga: centers = [(x, z)]."""
    rng = np.random.default_rng(seed)
    for x, z in centers:
        y = ground(f, x, z)
        if y is None:
            continue
        for _ in range(5):
            a = np.array((x + rng.uniform(-3, 3), y - 1, z + rng.uniform(-3, 3)))
            top = a + (rng.uniform(-1.5, 1.5), height * rng.uniform(0.6, 1.2), rng.uniform(-1.5, 1.5))
            f.spine(np.array([a, top]), 0.65, 0, FERN)
            f.spine(np.array([top, top + (0, 2.5, 0)]), 0.9, 0, WOOD)


def sprinkle(grid, piece, f, n=420, seed=9,
             plants=("grass", "grass", "grass", "fern", "fern", "dandelion", "poppy", "orange_tulip", "allium", "oxeye_daisy", "cornflower")):
    """Plantas sueltas sobre musgo/hierba (solo decoran; sin soporte de tierra caen en el juego si se actualizan)."""
    soil = {i for i, (name, _) in enumerate(vl.palette) if name.endswith(("moss_block", "grass_block"))}
    x, y, z = np.nonzero(np.isin(grid.blocks[:, :-1], list(soil)) & (grid.blocks[:, 1:] == 0))
    if not len(x):
        return
    rng = np.random.default_rng(seed)
    pick = rng.choice(len(x), min(n, len(x)), replace=False)
    for i in pick:
        grid.put(piece, x[i], y[i] + 1, z[i], vl.B(plants[rng.integers(len(plants))]))
