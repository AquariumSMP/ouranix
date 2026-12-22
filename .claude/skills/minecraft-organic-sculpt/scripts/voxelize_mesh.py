"""Voxeliza una malla 3D (OBJ / STL; GLB, GLTF, PLY, OFF si hay trimesh) a .litematic 1.20.1.

Solo numpy + nbtlib. OBJ y STL (ASCII y binario) se leen con lector propio; los demas formatos necesitan trimesh
(esta en requirements-skills.txt: lo instala ./setup.sh). SIN PROBAR: GLB/GLTF/PLY.

Modos (--mode):
  surface  solo la piel de 1 bloque (valida aunque la malla este abierta)
  hollow   piel de --thick bloques por dentro (por defecto 2): el modo barato para survival
  solid    macizo (caro: crece con el cubo de la altura)
Rellenar (solid/hollow) exige malla ESTANCA (cerrada); si hay fugas avisa y cae a surface.
Color: --palette (nombre de voxlib.RAMPS o lista de ids separados por comas, oscuro->claro) y --gradient
normal | height | both | flat (normal = luz por normal + oclusion; height = de abajo arriba).

Uso:  python voxelize_mesh.py modelo.obj --height 60 --mode hollow --palette stone --out DIR [--up z] [--split 3]
"""
import argparse
import struct
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import litematic_io as lio  # noqa: E402
import spawnproof  # noqa: E402
import voxlib as vl  # noqa: E402


# ---------------------------------------------------------------- lectura
def load_obj(path):
    verts, faces = [], []
    for line in Path(path).read_text(errors="ignore").splitlines():
        t = line.split()
        if not t:
            continue
        if t[0] == "v":
            verts.append([float(c) for c in t[1:4]])
        elif t[0] == "f":
            idx = [int(c.split("/")[0]) for c in t[1:]]
            idx = [i - 1 if i > 0 else len(verts) + i for i in idx]
            faces += [[idx[0], idx[k], idx[k + 1]] for k in range(1, len(idx) - 1)]  # abanico: poligonos -> triangulos
    return np.array(verts, float), np.array(faces, int)


def load_stl(path):
    data = Path(path).read_bytes()
    n = struct.unpack("<I", data[80:84])[0] if len(data) >= 84 else -1
    if len(data) == 84 + 50 * n:  # binario
        rec = np.frombuffer(data, np.dtype([("n", "<f4", 3), ("v", "<f4", (3, 3)), ("a", "<u2")]), count=n, offset=84)
        tri = rec["v"].astype(float).reshape(-1, 3)
    else:  # ASCII
        tri = np.array([[float(c) for c in ln.split()[1:4]] for ln in data.decode(errors="ignore").splitlines()
                        if ln.strip().startswith("vertex")])
    # soldar vertices repetidos
    uniq, inv = np.unique(np.round(tri, 6), axis=0, return_inverse=True)
    return uniq, inv.reshape(-1, 3)


def load_mesh(path):
    ext = Path(path).suffix.lower()
    if ext == ".obj":
        return load_obj(path)
    if ext == ".stl":
        return load_stl(path)
    try:
        import trimesh
    except ImportError:
        sys.exit(f"{ext}: hace falta trimesh (pip install trimesh en un venv propio) o convierte a OBJ/STL")
    m = trimesh.load(path, force="mesh")  # GLB/GLTF/PLY/OFF: SIN PROBAR en esta skill
    return np.asarray(m.vertices, float), np.asarray(m.faces, int)


# ---------------------------------------------------------------- voxelizacion
def fit(verts, height, up):
    """Eje `up` -> Y, base en y=0, centrado en x/z, escala para que la altura sean `height` bloques."""
    v = verts.copy()
    if up == "z":
        v = np.stack([v[:, 0], v[:, 2], -v[:, 1]], 1)
    elif up == "x":
        v = np.stack([v[:, 1], v[:, 0], v[:, 2]], 1)
    v -= v.min(0)
    scale = (height - 1e-3) / max(v[:, 1].max(), 1e-9)
    v *= scale
    v[:, [0, 2]] += 1.0  # margen de 1 bloque
    return v, scale


def surface(verts, faces, shape, step=0.5):
    """Voxeliza la superficie muestreando cada triangulo con paso <= step voxeles (conexo en 26 -> sella el relleno)."""
    tri = verts[faces]  # (T,3,3)
    edge = np.maximum.reduce([np.linalg.norm(tri[:, 1] - tri[:, 0], axis=1), np.linalg.norm(tri[:, 2] - tri[:, 1], axis=1),
                              np.linalg.norm(tri[:, 0] - tri[:, 2], axis=1)])
    nsub = np.maximum(1, np.ceil(edge / step).astype(int))
    vox = np.zeros(shape, bool)
    for n in np.unique(nsub):
        sel = tri[nsub == n]
        i, j = np.meshgrid(np.arange(n + 1), np.arange(n + 1), indexing="ij")
        ok = (i + j) <= n
        a, b = (i[ok] / n)[:, None], (j[ok] / n)[:, None]
        p = (sel[:, None, 0] * (1 - a - b)[None] + sel[:, None, 1] * a[None] + sel[:, None, 2] * b[None]).reshape(-1, 3)
        c = np.floor(p).astype(int)
        c = c[((c >= 0) & (c < shape)).all(1)]
        vox[c[:, 0], c[:, 1], c[:, 2]] = True
    return vox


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


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("mesh")
    ap.add_argument("--height", type=int, required=True, help="altura final en bloques")
    ap.add_argument("--up", default="y", choices=["y", "z", "x"], help="eje arriba de la malla (STL/CAD suele ser z)")
    ap.add_argument("--mode", default="hollow", choices=["surface", "hollow", "solid"])
    ap.add_argument("--thick", type=int, default=2)
    ap.add_argument("--palette", default="stone", help="nombre de RAMPS o ids 'a,b,c' oscuro->claro")
    ap.add_argument("--gradient", default="normal", choices=["normal", "height", "both", "flat"])
    ap.add_argument("--split", type=int, default=1, help="partir en N piezas horizontales (un litematic por pieza)")
    ap.add_argument("--spawnproof", action="store_true")
    ap.add_argument("--flip-x", action="store_true")
    ap.add_argument("--name")
    ap.add_argument("--out", default="out_voxel")
    a = ap.parse_args()

    verts, faces = load_mesh(a.mesh)
    assert len(faces), "la malla no tiene caras"
    if a.flip_x:
        verts[:, 0] *= -1
    v, scale = fit(verts, a.height, a.up)
    shape = tuple(int(np.ceil(v[:, k].max())) + 2 for k in range(3))
    print(f"malla: {len(verts):,} vertices, {len(faces):,} triangulos; escala {scale:.4g} bloques/unidad; rejilla {shape}")
    surf = surface(v, faces, shape)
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

    ramp_ids = vl.ramp_ids(a.palette) if a.palette in vl.RAMPS else vl.Bs(*a.palette.split(","))
    (i, j, k), ids = shade(mask, dens, a.gradient, ramp_ids, shape[1])
    g = vl.Grid((shape[0], shape[1] + 1, shape[2]))
    bands = np.minimum(j * a.split // max(shape[1], 1), a.split - 1)
    for b in range(a.split):
        sel = bands == b
        g.put(f"p{b + 1}" if a.split > 1 else "model", i[sel], j[sel], k[sel], ids[sel])
    n_proof = spawnproof.apply(g) if a.spawnproof else 0
    name = a.name or Path(a.mesh).stem
    man = lio.export_pieces(a.out, name, g)
    tot = lio.material_list_md(man, Path(a.out) / "materiales.md")
    lo, hi = g.bbox()
    print(f"bbox {lo}..{hi}; anti-spawn {n_proof:,}")
    for p, m in man.items():
        print(f"{p:6s} origen {m['origin']} tamano {m['size']} bloques {m['blocks']:,}")
    print(f"total {sum(m['blocks'] for m in man.values()):,} bloques, {len(tot)} materiales -> {a.out}")


if __name__ == "__main__":
    main()
