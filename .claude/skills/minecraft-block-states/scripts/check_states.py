#!/usr/bin/env python3
"""Find (and fix) block states with a missing orientation or an invalid id/property.

check_states.py FILE...         .schem, or source text (.rhai, .json, .mcfunction, .py)
check_states.py --fix FILE...   write the vanilla default into source text
check_states.py --selftest
Exit code 1 while something is left to fix. Block table: Minecraft Java 1.20.1.
"""
import gzip, json, re, sys
from pathlib import Path

TABLE = json.loads((Path(__file__).resolve().parents[2] / "minecraft-organic-sculpt/scripts/blocks_1_20_1.json").read_text())
ORIENT = ("facing", "face")  # a missing `axis` is always y, which is what people mean by a bare pillar
LITERAL = re.compile(r'(?P<cmp>[=!]=\s*)?"(?:minecraft:)?(?P<id>[a-z0-9_]+)(?:\[(?P<props>[^\]"]*)\])?"')
# Palette keys are names of NBT int tags (type 3 + 2-byte length); entity ids are values and must not match.
PALETTE = re.compile(rb"\x03[\x00-\x03].minecraft:([a-z0-9_]+)(?:\[([^\]]*)\])?", re.S)


def problems(block, props, known_block):
    """Return (errors, missing) for one state; missing maps property -> vanilla default."""
    spec = TABLE.get(block)
    if spec is None:
        return ([f"unknown block '{block}'"] if known_block else []), {}
    given = dict(p.split("=", 1) for p in (props or "").split(",") if "=" in p)
    allowed = spec.get("p", {})
    bad = [f"invalid {k}={v}" for k, v in given.items() if v.strip() not in allowed.get(k.strip(), [])]
    return bad, {k: spec["d"][k] for k in ORIENT if k in allowed and k not in given}


def label(block, props):
    return f"{block}[{props}]" if props else block


def report(where, block, props, errors, missing):
    for e in errors:
        print(f"{where}: {label(block, props)}: {e}")
    if missing:
        d = ",".join(f"{k}={v}" for k, v in missing.items())
        note = "" if missing.get("facing") in ("up", "down") else "  <- check this is the side you want"
        print(f"{where}: {label(block, props)}: no orientation, Minecraft uses {d}{note}")


def check_text(name, text, fix):
    """Return (new text, count of problems left)."""
    left = 0

    def visit(m):
        nonlocal left
        block, props = m["id"], m["props"]
        if m["cmp"]:  # comparison such as get(x,y,z)=="lectern", not a placed block
            return m[0]
        # Bare unknown words are ordinary strings; only bracketed ones are surely block states.
        # shortcut: states built by concatenation ("x[facing="+f+"]") are not seen; check the .schem too.
        errors, missing = problems(block, props, props is not None)
        if errors or missing:
            report(f"{name}:{text.count(chr(10), 0, m.start()) + 1}", block, props, errors, missing)
        left += len(errors)
        if missing and fix and not errors:
            full = ",".join(filter(None, [props] + [f"{k}={v}" for k, v in missing.items()]))
            head = m[0][: m[0].index(block) + len(block)]
            return f'{head}[{full}]"'
        left += bool(missing)
        return m[0]

    return LITERAL.sub(visit, text), left


def check_schem(path):
    left = 0
    found = sorted(set(PALETTE.findall(gzip.open(path).read())))
    if not found:
        sys.exit(f"{path}: no block palette found (only Sponge .schem is supported)")
    for block, props in found:
        block, props = block.decode(), props.decode()
        errors, missing = problems(block, props, True)
        report(path, block, props, errors, missing)
        left += len(errors) + bool(missing)
    return left


def selftest():
    src = 'set(x,y,z,"end_rod"); if get(x,y,z)=="lectern" {} set(x,y,z,"minecraft:stone_button[facing=east]"); say("hello"); set(x,y,z,"quartz_pillar");'
    out, left = check_text("t", src, True)
    assert '"end_rod[facing=up]"' in out and '=="lectern"' in out and left == 0, out
    assert '"minecraft:stone_button[facing=east,face=wall]"' in out and '"hello"' in out and '"quartz_pillar"' in out, out
    assert check_text("t", out, False) == (out, 0)
    assert check_text("t", '"end_rod[facing=upp]" "not_a_block[a=b]"', True)[1] == 2
    nbt = b'\x03\x00\x11minecraft:end_rod\x00\x00\x00\x01\x08\x00\x02Id\x00\x11minecraft:lectern'
    assert PALETTE.findall(nbt) == [(b"end_rod", b"")]
    print("selftest ok")


def main(args):
    if args == ["--selftest"]:
        return selftest()
    fix = "--fix" in args
    files = [a for a in args if not a.startswith("--")]
    if not files:
        sys.exit(__doc__)
    left = 0
    for f in files:
        if f.endswith(".schem"):
            left += check_schem(f)
            continue
        text = Path(f).read_text(encoding="utf-8")
        new, n = check_text(f, text, fix)
        left += n
        if new != text:
            Path(f).write_text(new, encoding="utf-8")
    print(f"{left} problem(s) left")
    return left


if __name__ == "__main__":
    sys.exit(bool(main(sys.argv[1:])))
