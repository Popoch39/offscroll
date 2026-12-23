"""Signed-distance modelling: primitives, smooth booleans, block-sparse meshing with crisp rims."""
import numpy as np
import openvdb


def v(*a):
    return np.array(a, dtype=np.float64)


def unit(a):
    a = np.asarray(a, float)
    n = np.linalg.norm(a)
    return a / n if n > 1e-9 else a


def frame(x, up):
    """Rotation whose columns are (x, y, z) with x along `x` and z as close as possible to `up`."""
    x = unit(x)
    up = np.asarray(up, float)
    if np.linalg.norm(np.cross(x, up)) < 1e-4:
        up = v(1, 0, 0) if abs(x[0]) < .9 else v(0, 1, 0)
    y = unit(np.cross(up, x))
    return np.stack([x, y, np.cross(x, y)], 1)


class Node:
    def __init__(self, f, lo, hi, pairs=()):
        self.f, self.lo, self.hi, self.pairs = f, np.asarray(lo, float), np.asarray(hi, float), list(pairs)

    def __call__(self, P):
        return self.f(P)


def limb(a, b, radii, side=None, flat=1.0, ease=True):
    """Capsule from a to b with a radius profile. `side`/`flat` squash the section along one direction."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ab = b - a
    L2 = max(ab @ ab, 1e-12)
    rr = np.atleast_1d(np.asarray(radii, float))
    xs = np.linspace(0, 1, len(rr))
    if ease and len(rr) > 2:
        xx = np.linspace(0, 1, 65)
        yy = np.interp(xx, xs, rr)
        ker = np.hanning(17)[1:-1]
        ker /= ker.sum()
        yy = np.convolve(np.pad(yy, 7, mode='edge'), ker, 'valid')
        xs, rr = xx, yy
    s = None
    if side is not None and flat != 1.0:
        s = np.asarray(side, float) - ab * ((np.asarray(side, float) @ ab) / L2)
        s = unit(s)

    def f(P):
        q = P - a
        t = np.clip(q @ ab / L2, 0, 1)
        w = q - t[:, None] * ab
        r = np.interp(t, xs, rr)
        if s is None:
            return np.sqrt((w * w).sum(1)) - r
        c = w @ s
        rest = w - c[:, None] * s
        m = np.sqrt((rest * rest).sum(1) + (c / flat) ** 2)
        return (m - r) * min(1, flat) ** .5
    R = max(np.max(rr) * max(1, flat), 1e-4)
    return Node(f, np.minimum(a, b) - R, np.maximum(a, b) + R)


def ell(c, r, R=None):
    c = np.asarray(c, float)
    r = np.asarray(r, float) * np.ones(3)
    R = np.eye(3) if R is None else np.asarray(R, float)

    def f(P):
        q = (P - c) @ R
        k0 = np.sqrt(((q / r) ** 2).sum(1))
        k1 = np.sqrt(((q / (r * r)) ** 2).sum(1))
        return k0 * (k0 - 1) / np.maximum(k1, 1e-9)
    e = np.sqrt(((R * r) ** 2).sum(1))
    return Node(f, c - e, c + e)


def box(c, h, R=None, rnd=0.0, taper=None):
    """Rounded box. `taper`=(axis, amount) narrows the other axes along +axis."""
    c = np.asarray(c, float)
    h = np.asarray(h, float)
    R = np.eye(3) if R is None else np.asarray(R, float)

    def f(P):
        q = (P - c) @ R
        if taper:
            ax, am = taper
            s = 1 - am * np.clip(q[:, ax] / h[ax], -1, 1)
            q = q.copy()
            for i in range(3):
                if i != ax:
                    q[:, i] = q[:, i] / s
        d = np.abs(q) - (h - rnd)
        return np.sqrt((np.maximum(d, 0) ** 2).sum(1)) + np.minimum(d.max(1), 0) - rnd
    e = np.sqrt(((R * h * (1.5 if taper else 1)) ** 2).sum(1))
    return Node(f, c - e, c + e)


def torus(c, axis, Rr, r):
    c, n = np.asarray(c, float), unit(axis)

    def f(P):
        q = P - c
        z = q @ n
        rad = np.sqrt(np.maximum((q * q).sum(1) - z * z, 0))
        return np.sqrt((rad - Rr) ** 2 + z * z) - r
    return Node(f, c - Rr - r, c + Rr + r)


def plane(p, n):
    """Half-space, negative behind the plane."""
    p, n = np.asarray(p, float), unit(n)
    return Node(lambda P: (P - p) @ n, v(-9, -9, -9), v(9, 9, 9))


def smin(a, b, k):
    if k <= 0:
        return np.minimum(a, b)
    h = np.maximum(k - np.abs(a - b), 0) / k
    return np.minimum(a, b) - h * h * k * .25


def U(k, *ns):
    ns = [n for n in ns if n is not None]

    def f(P):
        d = ns[0](P)
        for n in ns[1:]:
            d = smin(d, n(P), k)
        return d
    lo = np.min([n.lo for n in ns], 0)
    hi = np.max([n.hi for n in ns], 0)
    return Node(f, lo, hi, sum((n.pairs for n in ns), []))


def cut(a, b, k=0.0):
    """a minus b."""
    nb = Node(lambda P: -b(P), a.lo, a.hi)
    return inter(a, nb, k)


def inter(a, b, k=0.0):
    f = lambda P: -smin(-a(P), -b(P), k)
    lo, hi = np.maximum(a.lo, b.lo), np.minimum(a.hi, b.hi)
    pairs = list(a.pairs) + list(b.pairs)
    if k <= 0:
        pairs.append((a, b))
    return Node(f, lo, hi, pairs)


def off(a, r):
    return Node(lambda P: a(P) - r, a.lo - r, a.hi + r)


def warp(a, g, pad=.03):
    """Displace the domain: g(P) -> P'."""
    return Node(lambda P: a(g(P)), a.lo - pad, a.hi + pad)


def bump(a, g, pad=.02):
    """Add a displacement field g(P) to the distance."""
    return Node(lambda P: a(P) + g(P), a.lo - pad, a.hi + pad, a.pairs)


def grad(f, P, e):
    k = np.array([[1, -1, -1], [-1, -1, 1], [-1, 1, -1], [1, 1, 1]], float)
    g = 0
    for q in k:
        g = g + q * f(P + q * e)[:, None]
    return g / (4 * e)


def mesh(node, vox=.004, attrs=None, smooth_n=None):
    B = 8
    lo = node.lo - 3 * vox
    n = np.ceil((node.hi + 3 * vox - lo) / vox / B).astype(int)
    n = np.maximum(n, 1)
    g = np.stack(np.meshgrid(*[np.arange(i) for i in n], indexing='ij'), -1).reshape(-1, 3)
    cen = lo + (g * B + (B - 1) / 2) * vox
    d0 = np.concatenate([node(c) for c in np.array_split(cen, max(1, len(cen) // 200000))])
    act = np.abs(d0) < vox * B * .87 * 1.7 + 2 * vox
    bg = 3 * vox
    arr = np.repeat(np.repeat(np.repeat(np.clip(d0, -bg, bg).reshape(n).astype(np.float32), B, 0), B, 1), B, 2)
    loc = np.stack(np.meshgrid(*[np.arange(B)] * 3, indexing='ij'), -1).reshape(-1, 3)
    ga = g[act]
    for s in np.array_split(np.arange(len(ga)), max(1, len(ga) // 1500)):
        if not len(s):
            continue
        idx = (ga[s][:, None] * B + loc[None]).reshape(-1, 3)
        d = node(lo + idx * vox)
        arr[idx[:, 0], idx[:, 1], idx[:, 2]] = np.clip(d, -bg, bg)
    grid = openvdb.FloatGrid(bg)
    grid.copyFromArray(arr)
    P, T, Q = grid.convertToPolygons(0.0, 0.0)
    P = np.asarray(P, float) * vox + lo
    F = np.asarray(Q, np.int64).reshape(-1, 4)
    for _ in range(3):
        d = node(P)
        G = grad(node, P, vox * .25)
        s = d / np.maximum((G * G).sum(1), .2)
        P = P - np.clip(s, -vox, vox)[:, None] * G
    for a, b in node.pairs:
        da, db = a(P), b(P)
        m = (np.abs(da) < .7 * vox) & (np.abs(db) < .7 * vox) & (np.abs(node(P) - np.maximum(da, db)) < .2 * vox)
        if m.sum() < 3:
            continue
        X = P[m]
        for _ in range(4):
            ga_, gb_ = grad(a, X, vox * .2), grad(b, X, vox * .2)
            fa, fb = a(X), b(X)
            aa, bb, ab = (ga_ ** 2).sum(1), (gb_ ** 2).sum(1), (ga_ * gb_).sum(1)
            det = aa * bb - ab * ab
            ok = det > .05
            det = np.where(ok, det, 1)
            la, lb = (fa * bb - fb * ab) / det, (fb * aa - fa * ab) / det
            st = la[:, None] * ga_ + lb[:, None] * gb_
            ln = np.linalg.norm(st, axis=1, keepdims=True)
            st = st * np.minimum(1, vox * .8 / np.maximum(ln, 1e-9))
            X = X - np.where(ok[:, None], st, 0)
        P[m] = X
    N = grad(node, P, smooth_n or vox * .6)
    N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)
    # softer normals for the ink hull keep the line even around sharp rims
    H = grad(node, P, vox * 2.0)
    H /= np.maximum(np.linalg.norm(H, axis=1, keepdims=True), 1e-9)
    # orient faces along the gradient
    f0 = F[len(F) // 2]
    fn = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]])
    if (fn * N[F[:, 0]]).sum() < 0:
        F = F[:, ::-1]
    return dict(P=P, N=N, H=H, F=F, attrs={k: g(P) for k, g in (attrs or {}).items()})


# ---------- explicit surfaces ----------

def vnormals(P, F):
    a, b, c, d = (P[F[:, i]] for i in range(4))
    fn = np.cross(c - a, d - b)
    N = np.zeros_like(P)
    for i in range(4):
        np.add.at(N, F[:, i], fn)
    return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-12)


def spline(pts, n):
    """Centripetal-ish Catmull-Rom through the points, resampled to equal arc length."""
    p = np.asarray(pts, float)
    p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    out = []
    for i in range(1, len(p) - 2):
        t = np.linspace(0, 1, 40, endpoint=False)[:, None]
        a, b, c, d = p[i - 1:i + 3]
        out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t ** 2 + (3 * b - a - 3 * c + d) * t ** 3))
    out = np.vstack(out + [p[-2][None]])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(out, axis=0), axis=1))]
    u = np.linspace(0, s[-1], n)
    return np.stack([np.interp(u, s, out[:, i]) for i in range(out.shape[1])], 1)


def frames(C, up):
    """Parallel-transported (tangent, side, normal) frames along a curve."""
    T = np.gradient(C, axis=0)
    T /= np.maximum(np.linalg.norm(T, axis=1, keepdims=True), 1e-12)
    n = np.asarray(up, float)
    Ns = []
    for t in T:
        n = n - t * (n @ t)
        n = unit(n)
        Ns.append(n)
    Ns = np.array(Ns)
    return T, np.cross(Ns, T), Ns


def sweep(C, wid, thk, up, sec='round', nseg=20, twist=None, caps=True):
    """Tube along C. wid/thk are half sizes per point. sec: round | lens (sharp-edged lock) | flat."""
    C = np.asarray(C, float)
    n = len(C)
    wid, thk = np.broadcast_to(wid, n).astype(float), np.broadcast_to(thk, n).astype(float)
    T, S, Nn = frames(C, up)
    if twist is not None:
        c, s = np.cos(twist)[:, None], np.sin(twist)[:, None]
        S, Nn = S * c + Nn * s, Nn * c - S * s
    a = np.linspace(0, 2 * np.pi, nseg, endpoint=False)
    ca, sa = np.cos(a), np.sin(a)
    e = dict(round=1.0, lens=1.45, flat=.45)[sec]
    x = np.sign(ca) * np.abs(ca) ** (e if sec != 'lens' else 1.0)
    y = np.sign(sa) * np.abs(sa) ** e
    P = C[:, None] + S[:, None] * (wid[:, None] * x)[..., None] + Nn[:, None] * (thk[:, None] * y)[..., None]
    P = P.reshape(-1, 3)
    i, j = np.meshgrid(np.arange(n - 1), np.arange(nseg), indexing='ij')
    i, j = i.ravel(), j.ravel()
    k = (j + 1) % nseg
    F = np.stack([i * nseg + j, i * nseg + k, (i + 1) * nseg + k, (i + 1) * nseg + j], 1)
    tt = np.repeat(np.linspace(0, 1, n), nseg)
    if caps:
        P = np.vstack([P, C[0], C[-1]])
        tt = np.r_[tt, 0, 1]
        j = np.arange(nseg)
        k = (j + 1) % nseg
        c0, c1 = len(P) - 2, len(P) - 1
        F = np.vstack([F, np.stack([np.full(nseg, c0), k, j, np.full(nseg, c0)], 1),
                       np.stack([np.full(nseg, c1), (n - 1) * nseg + j, (n - 1) * nseg + k, np.full(nseg, c1)], 1)])
    fn = np.cross(P[F[0, 1]] - P[F[0, 0]], P[F[0, 2]] - P[F[0, 0]])
    if fn @ (P[F[0, 0]] - C[0]) < 0:
        F = F[:, ::-1]
    return dict(P=P, N=vnormals(P, F), F=F, attrs={'t': tt})


def lathe(prof, c, R, nseg=128, attrs=True):
    """Revolve (r, z) profile around the local z axis of frame R at c."""
    pr = np.asarray(prof, float)
    n = len(pr)
    a = np.linspace(0, 2 * np.pi, nseg + 1)
    L = np.stack([np.outer(pr[:, 0], np.cos(a)), np.outer(pr[:, 0], np.sin(a)), np.repeat(pr[:, 1:2], nseg + 1, 1)], -1).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(n - 1), np.arange(nseg), indexing='ij')
    i, j = i.ravel(), j.ravel()
    m = nseg + 1
    F = np.stack([i * m + j, i * m + j + 1, (i + 1) * m + j + 1, (i + 1) * m + j], 1)
    P = L @ np.asarray(R).T + np.asarray(c)
    # profile normals
    d = np.gradient(pr, axis=0)
    nn = np.stack([d[:, 1], -d[:, 0]], 1)
    nn /= np.maximum(np.linalg.norm(nn, axis=1, keepdims=True), 1e-9)
    i6 = n // 6
    if nn[i6] @ (pr[i6] - np.array([0, pr[:, 1].mean()])) < 0:
        nn = -nn
    NL = np.stack([np.outer(nn[:, 0], np.cos(a)), np.outer(nn[:, 0], np.sin(a)), np.repeat(nn[:, 1:2], m, 1)], -1).reshape(-1, 3)
    N = NL @ np.asarray(R).T
    q = len(F) // 2
    fn = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]])
    if (fn * N[F[:, 0]]).sum() < 0:
        F = F[:, ::-1]
    return dict(P=P, N=N, F=F, attrs={'u': np.tile(np.linspace(0, 1, m), n), 'w': np.repeat(pr[:, 1], m)})


def ik(a, target, l1, l2, pole):
    """Two-bone IK. Returns (joint, end); the end is clamped to the reachable range."""
    a, target = np.asarray(a, float), np.asarray(target, float)
    d = target - a
    L = np.linalg.norm(d)
    u = unit(d)
    Lc = min(max(L, abs(l1 - l2) + .02), (l1 + l2) * .998)
    end = a + u * Lc
    x = (l1 * l1 - l2 * l2 + Lc * Lc) / (2 * Lc)
    h = np.sqrt(max(l1 * l1 - x * x, 0))
    p = np.asarray(pole, float)
    p = unit(p - u * (p @ u))
    return a + u * x + p * h, end


def rot(yaw=0, pitch=0, roll=0):
    """Degrees. x forward, y left, z up. +yaw turns left, +pitch leans forward, +roll leans right."""
    a, b, c = np.radians([yaw, pitch, roll])
    Rz = np.array([[np.cos(a), -np.sin(a), 0], [np.sin(a), np.cos(a), 0], [0, 0, 1]])
    Ry = np.array([[np.cos(b), 0, np.sin(b)], [0, 1, 0], [-np.sin(b), 0, np.cos(b)]])
    Rx = np.array([[1, 0, 0], [0, np.cos(c), -np.sin(c)], [0, np.sin(c), np.cos(c)]])
    return Rz @ Ry @ Rx
