"""Steampunk furnace "HORNO + DECO": 68 s construction, 52 s construction + result, 30 s cinematic.
Not included in the repo: pass the build with --litematic. Music: CC0 tracks of the engine's music folder."""
import numpy as np
from cine import dist

LITEMATIC = "HORNO + DECO .litematic"
MUSIC = "../../../../target/release/music/"
# Machine blocks: they tell the smelter and the systems from the decoration around them
MACHINE = """furnace hopper powered_rail rail detector_rail activator_rail repeater comparator redstone_wire redstone_block
redstone_torch redstone_wall_torch observer dropper dispenser black_stained_glass gray_stained_glass glass gray_concrete water
bubble_column blue_ice packed_ice ice chest trapped_chest barrel note_block piston sticky_piston piston_head moving_piston slime_block
honey_block soul_sand target composter scaffolding coal_block ochre_froglight pearlescent_froglight verdant_froglight
chiseled_quartz_block quartz_slab quartz_stairs smooth_quartz_slab lever redstone_lamp magma_block kelp kelp_plant shulker_box gray_wool
oak_trapdoor spruce_trapdoor iron_trapdoor cauldron tripwire tripwire_hook cactus sand soul_torch smooth_stone smooth_stone_slab
crafting_table lectern ladder""".split()
FRAME = """polished_blackstone deepslate_bricks polished_deepslate polished_blackstone_stairs polished_blackstone_slab deepslate_brick_stairs
deepslate_brick_slab polished_blackstone_wall polished_deepslate_wall waxed_copper_block waxed_cut_copper""".split()
BASE, SMELTER, SYSTEMS, HEARTH, WALLS, NORTH, WEST, SOUTH, EAST, ROOF, AIRSHIPS, DRONES = range(1, 13)
part = None


def classify(b):
    """every block gets one part; later lines win"""
    x, y, z = b.x, b.y, b.z; p = np.zeros(b.v.shape, int)
    wall, mach = b.isin("mud_bricks", "packed_mud"), b.isin(*MACHINE); enc = b.enclosed(wall)
    size = np.bincount(b.lab.ravel())[b.lab]; body = b.S & ((b.lab == 1) | (size < 10))         # crumbs belong to the main body
    p[body] = (NORTH + np.stack([z - 75, x - 46, 134 - z, 91 - x]).argmin(0))[body]              # facade = nearest face
    p[body & wall] = WALLS
    p[body & (y <= 11)] = BASE
    p[body & (((y >= 60) & ~wall) | (y >= 62))] = ROOF
    p[body & ~wall & (x >= 45) & (x <= 91) & (z >= 75) & (z <= 134) & (enc >= 5) & (y >= 12)] = SYSTEMS
    p[(p == SYSTEMS) & (z <= 80) & (y <= 50)] = NORTH
    p[(p == SYSTEMS) & (x >= 85) & (y <= 20)] = EAST
    p[(p == SYSTEMS) & (y >= 66) & (x <= 60)] = ROOF
    p[body & mach & (x >= 44) & (x <= 84) & (z >= 82) & (z <= 132) & (y >= 12) & (y <= 48) & (enc >= 3)] = SMELTER
    p[body & (x >= 84) & (x <= 97) & (z >= 92) & (z <= 122) & (y >= 17) & (y <= 49) & ~b.isin(*FRAME) & ~wall & ~mach] = HEARTH
    p[np.isin(b.lab, (2, 3))] = AIRSHIPS
    p[b.S & (p == 0)] = DRONES
    return p


def order(b, o):
    global part
    p = part = classify(b); x, y, z = b.x, b.y, b.z
    o.lay(p == BASE, dist(x - 66, z - 100) + .4 * y, .3, 4.6)                                    # disc growing from the centre
    first = (p == SMELTER) & (y <= 15)
    o.lay(first, y * 1000 + x + np.floor(z / 5) * 2, 5.0, 11.6)                                  # one layer, slowly, close up
    o.lay((p == SMELTER) & ~first, y * 1000 + dist(x - 66, z - 106), 12.1, 18.0)                 # the rest, layer by layer
    o.lay(p == SYSTEMS, y * 3 + dist(x - 66, z - 100), 24.3, 31.0)
    hot = b.isin("lava", "fire", "campfire", "magma_block")
    o.lay((p == HEARTH) & ~hot, y * 100 + z, 31.9, 34.6)
    o.lay((p == HEARTH) & hot, -y, 34.4, 37.0)                                                   # lava falls
    o.lay(p == WALLS, y * 1000 + np.degrees(np.arctan2(z - 104, x - 68)) % 360, 37.95, 43.8)     # brick courses, going around
    o.lay(p == NORTH, dist(x - 62, y - 43, z - 74), 44.2, 46.6)                                  # facades grow from their centrepiece
    o.lay(p == WEST, dist(z - 108, y - 34, x - 46), 47.1, 49.6)
    train = (p == SOUTH) & (x < 62) & (z > 134) & (y > 18)
    o.lay((p == SOUTH) & ~train, dist(x - 75, y - 25), 50.0, 52.1)
    o.lay(train, z, 51.2, 52.7)
    o.lay(p == EAST, dist(z - 107, y - 34), 53.0, 56.3)
    o.lay(p == ROOF, y * 100 + x, 57.1, 59.4)
    for i, l in enumerate((2, 3)): o.lay(b.lab == l, x, 59.7 + i * .35, 61.3 + i * .35)
    ids = np.unique(b.lab[p == DRONES])
    for i, l in enumerate(ids): o.lay((p == DRONES) & (b.lab == l), -y, 59.8 + i * 1.7 / len(ids), 60.2 + i * 1.7 / len(ids))


def hidden(b, t):
    """cutaway: hides everything south of a plane that opens and closes again"""
    ease = lambda a: (lambda q: q * q * (3 - 2 * q))(min(1, max(0, a)))
    # whole 7-block furnace modules: a plane moving 1 block per frame alternates lit and unlit rows, and strobes
    n = round(7 * (ease((t - 62.4) / 1.9) - ease((t - 66.2) / 1.5)))
    return (b.z > 149 - 7 * n) & (part <= ROOF) if n else None


SHOTS = [
    # construction: name, from second, to second, [(camera, look at, fov), ...]
    ("01_base", 0, 5.0, [([128, 66, 168], [66, 8, 102], 46), ([112, 52, 162], [66, 9, 102], 46), ([98, 38, 154], [66, 10, 102], 46)]),
    ("02_capa", 5.0, 12.1, [([92, 24, 146], [70, 12, 116], 46), ([86, 22, 141], [66, 13, 112], 46), ([76, 22, 139], [60, 14, 110], 46)]),
    ("03_sube", 12.1, 18.35, [([108, 34, 150], [66, 18, 106], 50), ([124, 54, 158], [66, 28, 106], 50), ([134, 72, 160], [66, 34, 106], 50)]),
    ("04_pasillo", 18.35, 24.2, [([45, 28.5, 107], [85, 28.4, 107], 70), ([54, 28.5, 107], [94, 28.4, 107], 70), ([63, 28.5, 107], [103, 28.6, 107], 70)]),
    ("05_sistemas", 24.2, 31.9, [([112, 66, 150], [66, 46, 104], 50), ([98, 74, 142], [64, 50, 100], 50), ([82, 72, 136], [62, 52, 96], 52)]),
    ("06_lava", 31.9, 37.92, [([134, 34, 122], [90, 33, 107], 46), ([126, 35, 112], [90, 34, 107], 46), ([118, 36, 104], [88, 35, 107], 46)]),
    ("07_muros", 37.92, 44.17, [([150, 82, 150], [68, 28, 104], 48), ([138, 86, 54], [68, 32, 104], 48), ([70, 92, 24], [68, 36, 104], 48)]),
    ("08_norte", 44.17, 47.1, [([92, 40, 26], [64, 38, 76], 50), ([76, 42, 28], [63, 38, 76], 50), ([60, 44, 30], [62, 39, 76], 50)]),
    ("09_oeste", 47.1, 50.0, [([-6, 30, 84], [46, 34, 106], 50), ([-10, 34, 104], [46, 34, 106], 50), ([-8, 40, 122], [46, 34, 106], 50)]),
    ("10_sur", 50.0, 53.0, [([28, 26, 184], [64, 32, 130], 52), ([48, 28, 190], [64, 32, 130], 52), ([70, 32, 190], [64, 33, 130], 52)]),
    ("11_este", 53.0, 57.1, [([146, 28, 136], [90, 38, 104], 52), ([154, 36, 110], [90, 40, 103], 52), ([150, 46, 86], [90, 42, 101], 52)]),
    ("12_techo", 57.1, 59.6, [([116, 86, 140], [66, 62, 100], 50), ([108, 92, 134], [66, 64, 98], 50), ([100, 96, 128], [64, 65, 96], 50)]),
    ("13_cielo", 59.6, 62.1, [([192, 78, 180], [72, 48, 84], 51), ([202, 76, 170], [72, 48, 84], 51), ([210, 74, 160], [72, 48, 84], 51)]),
    ("14_corte", 62.1, 68.0, [([160, 54, 206], [70, 41, 100], 47), ([112, 47, 184], [67, 38, 100], 48), ([170, 58, 206], [70, 44, 94], 50)]),
    # finished build: name, seconds, [(camera, look at, fov), ...]
    ("A_lava", 3.32, [([107, 20, 115], [88, 27, 107], 50), ([106, 28, 110], [88, 35, 105], 50), ([105, 37, 105], [88, 42, 104], 50)]),
    ("B_gears", 3.37, [([24, 20, 96], [46, 31, 110], 50), ([20, 29, 112], [46, 35, 108], 48), ([20, 38, 126], [46, 38, 104], 46)]),
    ("C_train", 3.3, [([30, 24, 164], [52, 33, 134], 50), ([48, 23, 170], [53, 32, 134], 47), ([68, 27, 166], [53, 32, 134], 45)]),
    ("D_lab", 3.44, [([82, 84, 106], [58, 68, 88], 50), ([74, 81, 103], [56, 68, 84], 50), ([68, 79, 99], [57, 66, 82], 50)]),
    ("E_reveal", 4.23, [([84, 66, 2], [68, 58, 40], 50), ([128, 60, 22], [78, 50, 80], 50), ([160, 52, 60], [72, 46, 95], 50)]),
    ("F_counter", 2.54, [([112, 55, 122], [92, 60, 108], 44), ([112, 58, 109], [92, 60, 100], 43), ([110, 61, 96], [92, 61, 91], 42)]),
    ("G_core", 1.3, [([72, 38, 48], [61, 42, 76], 48), ([62, 42, 56], [61, 43, 76], 44)]),
    ("H_mouth", 1.95, [([134, 32, 116], [90, 35, 107], 50), ([116, 33, 109], [88, 35, 105], 54), ([103, 34, 105], [84, 35, 103], 58)]),
    ("I_hero", 6.7, [([152, 30, 156], [68, 42, 97], 50), ([192, 44, 176], [70, 46, 92], 49), ([232, 60, 180], [70, 48, 88], 47)]),
]

EDITS = {
    # cuts: shot, seconds (None = the whole shot), caption[, speed]
    "construccion": {"music": (MUSIC + "fantasia - The Field of Dreams.mp3", 15.81), "cuts": [
        ("01_base", None, "Cimientos"), ("02_capa", None, "Super smelter: primera capa"), ("03_sube", None, "Super smelter: 2.880 hornos"),
        ("04_pasillo", None, "Dentro del smelter"), ("05_sistemas", None, "Agua, almacén y redstone"), ("06_lava", None, "La boca del horno"),
        ("07_muros", None, "Muros"), ("08_norte", None, "Fachada norte"), ("09_oeste", None, "Fachada oeste: engranajes"),
        ("10_sur", None, "Fachada sur: locomotora"), ("11_este", None, "Fachada este: horno y contador"),
        ("12_techo", None, "Techo, laboratorio y chimeneas"), ("13_cielo", None, "Dirigibles y drones"), ("14_corte", None, "Corte transversal")]},
    "construccion_y_final": {"music": (MUSIC + "epica - Epic Endgame.wav", 34), "cuts": [
        ("01_base", 2.2, "Construcción"), ("02_capa", 3.6, ""), ("03_sube", 2.6, ""), ("04_pasillo", 2.8, ""), ("05_sistemas", 3.2, ""),
        ("06_lava", 2.6, ""), ("07_muros", 3.0, ""), ("08_norte", 1.4, ""), ("09_oeste", 1.4, ""), ("10_sur", 1.4, ""), ("11_este", 2.0, ""),
        ("12_techo", 1.2, ""), ("13_cielo", 1.34, ""), ("E_reveal", 4.2, "Resultado final"), ("14_corte", 3.6, ""), ("F_counter", 2.5, ""),
        ("C_train", 2.3, "", 1.4), ("D_lab", 2.0, "", 1.5), ("H_mouth", 1.9, ""), ("I_hero", 6.7, "")]},
    "cinematica": {"music": (MUSIC + "epica - Adventure Intro.wav", 0),
        # this track starts quiet: lift the intro so the first shots are not silent
        "gain": "volume='pow(10,(if(lt(t,11),9,if(lt(t,13.4),9-5*(t-11)/2.4,if(lt(t,20),4,if(lt(t,22),4-2*(t-20),0)))))/20)':eval=frame", "cuts": [
        ("A_lava", 3.32, ""), ("B_gears", 3.37, ""), ("C_train", 3.29, ""), ("D_lab", 3.44, ""), ("E_reveal", 4.22, ""), ("F_counter", 2.51, ""),
        ("G_core", 1.28, ""), ("H_mouth", 1.93, ""), ("I_hero", 6.64, "")]},
}
