"""Escritor/lector .litematic (Litematica v6, DataVersion 3465 = Java 1.20.1) y exportacion por piezas.

Dependencias: numpy + nbtlib (.venv de la raiz del repo). Logica de empaquetado probada
con 2,5M bloques en 16 archivos; el lector independiente de verify_litematic.py usa litemapy.
"""
import json
import time
from pathlib import Path

import nbtlib
import numpy as np
from nbtlib import Compound, Int, List, Long, LongArray, String

import voxlib as vl


def pack(values, bits):
    """Array de bits de Litematica: las entradas van apretadas y cruzan los limites de los long."""
    n = len(values)
    v = np.zeros((n + 63) // 64 * 64, np.uint64)
    v[:n] = values
    v = v.reshape(-1, 64)
    out = np.zeros((len(v), bits), np.uint64)
    for i in range(64):
        idx, off = divmod(i * bits, 64)
        out[:, idx] |= v[:, i] << np.uint64(off)
        if off + bits > 64:
            out[:, idx + 1] |= v[:, i] >> np.uint64(64 - off)
    return out.ravel()[:(n * bits + 63) // 64].view(np.int64)


def unpack(longs, bits, n):
    """Inverso de pack (lector propio, para comprobar sin depender del escritor)."""
    longs = np.asarray(longs, np.int64).view(np.uint64)
    mask = np.uint64((1 << bits) - 1)
    idx = np.arange(n, dtype=np.uint64) * np.uint64(bits)
    word, off = idx // np.uint64(64), idx % np.uint64(64)
    lo = longs[word.astype(np.int64)] >> off
    nxt = np.minimum(word + np.uint64(1), np.uint64(len(longs) - 1)).astype(np.int64)
    spill = (off + np.uint64(bits)) > np.uint64(64)
    hi = np.where(spill, longs[nxt] << (np.uint64(64) - off) % np.uint64(64), np.uint64(0))
    return ((lo | hi) & mask).astype(np.int64)


def _vec(x, y, z):
    return Compound(x=Int(x), y=Int(y), z=Int(z))


def write(path, name, arr, author="minecraft-organic-sculpt"):
    """arr[x,y,z] con ids globales de voxlib.palette. Devuelve el numero de bloques no aire."""
    sx, sy, sz = arr.shape
    flat = arr.transpose(1, 2, 0).ravel()  # orden litematic: y, z, x
    used = np.unique(np.concatenate(([0], np.unique(flat))))
    remap = np.zeros(int(used.max()) + 1, np.uint16)
    remap[used] = np.arange(len(used))
    local = remap[flat]
    pal = []
    for gid in used:
        bname, props = vl.palette[gid]
        entry = Compound(Name=String(bname))
        if props:
            entry["Properties"] = Compound({k: String(v) for k, v in props})
        pal.append(entry)
    bits = max(2, int(len(used) - 1).bit_length())
    total = int(np.count_nonzero(local))
    now = Long(int(time.time() * 1000))
    empty = List[Compound]([])
    root = nbtlib.File({
        "MinecraftDataVersion": Int(3465), "Version": Int(6), "SubVersion": Int(1),
        "Metadata": Compound(Name=String(name), Author=String(author), Description=String(""),
                             RegionCount=Int(1), TotalBlocks=Int(total), TotalVolume=Int(flat.size),
                             TimeCreated=now, TimeModified=now, EnclosingSize=_vec(sx, sy, sz)),
        "Regions": Compound({name: Compound(
            Position=_vec(0, 0, 0), Size=_vec(sx, sy, sz), BlockStatePalette=List[Compound](pal),
            BlockStates=LongArray(pack(local, bits)), TileEntities=empty, Entities=empty,
            PendingBlockTicks=empty, PendingFluidTicks=empty)}),
    }, gzipped=True)
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    root.save(path)
    return total


def read(path):
    """Lee una .litematic de una region: devuelve (arr[x,y,z] de indices locales, paleta [(nombre, props)], size)."""
    f = nbtlib.load(path)
    reg = next(iter(f["Regions"].values()))
    sx, sy, sz = (abs(int(reg["Size"][k])) for k in "xyz")
    pal = [(str(e["Name"]), tuple(sorted((str(k), str(v)) for k, v in e.get("Properties", {}).items())))
           for e in reg["BlockStatePalette"]]
    bits = max(2, int(len(pal) - 1).bit_length())
    flat = unpack(np.array(reg["BlockStates"], np.int64), bits, sx * sy * sz)
    return flat.reshape(sy, sz, sx).transpose(2, 0, 1), pal, (sx, sy, sz)


def export_pieces(out_dir, prefix, grid, shift=(0, 0, 0)):
    """Una .litematic por pieza (grid.owner), recortada a su bbox, + manifest.json con origen y lista de materiales.
    El origen es la esquina minima de cada pieza dentro de la rejilla (+shift): en Litematica coloca cada
    archivo en (esquina base + origen). Devuelve el manifest."""
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    manifest = {}
    for pid, piece in enumerate(grid.pieces):
        if not pid:
            continue
        mask = grid.owner == pid
        if not mask.any():
            continue
        lo, hi = grid.bbox(mask)
        sl = tuple(slice(a, b + 1) for a, b in zip(lo, hi))
        arr = np.where(mask[sl], grid.blocks[sl], 0).astype(np.uint16)
        name = f"{prefix}_{piece}"
        total = write(out / f"{name}.litematic", name, arr)
        ids, counts = np.unique(arr[arr != 0], return_counts=True)
        mats = {}
        for i, c in zip(ids, counts):
            n = vl.palette[i][0].removeprefix("minecraft:")
            mats[n] = mats.get(n, 0) + int(c)
        manifest[piece] = dict(file=f"{name}.litematic", origin=[a + s for a, s in zip(lo, shift)],
                               size=[b - a + 1 for a, b in zip(lo, hi)], blocks=total,
                               materials=dict(sorted(mats.items(), key=lambda kv: -kv[1])))
    (out / "manifest.json").write_text(json.dumps(manifest, indent=1))
    return manifest


def material_list_md(manifest, path):
    """Lista de materiales total y por pieza en Markdown, con shulkers (1728) y stacks (64)."""
    tot = {}
    for m in manifest.values():
        for k, v in m["materials"].items():
            tot[k] = tot.get(k, 0) + v

    def fmt(n):
        sh, r = divmod(n, 1728)
        st, r = divmod(r, 64)
        return f"{sh} sh + {st} st + {r}"
    lines = ["# Materiales", "", f"Total: {sum(tot.values()):,} bloques", "", "| Bloque | Cantidad | Shulkers + stacks + sueltos |",
             "|---|---:|---|"]
    lines += [f"| {k} | {v:,} | {fmt(v)} |" for k, v in sorted(tot.items(), key=lambda kv: -kv[1])]
    for piece, m in manifest.items():
        lines += ["", f"## {m['file']} (origen {m['origin']}, tamano {m['size']}, {m['blocks']:,} bloques)", ""]
        lines += [f"- {k}: {v:,}" for k, v in m["materials"].items()]
    Path(path).write_text("\n".join(lines) + "\n")
    return tot
