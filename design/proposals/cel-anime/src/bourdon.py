"""OMA BOURDON - fighter B. She wears the cracked bell and swings its clapper. build(pose) returns a Fig facing +x."""
import bpy
import os
import numpy as np
from sdf import *
from fig import *
import cel

HERE = os.path.dirname(os.path.abspath(__file__))
SKIN = ('#f6bfa4', '#c9788a', '#94506f')
TEAL = ('#1fc0ad', '#137a94', '#134a72')
GOLD = ('#ffcf4a', '#cf7f2c', '#8c4a2c')
INDI = ('#4a3fb0', '#2b2170', '#1c1650')
NIGHT = ('#33256b', '#1f1548', '#150e35')
HAIR = ('#f3efff', '#a9a0dc', '#756ab4')
CREAM = ('#fbf3e4', '#b9b0d6', '#857bb0')
IRON = ('#6b6fa0', '#3b3a70', '#262452')
INK = '#150b33'
SKINK = '#471733'


def M(name, *a, **k):
    return lambda: cel.cel('bo_' + name, *a, **k)


def img(n):
    return bpy.data.images.load(os.path.join(HERE, 'faces', n + '.png'), check_existing=True)


DEF = dict(
    hip=(0, 0, .95), pel=(0, 0, 0), head=(0, 0, 0),
    club=((.4, -.4, 1.1), (-.6, 0, .8)), hR=0.0, hL=(.3, .5, .9), eR=(-.3, -1, -.6), eL=(-.3, 1, -.6),
    fR=(0, -.2, .13), fL=(0, .2, .13), kR=(1, -.3, 0), kL=(1, .3, 0), tR=(1, -.25, 0), tL=(1, .25, 0), uR=(0, 0, 1), uL=(0, 0, 1),
    handR='grip', handL='relax', bR=(0, -1, .3), bL=(0, 1, .3), dR=None, dL=None, sR=1, sL=1,
    face='smug', wind=(-.3, 0, -1), fine=1.0,
)
HS = 1.56
HK = 1.62


def profile():
    out = spline([(.02, .462), (.15, .462), (.25, .445), (.325, .39), (.368, .30), (.392, .18), (.412, .05), (.440, -.08), (.482, -.20), (.545, -.31), (.605, -.385)], 170)
    lip = spline([(.605, -.385), (.632, -.415), (.628, -.448), (.598, -.462), (.560, -.445)], 26)[1:]
    inn = spline([(.560, -.445), (.50, -.33), (.43, -.16), (.385, .05), (.35, .25), (.02, .33)], 40)[1:]
    box_ = lambda z, a, b, s=.006: 1 / (1 + np.exp(-(z - a) / s * 2)) * 1 / (1 + np.exp((z - b) / s * 2))
    z = out[:, 1]
    r = out[:, 0] + .013 * box_(z, .265, .305) + .009 * box_(z, .225, .240) + .012 * box_(z, -.135, -.100) + .009 * box_(z, -.165, -.152) + .014 * box_(z, -.345, -.305)
    out = np.stack([r, z], 1)
    return np.vstack([out, lip, inn]), len(out) + len(lip)


def build(pose):
    p = {**DEF, **pose}
    g = Fig()
    q = p['fine']
    A = np.asarray
    c = A(p['hip'], float)
    Rb, Rh = rot(*p['pel']), rot(*p['head'])
    B = lambda x: c + Rb @ A(x, float)

    # ---------------- the bell
    prof, n_out = profile()
    bell = lathe(prof, c, Rb, 160)
    m = 161
    bell['attrs']['ins'] = np.where(np.arange(len(prof)) >= n_out, 1.0, 0.0).repeat(m)
    bell['attrs']['uu'] = (bell['attrs']['u'] + .5) % 1.0
    # split the seam so that u is continuous across the front
    u = bell['attrs']['u']
    bell['attrs']['uu'] = np.where(u > .5, u - 1, u)
    seam = np.isclose(u, .5)
    F = bell['F']
    # back seam duplicates: faces beyond the seam use -0.5
    P0, N0 = bell['P'], bell['N']
    ids = np.where(seam)[0]
    remap = np.arange(len(P0))
    remap[ids] = len(P0) + np.arange(len(ids))
    hi_side = (u[F].max(1) > .5 + 1e-6)
    F = np.where(hi_side[:, None], remap[F], F)
    bell['P'], bell['N'], bell['F'] = np.vstack([P0, P0[ids]]), np.vstack([N0, N0[ids]]), F
    for k in bell['attrs']:
        bell['attrs'][k] = np.r_[bell['attrs'][k], bell['attrs'][k][ids]]
    bell['attrs']['uu'][len(P0):] = -.5
    g.add('bell', bell, lambda: cel.cel('bo_bell', TEAL, ink=INK, tex=(img('bell'), 'uu', 'w', (1, 1, .5, .5), '#8a5f9c', '#54407a'),
          zones=[('ins', .5, ('#2a2468', '#1a1548', '#120d36'), 0)], hi='#c9fff0', hi_t=.972, t1=.10), 4.0)

    # ---------------- arms
    club0, cdir = A(p['club'][0], float), unit(p['club'][1])
    arms = {}
    for s, k in ((-1, 'R'), (1, 'L')):
        sh = B((-.01, s * .375, .285))
        h = p['h' + k]
        if isinstance(h, (int, float)):
            y = cdir * p['s' + k]
            z = A(p['b' + k], float)
            z = unit(z - y * (z @ y))
            R = np.stack([np.cross(y, z), y, z], 1)
            tgt = club0 + cdir * h - R @ (v(.074, 0, -.031) * HK)
        else:
            tgt, R = A(h, float), None
        d = unit(tgt - sh)
        sh = sh + d * .05
        e, w = ik(sh, tgt, .35, .35, p['e' + k])
        if R is None:
            R = frame(unit(w - e) if p['d' + k] is None else p['d' + k], p['b' + k])
        arms[k] = (s, sh, e, w, R)
        uf, ue = unit(w - e), unit(e - sh)
        arm = U(.05, limb(sh, e, [.125, .125, .100]), limb(e, w, [.100, .134, .122, .086, .066], R[:, 2], .94), ell(e, .098))

        def al(P, e=e, uf=uf, ue=ue, sh=sh):
            t2 = (P - e) @ uf
            d1 = np.linalg.norm(P - sh - np.clip((P - sh) @ ue, 0, .35)[:, None] * ue, axis=1)
            d2 = np.linalg.norm(P - e - np.clip(t2, 0, .35)[:, None] * uf, axis=1)
            return np.where(d2 < d1, t2, -.1)
        st = [('al', .150, INDI, .004), ('al', .196, CREAM, .0025), ('al', .242, INDI, .0025), ('al', .288, SKIN, .0025)]
        g.add('arm' + k, arm, M('arm', SKIN, zones=st, ink=SKINK), 3.2, .0062 / q, attrs={'al': al})
        hd, tips, W = hand(w, R, -s, p['hand' + k], HK, 1.14)
        g.add('hand' + k, hd, M('skin', SKIN, ink=SKINK), 2.8, .0036 / q)
        g.add('cuff' + k, sweep(np.array([w - uf * .035, w - uf * .02, w + uf * .0, w + uf * .012]), np.array([.070, .080, .080, .070]), np.array([.070, .080, .080, .070]) * .95, R[:, 2], 'round', 40), M('gold', GOLD, ink=INK, hi='#fff7cf', hi_t=.95), 2.6)
        # puff sleeve with rolled cuff
        pf = U(.05, ell(sh - ue * .01, (.185, .180, .180), frame(ue, Rb[:, 2])), limb(sh, sh + ue * .16, [.170, .160]))

        def pleat(P, sh=sh, ue=ue):
            z = P - sh
            fr = frame(ue, v(.1, .2, 1))
            y = z @ fr
            an = np.arctan2(y[:, 1], y[:, 2])
            return .010 * np.abs(np.sin(an * 5)) ** .5 * np.clip((y[:, 0] + .06) / .12, 0, 1) - .006
        pf = bump(pf, pleat)
        pf = inter(pf, plane(sh + ue * .165, ue))
        g.add('puff' + k, pf, M('indi', INDI, ink=INK), 3.4, .0062 / q)
        roll = torus(sh + ue * .172, ue, .128, .030)
        g.add('roll' + k, roll, M('gold', GOLD, ink=INK, hi='#fff7cf', hi_t=.95), 2.8, .005 / q)
        g.anchors['hand' + k] = W((.08, 0, 0))

    # ---------------- legs and clogs
    for s, k in ((-1, 'R'), (1, 'L')):
        hp = B((0, s * .185, -.20))
        kn, an = ik(hp, p['f' + k], .33, .31, p['k' + k])
        Rf = frame(p['t' + k], p['u' + k])
        u2 = unit(an - kn)
        leg = U(.05, limb(hp, kn, [.175, .168, .135]), limb(kn, an, [.135, .150, .130, .092]))
        # knees stay under the skirt of the bell
        def room(P):
            z = (P - c) @ Rb
            return np.minimum(np.hypot(z[:, 0], z[:, 1]) - np.interp(z[:, 2], [-.44, -.33, -.16, .05, .25], [.55, .485, .415, .37, .33]), np.maximum(z[:, 2] + .44, -.5) if False else np.where(z[:, 2] < -.445, -.2, 1.0))
        leg = inter(leg, Node(room, v(-9, -9, -9), v(9, 9, 9)), .0001)
        g.add('leg' + k, leg, M('night', INDI, ink=INK), 3.4, .0065 / q)
        X = lambda a: an + Rf @ (A(a, float) * 1.12)
        boot = U(.05, ell(X((-.03, 0, -.03)), A((.088, .082, .088)) * 1.12, Rf), ell(X((.085, 0, -.035)), A((.135, .098, .082)) * 1.12, Rf), limb(X((0, 0, -.02)), an - u2 * .10, [.095, .108]))
        boot = inter(boot, plane(an - u2 * .085, -u2))
        boot = inter(boot, plane(X((0, 0, -.085)), -Rf[:, 2]))
        sole = inter(inter(off(U(.05, ell(X((-.03, 0, -.03)), A((.090, .084, .100)) * 1.12, Rf), ell(X((.085, 0, -.035)), A((.137, .100, .100)) * 1.12, Rf)), .006), plane(X((0, 0, -.080)), Rf[:, 2])), plane(X((0, 0, -.118)), -Rf[:, 2]))
        toe = lambda P, an=an, Rf=Rf: ((P - an) @ Rf[:, 0]) - .3 * ((P - an) @ Rf[:, 2])
        rim = lambda P, an=an, u2=u2: -((P - an + u2 * .085) @ u2)
        g.add('boot' + k, boot, M('boot', NIGHT, zones=[('toe', .140, GOLD, .004), ('rim', -.026, TEAL, .004)], ink=INK, hi='#fff2c0', hi_t=.965), 3.4, .0056 / q, attrs={'toe': toe, 'rim': rim})
        g.add('sole' + k, sole, M('iron', IRON, ink=INK), 3.0, .0056 / q)
        g.anchors['foot' + k] = X((.05, 0, -.10))

    # ---------------- the clapper
    LF, LB = 1.02, .36
    a, b = club0 - cdir * LB, club0 + cdir * LF
    g.add('shaft', sweep(np.linspace(a, b, 40), np.interp(np.linspace(0, 1, 40), [0, .55, 1], [.030, .036, .054]), np.interp(np.linspace(0, 1, 40), [0, .55, 1], [.030, .036, .054]), v(.1, .3, 1), 'round', 24), M('iron', IRON, ink=INK, hi='#d9e0ff', hi_t=.94), 3.0)
    # grip rope
    hs = []
    ts = np.linspace(-.30, .16, 200)
    fr = frame(cdir, (.1, .3, 1))
    for i in range(2):
        ph = ts / .075 * np.pi + i * np.pi
        C_ = club0 + ts[:, None] * cdir + (np.cos(ph)[:, None] * fr[:, 1] + np.sin(ph)[:, None] * fr[:, 2]) * .030
        g.add('grip%d' % i, sweep(C_, .0215, .0165, v(0, 0, 1), 'round', 10), M('grip%d' % i, (CREAM, INDI)[i], ink=INK), 2.0)
    bc = b + cdir * .10
    Rk = np.stack([fr[:, 1], fr[:, 2], cdir], 1)
    pr = spline([(.052, -.19), (.070, -.15), (.120, -.105), (.172, -.045), (.190, .02), (.172, .085), (.120, .135), (.075, .158), (.066, .19), (.080, .215), (.066, .245), (.004, .258)], 90)
    ball = lathe(pr, bc, Rk, 72)
    g.add('ball', ball, M('ball', IRON, zones=[('w', -.022, GOLD, .005), ('w', .040, IRON, .005), ('w', .158, GOLD, .005)], ink=INK, hi='#eef2ff', hi_t=.962), 3.8)
    g.add('ring', torus(a - cdir * .035, fr[:, 1], .045, .014), M('gold', GOLD, ink=INK, hi='#fff7cf', hi_t=.95), 2.4, .004 / q)
    g.anchors.update(ball=bc, balltip=b + cdir * .36, clubgrip=club0, clubend=a)

    # ---------------- coil of bell rope around the neck
    for lv, (Rr, rr, z) in enumerate(((.236, .080, .475), (.196, .062, .575))):
        an = np.linspace(0, 2 * np.pi, 260) + np.pi
        C_ = np.stack([Rr * np.cos(an), Rr * np.sin(an) * 1.1, np.full_like(an, z)], 1)
        for i in range(3):
            ph = an * (6 - lv) + i * 2 * np.pi / 3
            rad = np.stack([np.cos(an), np.sin(an), 0 * an], 1)
            O = C_ + (rad * np.cos(ph)[:, None] + v(0, 0, 1) * np.sin(ph)[:, None]) * rr * .55
            g.add('coil%d%d' % (lv, i), sweep(c + O @ Rb.T, rr * .60, rr * .60, Rb[:, 2], 'round', 14), M('coil%d' % i, (INDI, CREAM, INDI)[i], ink=INK), 2.8)

    head(g, p, B, Rb, Rh, q)
    g.anchors.update(hip=c, lip=B((.6, 0, -.42)), crown=B((0, 0, .5)))
    return g


def head(g, p, B, Rb, Rh, q):
    nk = B((.035, 0, .69))
    hc = nk + unit(Rb[:, 2] + Rh[:, 2]) * .165 + Rh @ v(.035, 0, 0)
    H = lambda x: hc + Rh @ (np.asarray(x, float) * HS)
    E = lambda c, r, R=None: ell(H(c), np.asarray(r) * HS, Rh if R is None else Rh @ R)
    L = lambda P: (P - hc) @ Rh / HS
    skull = E((-.012, 0, .030), (.102, .096, .092))
    face = U(.05 * HS, skull, E((.018, 0, -.030), (.080, .086, .076)), limb(H((.028, 0, -.058)), H((.058, 0, -.088)), np.array([.066, .046]) * HS, Rh[:, 1], 1.18))
    face = U(.03 * HS, face, E((.046, -.046, -.036), (.044, .038, .032)), E((.046, .046, -.036), (.044, .038, .032)), E((.078, 0, -.098), (.022, .026, .018)))
    face = U(.02 * HS, face, limb(nk - Rb[:, 2] * .05, H((-.01, 0, -.06)), [.115, .105]))
    for s in (-1, 1):
        face = cut(face, E((.118, s * .042, .006), (.024, .026, .020)), .026 * HS)
    face = U(.010 * HS, face, limb(H((.092, 0, .002)), H((.112, 0, -.018)), np.array([.009, .012]) * HS), E((.116, 0, -.024), (.019, .021, .017)), E((.104, -.016, -.027), (.012, .011, .011)), E((.104, .016, -.027), (.012, .011, .011)))
    ears = [U(.01, E((-.010, s * .097, -.012), (.022, .010, .030), rot(s * 22, -10, 0)), E((-.010, s * .088, -.02), (.014, .012, .02))) for s in (-1, 1)]
    at = dict(fx=lambda P: L(P)[:, 1], fy=lambda P: L(P)[:, 2], fm=lambda P: np.minimum(L(P)[:, 0] - .012, .05))
    ov = (img('bourdon-' + p['face']), 'fx', 'fy', (1 / .24, 1 / .24, .5, .5), 'fm')
    m = mesh(U(.012, face, *ears), .0030 * HS / q, at)
    egg = m['P'] - (hc + Rh @ (v(-.03, 0, -.012) * HS))
    egg = egg / np.linalg.norm(egg, axis=1, keepdims=True)
    lp = L(m['P'])
    nose = np.clip((np.linalg.norm(lp - v(.112, 0, -.020), axis=1) - .022) / .012, 0, 1)
    w = (np.clip((lp[:, 0] - .02) / .05, 0, 1) * np.clip((lp[:, 2] + .115) / .03, 0, 1) * .85 * nose)[:, None]
    N = m['N'] * (1 - w) + egg * w
    m['N'] = N / np.linalg.norm(N, axis=1, keepdims=True)
    g.add('head', m, lambda: cel.cel('bo_face_' + p['face'], SKIN, ink=SKINK, overlay=ov, t1=.02), 3.0)

    # hair: a swept-up dome that echoes the crown of a bell
    dome = U(.05 * HS, off(skull, .014 * HS), E((-.018, 0, .098), (.112, .118, .068)))
    dome = cut(dome, box(H((.105, 0, -.036)), np.array([.075, .15, .098]) * HS, Rh @ rot(0, -20, 0), .02), .012)
    dome = inter(dome, plane(H((0, 0, -.052)), Rh @ v(.5, 0, -1)), .01)

    def groove(P):
        z = L(P) - v(-.03, 0, .10)
        a = np.arctan2(z[:, 1], z[:, 0])
        return -.006 * np.abs(np.sin(a * 6.5 + .4)) ** .55 * np.clip((np.hypot(z[:, 0], z[:, 1]) - .03) / .05, 0, 1)
    hm = lambda: cel.cel('bo_hair', HAIR, ink='#2c2266', hi='#ffffff', hi_t=.975)
    g.add('dome', bump(dome, groove), hm, 3.0, .0040 * HS / q)
    ax = unit(v(-.22, 0, 1))
    k0 = v(-.035, 0, .165)
    bun = U(.012 * HS, E(k0 + ax * .052, (.078, .082, .066), rot(0, -12, 0)))

    def swirl(P):
        z = L(P) - (k0 + ax * .052)
        a = np.arctan2(z[:, 1], z[:, 0])
        h = z @ ax
        return -.007 * np.abs(np.sin(a * 2 + h * 42)) ** .5
    g.add('bun', bump(bun, swirl), hm, 3.0, .0040 * HS / q)
    # two great braid loops, like the cannons a bell hangs from
    LP = []
    for s in (-1, 1):
        t = np.linspace(-.42 * np.pi, 1.28 * np.pi, 90)
        cx = np.stack([0 * t - .045 - .02 * np.sin(t), s * (.104 + .078 * np.cos(t)), .200 + .098 * np.sin(t)], 1)
        cw = hc + (cx * HS) @ Rh.T
        T, S, Nn = frames(cw, Rh[:, 0])
        for i in range(2):
            ph = np.linspace(0, 7.5 * np.pi, 90) + i * np.pi
            LP.append(sweep(cw + (S * np.cos(ph)[:, None] + Nn * np.sin(ph)[:, None]) * .0165 * HS, .0215 * HS, .0215 * HS, Rh[:, 0], 'round', 12))
    g.add('loops', merge(LP), hm, 2.8)
    g.add('band', torus(H(k0 + ax * .004), Rh @ ax, .064 * HS, .013 * HS), M('gold', GOLD, ink=INK, hi='#fff7cf', hi_t=.95), 2.6, .0042 / q)
    LK = []

    def lk(pts, w, th=.013, **k):
        P_ = [H(x) for x in pts]
        LK.append(lock(P_, w * HS, th * HS, unit(P_[len(P_) // 2] - H((-.02, 0, .02))), **k))
    for i, a in enumerate(np.linspace(-68, 68, 7)):
        r = np.radians(a)
        y, x = np.sin(r), np.cos(r)
        lk([(-.012 + .090 * x, .100 * y, .040 + .016 * x), (-.008 + .122 * x, .126 * y, .088), (-.018 + .112 * x, .120 * y, .138), (-.034 + .060 * x, .066 * y, .172)], .036, .016, base=.35, peak=.45)
    lk([(.060, .030, .145), (.124, .044, .118), (.134, .076, .064), (.096, .106, .020), (.104, .116, -.020)], .020)
    for s in (-1, 1):
        lk([(.010, s * .098, .050), (.030, s * .116, .010), (.022, s * .118, -.040), (.044, s * .104, -.078)], .017)
        lk([(-.040, s * .092, .040), (-.062, s * .112, -.005), (-.066, s * .116, -.045), (-.096, s * .130, -.062)], .022)
    g.add('locks', merge(LK), hm, 2.6)
    # tuning-fork hairpin
    fo, fa, fb = v(-.02, -.030, .296), unit(v(0, -.5, .87)), unit(v(0, .87, .5))
    U_ = [fo + fa * .185 + fb * .034, fo + fa * .06 + fb * .034, fo + fa * .022 + fb * .024, fo + fa * .008, fo + fa * .022 - fb * .024, fo + fa * .06 - fb * .034, fo + fa * .185 - fb * .034]
    pin = [sweep(spline([H(x) for x in U_], 90), .0105 * HS, .0105 * HS, Rh[:, 0], 'round', 12),
           sweep(np.array([H(fo + fa * .008), H(fo - fa * .20)]), .0105 * HS, .0105 * HS, Rh[:, 0], 'round', 12)]
    g.add('pin', merge(pin), M('gold', GOLD, ink=INK, hi='#fff7cf', hi_t=.95), 2.2)
    # bell earrings
    for s in (-1, 1):
        e0 = H((-.004, s * .104, -.046))
        pr = np.array([(.002, .0), (.008, -.002), (.012, -.012), (.014, -.024), (.021, -.034), (.021, -.038), (.002, -.038)]) * HS
        pr = np.vstack([np.linspace(pr[i], pr[i + 1], 5)[:-1] for i in range(len(pr) - 1)] + [pr[-1:]])
        g.add('ear%d' % s, lathe(pr, e0, np.eye(3), 24), M('gold', GOLD, ink=INK, hi='#fff7cf', hi_t=.95), 2.0)
    g.anchors.update(head=hc, face=H((.1, 0, 0)), top=H((-.05, 0, .3)))
