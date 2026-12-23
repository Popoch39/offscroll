"""Effect parts, display stands and lettering shared by the pictures."""
from toykit import *

FONT = "/usr/share/fonts/noto/NotoSans-Black.ttf"


def placed(fn, *args, at=(0, 0, 0), rot=0, scale=1, tilt=0):
    """Run a builder and move everything it created as one toy."""
    before = set(bpy.data.objects)
    fn(*args)
    bpy.context.view_layer.update()
    root = link(bpy.data.objects.new("root", None))
    new = [o for o in bpy.data.objects if o not in before and o is not root and o.parent is None]
    for o in new:
        o.parent = root
    root.matrix_world = (Matrix.Translation(V(at)) @ Matrix.Rotation(rot, 4, 'Z') @ Matrix.Rotation(tilt, 4, 'Y')
                         @ Matrix.Diagonal((scale, scale, scale, 1)))
    bpy.context.view_layer.update()
    return root


def text(s, c, size, mat, depth=.03, rot=None, align='CENTER', bevel=.008):
    cu = bpy.data.curves.new("text", 'FONT'); cu.body = s
    try:
        cu.font = bpy.data.fonts.load(FONT, check_existing=True)
    except RuntimeError:
        pass
    cu.size = size; cu.extrude = depth; cu.bevel_depth = bevel; cu.bevel_resolution = 3
    cu.align_x = align; cu.align_y = 'CENTER'
    cu.materials.append(mat)
    o = link(bpy.data.objects.new("text", cu))
    R = rot or Matrix.Rotation(math.pi / 2, 3, 'X')
    o.matrix_world = Matrix.Translation(V(c)) @ R.to_4x4()
    return o


def burst(c, R, col="#FFC21A", core="#FFF6D8", n=12, seed=1, normal=(0, -1, 0), inner=.34, emit=.5, sx=1.0):
    """Moulded impact star, clipped on like a figure accessory."""
    rnd = random.Random(seed)
    q = V(normal).normalized(); x = (X - q * X.dot(q)).normalized(); y = q.cross(x)
    for lay, (k, colr, dz) in enumerate(((1.0, col, 0), (.60, core, .10))):
        vs, fs = [], []
        m = n * 2
        for i in range(m):
            a = i / m * 2 * math.pi + .1 + lay * .2
            r = R * k * ((.74 + .42 * rnd.random()) if i % 2 == 0 else inner + .08)
            if i % 2:
                r = R * k * inner * 1.25
            vs.append(V(c) + (x * math.cos(a) * sx + y * math.sin(a)) * r + q * (dz * R))
        vs.append(V(c) + q * (dz + .34 * k) * R); vs.append(V(c) + q * (dz - .20 * k) * R)
        for i in range(m):
            j = (i + 1) % m
            fs.append((i, j, m)); fs.append((j, i, m + 1))
        ob = mesh_obj("burst", vs, fs, plastic(colr, .2, .8, .15, peel=0, emit=.12 if lay == 0 else .35), smooth=False)
        b = ob.modifiers.new("b", "BEVEL"); b.width = .025 * R; b.segments = 3
    for i in range(7):
        a = rnd.random() * 6.28; r = R * (1.05 + .5 * rnd.random())
        ellipsoid("chip", V(c) + (x * math.cos(a) * sx + y * math.sin(a)) * r + q * .1, R * (.035 + .05 * rnd.random()), plastic(col, .2, .8, .15, peel=0, emit=.12))


def streak(b, d, r=.045, col="#FFFFFF"):
    """Solid speed line, tapered at both ends."""
    b, d = V(b), V(d)
    sweep("streak", [b, b + d * .3, b + d], [r * .5, r, .004], plastic(col, .3, .5, .1, peel=0, emit=.25), segs=14)


def swoosh(pts, w, col, emit=.35, side=Y, thick=.02, trans=.6):
    return sweep("swoosh", pts, [(max(.004, a), thick * min(1, .2 + a * 4)) for a in w], resin(col, .1, emit, trans=trans), side=side, segs=24, rings=90, power=2)


def puff(c, r, col, seed=0, emit=.1, trans=.0):
    """Cartoon smoke clump in soft plastic."""
    rnd = random.Random(seed)
    m = plastic(col, .45, .15, .25, peel=0, emit=emit) if not trans else resin(col, .2, emit, trans=trans)
    ellipsoid("puff", c, r, m)
    for i in range(6):
        a = i / 6 * 6.28 + rnd.random() * .5
        ellipsoid("puff", V(c) + V((math.cos(a) * r * .75, -.12 * r * rnd.random(), math.sin(a) * r * .7)), r * (.42 + .22 * rnd.random()), m)


def splash(c, R, h, col="#5FD4F2", n=11, seed=3, emit=.12):
    """Crown of resin water."""
    rnd = random.Random(seed)
    m = resin(col, .05, emit, trans=.8)
    for i in range(n):
        a = i / n * 2 * math.pi + rnd.random() * .2
        d = V((math.cos(a), math.sin(a), 0)); k = h * (.65 + .6 * rnd.random())
        b = V(c) + d * R * .62
        sweep("spl", [b, b + d * R * .12 + Z * k * .5, b + d * R * .42 + Z * k], [(.17 * R, .10 * R), (.11 * R, .07 * R), (.035 * R, .035 * R)], m, side=Z.cross(d), segs=16)
        ellipsoid("drop", b + d * R * (.55 + .15 * rnd.random()) + Z * k * (1.12 + .2 * rnd.random()), R * (.045 + .04 * rnd.random()), m)
    pts = [V(c) + V((math.cos(t), math.sin(t), 0)) * R * .72 for t in [i / 60 * 2 * math.pi for i in range(60)]]
    ring("splring", pts, .13 * R, m, rb=.09 * R)
    ellipsoid("pool", V(c), (R * .75, R * .75, .06 * R), m)


def disc(c, r, h, mat, seg=96, bevel=.03, sides=None):
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=sides or seg, radius1=r, radius2=r, depth=h)
    ed = [e for e in bm.edges if abs(e.verts[0].co.z - e.verts[1].co.z) < 1e-5 or sides]
    bmesh.ops.bevel(bm, geom=ed, offset=bevel, segments=5, profile=.5, affect='EDGES')
    me = bpy.data.meshes.new("disc"); bm.to_mesh(me); bm.free()
    for p in me.polygons:
        p.use_smooth = p.area < .02 * r
    me.materials.append(mat)
    o = link(bpy.data.objects.new("disc", me)); o.location = c
    if sides:
        o.rotation_euler.z = math.pi / sides
    return o


def acrylic():
    return resin("#EAF7FF", .03, 0.03, trans=.96)


def stand(base, to, r=.045):
    """Clear bent post that holds an airborne figure."""
    b, t = V(base), V(to)
    sweep("post", [b, b.lerp(V((b.x, b.y, t.z)), .55), b.lerp(t, .85) + Z * .02, t], [r, r, r, r * 1.5], acrylic(), segs=16)


def canopy(c, w, h, mat, depth=.85, pull=.62):
    """Bath towel filled with steam, corners gathered at both ends."""
    vs, fs, uv = [], [], []
    nu, nv = 120, 40
    for j in range(nv + 1):
        t = j / nv; th = t * math.pi * .56
        for i in range(nu):
            f = i / nu * 2 * math.pi
            cs = abs(math.cos(f)) ** 3
            fold = .045 * math.sin(f * 9) * t ** 2 + .03 * math.sin(f * 4 + 1) * t
            r = math.sin(th) * (1 + fold) * (1 - .24 * cs * t ** 4)
            z = math.cos(th) * h - pull * cs * t ** 4 + .10 * (1 - cs) * t ** 5
            vs.append(V(c) + V((math.cos(f) * r * w, math.sin(f) * r * w * depth, z)))
            uv.append((i / nu, t))
    for j in range(nv):
        for i in range(nu):
            k = (i + 1) % nu
            fs.append((j * nu + i, (j + 1) * nu + i, (j + 1) * nu + k, j * nu + k))
    ob = mesh_obj("canopy", vs, fs, mat, uv)
    fix_normals(ob)
    m = ob.modifiers.new("sol", "SOLIDIFY"); m.thickness = .05
    rim = [vs[nv * nu + i] for i in range(nu)]
    ring("canopyrim", rim, .04, mat, rb=.05)
    return ob
