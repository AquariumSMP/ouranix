"""Compara un .schematic (MCEdit, 1.12) con lo que hay REALMENTE en server/world/region.

  python check_paste.py pieza.schematic X Y Z [--world server/world] [--search N] [--xz]

X Y Z = esquina mínima donde se pegó (la de origenes.txt). Cuenta solo celdas no-aire de la pieza.
--search N prueba desplazamientos de -N..N en Y (con --xz también en X y Z) y dice cuál encaja mejor:
sirve para detectar piezas pegadas a otra altura. Lee el disco, no la memoria del servidor: haz `save-all` antes.
"""
import argparse, pathlib, sys, zlib
import numpy as np
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / 'minecraft-build-design/scripts'))
from mcbuild import nbt

def load(p):
    s = nbt.load(p); W, H, L = (int(s[k]) for k in ('Width', 'Height', 'Length'))
    return [np.asarray(s[k], np.int8).view(np.uint8).reshape(H, L, W) for k in ('Blocks', 'Data')]

def read_world(region, x0, y0, z0, W, H, L):
    """ids, data del cubo [x0,x0+W) x [y0,y0+H) x [z0,z0+L); known=False donde falta el chunk."""
    ids = np.zeros((H, L, W), np.uint8); dat = np.zeros_like(ids); known = np.zeros((L, W), bool)
    for cx in range(x0 >> 4, (x0 + W - 1 >> 4) + 1):
        for cz in range(z0 >> 4, (z0 + L - 1 >> 4) + 1):
            f = region / f'r.{cx >> 5}.{cz >> 5}.mca'
            if not f.exists(): continue
            raw = f.read_bytes(); i = 4 * ((cx & 31) + 32 * (cz & 31))
            at = int.from_bytes(raw[i:i + 3], 'big') * 4096
            if not at: continue
            n = int.from_bytes(raw[at:at + 4], 'big')
            lvl = nbt.loads(zlib.decompress(raw[at + 5:at + 4 + n]))[0]['Level']
            bx, bz = cx * 16 - x0, cz * 16 - z0
            xs, xe, zs, ze = max(0, -bx), min(16, W - bx), max(0, -bz), min(16, L - bz)
            known[bz + zs:bz + ze, bx + xs:bx + xe] = True
            for sec in lvl['Sections']:
                y = int(sec['Y']) * 16
                ys, ye = max(0, y0 - y), min(16, y0 + H - y)
                if ys >= ye: continue
                b = np.frombuffer(sec['Blocks'].tobytes(), np.uint8).reshape(16, 16, 16)
                nib = np.frombuffer(sec['Data'].tobytes(), np.uint8)
                d = np.stack([nib & 15, nib >> 4], 1).ravel().reshape(16, 16, 16)
                dst = (slice(y + ys - y0, y + ye - y0), slice(bz + zs, bz + ze), slice(bx + xs, bx + xe))
                ids[dst], dat[dst] = b[ys:ye, zs:ze, xs:xe], d[ys:ye, zs:ze, xs:xe]
    return ids, dat, known

def score(sid, sd, wid, wd, known, dy=0, dz=0, dx=0, pad=0):
    H, L, W = sid.shape
    w = (slice(pad + dy, pad + dy + H), slice(pad + dz, pad + dz + L), slice(pad + dx, pad + dx + W))
    m = (sid != 0) & known[pad + dz:pad + dz + L, pad + dx:pad + dx + W][None]
    n = int(m.sum()); 
    if not n: return 0, 0, 0
    i = int(((sid == wid[w]) & m).sum()); d = int(((sid == wid[w]) & (sd == wd[w]) & m).sum())
    return n, i, d

if __name__ == '__main__':
    a = argparse.ArgumentParser(); a.add_argument('schem'); a.add_argument('x', type=int); a.add_argument('y', type=int); a.add_argument('z', type=int)
    a.add_argument('--world', default='server/world'); a.add_argument('--search', type=int, default=0); a.add_argument('--xz', action='store_true')
    o = a.parse_args(); region = pathlib.Path(o.world) / 'region'
    sid, sd = load(o.schem); H, L, W = sid.shape; N = o.search
    wid, wd, known = read_world(region, o.x - N, o.y - N, o.z - N, W + 2 * N, H + 2 * N, L + 2 * N)
    if not known[N:N + L, N:N + W].any(): sys.exit('ningún chunk de esa zona está en disco: ¿coordenadas o --world mal?')
    n, i, d = score(sid, sd, wid, wd, known, pad=N)
    print(f'{o.schem} en ({o.x},{o.y},{o.z}): {n} bloques comparables, id {i / max(n, 1):.1%}, id+data {d / max(n, 1):.1%}')
    unk = (sid != 0).any(0) & ~known[N:N + L, N:N + W]
    if unk.any(): print(f'  aviso: {int(unk.sum())} columnas en chunks sin generar/guardar, no cuentan')
    if N:
        r = range(-N, N + 1)
        best = max(((score(sid, sd, wid, wd, known, dy, dz, dx, N)[1], dy, dz, dx) for dy in r for dz in (r if o.xz else [0]) for dx in (r if o.xz else [0])))
        print(f'  mejor desplazamiento: dy={best[1]} dz={best[2]} dx={best[3]} -> id {best[0] / max(n, 1):.1%}')
