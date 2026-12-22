"""Escultura por distancia con signo (SDF) en una rejilla local, piel hueca y terminos de sombreado.

Solo numpy + voxlib + rig.
Receta: Field(lo, hi) -> ellipsoid/capsule/tube (union suave con k) -> carve (huecos) -> displace (ruido)
-> skin(thick) devuelve celdas de la piel, normales y oclusion -> pintar con voxlib.ramp.
Coordenadas en bloques; d<=0 es dentro. k = radio de la union suave (0 = union dura).
"""
import numpy as np

import rig
import voxlib as vl


class Field:
    def __init__(self, lo, hi):
        self.lo = np.floor(np.array(lo, float)).astype(int)
        self.n = np.ceil(np.array(hi, float)).astype(int) - self.lo + 1
        self.d = np.full(self.n, 50.0, np.float32)
        # por celda, de la primitiva que manda: region (para pintar) y coordenadas propias (u a lo largo, v alrededor)
        self.reg = np.zeros(self.n, np.uint8)
        self.u = np.zeros(self.n, np.float32)
        self.v = np.zeros(self.n, np.float32)
        self.posts = []   # funciones (grid, field) que corren tras pintar y suavizar (agua, cara)

    def _sub(self, lo, hi):
        a = np.clip(np.floor(lo).astype(int) - self.lo, 0, self.n)
        b = np.clip(np.ceil(hi).astype(int) - self.lo + 1, 0, self.n)
        sl = tuple(slice(i, j) for i, j in zip(a, b))
        return sl, [g + o for g, o in zip(np.ogrid[sl], self.lo)]

    def _merge(self, sl, d, k, region=0, u=0.0, v=0.0):
        cur = self.d[sl]
        win = d < cur
        for arr, val in ((self.reg, region), (self.u, u), (self.v, v)):
            arr[sl] = np.where(win, val, arr[sl])
        if k > 0:  # union suave polinomial: rellena la juntura (hombro, cuello, raiz de ala)
            h = np.clip(0.5 + 0.5 * (cur - d) / k, 0, 1)
            self.d[sl] = cur * (1 - h) + d * h - k * h * (1 - h)
        else:
            self.d[sl] = np.minimum(cur, d)

    def ellipsoid(self, c, r, k=4, region=0):
        c, r = np.array(c, float), np.broadcast_to(np.array(r, float), (3,))
        sl, (x, y, z) = self._sub(c - r - k - 3, c + r + k + 3)
        px, py, pz = x - c[0], y - c[1], z - c[2]
        k0 = np.sqrt((px / r[0]) ** 2 + (py / r[1]) ** 2 + (pz / r[2]) ** 2)
        k1 = np.sqrt((px / r[0] ** 2) ** 2 + (py / r[1] ** 2) ** 2 + (pz / r[2] ** 2) ** 2)
        self._merge(sl, k0 * (k0 - 1) / np.maximum(k1, 1e-6), k, region, py, np.arctan2(px, pz))   # u en bloques: escamas

    def capsule(self, a, b, ra, rb=None, k=3, region=0):
        """Capsula ahusada de a (radio ra) a b (radio rb): miembros, cuellos, colas, dedos."""
        a, b = np.array(a, float), np.array(b, float)
        rb = ra if rb is None else rb
        m = max(ra, rb) + k + 3
        sl, (x, y, z) = self._sub(np.minimum(a, b) - m, np.maximum(a, b) + m)
        ab = b - a
        px, py, pz = x - a[0], y - a[1], z - a[2]
        t = np.clip((px * ab[0] + py * ab[1] + pz * ab[2]) / max(ab @ ab, 1e-6), 0, 1)
        d = np.sqrt((px - t * ab[0]) ** 2 + (py - t * ab[1]) ** 2 + (pz - t * ab[2]) ** 2) - (ra + (rb - ra) * t)
        self._merge(sl, d, k, region, t * np.linalg.norm(ab), 0.0)

    def tube(self, pts, radii, k=0.8):
        """Tubo a lo largo de una polilinea con radio variable (tentaculos, colas, cuernos, serpientes)."""
        for i in range(len(pts) - 1):
            self.capsule(pts[i], pts[i + 1], radii[i], radii[i + 1], k)

    def spine(self, pts, radii, k=0.0, region=0, squash=(1.0, 1.0), up=(0, 1, 0), fold=None, u0=0.0):
        """Barrido de seccion eliptica a lo largo de una polilinea (cuellos, torsos, colas, miembros, cuernos curvos).
        squash=(lateral, vertical) multiplica el radio. u = longitud de arco (+u0), v = angulo (0 arriba, +-pi abajo).
        fold=(amp, n, giro) ondula el radio alrededor y creciendo con u: pliegues de tela."""
        pts = np.asarray(pts, float)
        radii = np.broadcast_to(np.asarray(radii, float), (len(pts),))
        _, nor, side = rig.frames(pts, up)
        s = rig.arclen(pts)
        sw, sh = squash
        amp = fold[0] if fold else 0.0
        grow_r = max(sw, sh) * (1 + 1.4 * amp)
        m = radii.max() * grow_r + k + 3
        sl, origin = self._sub(pts.min(0) - m, pts.max(0) + m)
        shape = self.d[sl].shape
        if 0 in shape:
            return
        base = [int(o.flat[0]) for o in origin]
        d, u, v = np.full(shape, 50.0, np.float32), np.zeros(shape, np.float32), np.zeros(shape, np.float32)
        for i in range(len(pts) - 1):
            a, ab = pts[i], pts[i + 1] - pts[i]
            r = max(radii[i], radii[i + 1]) * grow_r + k + 3
            lo = np.floor(np.minimum(a, a + ab) - r).astype(int) - base
            hi = np.ceil(np.maximum(a, a + ab) + r).astype(int) - base + 1
            sub = tuple(slice(int(np.clip(x, 0, n)), int(np.clip(y, 0, n))) for x, y, n in zip(lo, hi, shape))
            if any(c.start >= c.stop for c in sub):
                continue
            x, y, z = np.ogrid[sub]
            px, py, pz = x + base[0] - a[0], y + base[1] - a[1], z + base[2] - a[2]
            tu = (px * ab[0] + py * ab[1] + pz * ab[2]) / max(ab @ ab, 1e-9)
            t = np.clip(tu, 0, 1)
            qx, qy, qz = px - t * ab[0], py - t * ab[1], pz - t * ab[2]
            up_i, side_i, tan_i = nor[i], side[i], rig.unit(ab)
            h = qx * up_i[0] + qy * up_i[1] + qz * up_i[2]
            w = qx * side_i[0] + qy * side_i[1] + qz * side_i[2]
            lg = qx * tan_i[0] + qy * tan_i[1] + qz * tan_i[2]
            th = np.arctan2(w / sw, h / sh)
            rad = radii[i] + (radii[i + 1] - radii[i]) * t
            # en las tapas de los extremos u sigue creciendo (si no, una sola escama cubre toda la cupula)
            su = s[i] + np.clip(tu, None if i == 0 else 0, None if i == len(pts) - 2 else 1) * (s[i + 1] - s[i])
            if fold:
                grow = np.clip(su / s[-1], 0, 1) ** 1.3
                rad = rad * (1 + amp * grow * (np.cos(fold[1] * th + fold[2] * su) + 0.4 * np.cos(2.3 * fold[1] * th - 1)))
            dist = (np.sqrt((w / sw) ** 2 + (h / sh) ** 2 + lg ** 2) - rad) * min(sw, sh)
            win = dist < d[sub]
            d[sub] = np.where(win, dist, d[sub])
            u[sub] = np.where(win, su + u0, u[sub])
            v[sub] = np.where(win, th, v[sub])
        self._merge(sl, d, k, region, u, v)

    def limb(self, a, b, ra, belly, rb, at=0.35, off=(0, 0, 0), k=3, region=0, n=10, u0=0.0):
        """Miembro con vientre muscular: radio ra -> belly (en `at`) -> rb; `off` desplaza el vientre del eje."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        t = np.linspace(0, 1, n)
        bump = np.where(t < at, np.sin(0.5 * np.pi * t / at), np.cos(0.5 * np.pi * (t - at) / (1 - at)))
        pts = a + (b - a) * t[:, None] + np.asarray(off, float) * bump[:, None]
        self.spine(pts, np.interp(t, [0, at, 1], [ra, belly, rb]), k, region, u0=u0)

    def triangles(self, tris, thick, region=0, uv=None, k=0.0):
        """Lamina gruesa: union de triangulos (N,3,3) con radio `thick` (>= 0.87 no deja agujeros). uv (N,2) por triangulo."""
        tris = np.asarray(tris, float)
        sl, origin = self._sub(tris.min((0, 1)) - thick - 3, tris.max((0, 1)) + thick + 3)
        shape = self.d[sl].shape
        if 0 in shape:
            return
        base = [int(o.flat[0]) for o in origin]
        d, u, v = np.full(shape, 50.0, np.float32), np.zeros(shape, np.float32), np.zeros(shape, np.float32)
        for i, (a, b, c) in enumerate(tris):
            lo = np.floor(tris[i].min(0) - thick - 1).astype(int) - base
            hi = np.ceil(tris[i].max(0) + thick + 1).astype(int) - base + 1
            sub = tuple(slice(int(np.clip(x, 0, n)), int(np.clip(y, 0, n))) for x, y, n in zip(lo, hi, shape))
            if any(s.start >= s.stop for s in sub):
                continue
            p = np.stack(np.meshgrid(*(np.arange(s.start, s.stop) + o for s, o in zip(sub, base)), indexing="ij"), -1)
            dist = np.sqrt(_tri_dist2(p, a, b, c)) - thick
            win = dist < d[sub]
            d[sub] = np.where(win, dist, d[sub])
            if uv is not None:
                u[sub] = np.where(win, uv[i][0], u[sub])
                v[sub] = np.where(win, uv[i][1], v[sub])
        self._merge(sl, d, k, region, u, v)

    def leaf(self, a, b, width, normal, region=0, thick=0.8, camber=0.0, v=0.0, urange=(0.0, 1.0), taper=True):
        """Pluma / placa: hoja plana de a (raiz) a b (punta), semiancho `width`, plano de normal `normal`.
        u guardada = 0..1 a lo largo; v guardada = v (indice) + posicion lateral/10."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        axis = b - a
        length = np.linalg.norm(axis)
        tan = axis / length
        nrm = rig.unit(np.asarray(normal, float) - (np.asarray(normal, float) @ tan) * tan)
        lat = np.cross(nrm, tan)
        m = width + thick + abs(camber) + 3
        sl, (x, y, z) = self._sub(np.minimum(a, b) - m, np.maximum(a, b) + m)
        px, py, pz = x - a[0], y - a[1], z - a[2]
        along = px * tan[0] + py * tan[1] + pz * tan[2]
        t = np.clip(along / length, 0, 1)
        w = width * (np.interp(t, [0, 0.2, 0.7, 0.9, 1], [0.55, 0.95, 1.0, 0.75, 0.2]) if taper else np.ones_like(t))
        side = px * lat[0] + py * lat[1] + pz * lat[2]
        dl = np.abs(side) - w
        dn = np.abs(px * nrm[0] + py * nrm[1] + pz * nrm[2] - camber * np.sin(np.pi * t)) - thick
        de = np.maximum(-along, along - length)
        inner = np.minimum(np.maximum(dl, np.maximum(dn, de)), 0)
        d = np.sqrt(np.maximum(dl, 0) ** 2 + np.maximum(dn, 0) ** 2 + np.maximum(de, 0) ** 2) + inner
        self._merge(sl, d, 0, region, urange[0] + t * (urange[1] - urange[0]), v + np.clip(side / np.maximum(w, 0.5), -1, 1) / 10)

    def stamp(self, c, r, region):
        """Cambia la region dentro de una esfera (pupilas, narinas, marcas) sin cambiar la forma."""
        c = np.asarray(c, float)
        sl, (x, y, z) = self._sub(c - r - 1, c + r + 1)
        self.reg[sl] = np.where((x - c[0]) ** 2 + (y - c[1]) ** 2 + (z - c[2]) ** 2 <= r * r, region, self.reg[sl])

    def carve(self, c, r, k=0.0):
        """Resta un elipsoide: boca, cuencas, narinas. k > 0 = resta suave (borde redondeado)."""
        c, r = np.array(c, float), np.broadcast_to(np.array(r, float), (3,))
        sl, (x, y, z) = self._sub(c - r - k - 3, c + r + k + 3)
        k0 = np.sqrt(((x - c[0]) / r[0]) ** 2 + ((y - c[1]) / r[1]) ** 2 + ((z - c[2]) / r[2]) ** 2)
        cut = (1 - k0) * r.min()
        cur = self.d[sl]
        if k > 0:
            h = np.clip(0.5 - 0.5 * (cur - cut) / k, 0, 1)
            self.d[sl] = cur * (1 - h) + cut * h + k * h * (1 - h)
        else:
            self.d[sl] = np.maximum(cur, cut)

    def grid(self):
        return tuple(g + o for g, o in zip(np.ogrid[0:self.n[0], 0:self.n[1], 0:self.n[2]], self.lo))

    def displace(self, amp, scale, seed=1, stretch=(1, 1, 1), regions=None):
        """Ruido en la superficie (musculo, roca, corteza). stretch>1 en un eje alarga el grano en ese eje;
        stretch=None lo alarga siguiendo las coordenadas propias (u, v) de cada primitiva (tangente a la curva).
        regions limita el efecto a esas regiones."""
        i, j, k = np.nonzero(np.abs(self.d) < amp + 2)
        if stretch is None:
            x, y, z = self.u[i, j, k] / 3.0, self.v[i, j, k] * 6.0, self.reg[i, j, k] * 37.0
        else:
            x, y, z = ((idx + o) / st for idx, o, st in zip((i, j, k), self.lo, stretch))
        n = ((vl.fbm(x, y, z, scale, seed) - 0.5) * 2 * amp).astype(np.float32)
        if regions is not None:
            n *= np.isin(self.reg[i, j, k], regions)
        self.d[i, j, k] += n

    def solid_cells(self):
        i, j, k = np.nonzero(self.d <= 0)
        return i + self.lo[0], j + self.lo[1], k + self.lo[2]

    def skin(self, thick=2.0):
        """(mask, (x,y,z), normal, occlusion) de la capa hueca de grosor `thick` bloques.
        normal: gradiente unitario (apunta hacia fuera). occlusion: fraccion de solido en un cubo 5^3 (0..1)."""
        solid = self.d <= 0
        mask = solid & (self.d >= -thick)
        i, j, k = np.nonzero(mask)
        g = np.gradient(self.d)
        nrm = np.stack([c[i, j, k] for c in g], 1)
        nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-6)
        s = np.pad(solid.astype(np.int32), ((3, 2), (3, 2), (3, 2))).cumsum(0).cumsum(1).cumsum(2)
        for ax in range(3):
            s = np.take(s, range(5, s.shape[ax]), ax) - np.take(s, range(0, s.shape[ax] - 5), ax)
        occ = s[i, j, k] / 125.0
        return mask, (i + self.lo[0], j + self.lo[1], k + self.lo[2]), nrm, occ


def _tri_dist2(p, a, b, c):
    """Distancia al cuadrado de cada punto p[...,3] al triangulo abc."""
    ab, ac = b - a, c - a
    n = np.cross(ab, ac)
    nn = max(n @ n, 1e-9)
    ap = p - a
    w1 = np.cross(ab, ap) @ n / nn
    w2 = np.cross(ap, ac) @ n / nn
    inside = (n @ n > 1e-6) & (w1 >= 0) & (w2 >= 0) & (w1 + w2 <= 1)  # degenerado: solo aristas
    best = np.where(inside, (ap @ n) ** 2 / nn, np.inf)
    for q, e in ((a, ab), (b, c - b), (c, a - c)):
        pq = p - q
        t = np.clip(pq @ e / max(e @ e, 1e-9), 0, 1)
        best = np.minimum(best, ((pq - t[..., None] * e) ** 2).sum(-1))
    return best


def bezier(p0, p1, p2, p3, n):
    t = np.linspace(0, 1, n)[:, None]
    p0, p1, p2, p3 = (np.array(p, float) for p in (p0, p1, p2, p3))
    return (1 - t) ** 3 * p0 + 3 * (1 - t) ** 2 * t * p1 + 3 * (1 - t) * t ** 2 * p2 + t ** 3 * p3


def tentacle(field, p0, p1, p2, p3, r0, r1, phase=0.0, amp=4.0):
    """Tubo ahusado con ondulacion helicoidal sobre una bezier. Devuelve (puntos, radios) para pintar ventosas."""
    length = np.linalg.norm(np.diff(bezier(p0, p1, p2, p3, 40), axis=0), axis=1).sum()
    n = max(8, int(length / 2.5))
    pts = bezier(p0, p1, p2, p3, n)
    t = np.linspace(0, 1, n)
    a = amp * np.sin(np.pi * t) ** 0.5
    pts[:, 0] += a * np.sin(t * 3.2 * np.pi + phase)
    pts[:, 2] += a * np.cos(t * 3.2 * np.pi + phase)
    radii = r0 + (r1 - r0) * t ** 0.85
    field.tube(pts, radii)
    return pts, radii


def paint_tentacle(grid, piece, field, line, radii, belly):
    """Pinta un tentaculo: lomo oscuro brillante, vientre palido hacia `belly`, ventosas anilladas de hueso."""
    belly = np.array(belly, float) / np.linalg.norm(belly)
    _, (x, y, z), nrm, occ = field.skin(2.0)
    light = 0.5 + 0.32 * nrm[:, 1] - 0.45 * (occ - 0.5)
    back = vl.ramp(light, vl.ramp_ids("flesh"), x, y, z, 0.05)
    under = vl.ramp(light, vl.ramp_ids("belly"), x, y, z, 0.05)
    grid.put(piece, x, y, z, np.where(nrm @ belly > 0.5, under, back))
    seg = np.linalg.norm(np.diff(line, axis=0), axis=1)
    s = np.concatenate(([0], seg.cumsum()))
    d = 5.0
    while d < s[-1] - 2:
        p = np.array([np.interp(d, s, line[:, a]) for a in range(3)])
        r = np.interp(d, s, radii)
        tan = np.array([np.interp(d + 1, s, line[:, a]) - np.interp(d - 1, s, line[:, a]) for a in range(3)])
        tan /= max(np.linalg.norm(tan), 1e-6)
        out = belly - (belly @ tan) * tan
        out /= max(np.linalg.norm(out), 1e-6)
        rim = max(1.0, r * 0.38)
        if r >= 1.8:  # solo donde el tentaculo es ancho: un anillo de hueso con centro negro
            u = np.cross(tan, out)
            c = p + out * (r + 0.2)
            for ang in np.linspace(0, 2 * np.pi, 17)[:-1]:
                grid.put(piece, *(c + (tan * np.cos(ang) + u * np.sin(ang)) * rim), vl.B("bone_block"))
            grid.put(piece, *c, vl.B("black_concrete"))
        d += rim * 2 + 2


def fan_cells(hub, p, q, sag=1.5, scallop=0.22, density=1.8):
    """Superficie fina entre un eje `hub` y el borde p-q (panel de ala de membrana). Devuelve (celdas Nx3, u, v):
    u 0..1 del eje al borde, v 0..1 a lo largo del borde. sag hunde el panel en z (+ volumen), scallop curva el borde."""
    hub, p, q = (np.array(a, float) for a in (hub, p, q))
    n = int(max(np.linalg.norm(p - hub), np.linalg.norm(q - hub)) * density) + 2
    m = int(np.linalg.norm(q - p) * density) + 2
    u, v = np.linspace(0, 1, n)[:, None], np.linspace(0, 1, m)[None, :]
    edge = p + (q - p) * v.T
    edge = edge - (edge - hub) * scallop * np.sin(np.pi * v.T)
    pts = hub + u[:, :, None] * (edge - hub)[None]
    pts[:, :, 2] -= sag * np.sin(np.pi * v) * u
    uu, vv = np.broadcast_arrays(u, v)
    return np.rint(pts).astype(int).reshape(-1, 3), uu.ravel(), vv.ravel()
