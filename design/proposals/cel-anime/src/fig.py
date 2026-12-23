"""Shared figure helpers: skeleton solving, hands, hair locks, part collection."""
import numpy as np
from sdf import *

HANDS = dict(
    fist=([(78, 95, 62)] * 4, 0, 'over'),
    grip=([(62, 72, 50)] * 4, 0, 'wrap'),
    open=([(4, 10, 8), (0, 8, 6), (4, 10, 8), (12, 14, 10)], 11, 'out'),
    relax=([(18, 28, 18), (26, 34, 20), (32, 38, 22), (36, 42, 24)], 3, 'side'),
    claw=([(-6, 52, 40), (-10, 50, 40), (-6, 52, 40), (0, 54, 42)], 12, 'out'),
    point=([(0, 6, 4), (76, 95, 60), (80, 95, 60), (82, 95, 60)], 0, 'over'),
    pinch=([(48, 42, 22), (22, 34, 20), (14, 26, 16), (6, 20, 14)], 7, 'pinch'),
    blade=([(4, 6, 4)] * 4, 0, 'side'),
)


def hand(w, R, s, pose, k=1.0, fat=1.0):
    """Hand SDF. R columns: x fingers, z back of hand. s=+1 puts the thumb on +y (right hand)."""
    curls, spread, thumb = HANDS[pose]
    W = lambda p: w + R @ (np.array([p[0], p[1] * s, p[2]]) * k)
    palm = U(.012 * k, box(W((.046, 0, 0)), np.array([.044, .040, .0165 * fat]) * k, R, .015 * k),
             limb(W((-.012, 0, 0)), W((.03, 0, 0)), np.array([.024, .029]) * k * fat, R[:, 2], .72),
             ell(W((.034, .026, -.008)), np.array([.03, .02, .017 * fat]) * k, R))
    ys, ln, rr = [.031, .0105, -.0105, -.030], [.95, 1.05, .98, .78], [.0108, .0112, .0106, .0094]
    parts = []
    tips = {}
    for i in range(4):
        p = np.array([.084 - (.004 if i in (0,) else 0) - (.010 if i == 3 else 0), ys[i], .001])
        a = np.radians((1.5 - i) * spread * .8)
        th = 0
        pts = [p]
        for j, L in enumerate((.040, .029, .025)):
            th += np.radians(curls[i][j])
            d = np.array([np.cos(th) * np.cos(a), np.cos(th) * np.sin(a), -np.sin(th)])
            p = p + d * L * ln[i]
            pts.append(p)
        q = [W(x) for x in pts]
        r = rr[i] * k * fat
        f = U(.003 * k, limb(q[0], q[1], [r * 1.05, r]), limb(q[1], q[2], [r, r * .92]), limb(q[2], q[3], [r * .92, r * .72]))
        parts.append(U(.010 * k, palm, f))
        tips[i] = q[3]
    T = dict(over=[(.016, .036, -.012), (.052, .044, -.034), (.082, .016, -.046)],
             wrap=[(.016, .036, -.012), (.046, .048, -.040), (.066, .026, -.062)],
             out=[(.014, .034, -.004), (.046, .070, -.010), (.066, .096, -.010)],
             side=[(.014, .034, -.006), (.054, .050, -.014), (.084, .046, -.018)],
             pinch=[(.014, .034, -.010), (.056, .050, -.034), (.090, .036, -.052)])[thumb]
    q = [W(x) for x in T]
    r = .0128 * k * fat
    th = U(.004 * k, limb(q[0], q[1], [r * 1.25, r]), limb(q[1], q[2], [r, r * .78]))
    parts.append(U(.012 * k, palm, th))
    tips['thumb'] = q[2]
    lo = np.min([p.lo for p in parts], 0)
    hi = np.max([p.hi for p in parts], 0)

    def f(P):
        d = parts[0](P)
        for p in parts[1:]:
            d = np.minimum(d, p(P))
        return d
    return Node(f, lo, hi), tips, W


def lock(pts, w, th, out, sec='lens', n=34, nseg=14, base=.55, peak=.32, sharp=.85):
    """Tapered anime hair clump through the points, broad side facing `out`."""
    C = spline(pts, n)
    t = np.linspace(0, 1, n)
    prof = np.where(t < peak, base + (1 - base) * np.sin(t / peak * np.pi / 2), np.maximum(1 - (np.maximum(t - peak, 0) / (1 - peak)) ** 1.25, 0) ** sharp)
    prof = np.maximum(prof, .004)
    return sweep(C, w * prof, th * prof ** .8, out, sec, nseg)


def ribbon(pts, w0, w1, out, n=48, th=.0035, point=.12, twist=None):
    """Flat cloth strip that ends in a sharp diagonal."""
    C = spline(pts, n)
    t = np.linspace(0, 1, n)
    w = w0 + (w1 - w0) * t
    w = w * np.clip((1 - t) / point, 0.02, 1)
    tw = None if twist is None else np.linspace(0, np.radians(twist), n)
    return sweep(C, w, np.full(n, th), out, 'flat', 12, tw)


def merge(ms):
    """Concatenate meshes that share a material."""
    P, N, F, o = [], [], [], 0
    keys = set.intersection(*[set(m.get('attrs', {})) for m in ms])
    at = {k: np.concatenate([m['attrs'][k] for m in ms]) for k in keys}
    for m in ms:
        P.append(m['P'])
        N.append(m['N'])
        F.append(m['F'] + o)
        o += len(m['P'])
    return dict(P=np.vstack(P), N=np.vstack(N), F=np.vstack(F), attrs=at)


class Fig:
    """Collects parts and world anchors; place() moves the finished figure into the scene."""

    def __init__(self):
        self.parts, self.anchors = [], {}

    def add(self, name, m, mat, px=3.0, vox=.004, attrs=None, smooth_n=None, shadow=True):
        if isinstance(m, Node):
            m = mesh(m, vox, attrs, smooth_n)
        self.parts.append([name, m, mat, px, shadow])
        return m

    def place(self, pos=(0, 0, 0), yaw=0, pitch=0, roll=0, k=1.0, pivot=(0, 0, 0)):
        R = rot(yaw, pitch, roll)
        pv = np.asarray(pivot, float)
        T = lambda P: (np.asarray(P, float) - pv) @ R.T * k + np.asarray(pos, float) + pv
        for p in self.parts:
            m = dict(p[1])
            m['P'], m['N'] = T(m['P']), m['N'] @ R.T
            if 'H' in m:
                m['H'] = m['H'] @ R.T
            p[1] = m
        self.anchors = {a: T(np.asarray(q)[None])[0] for a, q in self.anchors.items()}
        return self

    def mirror(self):
        """Flip left/right on screen (x), as a fighting game does when a fighter turns around."""
        for p in self.parts:
            m = dict(p[1])
            for k in ('P', 'N', 'H'):
                if k in m:
                    m[k] = m[k] * np.array([-1, 1, 1])
            F = m['F']
            tri = F[:, 3] == F[:, 0]
            m['F'] = np.where(tri[:, None], F[:, [0, 2, 1, 0]], F[:, ::-1])
            p[1] = m
        self.anchors = {a: np.asarray(q) * np.array([-1, 1, 1]) for a, q in self.anchors.items()}
        return self

    def emit(self, prefix='', line=1.0, silhouette=None):
        import cel
        for name, m, mat, px, sh in self.parts:
            cel.add_part(prefix + name, m, mat() if callable(mat) else mat, px * line, shadow=sh, silhouette=silhouette)
