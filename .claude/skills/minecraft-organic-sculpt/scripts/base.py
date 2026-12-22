"""Base de diorama: isla/pena de roca con estratos, musgo, arbustos y plinto escalonado."""
import numpy as np

import rig
import voxlib as vl
from anatomy import BLOOM, CRYSTAL, LEAF, PLINTH, ROCK, RUIN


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
