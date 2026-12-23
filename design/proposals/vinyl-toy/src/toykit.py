"""Small modelling kit for moulded-plastic figures: swept tubes, soft-blended
volumes, surface decals, plastic materials and a softbox studio."""
import bpy, bmesh, math, random
from mathutils import Vector as V, Matrix, Quaternion, noise
from mathutils.bvhtree import BVHTree

X, Y, Z = V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))
_mats = {}
BLACK = {"on": False}


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    _mats.clear()


def srgb(h):
    h = h.lstrip("#")
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(x / 12.92 if x <= .04045 else ((x + .055) / 1.055) ** 2.4 for x in c) + (1,)


# ---------------------------------------------------------------- objects
def link(ob):
    bpy.context.scene.collection.objects.link(ob)
    return ob


def mesh_obj(name, verts, faces, mat=None, uvs=None, smooth=True, sub=0):
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(v) for v in verts], [], faces)
    if uvs is not None:
        lay = me.uv_layers.new(name="UV")
        for poly in me.polygons:
            for li in poly.loop_indices:
                lay.data[li].uv = uvs[me.loops[li].vertex_index]
    ob = link(bpy.data.objects.new(name, me))
    if smooth:
        for p in me.polygons:
            p.use_smooth = True
    if mat:
        me.materials.append(mat)
    if sub:
        m = ob.modifiers.new("sub", "SUBSURF")
        m.levels = m.render_levels = sub
    return ob


def _spline(vals, t):
    """Catmull-Rom through equally weighted keys; vals may be floats or Vectors."""
    n = len(vals) - 1
    if n == 0:
        return vals[0]
    f = min(max(t, 0), 1) * n
    i = min(int(f), n - 1)
    u = f - i
    p1, p2 = vals[i], vals[i + 1]
    p0 = vals[i - 1] if i > 0 else p1 + (p1 - p2)
    p3 = vals[i + 2] if i + 2 <= n else p2 + (p2 - p1)
    return ((p1 * 2) + (p2 - p0) * u + (p0 * 2 - p1 * 5 + p2 * 4 - p3) * u * u
            + (p1 * 3 - p0 - p2 * 3 + p3) * u ** 3) * .5


def curve_pts(pts, n=24):
    return [_spline(pts, i / (n - 1)) for i in range(n)]


def sweep(name, pts, radii, mat=None, side=Y, segs=28, rings=None, caps=(1, 1), power=2,
          sub=1, wobble=None, t0=0, t1=1, off=0, open_ends=False):
    """Sweep a super-elliptic section along a spline. radii items: r or (r_side, r_other).
    'side' (vector or list of vectors) orients the first radius. caps: roundness of ends."""
    pts = [V(p) for p in pts]
    rr = [r if isinstance(r, (tuple, list)) else (r, r) for r in radii]
    ra, rb = [float(a) for a, _ in rr], [float(b) for _, b in rr]
    sides = [V(s) for s in side] if isinstance(side, list) else [V(side)]
    rings = rings or max(12, 8 * len(pts))
    P, D, S, A, B, T = [], [], [], [], [], []
    for i in range(rings):
        t = t0 + (t1 - t0) * i / (rings - 1)
        e = 1e-3
        d = _spline(pts, min(t + e, 1)) - _spline(pts, max(t - e, 0))
        if len(pts) == 2:
            d = pts[1] - pts[0]
        P.append(_spline(pts, t)); D.append(d.normalized()); T.append(t)
        S.append(_spline(sides, t).copy()); A.append(max(.001, _spline(ra, t)) + off)
        B.append(max(.001, _spline(rb, t)) + off)
    rows = []

    def add(p, d, s, a, b, t):
        s = (s - d * s.dot(d))
        s = s.normalized() if s.length > 1e-5 else d.orthogonal().normalized()
        u = d.cross(s)
        row = []
        for k in range(segs):
            th = 2 * math.pi * k / segs
            c, sn = math.cos(th), math.sin(th)
            if power != 2:
                c = math.copysign(abs(c) ** (2 / power), c)
                sn = math.copysign(abs(sn) ** (2 / power), sn)
            w = wobble(k / segs, t) if wobble else 0
            row.append((p + s * (c * (a + w)) + u * (sn * (b + w)), (k / segs, t)))
        rows.append(row)
    if caps[0] and not open_ends:
        for j in range(5, 0, -1):
            an = j / 6 * math.pi / 2
            m = min(A[0], B[0]) * caps[0]
            add(P[0] - D[0] * m * math.sin(an), D[0], S[0], A[0] * math.cos(an), B[0] * math.cos(an), T[0])
    for i in range(rings):
        add(P[i], D[i], S[i], A[i], B[i], T[i])
    if caps[1] and not open_ends:
        for j in range(1, 6):
            an = j / 6 * math.pi / 2
            m = min(A[-1], B[-1]) * caps[1]
            add(P[-1] + D[-1] * m * math.sin(an), D[-1], S[-1], A[-1] * math.cos(an), B[-1] * math.cos(an), T[-1])
    verts = [v for r in rows for v, _ in r]
    uvs = [uv for r in rows for _, uv in r]
    n = len(rows)
    faces = [(i * segs + k, i * segs + (k + 1) % segs, (i + 1) * segs + (k + 1) % segs, (i + 1) * segs + k)
             for i in range(n - 1) for k in range(segs)]
    if not open_ends:
        for i, end in ((0, -1), (n - 1, 1)):
            c = sum((rows[i][k][0] for k in range(segs)), V()) / segs
            m = min(A[0], B[0]) * caps[0] if end < 0 else min(A[-1], B[-1]) * caps[1]
            c = c + (D[0] * -1 if end < 0 else D[-1]) * m * .035
            verts.append(c); uvs.append((0, 0 if end < 0 else 1))
            ci = len(verts) - 1
            for k in range(segs):
                a, b = i * segs + k, i * segs + (k + 1) % segs
                faces.append((b, a, ci) if end < 0 else (a, b, ci))
    return mesh_obj(name, verts, faces, mat, uvs, sub=sub)


def ring(name, pts, r, mat, segs=14, power=2, rb=None, sub=1):
    """Closed tube through pts (already dense)."""
    n = len(pts)
    pts = [V(p) for p in pts]
    c = sum(pts, V()) / n
    verts, faces, uvs = [], [], []
    for i, p in enumerate(pts):
        d = (pts[(i + 1) % n] - pts[i - 1]).normalized()
        o = (p - c); o = (o - d * o.dot(d)).normalized()
        u = d.cross(o)
        for k in range(segs):
            th = 2 * math.pi * k / segs
            verts.append(p + o * math.cos(th) * r + u * math.sin(th) * (rb or r))
            uvs.append((k / segs, i / n))
    for i in range(n):
        for k in range(segs):
            j = (i + 1) % n
            faces.append((i * segs + k, j * segs + k, j * segs + (k + 1) % segs, i * segs + (k + 1) % segs))
    ob = mesh_obj(name, verts, faces, mat, uvs, sub=sub)
    fix_normals(ob)
    return ob


def fix_normals(ob):
    bm = bmesh.new(); bm.from_mesh(ob.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(ob.data); bm.free()


_sphere = {}


def ellipsoid(name, c, r, mat=None, rot=None, seg=32):
    if isinstance(r, (int, float)):
        r = (r, r, r)
    M = Matrix.Translation(V(c)) @ (rot.to_4x4() if rot else Matrix()) @ Matrix.Diagonal((*r, 1))
    key = (mat.name if mat else "", seg)
    me = _sphere.get(key)
    try:
        ok = me is not None and me.name is not None
    except ReferenceError:
        ok = False
    if not ok:
        bm = bmesh.new()
        bmesh.ops.create_uvsphere(bm, u_segments=seg, v_segments=seg // 2, radius=1)
        me = bpy.data.meshes.new("sph"); bm.to_mesh(me); bm.free()
        for p in me.polygons:
            p.use_smooth = True
        if mat:
            me.materials.append(mat)
        _sphere[key] = me
    ob = link(bpy.data.objects.new(name, me))
    ob.matrix_world = M
    return ob


def box(name, c, size, mat, bevel=.03, rot=None, seg=5):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    bmesh.ops.scale(bm, vec=size, verts=bm.verts)
    bmesh.ops.bevel(bm, geom=bm.edges[:], offset=min(bevel, min(size) * .49), segments=seg, profile=.5, affect='EDGES')
    me = bpy.data.meshes.new(name); bm.to_mesh(me); bm.free()
    for p in me.polygons:
        p.use_smooth = True
    me.materials.append(mat)
    ob = link(bpy.data.objects.new(name, me))
    ob.matrix_world = Matrix.Translation(V(c)) @ (rot.to_4x4() if rot else Matrix())
    return ob


def realise(ob):
    """Apply modifiers and transform; returns a world-space mesh object."""
    dg = bpy.context.evaluated_depsgraph_get()
    dg.update()
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg), depsgraph=dg)
    me.transform(ob.matrix_world)
    n = link(bpy.data.objects.new(ob.name, me))
    bpy.data.objects.remove(ob)
    return n


def blend(objs, voxel, smooth, mat, name="blend", sub=1):
    """Fuse overlapping volumes into one skin with soft fillets, like a sculpt before moulding."""
    bpy.context.view_layer.update()
    bm = bmesh.new()
    for o in objs:
        o = realise(o)
        bm.from_mesh(o.data)
        bpy.data.objects.remove(o)
    me = bpy.data.meshes.new(name); bm.to_mesh(me); bm.free()
    ob = link(bpy.data.objects.new(name, me))
    m = ob.modifiers.new("r", "REMESH"); m.mode = 'VOXEL'; m.voxel_size = voxel; m.use_smooth_shade = True
    s = ob.modifiers.new("s", "SMOOTH"); s.factor = .5; s.iterations = smooth
    ob = realise(ob)
    ob.data.materials.clear(); ob.data.materials.append(mat)
    for p in ob.data.polygons:
        p.use_smooth = True; p.material_index = 0
    if sub:
        m = ob.modifiers.new("sub", "SUBSURF"); m.levels = m.render_levels = sub
    return ob


# ---------------------------------------------------------------- frames & IK
def frame(fwd, up):
    """Rotation whose +X is fwd and +Z is as close as possible to up."""
    x = V(fwd).normalized()
    u = V(up)
    z = (u - x * u.dot(x))
    z = z.normalized() if z.length > 1e-4 else x.orthogonal().normalized()
    y = z.cross(x)
    return Matrix((x, y, z)).transposed()


def ik(a, b, l1, l2, pole):
    a, b = V(a), V(b)
    d = b - a
    L = d.length
    n = d.normalized()
    s = max(1, L / (l1 + l2) * 1.002)
    l1, l2 = l1 * s, l2 * s
    x = (l1 * l1 - l2 * l2 + L * L) / (2 * L)
    h = math.sqrt(max(0, l1 * l1 - x * x))
    p = V(pole); p = p - n * p.dot(n)
    p = p.normalized() if p.length > 1e-4 else n.orthogonal().normalized()
    return a + n * x + p * h


# ---------------------------------------------------------------- surface decals
class Surface:
    """Projects 2D drawings onto a head so that printed features follow its volume.
    (u, v) are in head units, seen from the front (-Y local); +v is up."""

    def __init__(self, ob, M):
        dg = bpy.context.evaluated_depsgraph_get(); dg.update()
        e = ob.evaluated_get(dg)
        bm = bmesh.new(); bm.from_mesh(e.to_mesh()); bm.transform(ob.matrix_world)
        self.bvh = BVHTree.FromBMesh(bm); bm.free()
        self.M, self.Mi = M, M.inverted()
        self.R = M.to_3x3().normalized()

    def __call__(self, u, v, off=0.0):
        o = self.M @ V((u, -3, v))
        h = self.bvh.ray_cast(o, self.R @ Y)
        if h[0] is None:
            return self.M @ V((u, -.2, v)), self.R @ -Y
        n = h[1] if h[1].dot(self.R @ Y) < 0 else -h[1]
        return h[0] + n * off, n

    def tube(self, uv, r, mat, off=0.0, n=28, closed=False, power=2, name="line"):
        if closed:
            d = [_spline([V((*p, 0)) for p in uv + uv[:3]], (i / n * len(uv)) / (len(uv) + 2)) for i in range(n)]
            return ring(name, [self(p.x, p.y, off)[0] for p in d], r, mat)
        d = curve_pts([V((*p, 0)) for p in uv], n)
        k = len(d)
        rs = r if isinstance(r, list) else [r]
        return sweep(name, [self(p.x, p.y, off)[0] for p in d],
                     [_spline([float(q) for q in rs], i / (k - 1)) for i in range(k)], mat,
                     side=self(d[0].x, d[0].y)[1], segs=14, rings=k * 2, power=power)

    def patch(self, uv, mat, off=.004, n=48, rings=7, name="patch", dome=0.0):
        """Filled closed shape hugging the surface."""
        d = [_spline([V((*p, 0)) for p in uv + uv[:3]], (i / n * len(uv)) / (len(uv) + 2)) for i in range(n)]
        c = sum(d, V()) / n
        verts = [self(c.x, c.y, off + dome)[0]]
        for r in range(1, rings + 1):
            f = r / rings
            for p in d:
                q = c.lerp(p, f)
                verts.append(self(q.x, q.y, off + dome * math.sqrt(max(0, 1 - f * f)))[0])
        faces = [(0, 1 + k, 1 + (k + 1) % n) for k in range(n)]
        for r in range(rings - 1):
            for k in range(n):
                a, b = 1 + r * n + k, 1 + r * n + (k + 1) % n
                faces.append((a, a + n, b + n, b))
        ob = mesh_obj(name, verts, faces, mat)
        return ob


# ---------------------------------------------------------------- materials
class NT:
    def __init__(self, mat):
        self.t = mat.node_tree; self.n = self.t.nodes; self.l = self.t.links
        self.b = next(x for x in self.n if x.type == 'BSDF_PRINCIPLED')

    def node(self, kind, **kw):
        x = self.n.new(kind)
        for k, v in kw.items():
            if k.startswith("i_"):
                x.inputs[int(k[2:])].default_value = v
            else:
                setattr(x, k, v)
        return x

    def math(self, op, a, b=None, c=None):
        x = self.node('ShaderNodeMath', operation=op)
        for i, q in enumerate((a, b, c)):
            if q is None:
                continue
            if isinstance(q, (int, float)):
                x.inputs[i].default_value = q
            else:
                self.l.new(q, x.inputs[i])
        return x.outputs[0]

    def mix(self, f, a, b):
        x = self.node('ShaderNodeMix', data_type='RGBA')
        self.l.new(f, x.inputs[0])
        for i, q in ((6, a), (7, b)):
            if isinstance(q, tuple):
                x.inputs[i].default_value = q
            else:
                self.l.new(q, x.inputs[i])
        return x.outputs[2]


def _new(name):
    m = bpy.data.materials.new(name)
    if not m.node_tree:
        m.use_nodes = True
    return m, NT(m)


def flat_black():
    if "BLACK" not in _mats:
        m, t = _new("BLACK")
        e = t.node('ShaderNodeEmission'); e.inputs[0].default_value = srgb("#15131c")
        out = next(x for x in t.n if x.type == 'OUTPUT_MATERIAL')
        t.l.new(e.outputs[0], out.inputs[0])
        _mats["BLACK"] = m
    return _mats["BLACK"]


def plastic(color, rough=.3, coat=.0, sss=.08, stripes=None, name=None, peel=.02, seam=False, metal=0,
            alpha=1, trans=0, emit=0):
    """Vinyl. stripes=(color2, [(v0, v1), ...]) paints crisp bands along a sweep's length."""
    if BLACK["on"]:
        return flat_black()
    key = (color, rough, coat, sss, str(stripes), peel, seam, metal, alpha, trans, emit)
    if key in _mats:
        return _mats[key]
    m, t = _new(name or "plastic_" + color)
    b = t.b.inputs
    c = srgb(color)
    b["Base Color"].default_value = c
    b["Roughness"].default_value = rough
    b["Metallic"].default_value = metal
    b["Coat Weight"].default_value = coat
    b["Coat Roughness"].default_value = .06
    b["Subsurface Weight"].default_value = sss
    b["Subsurface Radius"].default_value = (1, .45, .3)
    b["Subsurface Scale"].default_value = .05
    b["IOR"].default_value = 1.46
    b["Transmission Weight"].default_value = trans
    b["Alpha"].default_value = alpha
    if emit:
        b["Emission Color"].default_value = c
        b["Emission Strength"].default_value = emit
    if stripes:
        uv = t.node('ShaderNodeUVMap')
        sp = t.node('ShaderNodeSeparateXYZ'); t.l.new(uv.outputs[0], sp.inputs[0])
        tot = None
        for a, z in stripes[1]:
            f = t.math('MULTIPLY', t.math('GREATER_THAN', sp.outputs[1], a), t.math('LESS_THAN', sp.outputs[1], z))
            tot = f if tot is None else t.math('MAXIMUM', tot, f)
        t.l.new(t.mix(tot, c, srgb(stripes[0])), t.b.inputs["Base Color"])
    if peel:
        co = t.node('ShaderNodeTexCoord')
        ns = t.node('ShaderNodeTexNoise'); ns.inputs["Scale"].default_value = 26; ns.inputs["Detail"].default_value = 2
        t.l.new(co.outputs["Object"], ns.inputs["Vector"])
        bp = t.node('ShaderNodeBump'); bp.inputs["Strength"].default_value = peel * 4
        bp.inputs["Distance"].default_value = .01
        h = ns.outputs[0]
        if seam:
            uv = t.node('ShaderNodeUVMap')
            sp = t.node('ShaderNodeSeparateXYZ'); t.l.new(uv.outputs[0], sp.inputs[0])
            q = t.math('ABSOLUTE', t.math('SUBTRACT', t.math('FRACT', t.math('MULTIPLY', sp.outputs[0], 2)), .5))
            line = t.math('SUBTRACT', 1, t.math('SMOOTH_MIN', t.math('MULTIPLY', q, 60), 1, .3))
            h = t.math('ADD', h, t.math('MULTIPLY', line, 6))
        t.l.new(h, bp.inputs["Height"])
        t.l.new(bp.outputs[0], t.b.inputs["Normal"])
        if coat:
            t.l.new(bp.outputs[0], t.b.inputs["Coat Normal"])
    _mats[key] = m
    return m


def fuzzy(color, light=None, masks=(), scale=170, depth=.35, sheen=.6, stripes=None, sheen_tint="#ffffff", tag=""):
    """Flocked vinyl or terry cloth. masks: [(empty, softness)] blend to 'light' inside the unit
    sphere of the empty, so a painted zone follows the pose with a crisp edge."""
    if BLACK["on"]:
        return flat_black()
    m, t = _new("fuzzy_" + color + tag)
    b = t.b.inputs
    b["Roughness"].default_value = .95
    b["Specular IOR Level"].default_value = .15
    b["Sheen Weight"].default_value = sheen
    b["Sheen Roughness"].default_value = .35
    b["Sheen Tint"].default_value = srgb(sheen_tint)
    co = t.node('ShaderNodeTexCoord')
    ns = t.node('ShaderNodeTexNoise'); ns.inputs["Scale"].default_value = scale; ns.inputs["Detail"].default_value = 3
    t.l.new(co.outputs["Object"], ns.inputs["Vector"])
    col = None
    c = srgb(color)
    for e, soft in masks:
        tc = t.node('ShaderNodeTexCoord', object=e)
        ln = t.node('ShaderNodeVectorMath', operation='LENGTH'); t.l.new(tc.outputs["Object"], ln.inputs[0])
        d = t.math('ADD', ln.outputs["Value"], t.math('MULTIPLY', t.math('SUBTRACT', ns.outputs[0], .5), .06))
        mr = t.node('ShaderNodeMapRange'); mr.clamp = True
        t.l.new(d, mr.inputs[0]); mr.inputs[1].default_value = 1 + soft; mr.inputs[2].default_value = 1 - soft
        at = t.node('ShaderNodeAttribute', attribute_name="limb")
        f = t.math('MULTIPLY', mr.outputs[0], t.math('LESS_THAN', at.outputs["Fac"], .5))
        col = t.mix(f, col or c, srgb(light))
    if stripes:
        uv = t.node('ShaderNodeUVMap')
        sp = t.node('ShaderNodeSeparateXYZ'); t.l.new(uv.outputs[0], sp.inputs[0])
        tot = None
        for a, z in stripes[1]:
            f = t.math('MULTIPLY', t.math('GREATER_THAN', sp.outputs[1], a), t.math('LESS_THAN', sp.outputs[1], z))
            tot = f if tot is None else t.math('MAXIMUM', tot, f)
        col = t.mix(tot, col or c, srgb(stripes[0]))
    dark = t.node('ShaderNodeMix', data_type='RGBA', blend_type='MULTIPLY')
    dark.inputs[0].default_value = depth
    if col is None:
        dark.inputs[6].default_value = c
    else:
        t.l.new(col, dark.inputs[6])
    rp = t.node('ShaderNodeMapRange'); t.l.new(ns.outputs[0], rp.inputs[0])
    rp.inputs[1].default_value = .3; rp.inputs[2].default_value = .65
    t.l.new(rp.outputs[0], dark.inputs[7])
    t.l.new(dark.outputs[2], t.b.inputs["Base Color"])
    bp = t.node('ShaderNodeBump'); bp.inputs["Strength"].default_value = .55; bp.inputs["Distance"].default_value = .02
    t.l.new(ns.outputs[0], bp.inputs["Height"]); t.l.new(bp.outputs[0], t.b.inputs["Normal"])
    return m


def resin(color, rough=.08, emit=0.0, alpha=.0, trans=.85):
    """Translucent clip-on effect part."""
    if BLACK["on"]:
        return flat_black()
    key = ("resin", color, rough, emit, trans)
    if key not in _mats:
        m, t = _new("resin_" + color)
        b = t.b.inputs
        b["Base Color"].default_value = srgb(color)
        b["Roughness"].default_value = rough
        b["Transmission Weight"].default_value = trans
        b["IOR"].default_value = 1.18
        b["Coat Weight"].default_value = .6
        b["Emission Color"].default_value = srgb(color)
        b["Emission Strength"].default_value = emit
        _mats[key] = m
    return _mats[key]


def empty_at(M, name="mask"):
    e = link(bpy.data.objects.new(name, None))
    e.matrix_world = M
    return e


# ---------------------------------------------------------------- hands
def hand(name, wrist, fwd, back, size, mat, curls, thumb=(.2, .3), side=1, spread=.12, n=3,
         finger=(.13, .52), palm=(.42, .40, .17), nails=None, voxel=.03, sub=1, thumb_out=.7, pads=None):
    """Sculpted hand. fwd: finger direction, back: normal of the back of the hand,
    side: +1 puts the thumb on local +Y. curls: per finger (or one) bend 0..1."""
    R = frame(fwd, back)
    M = Matrix.Translation(V(wrist)) @ (R.to_4x4()) @ Matrix.Diagonal((size, size, size, 1))
    px, py, pz = palm
    if isinstance(curls, (int, float)):
        curls = [curls] * n
    parts, tips, padpos = [], [], []
    parts.append(ellipsoid("palm", (px * .95, 0, 0), (px, py, pz)))
    parts.append(ellipsoid("palmpad", (px * .55, 0, -pz * .25), (px * .6, py * .72, pz)))
    fr, fl = finger
    for i in range(n):
        f = (i - (n - 1) / 2)                       # local -Y .. +Y
        y = f * (py * 2) / n * 1.06
        yaw = f * spread
        c = curls[i]
        ln = fl * (1 - .10 * abs(f) - (.06 if i == 0 else 0))
        p = V((px * 1.6 - .07 * abs(f), y, .01))
        ptsf = [p - V((px * .5, y * .25, 0)), p]
        a = 0
        for seg_l, w in ((.42, 1.45), (.33, 1.75), (.25, 1.2)):
            a += c * w
            d = V((math.cos(a), math.sin(yaw) * (1 - .6 * c), -math.sin(a)))
            p = p + d * (ln * seg_l)
            ptsf.append(p)
        parts.append(sweep("f", ptsf, [fr * .9, fr * 1.02, fr * 1.0, fr * .97, fr * .84], side=Y, segs=16, rings=26))
        tips.append((p, d, V((math.sin(a), 0, math.cos(a))), fr))
        padpos.append((ptsf[-2].lerp(p, .35), d, V((math.sin(a), 0, math.cos(a)))))
    ta, tc = thumb
    base = V((px * .45, side * py * .62, -pz * .15))
    d1 = V((math.cos(ta + thumb_out), side * math.sin(ta + thumb_out), -.25)).normalized()
    p1 = base + d1 * fl * .42
    d2 = (d1 + V((.5, -side * .9, -.5)) * tc).normalized()
    p2 = p1 + d2 * fl * .36
    d3 = (d2 + V((.25, -side * .9, -.4)) * tc).normalized()
    p3 = p2 + d3 * fl * .18
    parts.append(sweep("t", [base - d1 * .1, base + d1 * .06, p1, p2, p3], [fr * 1.2, fr * 1.3, fr * 1.15, fr * 1.05, fr * .9],
                       side=Z, segs=16, rings=24))
    tn = d3.cross(V((0, 0, 1))).cross(d3).normalized()
    tips.append((p3, d3, tn, fr * 1.02))
    # wrist plug
    parts.append(sweep("w", [(-.12, 0, 0), (px * .5, 0, 0)], [(py * .5, pz * .95), (py * .8, pz)], side=Y, segs=20))
    bpy.context.view_layer.update()
    ob = blend(parts, voxel, 4, mat, name, sub)
    ob.data.transform(M)
    if side * 1 and M.determinant() < 0:
        ob.data.flip_normals()
    out = [ob]
    if pads and max(curls) < .45:              # moulded paw pads
        for p, d, nrm in padpos:
            out.append(ellipsoid("pad", M @ (p - nrm * fr * .78), (fr * 1.0 * size, fr * .60 * size, fr * .3 * size), pads, R @ frame(d, nrm)))
        out.append(ellipsoid("pad", M @ V((px * .98, 0, -pz * .97)), (px * .52 * size, py * .60 * size, pz * .22 * size), pads, R))
    if nails:
        for p, d, nrm, r in tips:
            Rn = frame(d, nrm)
            q = M @ (p + d * r * .42 + nrm * r * .5)
            out.append(ellipsoid("nail", q, (r * .72 * size, r * .62 * size, r * .3 * size), nails, R @ Rn))
    return out


# ---------------------------------------------------------------- studio
def area(loc, target, size, power, color="#ffffff", sy=None, spread=None):
    d = bpy.data.lights.new("softbox", 'AREA')
    d.shape = 'RECTANGLE'; d.size = size; d.size_y = sy or size; d.energy = power; d.color = srgb(color)[:3]
    if spread:
        d.spread = spread
    o = link(bpy.data.objects.new("softbox", d))
    o.location = loc
    o.rotation_euler = (V(target) - V(loc)).to_track_quat('-Z', 'Y').to_euler()
    return o


def camera(loc, target, lens=85, ortho=None, shift=(0, 0)):
    c = bpy.data.cameras.new("cam"); o = link(bpy.data.objects.new("cam", c))
    o.location = loc
    o.rotation_euler = (V(target) - V(loc)).to_track_quat('-Z', 'Y').to_euler()
    c.lens = lens; c.shift_x, c.shift_y = shift
    c.clip_end = 500
    if ortho:
        c.type = 'ORTHO'; c.ortho_scale = ortho
    bpy.context.scene.camera = o
    return o


def world(color="#ffffff", strength=.35):
    w = bpy.data.worlds.new("w"); bpy.context.scene.world = w
    if not w.node_tree:
        w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == 'BACKGROUND')
    bg.inputs[0].default_value = srgb(color); bg.inputs[1].default_value = strength


def cyclorama(color, y=4, width=60, depth=14, height=30, z=0, rough=.55, r=3):
    prof = [(-depth, 0), (y - r, 0)] + [(y - r + r * math.sin(a), r - r * math.cos(a)) for a in
                                        [i / 16 * math.pi / 2 for i in range(1, 17)]] + [(y, height)]
    verts = [(sx * width / 2, py, z + pz) for sx in (-1, 1) for py, pz in prof]
    n = len(prof)
    return mesh_obj("cyc", verts, [(i, i + n, i + n + 1, i + 1) for i in range(n - 1)], plastic(color, rough, sss=0, peel=0))


def render(path, w, h, samples=64, transparent=False, exposure=0, view='Khronos PBR Neutral', bounces=6):
    s = bpy.context.scene
    s.render.engine = 'CYCLES'; s.cycles.device = 'CPU'
    s.cycles.samples = samples; s.cycles.use_denoising = True
    s.cycles.use_adaptive_sampling = True; s.cycles.adaptive_threshold = .02
    s.cycles.max_bounces = bounces; s.cycles.diffuse_bounces = 3; s.cycles.glossy_bounces = 3
    s.cycles.transmission_bounces = bounces; s.cycles.transparent_max_bounces = 8
    s.cycles.sample_clamp_indirect = 4
    s.cycles.caustics_reflective = s.cycles.caustics_refractive = False
    s.render.resolution_x, s.render.resolution_y = w, h
    s.render.film_transparent = transparent
    s.view_settings.view_transform = view
    s.view_settings.exposure = exposure
    s.render.filepath = path
    s.render.image_settings.color_mode = 'RGBA' if transparent else 'RGB'
    s.render.threads_mode = 'FIXED'; s.render.threads = 7
    bpy.ops.render.render(write_still=True)
