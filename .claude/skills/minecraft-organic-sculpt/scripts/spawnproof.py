"""Anti-spawn para modelos en el Nether (o cualquier sitio oscuro), regla para 1.20.1.

Un mob puede aparecer en y+1 si el bloque en y tiene cara superior firme y y+1, y+2 estan vacios.
La luz NO frena los spawns del Nether, y el magma_block si deja aparecer mobs ignifugos, asi que cada hueco
con suelo firme recibe una losa inferior (del tono del bloque) o, si no hay losa, un boton (la redstone
impide el spawn dentro del boton y casi no se ve). Uso:  n = spawnproof.apply(grid)   (grid de voxlib).
Deja 1 capa libre arriba de la rejilla: lo que queda en la ultima capa no se puede cubrir.
"""
import numpy as np

import voxlib as vl

SEE_THROUGH = ("_button", "air", "_wall", "chain", "lantern", "iron_bars", "lava", "water", "glass")
PALE_WORDS = ("white", "quartz", "bone", "calcite", "diorite", "light_gray", "yellow", "gold", "sand", "iron_block",
              "froglight", "snow", "ice")
# tono equivalente cuando el bloque no tiene losa propia (terracotas, bloques de hongo, magma, ...)
SLAB_OVERRIDE = {
    "black_terracotta": "blackstone", "brown_terracotta": "nether_brick", "red_terracotta": "red_nether_brick",
    "nether_wart_block": "red_nether_brick", "magma_block": "red_nether_brick", "crimson_hyphae": "crimson",
    "warped_hyphae": "warped", "gold_block": "smooth_sandstone", "bone_block": "smooth_sandstone",
    "calcite": "diorite", "iron_block": "polished_diorite", "light_gray_concrete": "andesite",
    "orange_concrete": "red_sandstone", "yellow_concrete": "smooth_sandstone", "shroomlight": "red_sandstone",
    "crying_obsidian": "blackstone", "obsidian": "blackstone", "tuff": "andesite", "basalt": "polished_deepslate",
    "polished_basalt": "polished_deepslate", "smooth_basalt": "cobbled_deepslate", "ochre_froglight": "smooth_sandstone",
}


def floor_table(palette):
    """sturdy[id]: se puede pisar (cara superior firme). full[id]: bloquea la cabeza."""
    sturdy = np.zeros(len(palette), bool)
    full = np.zeros(len(palette), bool)
    for i, (name, props) in enumerate(palette):
        p = dict(props)
        n = name.removeprefix("minecraft:")
        partial = any(n.endswith(s) for s in SEE_THROUGH)
        if n.endswith("_slab"):
            partial = p.get("type") == "bottom"
        sturdy[i] = not partial
        full[i] = not partial or n.endswith("glass")
    return sturdy, full


def spawnable(blocks, palette, keep_air=None):
    """Mascara de celdas (x,y,z) que son suelo desde el que aun puede aparecer un mob (keep_air: huecos que no cuentan)."""
    sturdy, full = floor_table(palette)
    floor = sturdy[blocks]
    air1 = np.zeros(blocks.shape, bool)
    air1[:, :-1] = blocks[:, 1:] == 0
    if keep_air is not None:
        air1[:, :-1] &= ~keep_air[:, 1:]
    head = np.ones(blocks.shape, bool)
    head[:, :-2] = ~full[blocks[:, 2:]]
    return floor & air1 & head & (blocks != 0)


def _slab_name(n):
    if n in SLAB_OVERRIDE:
        return SLAB_OVERRIDE[n]
    for cand in (n, n.removesuffix("s"), n.removesuffix("_block"), n.removesuffix("_planks")):
        if cand + "_slab" in vl.REGISTRY:
            return cand
    return None


def apply(grid):
    """Pone losa inferior (o boton) sobre cada hueco spawneable. Devuelve cuantos puso."""
    mask = spawnable(grid.blocks, vl.palette)
    x, y, z = np.nonzero(mask)
    keep = y + 1 < grid.shape[1]
    x, y, z = x[keep], y[keep], z[keep]
    under = grid.blocks[x, y, z]
    lut = np.zeros(len(vl.palette), np.uint16)
    for i in np.unique(under):
        n = vl.palette[i][0].removeprefix("minecraft:")
        slab = _slab_name(n)
        if slab and slab + "_slab" in vl.REGISTRY:
            lut[i] = vl.B(slab + "_slab")  # type=bottom es el estado por defecto
        else:
            pale = any(w in n for w in PALE_WORDS)
            lut[i] = vl.B("stone_button" if pale else "polished_blackstone_button", face="floor", facing="north",
                          powered="false")
    ids = lut[under]
    own = grid.owner[x, y, z]
    grid.blocks[x, y + 1, z] = ids
    grid.owner[x, y + 1, z] = own
    return len(x)
