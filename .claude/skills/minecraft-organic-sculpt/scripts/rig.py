"""Esqueleto para posar: cadena FK, IK de dos huesos, Catmull-Rom y marcos de transporte paralelo.

Ejes Minecraft (y arriba, la criatura mira a +z). Autocomprobacion:  python rig.py
"""
import numpy as np


def V(*a):
    return np.array(a, float)


def unit(a):
    a = np.asarray(a, float)
    return a / max(np.linalg.norm(a), 1e-9)


def direction(yaw, pitch):
    """Vector unitario: yaw 0 = +z, 90 = +x; pitch 90 = arriba. En grados."""
    y, p = np.radians(yaw), np.radians(pitch)
    return V(np.sin(y) * np.cos(p), np.sin(p), np.cos(y) * np.cos(p))


def chain(root, bones):
    """FK: bones = [(largo, yaw, pitch), ...]. Devuelve las articulaciones (n+1, 3)."""
    pts = [np.asarray(root, float)]
    for length, yaw, pitch in bones:
        pts.append(pts[-1] + length * direction(yaw, pitch))
    return np.array(pts)


def ik2(root, target, l1, l2, pole):
    """IK de dos huesos: (codo/rodilla, extremo). La articulacion se dobla hacia `pole`;
    si el objetivo queda fuera de alcance el miembro se estira hacia el."""
    root, target = np.asarray(root, float), np.asarray(target, float)
    d = target - root
    dist = np.clip(np.linalg.norm(d), abs(l1 - l2) + 1e-6, l1 + l2 - 1e-6)
    axis = unit(d)
    a = (l1 * l1 - l2 * l2 + dist * dist) / (2 * dist)
    h = np.sqrt(max(l1 * l1 - a * a, 0))
    pole = np.asarray(pole, float)
    mid = root + axis * a + unit(pole - (pole @ axis) * axis) * h
    return mid, root + axis * dist


def spline(ctrl, n):
    """Catmull-Rom que pasa por todos los puntos de control, remuestreada a n puntos equidistantes."""
    c = np.asarray(ctrl, float)
    c = np.vstack([2 * c[0] - c[1], c, 2 * c[-1] - c[-2]])
    out = []
    for p0, p1, p2, p3 in zip(c, c[1:], c[2:], c[3:]):
        t = np.linspace(0, 1, 24)[:, None]
        out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t ** 2
                          + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    dense = np.vstack(out)
    s = arclen(dense)
    want = np.linspace(0, s[-1], n)
    return np.stack([np.interp(want, s, dense[:, i]) for i in range(3)], 1)


def arclen(pts):
    return np.concatenate(([0], np.linalg.norm(np.diff(pts, axis=0), axis=1).cumsum()))


def profile(n, keys):
    """Perfil de radios: keys = [(t 0..1, radio), ...] interpolado a n puntos."""
    t, r = zip(*keys)
    return np.interp(np.linspace(0, 1, n), t, r)


def frames(pts, up=(0, 1, 0)):
    """Marcos de transporte paralelo por punto: (tangente, normal 'arriba', lateral) sin giros bruscos."""
    pts = np.asarray(pts, float)
    tan = np.gradient(pts, axis=0)
    tan /= np.maximum(np.linalg.norm(tan, axis=1, keepdims=True), 1e-9)
    n = np.asarray(up, float) - (np.asarray(up, float) @ tan[0]) * tan[0]
    if np.linalg.norm(n) < 1e-3:  # tangente paralela a up
        n = np.cross(tan[0], (1, 0, 0))
    normals = [unit(n)]
    for t in tan[1:]:
        normals.append(unit(normals[-1] - (normals[-1] @ t) * t))
    normals = np.array(normals)
    return tan, normals, np.cross(tan, normals)


if __name__ == "__main__":
    mid, end = ik2((0, 0, 0), (6, -6, 0), 6, 6, (0, 0, 1))
    assert np.allclose([np.linalg.norm(mid), np.linalg.norm(end - mid)], 6) and np.allclose(end, (6, -6, 0)) and mid[2] > 0
    _, far = ik2((0, 0, 0), (100, 0, 0), 5, 4, (0, 1, 0))
    assert np.allclose(far, (9, 0, 0), atol=1e-3)
    pts = spline([(0, 0, 0), (0, 5, 5), (0, 0, 10), (6, 0, 14)], 40)
    assert np.allclose(pts[[0, -1]], [(0, 0, 0), (6, 0, 14)]) and np.diff(arclen(pts)).std() < 0.05
    t, n, b = frames(pts)
    assert np.allclose((t * n).sum(1), 0, atol=1e-6) and np.allclose(np.linalg.norm(b, axis=1), 1)
    assert (n[1:] * n[:-1]).sum(1).min() > 0.9
    assert np.allclose(chain((0, 0, 0), [(3, 90, 0), (2, 0, 90)])[-1], (3, 2, 0))
    print("rig OK")
