"""The two figures of the vinyl-toy proposal, each a function of a pose.
World axes: +X is screen right (fighters face right), -Y is toward the camera, +Z is up.
's' vectors point to the figure's own left."""
from toykit import *

# palettes ------------------------------------------------------------------
A_COL = dict(skin="#E39F72", yellow="#FFC21A", cream="#FFF3DA", orange="#FF5A1F", teal="#0AA9A2",
             ink="#1C1524", lip="#E5203A", lid="#12B5C9", blush="#F2694F", clip="#2F6BFF")
B_COL = dict(plum="#5B3FA0", lilac="#B9A0E6", pink="#FF6F96", nail="#FFF0DC", cream="#F7EBD3",
             ink="#1C1524", wood="#D9964A", stripe="#FF6F96", blue="#3E7BD6")


def P(x, y=0, z=0):
    return V((x, y, z))


def bisected(name, r, plane_n, plane_d, M, mat, thick=.02, seg=48):
    """Part of an ellipsoid on the positive side of a plane given on the unit sphere."""
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=seg, v_segments=seg // 2, radius=1)
    n = V(plane_n).normalized()
    bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=n * plane_d, plane_no=n, clear_inner=True)
    me = bpy.data.meshes.new(name); bm.to_mesh(me); bm.free()
    for p in me.polygons:
        p.use_smooth = True
    me.materials.append(mat)
    me.transform(M @ Matrix.Diagonal((*r, 1)))
    ob = link(bpy.data.objects.new(name, me))
    s = ob.modifiers.new("sol", "SOLIDIFY"); s.thickness = thick; s.offset = 0
    return ob


def head_matrix(c, look, up, scale=1):
    """Local -Y looks along 'look'."""
    l = V(look).normalized(); u = V(up)
    z = (u - l * u.dot(l)).normalized()
    y = -l
    x = y.cross(z)
    return Matrix.Translation(V(c)) @ Matrix((x, y, z)).transposed().to_4x4() @ Matrix.Diagonal((scale, scale, scale, 1))


def eye(M, c, nrm, r, gaze, upper, lower, tilt, side, cols, lash=True, iris="#0B6E7A"):
    """Glossy ball eye with a painted, moulded lid. upper/lower: -1 shut .. 1 wide open."""
    R0 = M.to_3x3().normalized()
    n = V(nrm)
    y = -n
    z = (R0 @ Z); z = (z - y * z.dot(y)).normalized()
    x = y.cross(z)
    E = Matrix.Translation(V(c)) @ Matrix((x, y, z)).transposed().to_4x4()
    rot = E.to_3x3()
    ellipsoid("sclera", c, r, plastic("#FFFDF6", .08, 1, 0, peel=0), rot)

    def on(u, v, k=1.0):
        q = max(0, 1 - u * u - v * v)
        p = V((u * r[0], -math.sqrt(q) * r[1] * k, v * r[2]))
        nn = V((u / r[0], -math.sqrt(q) / r[1], v / r[2])).normalized()
        return E @ p, rot @ nn

    def disc(u, v, s, mat, lift, squash=.16):
        p, nn = on(u, v)
        yy = -nn; zz = (rot @ Z); zz = (zz - yy * zz.dot(yy)).normalized()
        ellipsoid("iris", p + nn * lift, (s, s * squash, s * 1.12), mat, Matrix((yy.cross(zz), yy, zz)).transposed())
    gx, gy = gaze
    disc(gx, gy, r[0] * .62, plastic(iris, .55, 0, 0, peel=0), 0)
    disc(gx, gy, r[0] * .42, plastic("#120D1A", .6, 0, 0, peel=0), .006)
    disc(gx - .20, gy + .24, r[0] * .15, plastic("#FFFFFF", .1, 0, 0, peel=0, emit=.6), .018, .3)
    disc(gx + .16, gy - .2, r[0] * .07, plastic("#FFFFFF", .1, 0, 0, peel=0, emit=.5), .018, .3)
    k = 1.09
    rk = tuple(a * k for a in r)
    t = tilt * side
    nn = V((-t, 0, 1)).normalized()
    f = 1 / math.sqrt(1 + t * t)
    bisected("lid", rk, nn, upper * f, E, plastic(cols["lid"], .25, .6, .05, peel=0), .012)
    if lower is not None:
        nl = V((t * .3, 0, -1)).normalized()
        bisected("lidlow", rk, nl, -lower, E, plastic(cols["skin"], .38, .15, .1), .012)

    # lash line follows the lid edge
    pts = []
    for i in range(25):
        a = -1 + 2 * i / 24
        zc = upper + t * a * .95
        m = math.sqrt(max(0, 1 - zc * zc)) * .985
        u = a * m
        v = upper + t * u
        q = max(0, 1 - u * u - v * v)
        pts.append(E @ V((u * rk[0], -math.sqrt(q) * rk[1] - .006, v * rk[2])))
    sweep("lashline", pts, [.007, .012, .015, .012, .007][:: 1], plastic(cols["ink"], .2, .5, 0, peel=0), side=n, segs=10, rings=40)
    if lash:
        seq = pts if side > 0 else pts[::-1]
        for j, (idx, ln) in enumerate(((23, .115), (20, .10), (17, .075))):
            b = seq[idx]
            o = (rot @ V((side * (1 - .28 * j), -.55, .45 + .35 * j))).normalized()
            upv = rot @ Z
            sweep("lash", [b, b + o * ln * .55, b + o * ln + upv * ln * .35], [.016, .012, .003],
                  plastic(cols["ink"], .2, .5, 0, peel=0), side=n, segs=10)
    return on


def flower(c, nrm, r, petal, bead, petals=6, spin=0.0, open_=.42):
    q = V(nrm).normalized()
    x = q.orthogonal().normalized(); y = q.cross(x)
    for i in range(petals):
        a = spin + i * 2 * math.pi / petals
        d = x * math.cos(a) + y * math.sin(a)
        dd = (d * math.cos(open_) + q * math.sin(open_)).normalized()
        up = (q * math.cos(open_) - d * math.sin(open_)).normalized()
        R = Matrix((dd, up.cross(dd), up)).transposed()
        ellipsoid("petal", V(c) + dd * r * .56 + q * r * .05, (r * .5, r * .37, r * .13), petal, R, 40)
    ellipsoid("bead", V(c) + q * r * .2, r * .26, bead, None, 32)


# ===========================================================================
# FIGHTER A: Madame Plouf
# ===========================================================================
def build_plouf(p):
    C = A_COL
    skin = plastic(C["skin"], .36, .25, .12)
    teal = plastic(C["teal"], .26, .5, .05, stripes=(C["cream"], [(.18, .245), (.31, .375), (.44, .505)]))
    tealp = plastic(C["teal"], .26, .5)
    cream = plastic(C["cream"], .3, .4)
    yellow = plastic(C["yellow"], .28, .5, .1)
    orange = plastic(C["orange"], .24, .7, .1)
    oranged = plastic("#E8430E", .3, .5, .1)
    ink = plastic(C["ink"], .2, .6, 0, peel=0)

    pel, chest, neck = V(p["pelvis"]), V(p["chest"]), V(p["neck"])
    s1, s2 = V(p["hips"]).normalized(), V(p["shoulders"]).normalized()
    hc = V(p["head"])
    d0 = (chest - pel).normalized()
    bottom = pel - d0 * .13
    waist = pel.lerp(chest, .52) + V(p.get("waist", (0, 0, 0)))
    sh = chest.lerp(neck, .62)
    spine = [bottom, pel, waist, chest, sh, neck, neck.lerp(hc, .45)]
    rad = [(.215, .17), (.262, .215), (.195, .165), (.245, .20), (.20, .145), (.095, .095), (.09, .09)]
    sides = [s1, s1, s1.lerp(s2, .5), s2, s2, s2, s2]
    body = [sweep("torso", spine, rad, side=sides, segs=36, rings=70)]
    for k, sg in (("R", -1), ("L", 1)):
        a = p["arm" + k]
        S = sh + s2 * sg * .205 - (neck - chest).normalized() * .035
        H = V(a["at"])
        E = ik(S, H, .32, .31, a["pole"])
        body.append(sweep("arm", [S - s2 * sg * .06, S.lerp(E, .5), E, E.lerp(H, .5), H],
                          [.095, .084, .072, .072, .058], segs=20, rings=44))
        body.append(ellipsoid("sho", S, .104))
        fd = V(a.get("fwd") or (H - E))
        for o in hand("hand", H + fd.normalized() * .015, fd, a["back"], a.get("size", .33), skin, a.get("curl", .15), side=-sg,
                      thumb=a.get("thumb", (.2, .3)), spread=a.get("spread", .1), finger=(.118, .60), palm=(.36, .36, .17),
                      voxel=.03, thumb_out=a.get("tout", .6), nails=plastic(C["lip"], .1, 1, 0, peel=0)):
            pass
        w = (H - E).normalized()
        o = w.orthogonal().normalized(); q = w.cross(o)
        bc = H - w * .035
        if k == "R":
            ring("bangle", [bc + (o * math.cos(t) + q * math.sin(t)) * .082 for t in [i / 28 * 2 * math.pi for i in range(28)]], .021, yellow)
        ring("bangle", [bc - w * .05 + (o * math.cos(t) + q * math.sin(t)) * .084 for t in [i / 28 * 2 * math.pi for i in range(28)]], .021, cream if k == "R" else orange)
    torso = blend(body, .018, 7, skin, "skinA")

    # swimsuit: a second moulded shell over the torso
    top = .60
    sweep("suit", spine, rad, teal, side=sides, segs=48, rings=90, t0=0, t1=top, off=.017, caps=(1, 0), sub=1)
    tp = _pt(spine, top)
    td = (_pt(spine, top + .01) - _pt(spine, top - .01)).normalized()
    ra, rb = _rad(rad, top)
    sd = _pt(sides, top); sd = (sd - td * sd.dot(td)).normalized(); fr = td.cross(sd)       # fr points backward/forward
    ring("suitrim", [tp + sd * math.cos(t) * (ra + .02) + fr * math.sin(t) * (rb + .02) for t in _circ(48)], .017, cream, rb=.024)
    # straps
    dg = bpy.context.evaluated_depsgraph_get(); dg.update()
    bvh = BVHTree.FromObject(torso, dg)
    front = sd.cross(td)
    for sg in (-1, 1):
        q = [tp + sd * sg * .13 + front * .24 - td * .01, sh + s2 * sg * .15 + front * .17 + td * .06, sh + s2 * sg * .155 + td * .16,
             sh + s2 * sg * .15 - front * .17 + td * .04, tp + sd * sg * .12 - front * .24]
        pts = [bvh.find_nearest(x) for x in curve_pts(q, 26)]
        pts = [h[0] + h[1] * .016 for h in pts][2:-2]
        for _ in range(14):
            pts = [pts[0]] + [pts[i - 1] * .25 + pts[i] * .5 + pts[i + 1] * .25 for i in range(1, len(pts) - 1)] + [pts[-1]]
        out_ = []
        for q_ in pts:
            h = bvh.find_nearest(q_)
            d_ = (q_ - h[0]).dot(h[1])
            out_.append(q_ + h[1] * max(0, .014 - d_))
        sweep("strap", out_, [(.034, .016)] * 6, cream, side=s2, segs=14, rings=60, power=3)
    # skirt frill
    sk0, sk1 = pel + d0 * .05, pel - d0 * .17
    rf = p.get("frill", 1)
    fr_ = sweep("frill", [sk0, sk0.lerp(sk1, .5), sk1], [(.268, .225), (.315, .275), (.40 * rf, .36 * rf)], tealp, side=s1, segs=108, rings=16,
                open_ends=True, wobble=lambda u, t: .034 * t * math.cos(u * 2 * math.pi * 10))
    m = fr_.modifiers.new("sol", "SOLIDIFY"); m.thickness = .022
    fr_.modifiers.move(1, 0)
    edge = []
    for i in range(140):
        u = i / 140
        w = .034 * math.cos(u * 2 * math.pi * 10)
        dd = -d0
        ss = (s1 - dd * s1.dot(dd)).normalized(); uu = dd.cross(ss)
        edge.append(sk1 + ss * math.cos(u * 2 * math.pi) * (.40 * rf + w) + uu * math.sin(u * 2 * math.pi) * (.36 * rf + w))
    ring("frilledge", edge, .017, cream, segs=10)

    # legs and flippers
    for k, sg in (("R", -1), ("L", 1)):
        l = p["leg" + k]
        Hp = pel - d0 * .07 + s1 * sg * .125
        An = V(l["at"])
        K = ik(Hp, An, .47, .47, l["pole"])
        sweep("leg", [Hp, Hp.lerp(K, .5), K, K.lerp(An, .45), An], [.142, .128, .096, .098, .066], plastic(C["skin"], .36, .25, .12, seam=True), segs=24, rings=48)
        kd = ((K - Hp).normalized() - (An - K).normalized())
        kd = kd.normalized() if kd.length > .05 else V(l["pole"]).normalized()
        ellipsoid("kneecap", K + kd * .035, .074, skin)
        flipper(An, V(l["toe"]), V(l["top"]), l.get("bend", 0), orange, oranged, cream)

    # head ------------------------------------------------------------------
    M = head_matrix(hc, p["look"], p["hup"], p.get("hscale", 1))
    f = p.get("face", {})
    puff = f.get("puff", 0)
    ch = .165 + .10 * puff
    parts = [ellipsoid("cr", (0, .0, .06), (.50, .47, .46)), ellipsoid("jaw", (0, -.07, -.20), (.375 + .05 * puff, .36, .30)),
             ellipsoid("chin", (0, -.33, -.40), (.12, .10, .09)),
             ellipsoid("nose", (0, -.52, -.075), (.078, .115, .072)), ellipsoid("nosebr", (0, -.46, .02), (.045, .07, .10))]
    for sg in (-1, 1):
        parts.append(ellipsoid("cheek", (sg * (.235 + .04 * puff), -.315 - .02 * puff, -.17 - .02 * puff), (ch, ch * .85, ch * .92)))
        parts.append(ellipsoid("ear", (sg * .495, .03, -.10), (.05, .07, .10)))
    bpy.context.view_layer.update()
    head = blend(parts, .026, 5, skin, "headA")
    head.data.transform(M)
    surf = Surface(head, M)
    R3 = M.to_3x3()

    for sg in (-1, 1):
        c, n = surf(sg * .185, .045, -.035)
        n = (R3 @ V((sg * .28, -1, .05))).normalized()
        eye(M, c, n, (.125, .085, .145), (f.get("gaze", (0, 0))[0] - sg * .08, f.get("gaze", (0, 0))[1]),
            f.get("upper", .35), f.get("lower", -.75), f.get("tilt", .12), sg, C)
        bz = .235 + f.get("brow", 0)
        ti = f.get("browtilt", 0)
        surf.tube([(sg * .09, bz - .025 - ti), (sg * .19, bz + .025), (sg * .31, bz - .03 + ti)], [.010, .018, .016, .006], ink, .008, 24)
        # blush discs and laughter lines are tampo prints
        surf.patch([(sg * .30 + .062 * math.cos(t), -.155 + .05 * math.sin(t)) for t in _circ(10)], plastic(C["blush"], .4, .2, .05, peel=0), .003, 40, 5)
        crease = plastic("#B06C48", .5, 0, 0, peel=0)
        surf.tube([(sg * .105, -.115), (sg * .175, -.165), (sg * .205, -.235)], [.004, .009, .004], crease, .002, 14)
        surf.tube([(sg * .10, -.125 + .04), (sg * .19, -.122), (sg * .29, -.085)], [.003, .008, .003], crease, .003, 14)
        for j in range(3):
            surf.tube([(sg * (.345), .02 - j * .035), (sg * (.385), .03 - j * .05)], [.006, .003], plastic("#A85A38", .5, 0, 0, peel=0), .001, 6)
    mouth(surf, f.get("mouth", "grin"), C)

    # nose clip
    clip = plastic(C["clip"], .15, 1, 0, peel=0)
    q = [M @ V(v) for v in ((-.086, -.565, -.10), (-.078, -.578, -.045), (0, -.612, .004), (.078, -.578, -.045), (.086, -.565, -.10))]
    sweep("clip", q, [.013] * 5, clip, side=R3 @ Y, segs=12)
    for sg in (-1, 1):
        ellipsoid("pad", M @ V((sg * .086, -.565, -.10)), (.022, .046, .036), clip, R3)

    # bathing cap
    rc = (.53, .50, .49); cc = V((0, .008, .065))
    pn, pd = V((0, .80, .60)), -.15
    N = V((pn.x * rc[0], pn.y * rc[1], pn.z * rc[2])); dl = N.length
    Mc = M @ Matrix.Translation(cc)
    bisected("cap", rc, N, (pd) / dl, Mc, plastic("#F7A800", .28, .5, .1), .03)
    nn = N.normalized(); cd = pd / dl; cr = math.sqrt(1 - cd * cd)
    o1 = V((1, 0, 0)); o2 = nn.cross(o1)
    rim = [nn * cd + (o1 * math.cos(t) + o2 * math.sin(t)) * cr for t in _circ(64)]
    ring("caprim", [Mc @ V((a.x * rc[0], a.y * rc[1], a.z * rc[2])) for a in rim], .03, cream)
    # chin strap
    bv = surf.bvh
    st = curve_pts([V(v) for v in ((-.54, -.02, -.02), (-.46, -.10, -.30), (-.26, -.20, -.52), (0, -.24, -.58), (.26, -.20, -.52), (.46, -.10, -.30), (.54, -.02, -.02))], 40)
    pts = []
    for v in st:
        h = bv.find_nearest(M @ v)
        pts.append(h[0] + h[1] * .012)
    sweep("chinstrap", pts, [(.028, .013)] * 6, cream, side=R3 @ V((0, -1, .2)), segs=12, rings=70, power=3)
    for sg in (-1, 1):
        ellipsoid("pearl", M @ V((sg * .545, -.13, -.20)), .072, plastic("#FFF8EC", .12, 1, .1, peel=0))
        ellipsoid("pearlpin", M @ V((sg * .535, -.10, -.115)), .03, yellow)
    # white curls escaping from the cap
    hair = plastic("#F4F1F5", .3, .4, .1)
    for sg in (-1, 1):
        for j, (hy, hz, r0) in enumerate(((-.33, .16, .060), (-.29, .05, .068), (-.19, -.055, .066))):
            h = bv.find_nearest(M @ V((sg * .55, hy, hz)))
            n = h[1]; o = n.orthogonal().normalized(); q = n.cross(o)
            sw = []
            for i in range(22):
                t = i / 21; a = sg * t * math.pi * 3 + j
                sw.append(h[0] + n * (.012 + .03 * t) + (o * math.cos(a) + q * math.sin(a)) * r0 * (1 - .72 * t))
            sweep("curl", sw, [.024, .03, .028, .024, .02], hair, side=n, segs=12, rings=50)
    sp = []
    for i in range(26):
        t = i / 25
        a = math.pi * .5 + t * math.pi * 2.6
        r = .085 * (1 - t * .72)
        sp.append((-.05 + math.cos(a) * r - .06, .30 + math.sin(a) * r * 1.0 - .02))
    surf_pts = [surf(u, v, .035 + .02 * i / 25)[0] for i, (u, v) in enumerate(sp)]
    sweep("curl", surf_pts, [.03, .034, .03, .026, .02], hair, side=R3 @ Y, segs=14, rings=70)

    # rubber flowers
    rnd = random.Random(7)
    pal = [(yellow, orange), (cream, yellow), (yellow, cream), (orange, cream), (cream, orange), (yellow, orange)]
    big = [((.36, -.16, .46), .38, cream, orange), ((-.36, .0, .50), .27, yellow, cream), ((-.04, -.24, .56), .23, yellow, orange)]
    lag = R3.inverted() @ V(p.get("lag", (0, 0, 0)))
    placed = []
    for v, r, pa, be in big:
        v = V(v); nrm = V((v.x / rc[0] ** 2, v.y / rc[1] ** 2, v.z / rc[2] ** 2)).normalized()
        placed.append((v.normalized(), r / .5))
        base = _onell(v, rc)
        nrm2 = (nrm + V((0, -.75 if r > .3 else -.3, 0))).normalized()
        flower(Mc @ (base + nrm * (.07 if r > .3 else .03)), R3 @ (nrm2 + lag * .4).normalized(), r, pa, be, 7 if r > .3 else 6, rnd.random() * 6, .50)
    i = 0
    n = 400
    for j in range(n):
        z = 1 - 2 * (j + .5) / n; a = j * 2.399963
        u = V((math.sqrt(1 - z * z) * math.cos(a), math.sqrt(1 - z * z) * math.sin(a), z))
        b = V((u.x * rc[0], u.y * rc[1], u.z * rc[2]))
        if b.dot(pn) < pd + .10:
            continue
        r = .165 + .03 * rnd.random()
        if any((b.normalized() - w).length < (q + r / .5) * .56 for w, q in placed):
            continue
        placed.append((b.normalized(), r / .5))
        pa, be = pal[i % len(pal)]; i += 1
        nrm = V((u.x / rc[0], u.y / rc[1], u.z / rc[2])).normalized()
        flower(Mc @ (b + nrm * .01), R3 @ (nrm + lag * .3).normalized(), r, pa, be, 6, rnd.random() * 6)


def _circ(n):
    return [i / n * 2 * math.pi for i in range(n)]


def _pt(k, t):
    from toykit import _spline
    return _spline(k, t)


def _rad(r, t):
    from toykit import _spline
    return _spline([float(a) for a, _ in r], t), _spline([float(b) for _, b in r], t)


def _onell(v, r):
    k = math.sqrt(sum((v[i] / r[i]) ** 2 for i in range(3)))
    return V(v) / k


def mouth(surf, kind, C):
    dark = plastic("#5A0F22", .35, .2, 0, peel=0)
    white = plastic("#FFFDF6", .12, .8, 0, peel=0)
    lip = plastic(C.get("lip", "#E5203A"), .14, 1, .05, peel=0)
    tong = plastic("#F0607A", .25, .6, .05, peel=0)
    if kind == "grin":            # lopsided, delighted
        o = [(-.155, -.215), (-.06, -.245), (.06, -.245), (.165, -.20), (.12, -.315), (.0, -.355), (-.105, -.315)]
        surf.patch(o, dark, .004)
        surf.patch([(-.13, -.23), (-.05, -.252), (.05, -.252), (.142, -.217), (.115, -.268), (0, -.29), (-.105, -.272)], white, .012, dome=.004)
        surf.patch([(-.05, -.325), (.0, -.312), (.055, -.325), (.0, -.347)], tong, .010)
        surf.tube(o, .021, lip, .008, 60, True)
    elif kind == "shout":
        o = [(-.13, -.20), (0, -.225), (.13, -.20), (.15, -.29), (.08, -.40), (-.08, -.40), (-.15, -.29)]
        surf.patch(o, dark, .004)
        surf.patch([(-.11, -.215), (0, -.237), (.11, -.215), (.105, -.258), (0, -.272), (-.105, -.258)], white, .012, dome=.004)
        surf.patch([(-.075, -.375), (.0, -.335), (.075, -.375), (.0, -.395)], tong, .010)
        surf.tube(o, .021, lip, .008, 60, True)
    elif kind == "purse":         # holding her breath
        o = [(-.05, -.255), (0, -.24), (.05, -.255), (.055, -.29), (0, -.31), (-.055, -.29)]
        surf.patch(o, plastic("#B3122A", .3, .4, 0, peel=0), .012)
        surf.tube(o, .026, lip, .014, 48, True)


def flipper(an, toe, top, bend, mat, dark, cream):
    f = toe.normalized()
    u = (top - f * top.dot(f)).normalized()
    s = u.cross(f)
    pts, w = [], []
    a0 = an - u * .062
    L = .86
    for i in range(7):
        t = i / 6
        x = .14 + (L - .14) * t
        ang = bend * t * t
        pts.append(a0 + f * x * math.cos(ang * .5) + u * (x * math.sin(ang * .5) - .012 - .015 * t))
    wd = [.12, .135, .165, .20, .235, .262, .272]
    th = [.05, .036, .03, .027, .025, .023, .021]
    sweep("blade", pts, list(zip(wd, th)), mat, side=s, segs=40, rings=44, power=4.5, caps=(1, 1.6))
    for q, r in ((-.80, .024), (.80, .024), (-.27, .017), (.27, .017)):
        ln = pts[: 6] if abs(q) < .5 else pts
        e = [pp + s * wd[i] * q + u * (th[i] * .75) for i, pp in enumerate(ln)]
        sweep("rib", e, [r * .7, r, r, r, r, r * .8], dark, side=s, segs=14, rings=40)
    sweep("pocket", [an - f * .125 - u * .05, an - u * .035, an + f * .14 - u * .045, an + f * .30 - u * .06],
          [(.085, .075), (.105, .088), (.128, .078), (.12, .045)], mat, side=s, segs=30, rings=36)
    ax = (u * 1 - f * .12).normalized()
    o = f; q = ax.cross(o)
    ring("cuff", [an + ax * .035 + (o * math.cos(t) * 1.08 + q * math.sin(t)) * .083 for t in _circ(32)], .026, dark)
    ellipsoid("stud", an + f * .20 + u * .035, (.05, .05, .02), cream, frame(f, u))


# ===========================================================================
# FIGHTER B: Lumbar
# ===========================================================================
def build_lumbar(p):
    C = B_COL
    pink = plastic(C["pink"], .24, .6, .15)
    nail = plastic(C["nail"], .15, .9, .05, peel=0)
    ink = plastic(C["ink"], .2, .6, 0, peel=0)
    cream = fuzzy(C["cream"], scale=120, depth=.16, sheen=.25)
    wood = plastic(C["wood"], .38, .3, 0)
    pel, chest = V(p["pelvis"]), V(p["chest"])
    s1, s2 = V(p["hips"]).normalized(), V(p["shoulders"]).normalized()
    hc = V(p["head"])
    d0 = (chest - pel).normalized()
    M = head_matrix(hc, p["look"], p["hup"], p.get("hscale", 1))
    R3 = M.to_3x3()
    mid = pel.lerp(chest, .5) + V(p.get("belly", (0, 0, 0)))
    shp = chest + (hc - chest) * .55
    spine = [pel - d0 * .26, pel, mid, chest, shp, hc]
    rad = [(.56, .52), (.86, .78), (.95, .87), (.84, .76), (.64, .58), (.42, .40)]
    sides = [s1, s1, s1.lerp(s2, .5), s2, s2, s2]
    parts = [sweep("body", spine, rad, side=sides, segs=40, rings=50, caps=(.6, 1))]
    # head volumes in head space
    hp = [ellipsoid("hd", (0, 0, 0), (.50, .47, .46)), ellipsoid("sn", (0, -.40, -.10), (.33, .34, .235)),
          ellipsoid("sn2", (0, -.62, -.07), (.20, .18, .155))]
    for sg in (-1, 1):
        hp.append(ellipsoid("jowl", (sg * .20, -.33, -.20), (.20, .20, .15)))
    bpy.context.view_layer.update()
    for o in hp:
        o.matrix_world = M @ o.matrix_world
    parts += hp
    ends = {}
    for k, sg in (("R", -1), ("L", 1)):
        a = p["arm" + k]
        S = chest.lerp(shp, .35) + s2 * sg * .62
        H = V(a["at"])
        E = ik(S, H, .62, .58, a["pole"])
        parts.append(sweep("arm", [S - s2 * sg * .22, S.lerp(E, .4), E, E.lerp(H, .5), H - (H - E).normalized() * .16], [.36, .335, .285, .265, .235], segs=26, rings=40))
        ends[k] = (E, H)
    eA = empty_at(M @ Matrix.Translation((0, -.42, -.09)) @ Matrix.Diagonal((.43, .50, .36, 1)))
    fw = (s1.lerp(s2, .5)).cross(d0).normalized()
    bm = mid.lerp(chest, .35)
    eB = empty_at(Matrix.Translation(bm + fw * .80) @ frame(fw, d0).to_4x4() @ Matrix.Diagonal((.6, .56, .72, 1)))
    fur = fuzzy(C["plum"], C["lilac"], [(eA, .012), (eB, .012)], scale=95, depth=.30, sheen=.6, sheen_tint="#c9b2ff", tag=str(p.get("id", 0)))
    skin = blend(parts, .036, 9, fur, "furB")
    # keep the painted belly off the arms
    lim = skin.data.attributes.new("limb", 'FLOAT', 'POINT')
    segs_ = []
    for k, sg in (("R", -1), ("L", 1)):
        E, H = ends[k]
        S = chest.lerp(shp, .35) + s2 * sg * .62
        segs_ += [(S, E, .36, .30), (E, H, .30, .25)]
    for v in skin.data.vertices:
        best = 0
        for a_, b_, r0, r1 in segs_:
            ab = b_ - a_
            t = min(1, max(0, (v.co - a_).dot(ab) / ab.length_squared))
            r = r0 + (r1 - r0) * t
            best = max(best, min(1, max(0, .5 + (r * 1.10 - (v.co - a_ - ab * t).length) / .10)))
        lim.data[v.index].value = best

    # hands
    for k, sg in (("R", -1), ("L", 1)):
        a = p["arm" + k]
        E, H = ends[k]
        w = (H - E).normalized()
        fd = V(a.get("fwd") or w)
        hand("hand", H + w * .05, fd, a["back"], a.get("size", .84), pink, a.get("curl", .15), side=-sg,
             thumb=a.get("thumb", (.2, .3)), spread=a.get("spread", .22), n=3, finger=(.168, .54), palm=(.42, .50, .24),
             nails=nail, pads=plastic("#F0447A", .2, .7, .1), voxel=.032, thumb_out=a.get("tout", .8))
        bc = H - w * .05
        sweep("band", [bc - w * .13, bc, bc + w * .13], [.268, .282, .268],
              fuzzy(C["cream"], scale=90, depth=.18, sheen=.25, stripes=(C["stripe"], [(.36, .64)]), tag="band"), segs=40, rings=20, caps=(.35, .35))

    # legs, feet, clogs
    for k, sg in (("R", -1), ("L", 1)):
        l = p["leg" + k]
        Hp = pel - d0 * .12 + s1 * sg * .40
        An = V(l["at"])
        K = ik(Hp, An, .34, .32, l["pole"])
        blend([sweep("leg", [Hp, Hp.lerp(K, .5), K, K.lerp(An, .5), An], [.36, .34, .30, .27, .235], segs=26)], .04, 3, fur, "legB")
        f = V(l["toe"]).normalized(); u = V(l["top"]); u = (u - f * u.dot(f)).normalized(); s = u.cross(f)
        foot = [ellipsoid("ft", An + f * .16 - u * .05, (.36, .245, .15), None, frame(f, u))]
        for j in range(4):
            q = An + f * (.44 - .035 * abs(j - 1.5)) + s * (j - 1.5) * .125 - u * .075
            foot.append(ellipsoid("toe", q, (.12, .082, .085), None, frame(f, u)))
            ellipsoid("tnail", q + f * .09 + u * .03, (.05, .05, .04), nail, frame(f, u))
        bpy.context.view_layer.update()
        blend(foot, .03, 4, pink, "footB")
        c = An + f * .15 - u * .225
        R = frame(f, u)
        box("sole", c, (.96, .54, .085), wood, .042, R)
        for x in (-.24, .20):
            box("tooth", c + f * x - u * .085, (.13, .50, .12), wood, .03, R)
        sweep("thong", [c + f * .05 + s * .26 + u * .03, c + f * .10 + s * .18 + u * .25, c + f * .14 + u * .315, c + f * .10 - s * .18 + u * .25, c + f * .05 - s * .26 + u * .03],
              [(.07, .035)] * 5, plastic(C["cream"], .35, .3), side=f, segs=14, power=3)

    # bath towel
    if not p.get("no_towel"):
        th = pel + d0 * .30
        tl = th - d0.lerp(Z, p.get("hang", 0)).normalized() * .70      # cloth hangs, the body leans
        rl = p.get("flare", 1.0)
        sway = V(p.get("sway", (0, 0, 0)))
        tw = [tl + sway, tl.lerp(th, .33) + sway * .4, tl.lerp(th, .68), th]
        trad = [(.98 * rl, .92 * rl), (.95, .88), (.945, .865), (.955, .875)]
        mat = fuzzy(C["cream"], scale=90, depth=.16, sheen=.3, stripes=(C["blue"], [(.10, .16), (.20, .30), (.34, .40)]), tag="towel")
        t = sweep("towel", tw, trad, mat, side=s1, segs=96, rings=40, open_ends=True,
                  wobble=lambda u, v: (1 - v) ** 1.6 * (.035 * math.sin(u * 2 * math.pi * 9 + 1) + .022 * math.sin(u * 2 * math.pi * 4)))
        m = t.modifiers.new("sol", "SOLIDIFY"); m.thickness = .05; m.offset = 1
        t.modifiers.move(1, 0)
        sd = (s1 - d0 * s1.dot(d0)).normalized(); fr = sd.cross(d0)
        ring("towelroll", [th + sd * math.cos(a) * .985 + fr * math.sin(a) * .905 for a in _circ(72)], .058, cream, rb=.085)
        dg = bpy.context.evaluated_depsgraph_get(); dg.update()
        bv = BVHTree.FromObject(t, dg)
        ts = p.get("tuck", -.30)
        ed = []
        for i in range(14):
            v = i / 13
            q = th.lerp(tl + sway, v) + sd * (ts + .16 * v) + fr * 1.6
            h = bv.ray_cast(q, -fr)
            if h[0] is None:
                h = bv.find_nearest(th.lerp(tl + sway, v) + sd * (ts + .16 * v) + fr * .95)
            ed.append(h[0] + h[1] * .012)
        sweep("towelhem", ed, [(.05, .022)] * 5, cream, side=sd, segs=14, rings=50, power=3)
        # hotel emblem: a printed palm
        Mt = Matrix.Translation(pel) @ Matrix((sd, -fr, d0)).transposed().to_4x4()

        class T(Surface):
            def __init__(self):
                self.bvh, self.M, self.R = bv, Mt, Mt.to_3x3()
        tt = T()
        eb = plastic(C["pink"], .3, .5, 0, peel=0)
        ux = p.get("emblem", .22)
        ov = lambda x, z, a, b, r=0: [(x + a * math.cos(t) * math.cos(r) - b * math.sin(t) * math.sin(r), z + a * math.cos(t) * math.sin(r) + b * math.sin(t) * math.cos(r)) for t in _circ(12)]
        for (x, z, a, b, r) in ((0, 0, .085, .075, 0), (-.085, .10, .027, .065, .35), (-.03, .135, .028, .072, .1), (.03, .135, .028, .072, -.1), (.085, .10, .027, .065, -.35), (-.115, -.005, .027, .055, 1.0)):
            tt.patch(ov(ux + x, z - .03, a, b, r), eb, .012, 30, 4)
        # tucked corner
        if p.get("no_tuck"):
            ed[0] = th
        c0 = ed[0]
        ellipsoid("tuck", c0 + d0 * .02 + fr * .05, (.15, .07, .11), cream, Matrix((sd, -fr, d0)).transposed())
        sweep("tuckend", [c0 + fr * .08, c0 + fr * .13 - d0 * .14 + sd * .04, c0 + fr * .10 - d0 * .30 + sd * .10], [(.07, .03), (.10, .03), (.12, .022)], cream, side=sd, segs=18, power=3)
    else:
        sh = fuzzy(C["blue"], scale=90, depth=.2, sheen=.3, stripes=(C["cream"], [(.2, .3), (.42, .52), (.64, .74)]), tag="shorts")
        sweep("shorts", [pel - d0 * .27, pel - d0 * .05, pel + d0 * .26], [(.60, .56), (.85, .77), (.93, .85)], sh, side=s1, segs=60, rings=30, caps=(.6, 0), off=.025)
        for k, sg in (("R", -1), ("L", 1)):
            l = p["leg" + k]
            Hp = pel - d0 * .06 + s1 * sg * .40
            K = ik(pel - d0 * .12 + s1 * sg * .40, V(l["at"]), .34, .32, l["pole"])
            e = Hp.lerp(K, .92)
            sweep("shortleg", [Hp, Hp.lerp(e, .5), e], [.40, .385, .365], sh, side=s1, segs=40, rings=20, caps=(.6, .15))
            dd = (e - Hp).normalized(); o = dd.orthogonal().normalized(); q = dd.cross(o)
            ring("shorthem", [e + (o * math.cos(a) + q * math.sin(a)) * .355 for a in _circ(48)], .045, cream)
        sd = (s1 - d0 * s1.dot(d0)).normalized(); fr = sd.cross(d0)
        ring("waistband", [pel + d0 * .26 + sd * math.cos(a) * .955 + fr * math.sin(a) * .875 for a in _circ(72)], .05, cream, rb=.07)

    # face ------------------------------------------------------------------
    f = p.get("face", {})
    surf = Surface(skin, M)
    nosep = M @ V((0, -.80, -.035))
    ellipsoid("noseB", nosep, (.175, .125, .135), pink, R3)
    ellipsoid("nshine", M @ V((-.06, -.905, .03)), (.035, .014, .022), plastic("#FFFFFF", .2, 0, 0, peel=0, emit=.4), R3)
    for sg in (-1, 1):
        ellipsoid("nostril", M @ V((sg * .06, -.905, -.07)), (.026, .02, .034), plastic("#A02C50", .3, .3, 0, peel=0), R3)
        ex, ez = .235, .125
        st = f.get("eye" + ("L" if sg > 0 else "R"), "shut")
        if st == "shut":           # blissful, eyes smiling
            surf.tube([(sg * (ex - .080), ez - .012), (sg * (ex - .04), ez + .026), (sg * (ex + .02), ez + .028), (sg * (ex + .085), ez - .03)], [.017, .026, .026, .017], ink, .02, 30)
        elif st == "open":
            c, n = surf(sg * ex, ez, .0)
            eye(M, c, (R3 @ V((sg * .35, -1, .1))).normalized(), (.085, .06, .09), f.get("gaze", (0, 0)), f.get("upper", .15), None, f.get("tilt", .22), sg,
                dict(C, lid=C["lilac"], skin=C["lilac"]), False, "#7A2B52")
        else:                      # squeezed by effort
            surf.tube([(sg * (ex - .08), ez), (sg * (ex + .0), ez + .005), (sg * (ex + .085), ez + .05)], [.02, .028, .017], ink, .02, 24)
            surf.tube([(sg * (ex - .08), ez), (sg * (ex + .0), ez - .02), (sg * (ex + .08), ez - .05)], [.02, .024, .014], ink, .02, 24)
        bz = .315 + f.get("brow", 0); ti = f.get("browtilt", 0)
        c0, n0 = surf(sg * .225, bz, .03)
        c1, _ = surf(sg * .14, bz - .02 + ti, .035); c2, _ = surf(sg * .33, bz - .05 - ti, .02)
        sweep("browB", [c1, c0, c2], [.036, .056, .03], plastic(C["cream"], .5, .1), side=n0, segs=16)
    mk = f.get("mouth", "smile")
    if mk == "smile":
        surf.tube([(-.25, -.185), (-.17, -.262), (0, -.285), (.17, -.262), (.25, -.185)], [.012, .02, .02, .02, .012], ink, .010, 40)
    elif mk == "haa":              # long relaxed exhale
        o = [(-.15, -.235), (0, -.25), (.15, -.235), (.14, -.32), (0, -.385), (-.14, -.32)]
        surf.patch(o, plastic("#5A0F22", .35, .2, 0, peel=0), .012)
        surf.patch([(-.085, -.335), (0, -.30), (.085, -.335), (0, -.372)], plastic("#F0607A", .25, .6, .05, peel=0), .022)
        surf.tube(o, .018, ink, .014, 60, True)
    # folded towel balanced on the head
    if not p.get("no_hat"):
        q = V(p.get("hat", (0, .02, .475)))
        Rt = R3 @ (Matrix.Rotation(p.get("hatroll", .12), 3, 'Y') @ Matrix.Rotation(.12, 3, 'X'))
        path = [(-.27, 0), (.21, .0), (.255, .046), (.21, .092), (-.21, .092), (-.255, .138), (-.21, .184), (.22, .184)]
        dens = []
        for i in range(len(path) - 1):
            a, b = path[i], path[i + 1]
            for j in range(3):
                dens.append((a[0] + (b[0] - a[0]) * j / 3, a[1] + (b[1] - a[1]) * j / 3))
        dens.append(path[-1])
        base = M @ q
        sweep("hat", [base + Rt @ V((x, 0, z)) for x, z in dens], [(.24, .053)] * len(dens),
              fuzzy(C["cream"], scale=90, depth=.16, sheen=.3, stripes=(C["blue"], [(.70, .74), (.76, .83), (.85, .89)]), tag="hat"),
              side=Rt @ Y, segs=30, rings=120, power=4, caps=(.5, .5))
