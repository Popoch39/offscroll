"""IZZI QUICKMATCH - fighter A. build(pose) returns a Fig facing +x."""
import bpy
import os
import numpy as np
from sdf import *
from fig import *
import cel

HERE = os.path.dirname(os.path.abspath(__file__))
SKIN = ('#c9824f', '#8f4448', '#6b2f42')
YEL = ('#ffc81e', '#ef7f1a', '#c2541c')
RED = ('#f0303c', '#a3123f', '#74103c')
CREAM = ('#fff3d9', '#d9a99a', '#b57d86')
PLUM = ('#4a2466', '#2c1348', '#210d38')
HAIR = ('#ef2a5a', '#a01050', '#720c46')
BRASS = ('#ffd75a', '#c9761f', '#8a4120')
INK = '#1d0a26'
SKINK = '#3a1020'


def M(name, *a, **k):
    return lambda: cel.cel('iz_' + name, *a, **k)


def face_img(expr):
    p = os.path.join(HERE, 'faces', 'izzi-%s.png' % expr)
    return bpy.data.images.load(p, check_existing=True)


DEF = dict(
    hip=(0, 0, .86), pel=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0), spine=(0, 0),
    hR=(.2, -.3, .8), hL=(.2, .3, .8), eR=(-1, -.5, -.3), eL=(-1, .5, -.3),
    fR=(0, -.1, .1), fL=(0, .1, .1), kR=(1, -.2, 0), kL=(1, .2, 0),
    tR=(1, -.15, 0), tL=(1, .15, 0), uR=(0, 0, 1), uL=(0, 0, 1),
    handR='fist', handL='fist', dR=None, dL=None, bR=(0, -.3, 1), bL=(0, .3, 1),
    fuse=[(-.3, 0, .1), (-.6, 0, -.1), (-.8, 0, .1)], wind=(-1, 0, .1), face='grin', gaze=0, fine=1.0,
)
HS = 1.24


def build(pose):
    p = {**DEF, **pose}
    g = Fig()
    q = p['fine']
    A = np.asarray
    hip = A(p['hip'], float)
    Rp, Rc, Rh = rot(*p['pel']), rot(*p['chest']), rot(*p['head'])
    mid = unit(Rp[:, 2] + Rc[:, 2])
    waist = hip + Rp @ v(0, 0, .105)
    chest = waist + mid * .145 + Rc @ v(p['spine'][0], p['spine'][1], 0)
    neck0 = chest + Rc @ v(-.012, 0, .125)
    nd = unit(Rc[:, 2] + .8 * Rh[:, 2] + .25 * Rh[:, 0])
    hc = neck0 + nd * .075 + Rh @ v(.018, 0, .118)
    H = lambda x: hc + Rh @ (A(x, float) * HS)
    C = lambda x: chest + Rc @ A(x, float)
    B = lambda x: hip + Rp @ A(x, float)
    arms, legs = {}, {}
    for s, k in ((-1, 'R'), (1, 'L')):
        sh = C((-.005, s * .142, .075))
        tgt = A(p['h' + k], float)
        # let the shoulder follow the hand a little so raised arms do not look dislocated
        d = unit(tgt - sh)
        sh = sh + d * .022 + Rc[:, 2] * max(0, d @ Rc[:, 2]) * .025
        e, w = ik(sh, tgt, .245, .235, p['e' + k])
        fd = unit(w - e) if p['d' + k] is None else unit(p['d' + k])
        arms[k] = (s, sh, e, w, frame(fd, p['b' + k]))
        hp = B((0, s * .082, -.02))
        kn, an = ik(hp, p['f' + k], .425, .43, p['k' + k])
        legs[k] = (s, hp, kn, an, frame(p['t' + k], p['u' + k]))

    # ---------------- skin: torso, neck, arms
    ty = Rc[:, 1]
    torso = U(.05,
              ell(C((.0, 0, .02)), (.092, .122, .125), Rc),
              limb(C((-.01, 0, -.06)), B((0, 0, .06)), [.082, .070, .080], ty, 1.22),
              ell(B((-.005, 0, .0)), (.092, .125, .085), Rp),
              limb(C((-.01, -.10, .085)), C((-.01, .10, .085)), [.045, .055, .045]),
              limb(neck0 - nd * .03, H((-.012, 0, -.05)), [.046, .039, .040]))
    nodes = [torso]
    for k, (s, sh, e, w, R) in arms.items():
        nodes.append(U(.02, limb(sh, e, [.047, .043, .035]), limb(e, w, [.035, .039, .031, .024], R[:, 2], .9)))
    skin = U(.03, *nodes)
    g.add('skin', skin, M('skin', SKIN, ink=SKINK), 2.6, .005 / q)
    # navel and midriff ink accents are left to the light

    # ---------------- hands with fingerless gloves
    for k, (s, sh, e, w, R) in arms.items():
        hd, tips, W = hand(w, R, -s, p['hand' + k], 1.22, 1.06)
        g.add('hand' + k, hd, M('skin', SKIN, ink=SKINK), 2.4, .0028 / q)
        gl = inter(off(hand(w, R, -s, p['hand' + k], 1.22, 1.06)[0], .0045), plane(W((.108, 0, 0)), R[:, 0]))
        gl = inter(gl, plane(W((-.03, 0, 0)), -R[:, 0]))
        wr = lambda P, w=w, R=R: -(P - w) @ R[:, 0] - .004
        g.add('glove' + k, gl, M('glove', PLUM, zones=[('wr', 0, RED, .0022)], ink=INK), 2.2, .0032 / q, attrs={'wr': wr})
        g.anchors['hand' + k] = w + R[:, 0] * .09
        if p.get('hold') == k:
            c_, d_ = W((.086, .034, -.052)), unit(p.get('holddir', (0, .2, 1)))
            p['_pinch'] = [c_ - d_ * .10, c_ + d_ * .02, c_ + d_ * .20]

    # ---------------- legs: skin above, cream match-stick stockings below
    for k, (s, hp, kn, an, Rf) in legs.items():
        u1, u2 = unit(kn - hp), unit(an - kn)
        fw = unit(np.cross(np.cross(u1, u2), u1)) if np.linalg.norm(np.cross(u1, u2)) > .08 else Rf[:, 0]
        back = unit(-(Rf[:, 0] - u2 * (Rf[:, 0] @ u2)) + 1e-6)
        leg = U(.03, limb(hp, kn, [.086, .084, .070, .054, .050]),
                limb(kn, an, [.050, .053, .050, .040, .034]),
                ell(kn + u2 * .13 + back * .016, (.045, .043, .10), frame(back, u2)),
                ell(kn - back * .008, .049))

        def along(P, hp=hp, kn=kn, an=an, u1=u1, u2=u2):
            t1, t2 = np.clip((P - hp) @ u1, 0, .425), np.clip((P - kn) @ u2, 0, .43)
            d1 = np.linalg.norm(P - hp - t1[:, None] * u1, axis=1)
            d2 = np.linalg.norm(P - kn - t2[:, None] * u2, axis=1)
            return np.where(d1 < d2, (P - hp) @ u1, .425 + (P - kn) @ u2)
        g.add('leg' + k, leg, M('leg', SKIN, zones=[('al', .222, RED, .003), ('al', .256, CREAM, .0025)], ink=INK, rim=False), 2.8, .005 / q, attrs={'al': along})
        g.anchors['knee' + k] = kn

        # boots
        X = lambda a, an=an, Rf=Rf: an + Rf @ (A(a, float) * 1.16)
        fx, fy, fz = Rf[:, 0], Rf[:, 1], Rf[:, 2]
        foot = U(.03, ell(X((-.028, 0, -.038)), A((.046, .040, .046)) * 1.16, Rf),
                 limb(X((-.01, 0, -.012)), X((.105, 0, -.047)), A((.047, .046, .040)) * 1.16, fy, 1.05),
                 ell(X((.115, 0, -.047)), A((.062, .050, .036)) * 1.16, Rf))
        toe = limb(X((.12, 0, -.048)), X((.222, 0, -.022)), A((.044, .034, .007)) * 1.16, fy, .95)
        foot = U(.028, foot, toe)
        shaft = limb(an + fz * -.01, an - u2 * .235, [.050, .050, .066, .092])
        top = an - u2 * .200
        tn = unit(-u2 * 1.0 + back * .75)
        shaft = inter(shaft, plane(top, tn))
        hole = limb(an - u2 * .16, an - u2 * .30, [.045, .100])
        shaft = cut(shaft, hole)
        boot = U(.02, foot, shaft)
        boot = inter(boot, plane(X((0, 0, -.078)), -fz))

        def cuff(P, top=top, tn=tn):
            return (P - top) @ tn
        toecap = lambda P, an=an, fx=fx, fz=fz: (P - an) @ unit(fx - .35 * fz)
        g.add('boot' + k, boot, M('boot', RED, zones=[('cf', -.022, YEL, .003), ('toe', .196, BRASS, .003)], ink=INK, hi='#ff8f8a', hi_t=.955), 3.2, .0042 / q,
              attrs={'cf': cuff, 'toe': toecap})

        # shoe-print outline extruded into a sole and a heel block
        def prt(P, an=an, Rf=Rf):
            z = (P - an) @ Rf / 1.16
            t = np.clip((z[:, 0] + .036) / .246, 0, 1)
            r = np.interp(t, [0, .22, .5, .62, .85, 1], [.044, .036, .050, .049, .022, .004])
            return (np.hypot(z[:, 0] + .036 - t * .238, z[:, 1]) - r) * 1.16 * .9
        big = Node(prt, an - .3, an + .3)
        # the sole curls up with the toe
        curl = lambda P, an=an, fx=fx, fz=fz: P - (np.maximum(((P - an) @ fx) / 1.16 - .105, 0) ** 2 * 3.1 * 1.16)[:, None] * fz
        sole = inter(inter(big, plane(X((0, 0, -.073)), fz)), plane(X((0, 0, -.094)), -fz))
        sole = warp(Node(sole.f, sole.lo, sole.hi), curl)
        heel = inter(inter(inter(big, plane(X((0, 0, -.085)), fz)), plane(X((0, 0, -.120)), -fz)), plane(X((-.004, 0, 0)), fx - .25 * fz))
        sole = U(0, sole, heel)
        def tread(P, an=an, Rf=Rf):
            z = (curl(P) - an) @ Rf / 1.16
            a_ = np.arctan2(z[:, 1], z[:, 0] - .072)
            tri = np.abs(((a_ / (2 * np.pi) * 8) % 1) * 2 - 1)
            star = (.016 + .032 * tri) - np.hypot(z[:, 0] - .072, z[:, 1])
            heel = .024 - np.hypot(z[:, 0] + .036, z[:, 1])
            return np.where(z[:, 2] < -.090, np.maximum(star, heel), -1)
        g.add('sole' + k, sole, M('sole', PLUM, zones=[('trd', 0, YEL, .0022)], ink=INK, rim=False), 3.0, .0042 / q, attrs={'trd': tread})
        g.anchors['foot' + k] = X((.10, 0, -.05))
        g.anchors['heel' + k] = X((-.03, 0, -.10))
        g.anchors['toe' + k] = X((.2, 0, -.03))

    # ---------------- top, shorts, sash
    top = off(U(.05, ell(C((.004, 0, .02)), (.097, .124, .125), Rc), limb(C((-.01, 0, -.06)), B((0, 0, .06)), [.084, .072, .080], ty, 1.22),
                ell(C((.042, -.044, .008)), (.042, .048, .046), Rc), ell(C((.042, .044, .008)), (.042, .048, .046), Rc)), .005)
    top = inter(inter(top, plane(C((0, 0, .085)), Rc @ v(-.25, 0, 1))), plane(C((0, 0, -.062)), Rc @ v(.2, 0, -1)))
    g.add('top', top, M('top', PLUM, zones=[('b', 0, RED, .0025)], ink=INK), 2.4, .0045 / q, attrs={'b': lambda P: -((P - C((0, 0, -.044))) @ (Rc @ v(-.2, 0, 1)))})

    pel = ell(B((-.006, 0, .0)), (.112, .140, .098), Rp)
    sl, planes = [pel], {}
    for k, (s, hp, kn, an, Rf) in legs.items():
        u1 = unit(kn - hp)
        hem = hp + u1 * .175
        out = unit(Rp[:, 1] * s + Rp[:, 0] * .15)
        n = unit(u1 + out * .42 * -1)
        L = limb(hp - u1 * .01, hp + u1 * .27, [.104, .112, .136, .158])
        hole = limb(hp + u1 * .10, hp + u1 * .30, [.085, .150])
        planes[k] = (hem, n, L)
        sl.append(inter(cut(L, hole), plane(hem, n)))
    shorts = U(.022, *sl)

    def hemd(P):
        a, b = planes['R'], planes['L']
        return np.where(a[2](P) < b[2](P), (P - a[0]) @ a[1], (P - b[0]) @ b[1])
    g.add('shorts', shorts, M('shorts', PLUM, zones=[('hem', -.020, YEL, .003)], ink=INK), 3.0, .0045 / q, attrs={'hem': hemd})

    sash = off(U(.05, limb(C((-.01, 0, -.06)), B((0, 0, .06)), [.082, .070, .080], ty, 1.22), ell(B((-.005, 0, .0)), (.096, .128, .085), Rp)), .020)
    sash = inter(inter(sash, plane(B((0, 0, .098)), Rp @ v(.12, .10, 1))), plane(B((0, 0, .040)), Rp @ v(-.1, -.14, -1)))
    g.add('sash', sash, M('sash', RED, ink=INK), 2.6, .0042 / q)
    wd = A(p['wind'], float)
    kn0 = B((-.075, .118, .070))
    g.add('knot', U(.01, ell(kn0, (.030, .026, .034), Rp), ell(kn0 + Rp @ v(-.01, .012, .034), (.020, .012, .034), Rp @ rot(0, 25, -30)), ell(kn0 + Rp @ v(-.02, .008, -.03), (.018, .012, .03), Rp @ rot(0, -30, -20))),
          M('sash', RED, ink=INK), 2.4, .0036 / q)
    for i, (L, dz, w0) in enumerate(((.46, 0, .026), (.34, .07, .022))):
        side = unit(np.cross(wd, (0, 0, 1)) + 1e-6)
        pts = [kn0, kn0 + unit(wd) * L * .3 + v(0, 0, -.05 - dz), kn0 + unit(wd) * L * .65 + v(0, 0, .02 - dz * 1.4) + side * .03, kn0 + unit(wd) * L + v(0, 0, -.05 - dz * 1.6)]
        g.add('tail%d' % i, ribbon(pts, w0, w0 * 1.6, side + v(0, 0, .5), point=.18, twist=40), M('sash', RED, ink=INK), 2.4)

    # ---------------- firecracker string on the right hip
    cr, cc = [], []
    c0 = B((.045, -.150, .060))
    dn = unit(v(0, 0, -1) + wd * .35)
    sd = Rp[:, 0]
    pts = spline([c0, c0 + dn * .10 + Rp @ v(.0, -.040, 0), c0 + dn * .25 + Rp @ v(0, -.052, 0)], 6)
    for i, c in enumerate(pts[:-1] + np.diff(pts, axis=0) * .5):
        for sg in (-1, 1):
            d = unit(sd * sg * .75 + dn * .8)
            a = c + d * .006
            cr.append(sweep(np.array([a, a + d * .042]), .0115, .0115, v(0, 1, .1), 'round', 14))
            cc.append(sweep(np.array([a + d * .040, a + d * .050]), .0122, .0122, v(0, 1, .1), 'round', 14))
    g.add('crackers', merge(cr), M('sash', RED, ink=INK), 1.7)
    g.add('crackcaps', merge(cc), M('cream', CREAM, ink=INK), 1.4)

    # ---------------- jacket: cropped, knife-sharp sleeves
    body = U(.03, ell(C((.002, 0, .012)), (.124, .150, .140), Rc), limb(C((-.012, 0, .02)), C((-.012, 0, -.16)), [.118, .132, .150], ty, 1.18),
             limb(C((-.008, -.125, .078)), C((-.008, .125, .078)), [.062, .066, .062]))
    inn = U(.03, ell(C((.002, 0, .012)), (.112, .138, .128), Rc), limb(C((-.012, 0, .02)), C((-.012, 0, -.16)), [.106, .120, .139], ty, 1.18))
    sn, sinfo = [], []
    for k, (s, sh, e, w, R) in arms.items():
        ue, uf = unit(e - sh), unit(w - e)
        sn.append(U(.03, limb(sh, e, [.064, .062, .066]), limb(e, e + uf * .19, [.066, .088, .122])))
        dn_ = unit(-R[:, 2] * .0 + unit(np.cross(np.cross(uf, ue), uf) * -1 + 1e-6))
        sinfo.append((sh, ue, e, uf, e + uf * .118, unit(uf + .62 * dn_)))
    jac = U(.035, body, *sn)
    holes = [U(.01, limb(i[2] - i[1] * .02, i[2] + i[3] * .22, [.040, .062, .122])) for i in sinfo]
    jac = cut(cut(jac, inn), U(0, *holes))
    for sh, ue, e, uf, hp_, hn in sinfo:
        near = lambda P, e=e, uf=uf: np.linalg.norm(P - e - np.clip((P - e) @ uf, 0, .3)[:, None] * uf, axis=1)
        # cut the cuff only around its own forearm
        cp = Node(lambda P, hp_=hp_, hn=hn, near=near: np.maximum(-(P - hp_) @ hn, near(P) - .17), v(-9, -9, -9), v(9, 9, 9))
        jac = cut(jac, cp)
    jac = inter(jac, plane(C((0, 0, -.052)), Rc @ v(-.42, 0, -1)))
    # open front, V shaped
    wedge = box(C((.13, 0, .02)), (.10, .040, .30), Rc @ rot(0, 0, 0), 0, (2, .55))
    wedge = box(C((.14, .0, -.01)), (.12, .052, .20), Rc @ rot(180, 180, 0), 0, (2, .45))
    jac = cut(jac, wedge)

    def lining(P):
        a = np.abs(np.minimum(inn(P), np.minimum(holes[0](P), holes[1](P))))
        return .004 - a

    def trim(P):
        d = (P - C((0, 0, -.052))) @ unit(Rc @ v(-.42, 0, -1))
        d = np.where(body(P) < .012, d, -1)
        for (sh, ue, e, uf, hp_, hn), n_ in zip(sinfo, sn):
            t = (P - hp_) @ hn
            nr = np.linalg.norm(P - e - np.clip((P - e) @ uf, 0, .3)[:, None] * uf, axis=1)
            d = np.where((nr < .16) & (n_(P) < .01), np.maximum(d, t), d)
        return d
    def burst(P):
        d = np.full(len(P), -1.0)
        for (sh, ue, e, uf, hp_, hn), sd_ in zip(sinfo, (-1, 1)):
            o = unit(Rc[:, 1] * sd_ * .7 + Rc[:, 0] * .75 + Rc[:, 2] * .1)
            o = unit(o - ue * (o @ ue))
            z = P - (sh + ue * .10 + o * .06)
            fr = frame(ue, o)
            y = z @ fr
            an = np.arctan2(y[:, 1], y[:, 0])
            tri = np.abs(((an / (2 * np.pi) * 9) % 1) * 2 - 1)
            r = np.hypot(y[:, 0], y[:, 1])
            d = np.where((y[:, 2] > -.03) & (r < .09), (.030 + .034 * tri) - r, d)
        return d
    g.add('jacket', jac, M('jacket', YEL, zones=[('bu', 0, RED, .002), ('bu', .024, CREAM, 0), ('tr', -.017, PLUM, .002), ('ln', 0, RED, .0016)], ink=INK), 3.0, .0042 / q, attrs={'tr': trim, 'ln': lining, 'bu': burst})
    # collar
    cz = unit(Rc[:, 2] + .25 * Rh[:, 2])
    cR = frame(Rc[:, 0], cz)
    c0 = C((-.022, 0, .118))

    def col(P):
        z = (P - c0) @ cR
        r = np.sqrt((z[:, 0] / 1.0) ** 2 + z[:, 1] ** 2)
        return (np.abs(r - (.066 + .62 * z[:, 2] + 2.2 * np.maximum(z[:, 2], 0) ** 2)) - .0065) * .8
    colr = Node(col, c0 - .17, c0 + .17)
    colr = inter(colr, Node(lambda P: ((P - c0) @ cR)[:, 2] - (.085 - .16 * ((P - c0) @ cR)[:, 0]) * 1.0, c0 - .17, c0 + .17))
    colr = inter(colr, plane(c0 - cz * .012, -cz))
    colr = cut(colr, box(c0 + cR @ v(.14, 0, .05), (.13, .045, .16), cR @ rot(180, 180, 0), 0, (2, -.35)))
    g.add('collar', colr, M('collar', YEL, zones=[('ln', 0, RED, .0016)], ink=INK), 2.8, .0038 / q,
          attrs={'ln': lambda P: -(np.sqrt(((P - c0) @ cR)[:, 0] ** 2 + ((P - c0) @ cR)[:, 1] ** 2) - (.066 + .62 * ((P - c0) @ cR)[:, 2] + 2.2 * np.maximum(((P - c0) @ cR)[:, 2], 0) ** 2))})

    head(g, p, H, Rh, hc, q, wd)
    g.anchors.update(hip=hip, chest=chest, head=hc, face=H((.1, 0, 0)))
    return g


def head(g, p, H, Rh, hc, q, wd):
    E = lambda c, r, R=None: ell(H(c), np.asarray(r) * HS, Rh if R is None else Rh @ R)
    skull = E((-.012, 0, .036), (.104, .092, .098))
    face = U(.045 * HS, skull, E((.022, 0, -.020), (.074, .078, .078)), limb(H((.030, 0, -.040)), H((.064, 0, -.106)), np.array([.058, .037, .013]) * HS))
    face = U(.03 * HS, face, E((.036, -.034, -.030), (.042, .036, .034)), E((.036, .034, -.030), (.042, .036, .034)))
    for s in (-1, 1):
        face = cut(face, E((.112, s * .040, .002), (.022, .026, .022)), .024 * HS)
    face = U(.014 * HS, face, limb(H((.088, 0, -.006)), H((.111, 0, -.030)), np.array([.006, .0075]) * HS))
    ears = [U(.01, E((-.012, s * .090, -.012), (.022, .009, .031), rot(s * 22, -14, 0)), E((-.010, s * .084, -.02), (.014, .01, .02))) for s in (-1, 1)]
    L = lambda P: (P - hc) @ Rh / HS
    at = dict(fx=lambda P: L(P)[:, 1], fy=lambda P: L(P)[:, 2], fm=lambda P: np.minimum(L(P)[:, 0] - .012, .05))
    ov = (face_img(p['face']), 'fx', 'fy', (1 / .24, 1 / .24, .5, .5), 'fm')
    m = mesh(U(.012, face, *ears), .0028 * HS / q, at)
    # clean anime shading: bend the face normals towards a simple egg
    egg = m['P'] - (hc + Rh @ (v(-.035, 0, -.005) * HS))
    egg = egg / np.linalg.norm(egg, axis=1, keepdims=True)
    lp = L(m['P'])
    w = np.clip((lp[:, 0] - .02) / .05, 0, 1)[:, None] * np.clip((lp[:, 2] + .125) / .03, 0, 1)[:, None] * .85
    N = m['N'] * (1 - w) + egg * w
    m['N'] = N / np.linalg.norm(N, axis=1, keepdims=True)
    g.add('head', m, lambda: cel.cel('iz_face_' + p['face'], SKIN, ink=SKINK, overlay=ov, t1=.02), 2.6)

    # brass ferrule that holds the fuse
    ax = unit(Rh @ v(-.62, 0, .80))
    f0 = H((-.070, 0, .105))
    fR = frame(np.cross(ax, Rh[:, 1]), ax)
    fR = np.stack([fR[:, 0], np.cross(ax, fR[:, 0]), ax], 1)
    prof = np.array([(.0, -.02), (.050, -.02), (.052, .002), (.044, .010), (.038, .030), (.036, .052), (.043, .056), (.043, .068), (.036, .072), (.0, .072)]) * HS
    pr = np.vstack([np.linspace(prof[i], prof[i + 1], 5)[:-1] for i in range(len(prof) - 1)] + [prof[-1:]])
    g.add('ferrule', lathe(pr, f0, fR, 48), M('brass', BRASS, ink=INK, hi='#fff6c8', hi_t=.93), 2.4)

    # hair cap, grooves radiating from the ferrule
    cap = off(skull, .013 * HS)
    line = inter(plane(H((.052, 0, .055)), Rh @ v(1, 0, -.55)), plane(H((.0, 0, -.045)), Rh @ v(.55, 0, -1)))
    cap = inter(cap, line, .01)

    def groove(P):
        z = (P - f0) @ fR
        a = np.arctan2(z[:, 1], z[:, 0])
        r = np.sqrt(z[:, 0] ** 2 + z[:, 1] ** 2)
        return -.0035 * np.abs(np.sin(a * 9)) ** .6 * np.clip((r - .05) / .06, 0, 1)
    g.add('cap', bump(cap, groove), M('hair', HAIR, ink='#3a0626', hi='#ff8fa0', hi_t=.965), 2.6, .0032 * HS / q)

    LK = []

    def lk(pts, w, th=.013, out=None, **k):
        P_ = [H(x) for x in pts]
        o = unit(P_[len(P_) // 2] - H((-.02, 0, .02))) if out is None else Rh @ v(*out)
        LK.append(lock(P_, w * HS, th * HS, o, **k))
    # swept fringe: a fan of blades from a parting over her right brow
    lk([(.050, -.030, .128), (.108, -.020, .108), (.128, .018, .062), (.112, .062, .012)], .030)
    lk([(.048, -.026, .130), (.098, .012, .114), (.112, .056, .070), (.076, .098, .008)], .030)
    lk([(.040, -.020, .132), (.074, .044, .118), (.066, .092, .066), (.020, .112, -.020)], .030)
    lk([(.054, -.036, .124), (.112, -.040, .100), (.124, -.036, .060), (.120, -.012, .030)], .021)
    lk([(.050, -.042, .124), (.096, -.066, .100), (.096, -.088, .052), (.074, -.098, -.006)], .026)
    # side blades
    lk([(.028, -.084, .070), (.040, -.104, .010), (.038, -.100, -.060), (.052, -.084, -.128)], .021)
    lk([(.020, .086, .070), (.030, .106, .010), (.026, .106, -.062), (.044, .092, -.142)], .023)
    # short spikes behind the ears and nape
    for s in (-1, 1):
        lk([(-.030, s * .088, .060), (-.044, s * .114, .015), (-.050, s * .132, -.035), (-.066, s * .186, -.062)], .030)
        lk([(-.060, s * .072, .050), (-.086, s * .094, .0), (-.096, s * .104, -.06), (-.124, s * .160, -.112)], .032)
        lk([(-.080, s * .030, .050), (-.112, s * .036, -.01), (-.120, s * .040, -.07), (-.168, s * .066, -.128)], .032)
        # rebel tufts breaking the crown
        lk([(-.010, s * .050, .120), (-.034, s * .080, .146), (-.070, s * .100, .150), (-.112, s * .116, .128)], .024, base=.9, peak=.1)
    lk([(.020, .012, .134), (.034, .030, .154), (.030, .056, .170), (.004, .092, .168)], .019, base=.8, peak=.1)
    g.add('locks', merge(LK), M('hair', HAIR, ink='#3a0626', hi='#ff8fa0', hi_t=.965), 2.5)

    # the fuse: crimson and cream strands twisted into a rope
    f1 = f0 + ax * .06 * HS
    pts = [f1, f1 + ax * .10] + [f1 + np.asarray(x, float) for x in p['fuse']]
    if p.get('hold'):
        pts = [f1, f1 + ax * .10] + [np.asarray(x, float) for x in p['fuse']] + list(p['_pinch'])
    n = 420
    C = spline(pts, n)
    T, S, N = frames(C, v(.2, .3, 1))
    Ln = np.linalg.norm(np.diff(C, axis=0), axis=1).sum()
    t = np.linspace(0, 1, n)
    rad = np.interp(t, [0, .06, .3, .8, 1], [.024, .034, .037, .030, .022])
    ph = np.linspace(0, Ln / .17 * 2 * np.pi, n)
    for i, mt in enumerate((('hair', HAIR), ('rope', CREAM), ('hair', HAIR), ('rope', CREAM)) if False else (('hair', HAIR), ('rope', CREAM), ('rope', CREAM))):
        a = ph + i * 2 * np.pi / 3
        off_ = (S * np.cos(a)[:, None] + N * np.sin(a)[:, None]) * (rad * .56)[:, None]
        sw = sweep(C + off_, rad * .60, rad * .60, v(0, 0, 1), 'round', 14)
        sw['attrs']['char'] = sw['attrs']['t']
        g.add('fuse%d' % i, sw, M('f' + mt[0], mt[1], zones=[('char', .972, ('#5a2a3a', '#3a1630', '#2a1028'), 0)], ink=INK), 2.4)
    g.anchors['spark'] = C[-1]
    g.anchors['spark_dir'] = C[-1] + T[-1] * .1
