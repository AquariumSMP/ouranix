#!/usr/bin/env python3
"""Cinematic and construction videos of a .litematic, rendered with a private, temporary Ouranix engine.

  cine.py PROJECT.py info                       components, main blocks, bounds, x/y/z slices (slices.png)
  cine.py PROJECT.py music FILE                 loudness per second and accents, to place the cuts
  cine.py PROJECT.py preview OUT.png [SHOT..]   3 frames per shot (12 %, 50 %, 93 %)
  cine.py PROJECT.py render [SHOT..]            clips/<shot>.mp4; without names, only the missing ones
  cine.py PROJECT.py check                      brightness jumps between frames (strobing)
  cine.py PROJECT.py edit NAME                  cut, grade, caption and mux EDITS[NAME] -> <NAME>.mp4

Options: --litematic FILE (instead of the project's), --out DIR, --force (replace an existing video).
See SKILL.md for the project format and examples/horno_aq.py for a complete one.
"""
import argparse, collections, functools, gzip, importlib.util, json, math, os, shutil, socket, struct
import subprocess, sys, tempfile, time, urllib.request
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw

REPO = Path(__file__).resolve().parents[4]
FPS, OUT_W, OUT_H, BAR = 30, 1920, 818, 131          # 2.35:1 picture inside a 1920x1080 frame
SKY = {"version": 1, "zenith": [.012, .016, .05], "horizon": [.13, .06, .09], "ground": [.012, .008, .02],
       "sun": {"enabled": True, "color": [.34, .15, .08], "size": .03}, "moon": {"enabled": False}, "stars": .5,
       "clouds": 0, "fog": {"color": [.05, .03, .06], "density": 1.0, "extra": 0.0}, "ambient": [.9, .82, .95], "light_scale": 1.0}
LOOK = {"quality": "cinematic", "time_of_day": "night", "exposure": 1.2, "fog_density": .55, "bloom_strength": .55, "gi_strength": 1.05}
SMOKE = {"base": (.085, .12, .21), "glow": (.38, .15, .07), "veins": (.30, .11, .03)}   # sky panorama colours
GRADE = "eq=gamma=1.26:contrast=1.06:saturation=1.1,vignette=PI/8,noise=alls=3:allf=t"
AIR = ("air", "cave_air", "void_air")


# ---------------------------------------------------------------- build

def read_nbt(data):
    pos = 0
    def u(f):
        nonlocal pos
        r = struct.unpack_from(">" + f, data, pos)[0]; pos += struct.calcsize(f); return r
    def text():
        nonlocal pos
        n = u("H"); r = data[pos:pos + n].decode("utf8", "replace"); pos += n; return r
    def value(t):
        nonlocal pos
        if t <= 6: return u(" bhiqfd"[t])
        if t == 8: return text()
        if t == 9:
            e, n = u("b"), u("i"); return [value(e) for _ in range(n)]
        if t == 10:
            o = {}
            while k := u("b"):
                n = text(); o[n] = value(k)
            return o
        n = u("i"); a = np.frombuffer(data, {7: ">i1", 11: ">i4", 12: ">i8"}[t], n, pos); pos += a.nbytes; return a
    u("b"); text()
    return value(10)


class Build:
    """v[y,z,x] = palette index, pal = block states, names = their names without namespace, S = solid mask,
    x/y/z = coordinate grids, lab = component id per block (1 = largest; blocks up to 2 apart are joined)."""
    def __init__(s, path):
        nbt = read_nbt(gzip.open(path).read()); s.data_version = nbt.get("MinecraftDataVersion"); regions = list(nbt["Regions"].values())
        lo = [min(min(r["Position"][c], r["Position"][c] + r["Size"][c] + 1) for r in regions) for c in "xyz"]
        hi = [max(max(r["Position"][c] + 1, r["Position"][c] + r["Size"][c]) for r in regions) for c in "xyz"]
        s.pal = ["minecraft:air"]; index = {"minecraft:air": 0}
        s.v = np.zeros((hi[1] - lo[1], hi[2] - lo[2], hi[0] - lo[0]), np.uint16)
        for r in regions:
            X, Y, Z = (abs(r["Size"][c]) for c in "xyz")
            ids = []
            for b in r["BlockStatePalette"]:
                p = b.get("Properties"); q = b["Name"] + ("[" + ",".join(f"{k}={w}" for k, w in sorted(p.items())) + "]" if p else "")
                if q not in index: index[q] = len(s.pal); s.pal.append(q)
                ids.append(index[q])
            bits = np.uint64(max(2, (len(ids) - 1).bit_length())); a = r["BlockStates"].astype("u8")
            i = np.arange(X * Y * Z, dtype="u8") * bits; w = (i >> np.uint64(6)).astype(int); o = i & np.uint64(63)
            nxt = a[np.minimum(w + 1, len(a) - 1)] << ((np.uint64(64) - o) & np.uint64(63))
            idx = ((a[w] >> o) | np.where(o > 0, nxt, np.uint64(0))) & ((np.uint64(1) << bits) - np.uint64(1))
            x0, y0, z0 = (min(r["Position"][c], r["Position"][c] + r["Size"][c] + 1) - l for c, l in zip("xyz", lo))
            part = np.array(ids, np.uint16)[idx.astype(int)].reshape(Y, Z, X); view = s.v[y0:y0 + Y, z0:z0 + Z, x0:x0 + X]
            view[part > 0] = part[part > 0]
        s.names = np.array([q.split("[")[0].split(":", 1)[-1] for q in s.pal])
        s.S = ~np.isin(s.names, AIR)[s.v]
        s.y, s.z, s.x = (np.broadcast_to(g, s.v.shape) for g in np.ogrid[tuple(slice(0., n) for n in s.v.shape)])   # views: no memory per block

    def isin(s, *names): return np.isin(s.names, names)[s.v] & s.S

    @functools.cached_property
    def lab(s):
        left = set(map(tuple, np.argwhere(s.S).tolist())); comps = []; near = range(-2, 3)
        while left:
            stack = [left.pop()]; comp = [stack[0]]
            while stack:
                y, z, x = stack.pop()
                for a in near:
                    for b in near:
                        for c in near:
                            t = (y + a, z + b, x + c)
                            if t in left: left.discard(t); stack.append(t); comp.append(t)
            comps.append(np.array(comp))
        out = np.zeros(s.v.shape, int)
        for i, c in enumerate(sorted(comps, key=len, reverse=True), 1): out[tuple(c.T)] = i
        return out

    def enclosed(s, wall):
        """per block, in how many of the 6 axis directions there is a `wall` block: >=5 means it is inside"""
        def beyond(ax, rev):
            c = np.maximum.accumulate(np.flip(wall, ax) if rev else wall, ax); return np.flip(c, ax) if rev else c
        return sum(beyond(ax, r).astype(int) for ax in range(3) for r in (0, 1))


class Order:
    """T[y,z,x] = second of the construction at which the block appears. Blocks never laid never appear."""
    def __init__(s, b): s.b, s.T = b, np.full(b.v.shape, np.inf)
    def lay(s, mask, key, t0, t1):
        """spread the blocks of `mask` over t0..t1 following `key` (rank based: constant blocks per second)"""
        mask = mask & s.b.S; k = key[mask]; r = np.empty(len(k))
        r[np.argsort(k, kind="stable")] = np.arange(len(k)) / max(1, len(k)); s.T[mask] = t0 + (t1 - t0) * r


def dist(*d): return np.sqrt(sum(q * q for q in d))


# ---------------------------------------------------------------- engine

def smoke_sky(path, base, glow, veins, seed=7):
    """dark smoky panorama; its noise also hides 8-bit banding"""
    r = np.random.default_rng(seed); W, H = 2048, 1024
    def noise(o0, sx):
        out = np.zeros((H, W)); a = 1
        for o in range(7):
            g = r.random((max(3, int(o0 * 2 ** o)) + 1, int(o0 * 2 * 2 ** o * sx))).astype("float32")
            out += a * (np.asarray(Image.fromarray(g).resize((W, H), Image.BICUBIC)) - .5); a *= .52
        k = np.linspace(0, 1, 160); out[:, -160:] = out[:, -160:] * (1 - k) + out[:, :160][:, ::-1] * k
        return out
    n1, n2 = noise(3, 1), noise(4, .7); lat = np.linspace(1, -1, H)[:, None]; hz = np.exp(-((lat + .04) / .24) ** 2)
    cloud = np.clip(.5 + 1.1 * n1, 0, 1); fil = np.clip(1 - np.abs(n2) * 3.2, 0, 1) ** 3
    col = np.array(base) * (.55 + .45 * np.clip(lat, 0, 1)[..., None]) * (.5 + .9 * cloud[..., None])
    col = col + (hz * (.25 + .75 * cloud))[..., None] * glow + (hz * fil * cloud)[..., None] * veins + r.normal(0, .006, (H, W, 3))
    Image.fromarray((np.clip(col, 0, 1) * 255).astype("uint8")).save(path)


class Engine:
    """Private Ouranix server on free ports with a throw-away data dir; the world always equals the wanted block mask."""
    def __init__(s, build, prj):
        s.b, s.prj = build, prj; s.cur = None; s.n = 0
        exe = next((p for p in (REPO / "target/release" / n for n in ("ouranix", "ouranix.exe")) if p.is_file()), None)
        if not exe: sys.exit("no engine: run `cargo build --release --locked --bin ouranix` (setup.sh does it)")
        s.dir = Path(tempfile.mkdtemp(prefix="cine-"))
        if (exe.parent / "assets").is_dir(): shutil.copytree(exe.parent / "assets", s.dir / "assets")
        ports = []
        for _ in range(2):
            k = socket.socket(); k.bind(("127.0.0.1", 0)); ports.append(k)
        port, tcp = (k.getsockname()[1] for k in ports); [k.close() for k in ports]
        s.url = f"http://127.0.0.1:{port}"; s.log = open(s.dir / "server.log", "w")
        s.proc = subprocess.Popen([str(exe), "serve", "--data-dir", str(s.dir), "--port", str(port), "--tcp-port", str(tcp)],
                                  cwd=s.dir, stdout=s.log, stderr=s.log, env={**os.environ, "OURANIX_NO_BROWSER": "1"})
    def __enter__(s):
        try:
            for _ in range(240):
                try: s.call("/api/workflows"); break
                except OSError:
                    if s.proc.poll() is not None: sys.exit((s.dir / "server.log").read_text())
                    time.sleep(.25)
            else: sys.exit("the engine did not start")
            s.call("/mcp", {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "ouranix_new_world",
                   "arguments": {"world_id": "cine", "name": "cine", "mc_version": getattr(s.prj, "MC", "1.20.1")}}})
            sky = {**SKY, **getattr(s.prj, "SKY", {})}
            if "image" not in sky:
                smoke_sky(s.dir / "sky.png", **{**SMOKE, **getattr(s.prj, "SMOKE", {})})
                s.call("/api/sky_presets/upload_image?name=cine&filename=sky.png", raw=(s.dir / "sky.png").read_bytes()); sky["image"] = "cine.png"
            s.look = {**LOOK, "sky_custom": sky, **getattr(s.prj, "LOOK", {})}
            return s
        except BaseException: s.__exit__(); raise
    def __exit__(s, *_):
        s.proc.terminate()
        try: s.proc.wait(20)
        except subprocess.TimeoutExpired: s.proc.kill(); s.proc.wait()
        s.log.close(); shutil.rmtree(s.dir, ignore_errors=True)
    def call(s, path, body=None, raw=None):
        h = {"Content-Type": "application/json" if raw is None else "application/octet-stream", "Accept": "application/json, text/event-stream"}
        data = raw if raw is not None else None if body is None else json.dumps(body).encode()
        r = json.load(urllib.request.urlopen(urllib.request.Request(s.url + path, data=data, headers=h), timeout=120))
        if r.get("error") or r.get("result", {}).get("isError"): raise RuntimeError(f"{path}: {str(r)[:400]}")
        return r
    def put(s, idx, air=False, clear=False):
        Y, Z, X = s.b.v.shape; pal = s.b.pal + ["minecraft:structure_void"]
        a = np.zeros(len(idx) + 2 * clear, np.dtype([("x", "<i4"), ("y", "<i4"), ("z", "<i4"), ("p", "<u2")])); q = a[:len(idx)]
        q["y"], q["z"], q["x"] = idx.T; q["p"] = 0 if air else s.b.v[tuple(idx.T)]
        # invisible corners keep the world bounds, and so fog and view distance, constant during the whole construction
        if clear: a[-2] = (0, 0, 0, len(pal) - 1); a[-1] = (X - 1, Y - 1, Z - 1, len(pal) - 1)
        head = struct.pack("<4sI", b"OVOX", len(pal)) + b"".join(struct.pack("<H", len(e := p.encode())) + e for p in pal)
        box = struct.pack("<I6iH", 1, 0, 0, 0, X - 1, Y - 1, Z - 1, 0) if clear else struct.pack("<I", 0)
        s.call("/api/voxel_bin?world=cine&label=cine", raw=head + box + struct.pack("<I", len(a)) + a.tobytes())
    def show(s, mask):
        if s.cur is None: s.put(np.argwhere(mask), clear=True)
        else:
            gone, new = np.argwhere(s.cur & ~mask), np.argwhere(mask & ~s.cur)
            if len(gone): s.put(gone, air=True)
            if len(new): s.put(new)
        s.cur = mask
    def job(s, **req):
        s.n += 1; j = s.call("/api/studio/render", {"world_id": "cine", "ssaa": 1, **s.look, **req, "name": f"c{s.n}"})["job_id"]
        while True:
            r = s.call("/api/studio/job/" + j); r = r.get("job", r)
            if r["status"] == "done": return Path(r["path"])
            if r["status"] == "error": raise RuntimeError(r["error"])
            time.sleep(.03)
    def still(s, cam, look, fov, w, h):
        return s.job(mode="poster", width=w, height=h, cam=cam, look_at=look, fov_deg=vfov(fov, w, h))


def vfov(f, w, h):
    """shot fov is given for a 16:9 frame; keep its horizontal angle in the wide picture"""
    return math.degrees(2 * math.atan(math.tan(math.radians(f) / 2) * h / w * 16 / 9))


def camera(keys, u):
    """eased curve through the shot's 2 or 3 keys [(cam, look_at, fov), ...]"""
    e = .35 * u + .65 * u * u * (3 - 2 * u); k = [np.array([*c, *l, f], float) for c, l, f in keys]
    if len(k) == 2: k.insert(1, (k[0] + k[1]) / 2)
    if len(k) != 3: raise SystemExit("a construction shot takes 2 or 3 camera keys")
    r = k[0] * (1 - e) * (1 - 2 * e) + k[1] * 4 * e * (1 - e) + k[2] * e * (2 * e - 1)
    return r[:3].tolist(), r[3:6].tolist(), float(r[6])


# ---------------------------------------------------------------- commands

class Shot:
    """(name, t0, t1, keys): construction shot. (name, seconds, keys): finished build, with animated lava and water."""
    def __init__(s, t): s.name, s.keys, s.live = t[0], t[-1], len(t) == 3; s.t0, s.t1 = (0, t[1]) if s.live else t[1:3]
    n = property(lambda s: round(s.t1 * FPS) - round(s.t0 * FPS))


def blocks_at(prj, b, T, shot, t):
    if shot.live: return b.S
    m = T <= t; h = prj.hidden(b, t) if hasattr(prj, "hidden") else None
    return m if h is None else m & ~h


def warn_inside(b, T, shots):
    """a camera inside a block films nothing but its texture"""
    for s in shots:
        if len(s.keys) not in (2, 3): continue
        bad = []
        for i in range(s.n):
            x, y, z = (math.floor(q) for q in camera(s.keys, i / max(1, s.n - 1))[0])
            if 0 <= y < b.S.shape[0] and 0 <= z < b.S.shape[1] and 0 <= x < b.S.shape[2] and b.S[y, z, x] and (s.live or T[y, z, x] <= s.t0 + i / FPS): bad.append(i)
        if bad: print(f"WARNING: {s.name}: the camera is inside a block in {len(bad)} of {s.n} frames ({bad[0]}..{bad[-1]})")


def sheet(files, labels, cols, out, w=640):
    ims = [Image.open(f).convert("RGB") for f in files]; ims = [i.resize((w, i.height * w // i.width)) for i in ims]; h = max(i.height for i in ims) + 14
    S = Image.new("RGB", (cols * (w + 4), -(-len(ims) // cols) * h)); d = ImageDraw.Draw(S)
    for i, (im, l) in enumerate(zip(ims, labels)): x, y = i % cols * (w + 4), i // cols * h; S.paste(im, (x, y + 12)); d.text((x + 2, y), l, fill="white")
    S.save(out)


def cmd_info(b, out):
    print("size x,y,z:", b.v.shape[2], b.v.shape[0], b.v.shape[1], "| blocks:", int(b.S.sum()), "| Minecraft data version:", b.data_version)
    count = collections.Counter()
    for n, c in zip(b.names, np.bincount(b.v[b.S], minlength=len(b.pal))): count[str(n)] += int(c)
    print("main blocks:", ", ".join(f"{n} {c}" for n, c in count.most_common(40)))
    for i in range(1, min(b.lab.max(), 25) + 1):
        q = np.argwhere(b.lab == i)[:, [2, 0, 1]]; print(f"component {i}: {len(q)} blocks, x,y,z {q.min(0).tolist()} .. {q.max(0).tolist()}")
    rng = np.random.default_rng(1); col = {n: rng.integers(60, 255, 3) for n in np.unique(b.names)}; col.update({a: np.zeros(3) for a in AIR})
    rgb = np.array([col[n] for n in b.names], "uint8")
    files, labels = [], []
    with tempfile.TemporaryDirectory() as tmp:
        for ax, label in ((0, "y"), (2, "x"), (1, "z")):
            for f in (.15, .3, .45, .6, .75, .9):
                i = int(f * b.v.shape[ax]); a = rgb[np.take(b.v, i, ax)]; a = a if ax == 0 else a[::-1]
                p = f"{tmp}/{label}{i}.png"; k = max(1, 400 // max(a.shape[:2])); Image.fromarray(a.repeat(k, 0).repeat(k, 1)).save(p); files.append(p); labels.append(f"{label}={i}")
        sheet(files, labels, 6, out / "slices.png", 400)
    print("slices (y: north up; x and z: top up):", out / "slices.png")


def pcm(f, sr=22050): return np.frombuffer(subprocess.run(["ffmpeg", "-v", "error", "-i", f, "-ac", "1", "-ar", str(sr), "-f", "f32le", "-"], capture_output=True, check=True).stdout, "f4")


def cmd_music(f):
    sr, h = 22050, 512; a = pcm(f); n = (len(a) - 2048) // h
    F = np.log1p(30 * np.abs(np.fft.rfft(np.stack([a[i * h:i * h + 2048] for i in range(n)]) * np.hanning(2048))))
    on = np.r_[0, np.maximum(np.diff(F, axis=0), 0).mean(1)]; on -= np.convolve(on, np.ones(43) / 43, "same")
    print("dB per second:", *(round(20 * math.log10(1e-5 + float(np.sqrt((a[i * sr:(i + 1) * sr] ** 2).mean())))) for i in range(len(a) // sr)))
    print("accents second(strength):", *(f"{i * h / sr:.2f}({on[i] / on.std():.1f})" for i in range(3, n - 3) if on[i] == on[i - 3:i + 4].max() and on[i] > 2.2 * on.std()))


def cmd_preview(prj, b, T, shots, out):
    files, labels = [], []
    with Engine(b, prj) as e:
        for s in shots:
            for u in (.12, .5, .93):
                e.show(blocks_at(prj, b, T, s, s.t0 + (s.t1 - s.t0) * u))
                keys = s.keys if len(s.keys) in (2, 3) else [s.keys[0], s.keys[len(s.keys) // 2], s.keys[-1]]
                files.append(e.still(*camera(keys, u), 800, 340)); labels.append(f"{s.name} {u:.0%}")
        sheet(files, labels, 3, out)
    print(out)


def cmd_render(prj, b, T, shots, clips):
    clips.mkdir(parents=True, exist_ok=True); t0 = time.time(); done = 0; total = sum(s.n for s in shots)
    with Engine(b, prj) as e:
        for s in shots:
            tmp, out = clips / f"{s.name}.tmp.mp4", clips / f"{s.name}.mp4"
            if s.live:
                e.show(b.S); w, h = 2560, 1090; d = s.n / FPS      # the engine renders at least 2 s; edit() trims
                p = e.job(mode="keyframe", width=w, height=h, fps=FPS, duration_sec=max(2.0, d), keyframes=[{"cam": c, "look_at": l, "fov_deg": vfov(f, w, h)} for c, l, f in s.keys])
                shutil.move(p, tmp)
            else:
                w, h = 2240, 954; f0 = round(s.t0 * FPS)
                ff = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "image2pipe", "-c:v", "png", "-framerate", str(FPS), "-i", "-", "-vf", f"scale={OUT_W}:{OUT_H}:flags=lanczos",
                                       "-c:v", "libx264", "-preset", "veryfast", "-crf", "12", "-pix_fmt", "yuv420p", str(tmp)], stdin=subprocess.PIPE)
                for i in range(s.n):
                    e.show(blocks_at(prj, b, T, s, (f0 + i) / FPS)); p = e.still(*camera(s.keys, i / max(1, s.n - 1)), w, h); ff.stdin.write(p.read_bytes()); p.unlink()
                ff.stdin.close()
                if ff.wait(): sys.exit("ffmpeg failed on " + s.name)
            tmp.replace(out); done += s.n; el = time.time() - t0
            print(f"{out.name}: {s.n} frames | {done}/{total}, about {el / done * (total - done) / 60:.0f} min left", flush=True)


def cmd_check(shots, clips):
    for s in shots:
        f = clips / f"{s.name}.mp4"
        if not f.is_file(): continue
        a = np.frombuffer(subprocess.run(["ffmpeg", "-v", "error", "-i", str(f), "-vf", "scale=96:41,format=gray", "-f", "rawvideo", "-"], capture_output=True, check=True).stdout, "u1").reshape(-1, 41, 96)
        d = np.diff(a.mean((1, 2))); big = np.abs(d) > 1.5; flips = int((big[1:] & big[:-1] & (d[1:] * d[:-1] < 0)).sum())
        print(f"{s.name}: biggest jump {np.abs(d).max():.1f}/255 at frame {np.abs(d).argmax() + 1}, up-down flips {flips}" + ("   <-- STROBES, look at it" if flips >= 3 else ""))


def cmd_edit(prj, shots, name, clips, out, base):
    ed = prj.EDITS[name]; by = {s.name: s for s in shots}; g = txt = ""; inp = []; t = 0; at = 0.0
    font = next((f for f in (getattr(prj, "FONT", None), *Path.home().glob(".local/share/fonts/Minecraft.otf")) if f), None)
    for i, (shot, sec, cap, *speed) in enumerate(ed["cuts"]):
        s = by[shot]; sec = sec or s.n / FPS; at += sec; k = round(at * FPS) - t
        sp = speed[0] if speed else 1 if s.live else s.n / k              # construction clips are squeezed whole, live ones trimmed
        if s.live and k * sp > max(s.n, 2 * FPS) + 1: sys.exit(f"{shot}: the cut needs {k * sp / FPS:.2f} s of clip and it has {s.n / FPS:.2f}")
        inp += ["-i", str(clips / f"{shot}.mp4")]; g += f"[{i}:v]setpts=(PTS-STARTPTS)/{sp:.5f},fps={FPS},trim=end_frame={k},scale={OUT_W}:{OUT_H}:flags=lanczos,setsar=1,format=yuv420p[v{i}];"
        if cap:
            a, z = t / FPS + .15, min((t + k) / FPS - .1, t / FPS + 4); ff = f"fontfile='{font}':" if font else ""
            cap = cap.replace("\\", "").replace("'", r"'\\\''").replace(":", "\\:")
            txt += f",drawtext={ff}expansion=none:text='{cap}':fontsize=36:fontcolor=0xE8D9C8:x=(w-tw)/2:y={1080 - BAR}+({BAR}-th)/2:enable='between(t,{a:.2f},{z:.2f})':alpha='min(1\\,min((t-{a:.2f})/.3\\,({z:.2f}-t)/.3))'"
        t += k
    D = t / FPS; n = len(ed["cuts"]); music, start = ed["music"]; music = base / Path(music).expanduser()
    af = f"atrim={start}:{start + D},asetpts=PTS-STARTPTS,{ed['gain'] + ',' if ed.get('gain') else ''}afade=t=in:d=0.25,afade=t=out:st={D - 2.2:.2f}:d=2.2"
    m = subprocess.run(["ffmpeg", "-hide_banner", "-i", str(music), "-af", af + ",ebur128", "-f", "null", "-"], capture_output=True, text=True); log = m.stderr
    if m.returncode: sys.exit(log[-1500:])
    gain = -14 - float([l for l in log.splitlines() if l.strip().startswith("I:")][-1].split()[1])
    g += "".join(f"[v{i}]" for i in range(n)) + f"concat=n={n}:v=1[c];[c]{getattr(prj, 'GRADE', GRADE)},pad=1920:1080:0:{BAR}:black{txt},fade=in:0:20,fade=out:st={D - 1.8:.2f}:d=1.8,format=yuv420p[o];"
    g += f"[{n}:a]{af},volume={gain:.2f}dB,alimiter=limit=.84:level=false,apad=whole_dur={D:.3f}[a]"
    tmp = out.with_suffix(".tmp.mp4")
    subprocess.run(["ffmpeg", "-v", "error", "-y", *inp, "-i", str(music), "-filter_complex", g, "-map", "[o]", "-map", "[a]", "-t", f"{D:.3f}", "-c:v", "libx264", "-preset", "medium", "-crf", "18",
                    "-c:a", "aac", "-ar", "48000", "-b:a", "256k", "-movflags", "+faststart", str(tmp)], check=True)
    tmp.replace(out); print(f"{out}  {D:.2f} s, {out.stat().st_size / 1e6:.0f} MB")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("project", type=Path); ap.add_argument("cmd", choices="info music preview render check edit".split()); ap.add_argument("args", nargs="*")
    ap.add_argument("--litematic", type=Path); ap.add_argument("--out", type=Path); ap.add_argument("--force", action="store_true"); o = ap.parse_args()
    sys.modules.setdefault("cine", sys.modules[__name__])                      # `from cine import dist` in projects
    spec = importlib.util.spec_from_file_location("cine_project", o.project); prj = importlib.util.module_from_spec(spec); spec.loader.exec_module(prj)
    base = o.project.resolve().parent; out = o.out or base / "out"; clips = out / "clips"; shots = [Shot(t) for t in getattr(prj, "SHOTS", [])]
    if o.cmd == "music": return cmd_music(o.args[0])
    if o.cmd == "check": return cmd_check(shots, clips)
    out.mkdir(parents=True, exist_ok=True)
    if o.cmd == "edit":
        f = out / f"{o.args[0]}.mp4"
        if f.exists() and not o.force: sys.exit(f"{f} exists; use --force to replace it")
        return cmd_edit(prj, shots, o.args[0], clips, f, base)
    b = Build(o.litematic or base / prj.LITEMATIC)
    if o.cmd == "info": return cmd_info(b, out)
    want = o.args[o.cmd == "preview":]
    if bad := set(want) - {s.name for s in shots}: sys.exit(f"unknown shots: {sorted(bad)}")
    todo = [s for s in shots if s.name in want] if want else [s for s in shots if o.cmd == "preview" or not (clips / f"{s.name}.mp4").is_file()]
    if not todo: return print("nothing to render: every clip exists; name the shots to render them again")
    T = None
    if any(not s.live for s in todo):
        order = Order(b); prj.order(b, order); T = order.T
        if lost := int((b.S & np.isinf(T)).sum()): print(f"WARNING: {lost} blocks have no place in order() and never appear")
    warn_inside(b, T, todo)
    if o.cmd == "preview": cmd_preview(prj, b, T, todo, o.args[0])
    else: cmd_render(prj, b, T, todo, clips)


if __name__ == "__main__": main()
