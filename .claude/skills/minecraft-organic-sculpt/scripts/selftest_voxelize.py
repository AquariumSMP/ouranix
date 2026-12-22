"""Autocomprobacion de voxelize_mesh.py con modelos generados por codigo (todos los formatos, color y entradas hostiles).

Uso:  python selftest_voxelize.py [DIR_TRABAJO]   (por defecto, una carpeta temporal que se borra al terminar)
"""
import json
import struct
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE))
import make_test_mesh as mk  # noqa: E402


def run(*args):
    r = subprocess.run([sys.executable, "-B", str(HERE / args[0]), *map(str, args[1:])], capture_output=True, text=True,
                       timeout=600)
    return r.returncode, r.stdout + r.stderr


def convert(model, out, *extra):
    code, text = run("voxelize_mesh.py", model, "--height", 40, "--out", out, *extra)
    assert code == 0, (model, text)
    man = json.loads((out / "manifest.json").read_text())
    mats = set().union(*(m["materials"] for m in man.values()))
    files = [out / m["file"] for m in man.values()]
    code, ver = run("verify_litematic.py", *files, "--manifest", out / "manifest.json")
    assert code == 0, ver
    assert (out / "materiales.md").stat().st_size > 0
    return text, man, mats


def fails(model, out, expect, *extra):
    code, text = run("voxelize_mesh.py", model, "--height", 40, "--out", out, *extra)
    assert code != 0 and expect in text and "Traceback" not in text, (model, expect, text)


def main(work):
    work = Path(work)
    m = mk.colored(work / "models")
    V, F = mk.totem()
    mk.write_obj(m / "plain.obj", V, F)
    mk.write_stl(m / "plain.stl", V, F)
    # color: textura (obj, glb) y vertice (gltf, ply) deben dar cuerpo turquesa y aro amarillo
    for name in ("totem_tex.obj", "totem.glb", "totem_v.gltf", "totem_v.ply"):
        text, _, mats = convert(m / name, work / f"o_{name.replace('.', '_')}")
        assert "color del modelo" in text and any("cyan" in b or "prismarine" in b for b in mats), (name, mats)
        assert any("yellow" in b or "gold" in b or "orange" in b for b in mats), (name, mats)
        print("OK color ", name, len(mats), "materiales")
    # sin color -> rampa
    for name in ("plain.obj", "plain.stl", "totem_v.stl", "totem_v.off", "totem_v.3mf"):
        text, _, mats = convert(m / name, work / f"o_{name.replace('.', '_')}")
        assert "color por rampa" in text, (name, text)
        print("OK rampa ", name, sorted(mats))
    text, man, _ = convert(m / "totem.glb", work / "o_full", "--smooth", "--base", "--spawnproof", "--split", 2,
                           "--rotate", 90)
    assert set(man) == {"p1", "p2", "base"} and "suavizado" in text, (man.keys(), text)
    print("OK opciones: smooth, base, spawnproof, split, rotate")

    bad = work / "bad"
    bad.mkdir(exist_ok=True)
    (work / "secret.mtl").write_text("newmtl a\nKd 1 0 0\n")          # fuera de la carpeta del modelo
    tri = "v 0 0 0\nv 1 0 0\nv 0 1 0\nusemtl a\nf 1 2 3\n"
    for name, lib in (("up", "../secret.mtl"), ("abs", str(work / "secret.mtl")), ("url", "http://example.invalid/a.mtl"),
                      ("gone", "nope.mtl")):
        (bad / f"{name}.obj").write_text(f"mtllib {lib}\n{tri}")
        fails(bad / f"{name}.obj", work / "o_bad", "fuera de la carpeta", "--mode", "surface")
    (bad / "notex.obj").write_text((m / "totem_tex.obj").read_text())
    (bad / "totem_tex.mtl").write_text((m / "totem_tex.mtl").read_text())
    fails(bad / "notex.obj", work / "o_bad", "totem_tex.png")
    convert(bad / "notex.obj", work / "o_notex", "--ignore-missing")
    (bad / "cut.glb").write_bytes((m / "totem.glb").read_bytes()[:200])
    (bad / "junk.ply").write_bytes(b"ply\nformat ascii 1.0\nelement vertex 999999999\n")
    (bad / "junk.3mf").write_bytes(b"not a zip")
    for name in ("cut.glb", "junk.ply", "junk.3mf"):
        fails(bad / name, work / "o_bad", "ERROR")
    with zipfile.ZipFile(bad / "bomb.3mf", "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("3D/3dmodel.model", b"0" * (501 * 2 ** 20))
    fails(bad / "bomb.3mf", work / "o_bad", "demasiado grande")
    (bad / "nan.stl").write_bytes(b"x".ljust(80, b"\0") + struct.pack("<I", 1) + struct.pack("<12fH", 0, 0, 1, float("nan"),
                                                                                           0, 0, 1, 0, 0, 0, 1, 0, 0))
    fails(bad / "nan.stl", work / "o_bad", "ERROR")
    import voxelize_mesh as vm
    vm.MAX_TRIS = 10
    try:
        vm.load_model(m / "plain.obj")
        raise AssertionError("no aplico el limite de triangulos")
    except SystemExit as e:
        assert "triangulos" in str(e)
    print("OK entradas hostiles: rutas externas, textura ausente, truncados, bomba, NaN, limite de triangulos")
    mk.write_obj(bad / "open.obj", *mk.cylinder((0, 0, 0), 8, 30, caps=False))
    text, _, _ = convert(bad / "open.obj", work / "o_open")
    assert "no es estanca" in text, text
    print("OK malla abierta: avisa y usa superficie\nselftest_voxelize OK")


if __name__ == "__main__":
    if len(sys.argv) > 1:
        main(sys.argv[1])
    else:
        with tempfile.TemporaryDirectory() as d:
            main(d)
