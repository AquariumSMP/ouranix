"""Comprueba .litematic YA ESCRITOS (releidos del disco, no la memoria del generador).

Uso:  python verify_litematic.py archivo.litematic [...] [--manifest manifest.json] [--spawn] [--allow-lava]
Comprueba: tamano/bbox real, bloques no aire (y contra el manifest si se da), ids y propiedades validos en 1.20.1,
sin bloques de gravedad, sin inflamables, sin lava suelta, linternas/botones apoyados, y con --spawn cuantos
suelos siguen siendo spawneables. Lector: litemapy si esta instalado (independiente del escritor), si no el propio.
Sale con codigo 1 si algo falla.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import litematic_io as lio  # noqa: E402
import spawnproof  # noqa: E402
import voxlib as vl  # noqa: E402

GRAVITY = ("sand", "red_sand", "gravel", "scaffolding", "pointed_dripstone", "anvil", "dragon_egg")
BURNABLE = ("planks", "log", "wood", "wool", "carpet", "leaves", "bamboo", "hay", "bookshelf", "tnt", "vine", "scaffold")
fails = []


def check(name, ok, detail):
    print(f"{'OK  ' if ok else 'FAIL'} {name}: {detail}")
    if not ok:
        fails.append(name)


def load(path):
    """(arr[x,y,z] indices locales, paleta [(nombre, props)], size)."""
    try:
        from litemapy import Schematic
        reg = next(iter(Schematic.load(str(path)).regions.values()))
        arr = np.asarray(reg._Region__blocks)
        pal = [(b.id, tuple(sorted(b.properties()))) for b in reg.palette]
        return arr, pal, arr.shape
    except ImportError:
        return lio.read(path)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("files", nargs="+")
    ap.add_argument("--manifest")
    ap.add_argument("--spawn", action="store_true", help="contar suelos spawneables")
    ap.add_argument("--allow-lava", action="store_true")
    ap.add_argument("--allow-burnable", action="store_true", help="hojas/madera en bases decorativas del Overworld")
    a = ap.parse_args()
    man = json.loads(Path(a.manifest).read_text()) if a.manifest else {}
    by_file = {m["file"]: m for m in man.values()}
    tot = 0
    merged = []
    for f in a.files:
        arr, pal, size = load(f)
        names = [n.removeprefix("minecraft:") for n, _ in pal]
        nonair = np.array([n != "air" for n in names])[arr]
        n = int(nonair.sum())
        tot += n
        lo, hi = (np.array([np.nonzero(nonair.any(axis=tuple(k for k in range(3) if k != ax)))[0][i] for ax in range(3)])
                  for i in (0, -1)) if n else (np.zeros(3, int), np.zeros(3, int))
        print(f"\n== {Path(f).name}: tamano {tuple(int(s) for s in size)}, bbox real {lo.tolist()}..{hi.tolist()}, "
              f"{n:,} bloques, {len(pal)} estados")
        m = by_file.get(Path(f).name)
        if m:
            check("coincide con el manifest", n == m["blocks"] and list(size) == m["size"],
                  f"{n} vs {m['blocks']}, {tuple(size)} vs {m['size']}")
        bad = []
        for (_, props), short in zip(pal, names):
            if short == "air":
                continue
            spec = vl.REGISTRY.get(short)
            if spec is None or set(dict(props)) != set(spec["p"]) or any(v not in spec["p"][k] for k, v in props):
                bad.append((short, props))
        check("ids y propiedades existen en 1.20.1", not bad, bad[:5] or f"{len(pal) - 1} estados")
        grav = [s for s in names if s in GRAVITY or s.endswith("_concrete_powder")]
        check("sin bloques de gravedad", not grav, grav or 0)
        burn = [s for s in names if any(b in s for b in BURNABLE) and not s.startswith(("crimson", "warped"))]
        if not a.allow_burnable:
            check("sin inflamables", not burn, burn or 0)
        stateful = [dict(p) for (p_, p), s_ in zip(pal, names) if s_.endswith(("_slab", "_stairs", "_wall"))]
        bad_s = [p for p in stateful if p.get("waterlogged", "false") != "false" or p.get("type") == "double"]
        check("losas/escaleras/muros secos y no dobles", not bad_s, bad_s[:3] or f"{len(stateful)} estados")
        if not a.allow_lava:
            check("sin lava (colocarla a mano)", "lava" not in names, "lava" if "lava" in names else 0)
        for kind, test in (("linternas", lambda s: s.endswith("lantern") and s != "jack_o_lantern"),
                           ("botones", lambda s: s.endswith("_button"))):
            sel = np.array([test(s) for s in names])[arr]
            x, y, z = np.nonzero(sel)
            loose = int((~nonair[x, np.maximum(y - 1, 0), z]).sum()) if kind == "botones" else 0
            check(f"{kind} apoyados", loose == 0, f"{loose} sueltos de {len(x)}")
        if a.spawn:
            merged.append((m["origin"] if m else [0, 0, 0], arr, pal, names))
    if a.spawn and merged:  # juntas, con sus origenes: una pieza puede tapar los huecos de otra
        gid, gpal = {}, [("minecraft:air", ())]
        ext = np.max([[o[k] + arr.shape[k] for k in range(3)] for o, arr, _, _ in merged], axis=0)
        world = np.zeros(ext, np.uint16)
        for o, arr, pal, names in merged:
            lut = np.zeros(len(pal), np.uint16)
            for i, (p, s_) in enumerate(zip(pal, names)):
                if s_ != "air":
                    if p not in gid:
                        gid[p] = len(gpal)
                        gpal.append(p)
                    lut[i] = gid[p]
            v = lut[arr]
            view = world[o[0]:o[0] + arr.shape[0], o[1]:o[1] + arr.shape[1], o[2]:o[2] + arr.shape[2]]
            view[v != 0] = v[v != 0]
        sp = int(spawnproof.spawnable(world, gpal).sum())
        check("sin suelos spawneables (piezas juntas)", sp == 0, f"{sp} spawneables")
    print(f"\nTotal {tot:,} bloques en {len(a.files)} archivo(s)")
    print("TODO OK" if not fails else f"FALLOS: {fails}")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
