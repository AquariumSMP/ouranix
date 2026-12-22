"""Voxeliza un modelo 3D del usuario (OBJ, STL, GLB, GLTF, PLY, OFF, 3MF) a .litematic 1.20.1.

numpy + nbtlib + trimesh (+ lxml y networkx para 3MF); todo en requirements-skills.txt.

Modos (--mode):
  surface  solo la piel de 1 bloque (valida aunque la malla este abierta)
  hollow   piel de --thick bloques (por defecto 2): el modo barato para survival
  solid    macizo (caro: crece con el cubo de la altura)
Rellenar (solid/hollow) exige malla ESTANCA (cerrada); si hay fugas avisa y cae a surface.
Color: textura, color por vertice/cara o material del modelo -> bloque mas parecido (OKLab + tramado Bayer). Sin color
(o con --no-color): rampa --palette (nombre de voxlib.RAMPS o ids 'a,b,c' oscuro->claro) y --gradient.
Los modelos son datos no confiables: solo se leen archivos de la carpeta del modelo, con limites de tamano.

Uso:  python voxelize_mesh.py modelo.glb --height 60 --out DIR [--up z] [--rotate 90] [--smooth] [--base] [--split 3]
"""
import argparse
import sys
import zipfile
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import litematic_io as lio  # noqa: E402
import smooth  # noqa: E402
import spawnproof  # noqa: E402
import voxlib as vl  # noqa: E402

FORMATS = (".obj", ".stl", ".glb", ".gltf", ".ply", ".off", ".3mf")
MAX_FILE = 200 * 2 ** 20        # bytes: modelo o recurso (MTL, textura, buffer)
MAX_UNZIP = 500 * 2 ** 20       # 3MF descomprimido
MAX_TRIS = 2_000_000
MAX_CELLS = 40_000_000          # rejilla
MAX_PIXELS = 40_000_000         # textura

# Color medio APROXIMADO (escrito a mano, no copiado de texturas) de bloques completos, sin gravedad y no inflamables.
BLOCK_RGB = {
    "white_concrete": (207, 213, 214), "orange_concrete": (224, 97, 1), "magenta_concrete": (169, 48, 159),
    "light_blue_concrete": (36, 137, 199), "yellow_concrete": (241, 175, 21), "lime_concrete": (94, 169, 24),
    "pink_concrete": (214, 101, 143), "gray_concrete": (55, 58, 62), "light_gray_concrete": (125, 125, 115),
    "cyan_concrete": (21, 119, 136), "purple_concrete": (100, 32, 156), "blue_concrete": (45, 47, 143),
    "brown_concrete": (96, 60, 32), "green_concrete": (73, 91, 36), "red_concrete": (142, 33, 33),
    "black_concrete": (8, 10, 15),
    "terracotta": (152, 94, 68), "white_terracotta": (210, 178, 161), "orange_terracotta": (162, 84, 38),
    "magenta_terracotta": (150, 88, 109), "light_blue_terracotta": (113, 109, 138), "yellow_terracotta": (186, 133, 35),
    "lime_terracotta": (104, 118, 53), "pink_terracotta": (162, 78, 79), "gray_terracotta": (58, 42, 36),
    "light_gray_terracotta": (135, 107, 98), "cyan_terracotta": (87, 91, 91), "purple_terracotta": (118, 70, 86),
    "blue_terracotta": (74, 60, 91), "brown_terracotta": (77, 51, 36), "green_terracotta": (76, 83, 42),
    "red_terracotta": (143, 61, 47), "black_terracotta": (37, 23, 16),
    "stone": (126, 126, 126), "smooth_stone": (159, 159, 159), "andesite": (136, 136, 137), "diorite": (189, 188, 189),
    "polished_granite": (154, 107, 89), "deepslate": (80, 80, 83), "blackstone": (42, 36, 41), "calcite": (224, 225, 221),
    "smooth_quartz": (236, 230, 223), "iron_block": (220, 220, 220), "bone_block": (229, 226, 208),
    "smooth_sandstone": (224, 214, 170), "smooth_red_sandstone": (181, 98, 31), "gold_block": (246, 208, 62),
    "packed_mud": (142, 107, 80), "nether_bricks": (44, 22, 26), "nether_wart_block": (115, 3, 2),
    "prismarine_bricks": (99, 172, 158), "dark_prismarine": (52, 92, 76), "warped_planks": (43, 105, 99),
    "crimson_planks": (101, 49, 71), "purpur_block": (170, 126, 170), "amethyst_block": (133, 98, 191),
    "lapis_block": (31, 67, 140), "packed_ice": (142, 180, 250), "end_stone_bricks": (218, 224, 162),
    "waxed_oxidized_copper": (82, 163, 133), "waxed_copper_block": (192, 108, 80),
}


def die(msg):
    sys.exit(f"ERROR: {msg}")


# ---------------------------------------------------------------- lectura
def load_model(path, ignore_missing=False):
    """(vertices, caras, color) con color = None o dict(corner (T,3,3), tex (T,), uv (T,3,2), images [array])."""
    import trimesh
    from PIL import Image
    path = Path(path).resolve()
    ext = path.suffix.lower()
    if ext not in FORMATS:
        die(f"formato {ext or '?'} no admitido: {', '.join(FORMATS)}")
    if not path.is_file():
        die(f"no existe {path.name}")
    if path.stat().st_size > MAX_FILE:
        die(f"{path.name} supera {MAX_FILE >> 20} MB: simplifica el modelo")
    Image.MAX_IMAGE_PIXELS = MAX_PIXELS
    root, missing = path.parent, []

    class Folder(trimesh.resolvers.FilePathResolver):
        """Solo archivos dentro de la carpeta del modelo: ni rutas absolutas, ni '..', ni URL, ni enlaces hacia fuera."""

        def get(self, name):
            clean = str(name).strip().replace("\\", "/")
            target = (root / clean).resolve()
            if "://" in clean or not target.is_relative_to(root) or not target.is_file() or target.stat().st_size > MAX_FILE:
                missing.append(clean)
                raise FileNotFoundError(f"recurso rechazado o ausente: {clean}")
            return target.read_bytes()

    try:
        if ext == ".3mf":
            with zipfile.ZipFile(path) as z:
                if sum(i.file_size for i in z.infolist()) > MAX_UNZIP:
                    die("3MF demasiado grande al descomprimir")
        with open(path, "rb") as fh:
            scene = trimesh.load_scene(fh, file_type=ext[1:], resolver=Folder(path), allow_remote=False)
        nodes = [scene.graph[n] for n in scene.graph.nodes_geometry]
        geoms = [(t, scene.geometry[g]) for t, g in nodes]
        geoms = [(t, g) for t, g in geoms if hasattr(g, "faces") and len(g.faces)]
        total = sum(len(g.faces) for _, g in geoms)
        if total > MAX_TRIS:
            die(f"{total:,} triangulos (maximo {MAX_TRIS:,}): decima el modelo")
        if not total:
            die("el archivo no contiene ningun triangulo")
        verts, faces, corner, tex, uvs, images, off, coloured = [], [], [], [], [], [], 0, False
        for t, g in geoms:
            v = trimesh.transform_points(np.asarray(g.vertices, float), t)
            f = np.asarray(g.faces, int)
            if not np.isfinite(v).all() or f.min() < 0 or f.max() >= len(v):
                die("vertices no finitos o caras con indices fuera de rango")
            vis, n = g.visual, len(f)
            col, ti, uv = np.full((n, 3, 3), 150.0), -1, np.zeros((n, 3, 2))
            if vis.kind == "vertex":
                col, coloured = np.asarray(vis.vertex_colors, float)[:, :3][f], True
            elif vis.kind == "face":
                col, coloured = np.repeat(np.asarray(vis.face_colors, float)[:, None, :3], 3, 1), True
            elif vis.kind == "texture" and vis.material is not None:
                mat = vis.material
                pbr = hasattr(mat, "baseColorTexture")
                img = mat.baseColorTexture if pbr else mat.image
                factor = mat.baseColorFactor if pbr else mat.diffuse
                if img is not None and vis.uv is not None:
                    a = np.asarray(img.convert("RGB"), float)
                    if pbr and factor is not None:
                        a = a * np.asarray(factor, float)[:3] / 255.0
                    ti, uv, coloured = len(images), np.asarray(vis.uv, float)[f], True
                    images.append(a)
                elif factor is not None:
                    col, coloured = np.broadcast_to(np.asarray(factor, float)[:3], (n, 3, 3)).copy(), True
            verts.append(v)
            faces.append(f + off)
            corner.append(col)
            tex.append(np.full(n, ti))
            uvs.append(np.nan_to_num(uv))
            off += len(v)
    except (SystemExit, KeyboardInterrupt):
        raise
    except Exception as e:  # noqa: BLE001 - archivo ajeno: cualquier fallo del lector es "archivo danado"
        die(f"no se pudo leer {path.name} (danado o incompleto): {type(e).__name__}: {str(e)[:200]}")
    if missing:
        msg = f"recursos ausentes o fuera de la carpeta del modelo: {', '.join(sorted(set(missing))[:5])}"
        if not ignore_missing:
            die(msg + " (copia MTL/texturas junto al modelo o usa --ignore-missing)")
        print("AVISO:", msg)
    color = dict(corner=np.concatenate(corner), tex=np.concatenate(tex), uv=np.concatenate(uvs),
                 images=images) if coloured else None
    return np.concatenate(verts), np.concatenate(faces), color


# ---------------------------------------------------------------- voxelizacion
def fit(verts, height, up, rotate=0.0):
    """Eje `up` -> Y, giro `rotate` grados sobre Y, base en y=0, escala para que la altura sean `height` bloques."""
    v = verts.copy()
    if up == "z":
        v = np.stack([v[:, 0], v[:, 2], -v[:, 1]], 1)
    elif up == "x":
        v = np.stack([-v[:, 1], v[:, 0], v[:, 2]], 1)
    a = np.radians(rotate)
    v = v @ np.array([[np.cos(a), 0, -np.sin(a)], [0, 1, 0], [np.sin(a), 0, np.cos(a)]])
    v -= v.min(0)
    if v[:, 1].max() <= 1e-9:
        die("el modelo no tiene altura en ese eje (prueba --up z)")
    scale = (height - 1e-3) / v[:, 1].max()
    v *= scale
    v[:, [0, 2]] += 1.0  # margen de 1 bloque
    return v, scale


def surface(verts, faces, shape, step=0.5, color=None):
    """Voxeliza la superficie muestreando cada triangulo con paso <= step voxeles (conexo en 26 -> sella el relleno).
    Con color: devuelve (vox, rgb medio por celda)."""
    tri = verts[faces]  # (T,3,3)
    edge = np.maximum.reduce([np.linalg.norm(tri[:, 1] - tri[:, 0], axis=1), np.linalg.norm(tri[:, 2] - tri[:, 1], axis=1),
                              np.linalg.norm(tri[:, 0] - tri[:, 2], axis=1)])
    nsub = np.maximum(1, np.ceil(edge / step).astype(int))
    vox = np.zeros(shape, bool)
    size = int(np.prod(shape))
    rgb_sum, count = (np.zeros((size, 3)), np.zeros(size)) if color else (None, None)
    for n in np.unique(nsub):
        ids = np.nonzero(nsub == n)[0]
        i, j = np.meshgrid(np.arange(n + 1), np.arange(n + 1), indexing="ij")
        ok = (i + j) <= n
        w = np.stack([1 - (i[ok] + j[ok]) / n, i[ok] / n, j[ok] / n], 1)          # (P,3) baricentricas
        chunk = max(1, 1_000_000 // len(w))
        for s0 in range(0, len(ids), chunk):
            sel = ids[s0:s0 + chunk]
            c = np.floor(np.einsum("pk,tkd->tpd", w, tri[sel]).reshape(-1, 3)).astype(int)
            keep = ((c >= 0) & (c < shape)).all(1)
            c = c[keep]
            vox[c[:, 0], c[:, 1], c[:, 2]] = True
            if not color:
                continue
            rgb = np.einsum("pk,tkd->tpd", w, color["corner"][sel])
            for t in np.unique(color["tex"][sel]):
                if t >= 0:
                    m = color["tex"][sel] == t
                    img = color["images"][t]
                    uv = np.einsum("pk,tkd->tpd", w, color["uv"][sel[m]]) % 1.0   # repetir; origen UV abajo
                    px = np.minimum((uv[..., 0] * img.shape[1]).astype(int), img.shape[1] - 1)
                    py = np.minimum(((1 - uv[..., 1]) * img.shape[0]).astype(int), img.shape[0] - 1)
                    rgb[m] = img[py, px]
            flat = np.ravel_multi_index(c.T, shape)
            np.add.at(rgb_sum, flat, rgb.reshape(-1, 3)[keep])
            np.add.at(count, flat, 1)
    if not color:
        return vox
    return vox, (rgb_sum / np.maximum(count, 1)[:, None]).reshape(*shape, 3)


def spread(rgb, known, mask):
    """Color para las celdas de `mask` sin muestra (piel interior): media de vecinos ya coloreados, hacia dentro."""
    rgb, known = rgb.copy(), known.copy()
    mean = rgb[known].mean(0)
    for _ in range(8):
        todo = mask & ~known
        if not todo.any():
            break
        acc, n = np.zeros_like(rgb), np.zeros(known.shape)
        for ax in range(3):
            for d in (1, -1):
                k = np.roll(known, d, ax)
                acc += np.roll(rgb, d, ax) * k[..., None]
                n += k
        new = todo & (n > 0)
        rgb[new] = acc[new] / n[new][:, None]
        known |= new
    rgb[mask & ~known] = mean
    return rgb


def oklab(rgb):
    c = np.asarray(rgb, float) / 255.0
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    lms = np.cbrt(c @ np.array([[0.4122214708, 0.2119034982, 0.0883024619], [0.5363325363, 0.6806995451, 0.2817188376],
                                [0.0514459929, 0.1073969566, 0.6299787005]]))
    return lms @ np.array([[0.2104542553, 1.9779984951, 0.0259040371], [0.7936177850, -2.4285922050, 0.7827717662],
                           [-0.0040720468, 0.4505937099, -0.8086757660]])


def match_blocks(rgb, i, j, k, dither=1.0):
    """Id de bloque mas cercano en OKLab, con tramado ordenado en la claridad."""
    from paint import BAYER
    ids = vl.Bs(*BLOCK_RGB)
    pal = oklab(list(BLOCK_RGB.values()))
    lab = oklab(rgb)
    lab[:, 0] += (BAYER[(i + 2 * j) % 4, (k + j) % 4] - 0.5) * 0.07 * dither
    out = np.empty(len(lab), np.uint16)
    for s in range(0, len(lab), 50_000):
        out[s:s + 50_000] = ids[((lab[s:s + 50_000, None] - pal[None]) ** 2).sum(-1).argmin(1)]
    return out


def _dil6(m):
    o = m.copy()
    o[1:] |= m[:-1]
    o[:-1] |= m[1:]
    o[:, 1:] |= m[:, :-1]
    o[:, :-1] |= m[:, 1:]
    o[:, :, 1:] |= m[:, :, :-1]
    o[:, :, :-1] |= m[:, :, 1:]
    return o


def fill(surf):
    """Interior = lo que no alcanza el exterior por 6 vecinos sin cruzar la superficie. Devuelve (solido, hubo_fuga)."""
    pad = np.pad(surf, 1)
    out = np.zeros(pad.shape, bool)
    seed = np.zeros(pad.shape, bool)
    seed[0] = seed[-1] = True
    seed[:, 0] = seed[:, -1] = True
    seed[:, :, 0] = seed[:, :, -1] = True
    out = seed & ~pad
    while True:
        new = _dil6(out) & ~pad
        if (new == out).all():
            break
        out = new
    solid = (~out)[1:-1, 1:-1, 1:-1]
    return solid, int(solid.sum() - surf.sum()) < max(8, int(surf.sum() * 0.02))


def erode(m, n):
    for _ in range(n):
        p = np.pad(m, 1)
        m = (p[1:-1, 1:-1, 1:-1] & p[2:, 1:-1, 1:-1] & p[:-2, 1:-1, 1:-1] & p[1:-1, 2:, 1:-1] & p[1:-1, :-2, 1:-1]
             & p[1:-1, 1:-1, 2:] & p[1:-1, 1:-1, :-2])
    return m


def blur(f, n=2):
    for _ in range(n):
        for ax in range(3):
            f = (np.roll(f, 1, ax) + f + np.roll(f, -1, ax)) / 3
    return f


def shade(mask, density_src, mode, ramp_ids, height):
    """ids por celda de `mask`: normal+oclusion y/o altura mapeadas a la rampa."""
    i, j, k = np.nonzero(mask)
    d = blur(density_src.astype(np.float32), 2)
    g = np.gradient(d)
    nrm = -np.stack([c[i, j, k] for c in g], 1)
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-6)
    s = np.pad(density_src.astype(np.int32), ((3, 2), (3, 2), (3, 2))).cumsum(0).cumsum(1).cumsum(2)
    for ax in range(3):
        s = np.take(s, range(5, s.shape[ax]), ax) - np.take(s, range(0, s.shape[ax] - 5), ax)
    occ = s[i, j, k] / 125.0
    t_norm = 0.62 + 0.34 * nrm[:, 1] + 0.10 * nrm[:, 0] - 0.45 * (occ - 0.5)
    t_h = np.clip(j / max(height, 1), 0, 1)
    t = {"normal": t_norm, "height": t_h, "both": 0.6 * t_norm + 0.4 * t_h, "flat": np.full(len(i), 0.5)}[mode]
    return (i, j, k), vl.ramp(np.clip(t, 0, 0.999), ramp_ids, i, j, k, 0.10)


def add_base(g, footprint_x, footprint_z):
    """Peana de diorama bajo el modelo (misma rejilla; el modelo ya esta encima y manda donde se cruzan)."""
    import base
    import diorama
    import paint
    import sdf
    f = sdf.Field((0, 0, 0), (g.shape[0] - 1, g.shape[1] - 1, g.shape[2] - 1))
    cx, cz = g.shape[0] // 2, g.shape[2] // 2
    r = min(int(max(footprint_x, footprint_z) * 0.6) + 2, min(cx, cz) - 2)
    base.plinth(f, cx, cz, r, steps=((1.0, 2), (0.93, 1), (0.97, 2)))
    paint.shell(f, g, diorama.ROCK_LOOK, lambda region: "base")
    base.sprinkle(g, "base", f, n=int(r * r * 0.2))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("mesh")
    ap.add_argument("--height", type=int, required=True, help="altura final en bloques (1-320)")
    ap.add_argument("--up", default="y", choices=["y", "z", "x"], help="eje arriba de la malla (STL/CAD suele ser z)")
    ap.add_argument("--rotate", type=float, default=0.0, help="giro en grados sobre el eje vertical")
    ap.add_argument("--mode", default="hollow", choices=["surface", "hollow", "solid"])
    ap.add_argument("--thick", type=int, default=2)
    ap.add_argument("--palette", default="stone", help="rampa sin color: nombre de RAMPS o ids 'a,b,c' oscuro->claro")
    ap.add_argument("--gradient", default="normal", choices=["normal", "height", "both", "flat"])
    ap.add_argument("--no-color", action="store_true", help="ignorar el color del modelo y usar --palette")
    ap.add_argument("--dither", type=float, default=1.0, help="fuerza del tramado de color (0 = sin tramado)")
    ap.add_argument("--smooth", action="store_true", help="losas/escaleras donde el bloque tiene familia")
    ap.add_argument("--base", action="store_true", help="peana de diorama (pieza 'base')")
    ap.add_argument("--split", type=int, default=1, help="partir en N piezas horizontales (un litematic por pieza)")
    ap.add_argument("--spawnproof", action="store_true")
    ap.add_argument("--flip-x", action="store_true")
    ap.add_argument("--ignore-missing", action="store_true", help="seguir aunque falten texturas/MTL")
    ap.add_argument("--name")
    ap.add_argument("--out", default="out_voxel")
    a = ap.parse_args()
    if not 1 <= a.height <= 320:
        die("--height debe estar entre 1 y 320")
    if a.thick < 1 or a.split < 1:
        die("--thick y --split deben ser >= 1")

    verts, faces, color = load_model(a.mesh, a.ignore_missing)
    if a.no_color:
        color = None
    if a.flip_x:
        verts[:, 0] *= -1
    v, scale = fit(verts, a.height, a.up, a.rotate)
    shape = tuple(int(np.ceil(v[:, k].max())) + 2 for k in range(3))
    if np.prod(shape, dtype=float) > MAX_CELLS:
        die(f"rejilla {shape} demasiado grande: baja --height (modelo muy ancho o plano)")
    print(f"modelo: {len(verts):,} vertices, {len(faces):,} triangulos; escala {scale:.4g} bloques/unidad; rejilla {shape}; "
          f"color {'del modelo' if color else 'por rampa'}")
    if color:
        surf, rgb = surface(v, faces, shape, color=color)
    else:
        surf, rgb = surface(v, faces, shape), None
    n_surf = int(surf.sum())
    solid, leak = (None, False)
    if a.mode != "surface":
        solid, leak = fill(surf)
        if leak:
            print("AVISO: la malla no es estanca (el relleno se escapa): uso solo la superficie. Cierra los huecos en el "
                  "modelo o usa --mode surface.")
            a.mode, solid = "surface", None
    if a.mode == "solid":
        mask, dens = solid, solid
    elif a.mode == "hollow":
        mask, dens = solid & ~erode(solid, a.thick), solid
    else:
        mask, dens = surf, surf
    n_solid = int(solid.sum()) if solid is not None else n_surf
    print(f"superficie {n_surf:,}; macizo {n_solid:,}; resultado ({a.mode}) {int(mask.sum()):,} bloques"
          + (f" ({100 * mask.sum() / n_solid:.0f}% del macizo)" if solid is not None else ""))

    if color:
        i, j, k = np.nonzero(mask)
        ids = match_blocks(spread(rgb, surf, mask)[i, j, k], i, j, k, a.dither)
    else:
        ramp_ids = vl.ramp_ids(a.palette) if a.palette in vl.RAMPS else vl.Bs(*a.palette.split(","))
        (i, j, k), ids = shade(mask, dens, a.gradient, ramp_ids, shape[1])

    # desplazamiento dentro de la rejilla final (sitio para la peana)
    pad = int(0.3 * max(shape[0], shape[2])) + 4 if a.base else 0
    lift = 5 if a.base else 0
    g = vl.Grid((shape[0] + 2 * pad, shape[1] + lift + 1, shape[2] + 2 * pad))
    bands = np.minimum(j * a.split // max(shape[1], 1), a.split - 1)
    for b in range(a.split):
        sel = bands == b
        g.put(f"p{b + 1}" if a.split > 1 else "model", i[sel] + pad, j[sel] + lift, k[sel] + pad, ids[sel])

    if a.smooth:
        if a.mode == "surface" or np.prod(shape) > 4_000_000:
            print("AVISO: --smooth necesita malla estanca y rejilla <= 4M celdas; omitido")
        else:
            fine, _ = fill(surface(v * 2, faces, tuple(2 * s for s in shape)))
            exposed = mask & ~erode(solid, 1)
            x, y, z = np.nonzero(exposed)
            bits = np.zeros((len(x), 2, 2, 2), bool)
            for dy in (0, 1):
                for dx in (0, 1):
                    for dz in (0, 1):
                        bits[:, dy, dx, dz] = fine[2 * x + dx, 2 * y + dy, 2 * z + dz]
            print(f"suavizado: {smooth.apply_bits(g, (x + pad, y + lift, z + pad), bits):,} losas/escaleras/muros")
    if a.base:
        add_base(g, shape[0], shape[2])
    n_proof = spawnproof.apply(g) if a.spawnproof else 0
    name = a.name or Path(a.mesh).stem
    name = "".join(c if c.isalnum() or c in "-_" else "_" for c in name)[:60] or "model"
    man = lio.export_pieces(a.out, name, g)
    tot = lio.material_list_md(man, Path(a.out) / "materiales.md")
    lo, hi = g.bbox()
    print(f"bbox {lo}..{hi}; anti-spawn {n_proof:,}")
    for p, m in man.items():
        print(f"{p:6s} origen {m['origin']} tamano {m['size']} bloques {m['blocks']:,}")
    print(f"total {sum(m['blocks'] for m in man.values()):,} bloques, {len(tot)} materiales -> {a.out}")


if __name__ == "__main__":
    main()
