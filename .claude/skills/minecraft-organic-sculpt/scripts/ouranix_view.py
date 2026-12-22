"""Importa las piezas de un manifest.json en un mundo Ouranix (1.20.1) y toma vistas desde varios angulos.

Ouranix debe estar corriendo (HTTP MCP en 127.0.0.1:7860). Solo stdlib. No toca otros mundos.
Uso:  python ouranix_view.py MANIFEST_DIR --out DIR_PNG [--world-id organic_view] [--views front,back,left,right,q34,top]
                             [--ref referencia.png] [--ground] [--quality vanilla|cinematic] [--keep]
Las vistas se calculan alrededor del bbox del modelo; el modelo mira a +z (sur): 'front' esta en +z.
--ref ejecuta ademas ouranix_capture_camera(preset=ref_compare) con esa imagen (lado a lado + superposicion).
Al terminar borra el mundo de trabajo salvo que pases --keep.
"""
import argparse
import json
import shutil
import sys
import urllib.request
from pathlib import Path

URL = "http://127.0.0.1:7860/mcp"


def call(tool, **args):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                       "params": {"name": tool, "arguments": args}}).encode()
    req = urllib.request.Request(URL, body, {"Content-Type": "application/json",
                                             "Accept": "application/json, text/event-stream"})
    with urllib.request.urlopen(req, timeout=900) as r:
        text = r.read().decode()
    if text.startswith(("event:", "data:")):
        text = [ln[5:] for ln in text.splitlines() if ln.startswith("data:")][-1]
    res = json.loads(text)
    if "error" in res:
        raise RuntimeError(res["error"])
    out = res["result"]
    content = [c.get("text", "") for c in out.get("content", []) if c.get("type") == "text"]
    data = out.get("structuredContent") or (json.loads(content[0]) if content and content[0].startswith("{") else content)
    if out.get("isError"):
        raise RuntimeError(f"{tool}: {data}")
    return data


def find_pngs(o, out):
    if isinstance(o, dict):
        for v in o.values():
            find_pngs(v, out)
    elif isinstance(o, list):
        for v in o:
            find_pngs(v, out)
    elif isinstance(o, str) and o.endswith(".png") and Path(o).exists():
        out.append(o)


def shot(out_dir, name, **args):
    args.setdefault("images", "paths")
    res = call("ouranix_capture_camera", **args)
    paths = []
    find_pngs(res, paths)
    paths = list(dict.fromkeys(paths))
    if not paths:
        print(name, "SIN IMAGEN:", json.dumps(res)[:400])
        return []
    dst = []
    for i, p in enumerate(paths):
        d = Path(out_dir) / (f"{name}.png" if i == 0 else f"{name}_{i}.png")
        shutil.copy(p, d)
        dst.append(str(d))
    print(name, dst)
    return dst


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("manifest_dir")
    ap.add_argument("--out", required=True)
    ap.add_argument("--world-id", default="organic_view")
    ap.add_argument("--views", default="q34,front,side,back,top,hero")
    ap.add_argument("--ref")
    ap.add_argument("--quality", default="vanilla", choices=["standard", "vanilla", "cinematic"])
    ap.add_argument("--ground", action="store_true", help="losa de piedra bajo el modelo (y=-1)")
    ap.add_argument("--origin", default="20,1,20", help="donde pegar la esquina minima del modelo (x,y,z)")
    ap.add_argument("--width", type=int, default=960)
    ap.add_argument("--height", type=int, default=720)
    ap.add_argument("--keep", action="store_true")
    ap.add_argument("--dist", type=float, default=1.25, help="distancia de camara en multiplos del tamano maximo")
    a = ap.parse_args()
    d = Path(a.manifest_dir)
    man = json.loads((d / "manifest.json").read_text())
    Path(a.out).mkdir(parents=True, exist_ok=True)
    ox, oy, oz = (int(v) for v in a.origin.split(","))
    lo = [min(m["origin"][k] for m in man.values()) for k in range(3)]
    hi = [max(m["origin"][k] + m["size"][k] for m in man.values()) for k in range(3)]
    call("ouranix_new_world", world_id=a.world_id, name=a.world_id, mc_version="1.20.1", min_y=0, max_y=255,
         activate=False)
    try:
        total = 0
        for piece, m in man.items():
            off = [ox + m["origin"][k] - lo[k] for k in range(3)]
            off[1] = oy + m["origin"][1] - lo[1]
            r = call("ouranix_import_world", world_id=a.world_id, path=str((d / m["file"]).resolve()), offset=off,
                     clear_first=False)
            placed = r.get("report", {}).get("blocks_placed")
            total += placed or 0
            print(f"importado {piece}: {placed} de {m['blocks']} bloques")
        if a.ground:
            call("ouranix_fill_box", world_id=a.world_id, x0=ox - 30, y0=oy - 1, z0=oz - 30,
                 x1=ox + (hi[0] - lo[0]) + 30, y1=oy - 1, z1=oz + (hi[2] - lo[2]) + 30, block="stone")
        size = [hi[k] - lo[k] for k in range(3)]
        c = [ox + size[0] / 2, oy + size[1] * 0.45, oz + size[2] / 2]
        R = max(size) * a.dist
        dirs = {"front": (0, 0.25, 1), "back": (0, 0.25, -1), "left": (-1, 0.25, 0), "right": (1, 0.25, 0),
                "q34": (0.8, 0.45, 0.9), "q34b": (-0.8, 0.45, -0.9), "top": (0.001, 1, 0.001),
                "side": (1, 0.12, 0), "hero": (0.55, -0.02, 0.85)}
        for v in a.views.split(","):
            dx, dy, dz = dirs[v]
            n = (dx * dx + dy * dy + dz * dz) ** 0.5
            cam = [round(c[0] + R * dx / n, 1), round(c[1] + R * dy / n, 1), round(c[2] + R * dz / n, 1)]
            shot(a.out, v, world_id=a.world_id, cam=cam, look_at=[round(x, 1) for x in c], fov=55, width=a.width,
                 height=a.height, quality=a.quality, time_of_day="noon", max_dist=800)
        if a.ref:
            shot(a.out, "ref_compare", world_id=a.world_id, preset="ref_compare", reference_path=str(Path(a.ref).resolve()),
                 cam=[round(c[0] + R * 0.0, 1), round(c[1] + R * 0.1, 1), round(c[2] + R, 1)],
                 look_at=[round(x, 1) for x in c], width=a.width, height=a.height, quality=a.quality)
    finally:
        if not a.keep:
            try:
                call("ouranix_delete_world", world_id=a.world_id)
            except Exception as e:  # noqa: BLE001
                print("no se pudo borrar el mundo de trabajo:", e)


if __name__ == "__main__":
    sys.exit(main())
