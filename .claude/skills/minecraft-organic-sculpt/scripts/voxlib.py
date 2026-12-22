"""Mundo voxel para esculpir: paleta de estados validados para 1.20.1, ruido y rampas de color.

Dependencias: solo numpy. Los ids vienen de blocks_1_20_1.json (registro vanilla 1.20.1, junto a este archivo);
un id o propiedad que no exista en 1.20.1 lanza AssertionError, asi no se cuelan ids de versiones nuevas.
Uso tipico:  g = Grid((64, 80, 64)); g.put("body", x, y, z, ids)  (arrays numpy, ver Grid.put)
"""
import json
from pathlib import Path

import numpy as np

REGISTRY = json.loads((Path(__file__).parent / "blocks_1_20_1.json").read_text())
SEED = 666

palette = [("minecraft:air", ())]  # id global -> (nombre, ((prop, valor), ...))
_ids = {palette[0]: 0}


def B(name, **props):
    """Id de paleta para un estado de bloque 1.20.1 ('stone', 'oak_stairs', facing='north', ...)."""
    name = name.removeprefix("minecraft:")
    assert name in REGISTRY, f"{name} no existe en 1.20.1"
    spec = REGISTRY[name]
    state = dict(spec["d"])
    for k, v in props.items():
        assert k in spec["p"] and v in spec["p"][k], (name, k, v)
        state[k] = v
    key = ("minecraft:" + name, tuple(sorted(state.items())))
    if key not in _ids:
        _ids[key] = len(palette)
        palette.append(key)
    return _ids[key]


def Bs(*names):
    return np.array([B(n) for n in names], np.uint16)


# Rampas oscuro -> claro, todas con ids 1.20.1 verificados. Pensadas para sombreado por normal/AO.
RAMPS = {
    "flesh": ("black_terracotta", "crimson_hyphae", "nether_wart_block", "red_terracotta", "orange_terracotta"),
    "hide_green": ("black_terracotta", "gray_terracotta", "green_terracotta", "green_terracotta", "brown_terracotta"),
    "scales_teal": ("black_concrete", "cyan_terracotta", "cyan_terracotta", "warped_wart_block", "prismarine_bricks"),
    "belly": ("brown_terracotta", "terracotta", "pink_terracotta", "white_terracotta"),
    "bone": ("brown_terracotta", "terracotta", "white_terracotta", "bone_block", "calcite"),
    "metal": ("gray_concrete", "polished_andesite", "light_gray_concrete", "light_gray_concrete", "iron_block"),
    "dark_iron": ("blackstone", "polished_blackstone", "polished_deepslate", "polished_deepslate", "gray_concrete"),
    "gold": ("brown_terracotta", "orange_terracotta", "yellow_concrete", "gold_block", "ochre_froglight"),
    "feathers": ("red_terracotta", "orange_terracotta", "orange_concrete", "yellow_concrete", "gold_block", "ochre_froglight"),
    "stone": ("deepslate", "cobbled_deepslate", "stone", "andesite", "smooth_stone"),
    "marble": ("light_gray_concrete", "polished_diorite", "calcite", "smooth_quartz", "white_concrete"),
    "ice": ("blue_terracotta", "light_blue_terracotta", "packed_ice", "light_blue_concrete", "white_concrete"),
    "moss": ("black_terracotta", "green_terracotta", "moss_block", "lime_terracotta", "lime_concrete"),
    "glow": ("orange_terracotta", "magma_block", "shroomlight", "ochre_froglight", "yellow_concrete"),
}


def ramp_ids(name):
    return Bs(*RAMPS[name])


# ---------------------------------------------------------------- ruido
def _hash(ix, iy, iz, seed):
    h = (ix * 374761393 + iy * 668265263 + iz * 1442695041 + seed * 1274126177) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1103515245) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFFFF) / float(0xFFFFFF)


def noise(x, y, z, scale=1.0, seed=0):
    """Ruido de valor suave en [0,1]."""
    x, y, z = np.broadcast_arrays(np.asarray(x, float) / scale, np.asarray(y, float) / scale,
                                  np.asarray(z, float) / scale)
    ix, iy, iz = (np.floor(a).astype(np.int64) for a in (x, y, z))
    fx, fy, fz = (a - b for a, b in ((x, ix), (y, iy), (z, iz)))
    fx, fy, fz = (f * f * (3 - 2 * f) for f in (fx, fy, fz))
    out = 0
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                wgt = (fx if dx else 1 - fx) * (fy if dy else 1 - fy) * (fz if dz else 1 - fz)
                out = out + wgt * _hash(ix + dx, iy + dy, iz + dz, seed + SEED)
    return out


def fbm(x, y, z, scale, seed=0, octaves=3):
    return sum(noise(x, y, z, scale / 2 ** o, seed + 17 * o) * 0.5 ** o for o in range(octaves)) / (2 - 0.5 ** (octaves - 1))


def speckle(x, y, z, seed=0):
    """Aleatorio uniforme por celda en [0,1]."""
    x, y, z = (np.asarray(a).astype(np.int64) for a in (x, y, z))
    return _hash(x, y, z, seed + SEED)


def mix(x, y, z, ids, weights=None, seed=0):
    """Material aleatorio por celda entre ids, con pesos opcionales."""
    wgt = np.ones(len(ids)) if weights is None else np.asarray(weights, float)
    edges = np.cumsum(wgt) / wgt.sum()
    return ids[np.minimum(np.searchsorted(edges, speckle(x, y, z, seed)), len(ids) - 1)]


def ramp(t, ids, x, y, z, jitter=0.12, seed=5):
    """Degradado con tramado: t en [0,1] -> ids (0 = oscuro). El jitter rompe las bandas."""
    t = t + (speckle(x, y, z, seed) - 0.5) * jitter + (noise(x, y, z, 6, seed) - 0.5) * jitter * 2
    return ids[np.clip((t * len(ids)).astype(int), 0, len(ids) - 1)]


# ---------------------------------------------------------------- mundo
class Grid:
    """blocks[x,y,z] = id de paleta (0 = aire); owner[x,y,z] = indice de pieza (para exportar una litematic por pieza)."""

    def __init__(self, shape):
        self.shape = tuple(int(s) for s in shape)
        self.blocks = np.zeros(self.shape, np.uint16)
        self.owner = np.zeros(self.shape, np.uint8)
        self.pieces = [""]

    def pid(self, piece):
        if piece not in self.pieces:
            self.pieces.append(piece)
        return self.pieces.index(piece)

    def put(self, piece, x, y, z, ids, skip=True):
        """Escribe celdas (arrays o escalares, se redondean). skip=True: no pisa celdas de otra pieza;
        skip=False: error si pisa. Lo que cae fuera de la rejilla se descarta (comprueba bbox despues)."""
        x, y, z, ids = np.broadcast_arrays(x, y, z, ids)
        x, y, z = (np.rint(a).astype(np.int64).ravel() for a in (x, y, z))
        ids = ids.ravel()
        sx, sy, sz = self.shape
        ok = (x >= 0) & (x < sx) & (y >= 0) & (y < sy) & (z >= 0) & (z < sz)
        x, y, z, ids = x[ok], y[ok], z[ok], ids[ok]
        pid = self.pid(piece)
        other = (self.owner[x, y, z] != 0) & (self.owner[x, y, z] != pid)
        if other.any():
            if not skip:
                i = np.argmax(other)
                raise ValueError(f"{piece} pisa {self.pieces[self.owner[x[i], y[i], z[i]]]} en {x[i]},{y[i]},{z[i]}")
            x, y, z, ids = x[~other], y[~other], z[~other], ids[~other]
        self.blocks[x, y, z] = ids
        self.owner[x, y, z] = np.where(ids != 0, pid, 0)

    def put_mask(self, piece, origin, mask, ids, skip=True):
        i, j, k = np.nonzero(mask)
        if np.ndim(ids):
            ids = ids[i, j, k]
        self.put(piece, i + origin[0], j + origin[1], k + origin[2], ids, skip)

    def ball(self, piece, c, r, ids):
        """Esfera maciza (ojos, bolas, nudillos)."""
        c = np.array(c, float)
        x, y, z = np.ogrid[int(c[0] - r - 1):int(c[0] + r + 2), int(c[1] - r - 1):int(c[1] + r + 2),
                           int(c[2] - r - 1):int(c[2] + r + 2)]
        m = (x - c[0]) ** 2 + (y - c[1]) ** 2 + (z - c[2]) ** 2 <= r * r
        i, j, k = np.nonzero(m)
        self.put(piece, x.ravel()[i], y.ravel()[j], z.ravel()[k], ids)

    def solid_tube(self, piece, pts, radii, ids):
        """Tubo macizo (no hueco) fino: garras, colmillos, cuernos, pinchos. Devuelve nada."""
        from sdf import Field
        pts = np.array(pts, float)
        radii = np.maximum(radii, 0.62)
        f = Field(np.floor(pts.min(0) - max(radii) - 3), np.ceil(pts.max(0) + max(radii) + 3))
        f.tube(pts, radii, 0)
        i, j, k = np.nonzero(f.d <= 0.15)
        x, y, z = i + f.lo[0], j + f.lo[1], k + f.lo[2]
        self.put(piece, x, y, z, ids)

    def bbox(self, mask=None):
        m = self.blocks != 0 if mask is None else mask
        lo, hi = [], []
        for ax in range(3):
            nz = np.nonzero(m.any(axis=tuple(a for a in range(3) if a != ax)))[0]
            lo.append(int(nz[0]))
            hi.append(int(nz[-1]))
        return lo, hi
