"""Genera por codigo una malla de prueba ORIGINAL (un 'totem': cabeza ovoide con cuernos conicos, aro de toro y base)
en OBJ y STL binario, para probar voxelize_mesh.py sin assets de terceros.  Uso: python make_test_mesh.py DIR [--open]
Ademas, con trimesh: totem a color en OBJ+MTL+PNG (textura), GLB (textura), GLTF y PLY (color por vertice) y 3MF/OFF.
--open escribe tambien una variante NO estanca (cilindro sin tapas) para probar el aviso de fuga."""
import struct
import sys
from pathlib import Path

import numpy as np


def grid_surface(f, nu, nv, wrap_u=True):
    """Triangulos de una superficie parametrica f(u,v)->xyz en rejilla nu x nv (u periodico)."""
    u = np.linspace(0, 1, nu, endpoint=False)
    v = np.linspace(0, 1, nv)
    V = np.array([f(a, b) for b in v for a in u])
    F = []
    for j in range(nv - 1):
        for i in range(nu):
            a, b = j * nu + i, j * nu + (i + 1) % nu
            c, d = (j + 1) * nu + i, (j + 1) * nu + (i + 1) % nu
            F += [[a, b, d], [a, d, c]]
    return V, np.array(F)


def merge(parts):
    V, F, off = [], [], 0
    for v, f in parts:
        V.append(v)
        F.append(f + off)
        off += len(v)
    return np.concatenate(V), np.concatenate(F)


def ellipsoid(c, r, n=40):
    # polos degenerados: v en (0,1) con epsilon evita triangulos de area cero problematicos
    def f(u, v):
        th, ph = 2 * np.pi * u, np.pi * (0.001 + 0.998 * v)
        return c[0] + r[0] * np.sin(ph) * np.cos(th), c[1] + r[1] * np.cos(ph), c[2] + r[2] * np.sin(ph) * np.sin(th)
    return grid_surface(lambda u, v: np.array(f(u, v)), n, n // 2 + 1)


def torus(c, R, r, n=48):
    # toro: ambos parametros periodicos -> se cierra repitiendo el primer anillo
    def f(u, v):
        th, ph = 2 * np.pi * u, 2 * np.pi * v
        return np.array([c[0] + (R + r * np.cos(ph)) * np.cos(th), c[1] + r * np.sin(ph), c[2] + (R + r * np.cos(ph)) * np.sin(th)])
    return _close_torus(f, n)


def _close_torus(f, n, m=16):
    V = np.array([f(i / n, j / m) for j in range(m) for i in range(n)])
    F = []
    for j in range(m):
        for i in range(n):
            a, b = j * n + i, j * n + (i + 1) % n
            c, d = ((j + 1) % m) * n + i, ((j + 1) % m) * n + (i + 1) % n
            F += [[a, b, d], [a, d, c]]
    return V, np.array(F)


def cone(base, tip, r, n=24):
    base, tip = np.array(base, float), np.array(tip, float)
    ax = (tip - base) / np.linalg.norm(tip - base)
    p = np.cross(ax, [0, 0, 1.0] if abs(ax[2]) < 0.9 else [1.0, 0, 0])
    p /= np.linalg.norm(p)
    q = np.cross(ax, p)
    ring = [base + r * (np.cos(2 * np.pi * i / n) * p + np.sin(2 * np.pi * i / n) * q) for i in range(n)]
    V = np.array(ring + [tip, base])
    F = []
    for i in range(n):
        j = (i + 1) % n
        F += [[i, j, n], [j, i, n + 1]]  # lateral y tapa
    return V, np.array(F)


def cylinder(c, r, h, n=32, caps=True):
    V = np.array([[c[0] + r * np.cos(2 * np.pi * i / n), c[1] + y, c[2] + r * np.sin(2 * np.pi * i / n)] for y in (0, h) for i in range(n)]
                 + [[c[0], c[1], c[2]], [c[0], c[1] + h, c[2]]])
    F = []
    for i in range(n):
        j = (i + 1) % n
        F += [[i, j, n + j], [i, n + j, n + i]]
        if caps:
            F += [[j, i, 2 * n], [n + i, n + j, 2 * n + 1]]
    return V, np.array(F)


def totem():
    parts = [cylinder((0, 0, 0), 9, 6), ellipsoid((0, 20, 0), (9, 14, 8)),
             torus((0, 20, 0), 16, 2.2), ellipsoid((0, 36, 0), (7, 8, 7)),
             cone((-5, 40, 0), (-13, 58, 3), 3), cone((5, 40, 0), (13, 58, 3), 3),
             ellipsoid((-3, 38, 6), (1.8, 1.5, 1.5), 16), ellipsoid((3, 38, 6), (1.8, 1.5, 1.5), 16)]
    return merge(parts)


def write_obj(path, V, F):
    with open(path, "w") as fh:
        fh.write("# totem de prueba generado por codigo\n")
        fh.writelines(f"v {x:.5f} {y:.5f} {z:.5f}\n" for x, y, z in V)
        fh.writelines(f"f {a + 1} {b + 1} {c + 1}\n" for a, b, c in F)


def write_stl(path, V, F):
    with open(path, "wb") as fh:
        fh.write(b"totem de prueba".ljust(80, b"\0") + struct.pack("<I", len(F)))
        for a, b, c in F:
            n = np.cross(V[b] - V[a], V[c] - V[a])
            n = n / max(np.linalg.norm(n), 1e-9)
            fh.write(struct.pack("<12fH", *n, *V[a], *V[b], *V[c], 0))


# color por parte de totem(): peana, cuerpo, aro, cabeza, cuernos, ojos
PART_RGB = ((96, 60, 32), (21, 119, 136), (241, 175, 21), (73, 91, 36), (229, 226, 208), (142, 33, 33))
PART_OF = (0, 1, 2, 3, 4, 4, 5, 5)


def colored(out):
    """Escribe el totem a color en todos los formatos admitidos."""
    import trimesh
    from PIL import Image
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    parts = [cylinder((0, 0, 0), 9, 6), ellipsoid((0, 20, 0), (9, 14, 8)), torus((0, 20, 0), 16, 2.2),
             ellipsoid((0, 36, 0), (7, 8, 7)), cone((-5, 40, 0), (-13, 58, 3), 3), cone((5, 40, 0), (13, 58, 3), 3),
             ellipsoid((-3, 38, 6), (1.8, 1.5, 1.5), 16), ellipsoid((3, 38, 6), (1.8, 1.5, 1.5), 16)]
    V, F = merge(parts)
    part = np.concatenate([np.full(len(v), PART_OF[i]) for i, (v, _) in enumerate(parts)])
    n = len(PART_RGB)
    uv = np.stack([(part + 0.5) / n, np.full(len(V), 0.5)], 1)
    png = Image.fromarray(np.repeat(np.repeat(np.array([PART_RGB], np.uint8), 8, 0), 8, 1))
    png.save(out / "totem_tex.png")
    (out / "totem_tex.mtl").write_text("newmtl paint\nKd 1 1 1\nmap_Kd totem_tex.png\n")
    with open(out / "totem_tex.obj", "w") as fh:
        fh.write("mtllib totem_tex.mtl\nusemtl paint\n")
        fh.writelines(f"v {x:.5f} {y:.5f} {z:.5f}\n" for x, y, z in V)
        fh.writelines(f"vt {u:.5f} {v:.5f}\n" for u, v in uv)
        fh.writelines(f"f {a + 1}/{a + 1} {b + 1}/{b + 1} {c + 1}/{c + 1}\n" for a, b, c in F)
    mat = trimesh.visual.material.PBRMaterial(baseColorTexture=png, metallicFactor=0.0)
    tex = trimesh.Trimesh(V, F, process=False, visual=trimesh.visual.TextureVisuals(uv=uv, material=mat))
    tex.export(out / "totem.glb")
    rgba = np.c_[np.array(PART_RGB)[part], np.full(len(V), 255)].astype(np.uint8)
    col = trimesh.Trimesh(V, F, vertex_colors=rgba, process=False)
    for ext in ("gltf", "ply", "off", "3mf"):
        col.export(out / f"totem_v.{ext}")
    col.export(out / "totem_v.stl")
    return out


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    V, F = totem()
    write_obj(out / "totem.obj", V, F)
    write_stl(out / "totem.stl", V, F)
    print(f"totem.obj/.stl: {len(V)} vertices, {len(F)} triangulos")
    colored(out)
    print("totem a color: obj+mtl+png, glb, gltf, ply, off, 3mf, stl")
    if "--open" in sys.argv:
        V, F = cylinder((0, 0, 0), 8, 30, caps=False)
        write_obj(out / "tubo_abierto.obj", V, F)
        print("tubo_abierto.obj (no estanca)")
