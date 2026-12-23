"""Cel shading, inverted-hull ink and rendering helpers for Blender EEVEE."""
import bpy
import json
import math
import numpy as np
from mathutils import Matrix, Vector
from bpy_extras.object_utils import world_to_camera_view

STATE = dict(L=np.array([-.45, -.6, .66]), rim=np.array([.8, .5, .35]), rimcol='#ffffff', rimamt=.0, flat=None)


def lin(h):
    h = h.lstrip('#')
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(x / 12.92 if x <= .04045 else ((x + .055) / 1.055) ** 2.4 for x in c) + (1,)


def reset(samples=48):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = 'BLENDER_EEVEE'
    s.eevee.taa_render_samples = samples
    s.eevee.use_raytracing = False
    s.view_settings.view_transform = 'Standard'
    s.render.film_transparent = True
    s.render.image_settings.file_format = 'PNG'
    s.render.image_settings.color_mode = 'RGBA'
    w = bpy.data.worlds.new('w')
    w.use_nodes = True
    w.node_tree.nodes['Background'].inputs[0].default_value = (0, 0, 0, 1)
    s.world = w
    return s


def set_light(L, rim=None, rimcol='#ffffff', rimamt=0.0):
    L = np.asarray(L, float)
    STATE['L'] = L / np.linalg.norm(L)
    if rim is not None:
        rim = np.asarray(rim, float)
        STATE['rim'] = rim / np.linalg.norm(rim)
    STATE['rimcol'], STATE['rimamt'] = rimcol, rimamt
    d = bpy.data.lights.new('sun', 'SUN')
    d.energy = math.pi
    d.angle = 0
    d.use_shadow = True
    d.shadow_maximum_resolution = .001
    o = bpy.data.objects.new('sun', d)
    o.rotation_mode = 'QUATERNION'
    o.rotation_quaternion = Vector(STATE['L']).to_track_quat('Z', 'Y')
    bpy.context.scene.collection.objects.link(o)


class G:
    """Tiny node-graph builder."""

    def __init__(self, tree):
        self.t = tree

    def n(self, typ, **kw):
        n = self.t.nodes.new(typ)
        for k, val in kw.items():
            setattr(n, k, val)
        return n

    def put(self, sock, val):
        if hasattr(val, 'is_output') or isinstance(val, bpy.types.NodeSocket):
            self.t.links.new(val, sock)
        else:
            sock.default_value = val

    def m(self, op, a, b=0.0, c=0.0, clamp=False):
        n = self.n('ShaderNodeMath', operation=op, use_clamp=clamp)
        for i, x in enumerate((a, b, c)):
            self.put(n.inputs[i], x)
        return n.outputs[0]

    def dot(self, a, b):
        n = self.n('ShaderNodeVectorMath', operation='DOT_PRODUCT')
        self.put(n.inputs[0], a)
        self.put(n.inputs[1], b)
        return n.outputs['Value']

    def step(self, x, t, w=.02):
        return self.m('ADD', self.m('DIVIDE', self.m('SUBTRACT', x, t), w), .5, clamp=True)

    def mix(self, f, a, b, mode='MIX'):
        n = self.n('ShaderNodeMix', data_type='RGBA', blend_type=mode)
        self.put(n.inputs[0], f)
        self.put(n.inputs[6], a)
        self.put(n.inputs[7], b)
        return n.outputs[2]

    def attr(self, name):
        return self.n('ShaderNodeAttribute', attribute_name=name).outputs['Fac']


def cel(name, base, zones=(), ink='#1a0b26', tex=None, t1=.16, t2=-.5, hi=None, hi_t=.93, rim=True, overlay=None, flat=False, shadow=True):
    """base: (lit, shade, deep) hexes. zones: [(attr, threshold, (lit, shade, deep), ink_width)].
    tex: (image, attr_x, attr_y, scale, tint1, tint2) multiplies its own colour in shadow.
    overlay: (image, attr_x, attr_y, scale, mask_attr) alpha-over drawing, e.g. the face."""
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    mt = bpy.data.materials.new(name)
    mt.use_nodes = True
    t = mt.node_tree
    t.nodes.clear()
    g = G(t)
    cols = [lin(c) for c in base]
    for zone in zones:
        at, th, zc = zone[:3]
        a = g.attr(at)
        f = g.step(a, th, zone[4] if len(zone) > 4 else .0008)
        cols = [g.mix(f, c, lin(z)) for c, z in zip(cols, zc)]
        if len(zone) > 3 and zone[3]:
            w = zone[3]
            e = g.m('SUBTRACT', 1.0, g.step(g.m('ABSOLUTE', g.m('SUBTRACT', a, th)), w, w * .5))
            cols = [g.mix(e, c, lin(ink)) for c in cols]
    if tex:
        img, ax, ay, sc, k1, k2 = tex
        cv = g.n('ShaderNodeCombineXYZ')
        g.put(cv.inputs[0], g.m('MULTIPLY_ADD', g.attr(ax), sc[0], sc[2]))
        g.put(cv.inputs[1], g.m('MULTIPLY_ADD', g.attr(ay), sc[1], sc[3]))
        im = g.n('ShaderNodeTexImage', image=img, extension='EXTEND')
        g.put(im.inputs[0], cv.outputs[0])
        a = im.outputs['Alpha']
        c = im.outputs['Color']
        cols = [g.mix(a, cols[0], c), g.mix(a, cols[1], g.mix(1.0, c, lin(k1), 'MULTIPLY')), g.mix(a, cols[2], g.mix(1.0, c, lin(k2), 'MULTIPLY'))]
    ov = None
    if overlay:
        img, ax, ay, sc, mk = overlay
        cv = g.n('ShaderNodeCombineXYZ')
        g.put(cv.inputs[0], g.m('MULTIPLY_ADD', g.attr(ax), sc[0], sc[2]))
        g.put(cv.inputs[1], g.m('MULTIPLY_ADD', g.attr(ay), sc[1], sc[3]))
        im = g.n('ShaderNodeTexImage', image=img, extension='CLIP')
        g.put(im.inputs[0], cv.outputs[0])
        a = g.m('MULTIPLY', im.outputs['Alpha'], g.step(g.attr(mk), 0, .02))
        ov = (im.outputs['Color'], a)
    geo = g.n('ShaderNodeNewGeometry')
    N, V = geo.outputs['Normal'], geo.outputs['Incoming']
    L = tuple(STATE['L'])
    if flat:
        col = cols[0]
        lit = None
    else:
        half = g.dot(N, L)
        form = g.step(half, t1, .025)
        if shadow:
            df = g.n('ShaderNodeBsdfDiffuse')
            df.inputs[0].default_value = (1, 1, 1, 1)
            sr = g.n('ShaderNodeShaderToRGB')
            t.links.new(df.outputs[0], sr.inputs[0])
            sep = g.n('ShaderNodeSeparateColor')
            t.links.new(sr.outputs[0], sep.inputs[0])
            ratio = g.m('DIVIDE', sep.outputs[0], g.m('MAXIMUM', half, .05))
            form = g.m('MULTIPLY', form, g.step(ratio, .5, .3))
        lit = form
        deep = g.m('SUBTRACT', 1.0, g.step(half, t2, .03))
        col = g.mix(form, g.mix(deep, cols[1], cols[2]), cols[0])
        if hi:
            H = unit3(STATE['L'] + np.array([0, -1, 0.0]))
            vm = g.n('ShaderNodeVectorMath', operation='ADD')
            g.put(vm.inputs[0], V)
            g.put(vm.inputs[1], L)
            nm = g.n('ShaderNodeVectorMath', operation='NORMALIZE')
            t.links.new(vm.outputs[0], nm.inputs[0])
            s = g.m('MULTIPLY', g.step(g.dot(N, nm.outputs[0]), hi_t, .0025), form)
            col = g.mix(s, col, lin(hi))
        if rim and STATE['rimamt'] > 0:
            fr = g.m('SUBTRACT', 1.0, g.m('ABSOLUTE', g.dot(N, V)))
            r = g.m('MULTIPLY', g.step(fr, .70, .03), g.step(g.dot(N, tuple(STATE['rim'])), .35, .05))
            r = g.m('MULTIPLY', r, STATE['rimamt'])
            col = g.mix(r, col, lin(STATE['rimcol']))
    if ov:
        c, a = ov
        if lit is not None:
            c = g.mix(g.m('MULTIPLY', g.m('SUBTRACT', 1.0, lit), .45), c, g.mix(1.0, c, lin('#9a6a98'), 'MULTIPLY'))
        col = g.mix(a, col, c)
    em = g.n('ShaderNodeEmission')
    g.put(em.inputs[0], col)
    out = g.n('ShaderNodeOutputMaterial')
    t.links.new(em.outputs[0], out.inputs[0])
    mt['ink'] = ink
    return mt


def unit3(a):
    return a / np.linalg.norm(a)


def ink_mat(hexcol):
    n = 'ink' + hexcol
    if n in bpy.data.materials:
        return bpy.data.materials[n]
    m = bpy.data.materials.new(n)
    m.use_nodes = True
    m.use_backface_culling = True
    t = m.node_tree
    t.nodes.clear()
    e = t.nodes.new('ShaderNodeEmission')
    e.inputs[0].default_value = lin(hexcol)
    o = t.nodes.new('ShaderNodeOutputMaterial')
    t.links.new(e.outputs[0], o.inputs[0])
    return m


def to_obj(name, md, mat, normals=True):
    P, F = md['P'], md['F']
    me = bpy.data.meshes.new(name)
    me.vertices.add(len(P))
    me.vertices.foreach_set('co', P.astype(np.float32).ravel())
    # quads whose last index repeats are stored as triangles
    tri = (F[:, 3] == F[:, 0])
    ls = np.where(tri, 3, 4)
    st = np.r_[0, np.cumsum(ls)[:-1]]
    keep = np.ones((len(F), 4), bool)
    keep[tri, 3] = False
    me.loops.add(int(ls.sum()))
    me.loops.foreach_set('vertex_index', F[keep].astype(np.int32))
    me.polygons.add(len(F))
    me.polygons.foreach_set('loop_start', st.astype(np.int32))
    me.update(calc_edges=True)
    me.polygons.foreach_set('use_smooth', np.ones(len(F), bool))
    if normals:
        me.normals_split_custom_set_from_vertices(md['N'].astype(np.float32))
    for k, a in md.get('attrs', {}).items():
        at = me.attributes.new(k, 'FLOAT', 'POINT')
        at.data.foreach_set('value', np.asarray(a, np.float32))
    o = bpy.data.objects.new(name, me)
    if mat:
        me.materials.append(mat)
    bpy.context.scene.collection.objects.link(o)
    return o


def camera(loc, target, lens=50, res=(1600, 2000), roll=0, ortho=None, shift=(0, 0)):
    s = bpy.context.scene
    cd = bpy.data.cameras.new('cam')
    cd.lens = lens
    cd.sensor_width = 36
    cd.sensor_fit = 'HORIZONTAL'
    cd.clip_start = .01
    cd.shift_x, cd.shift_y = shift
    if ortho:
        cd.type = 'ORTHO'
        cd.ortho_scale = ortho
    o = bpy.data.objects.new('cam', cd)
    o.location = loc
    q = (Vector(target) - Vector(loc)).to_track_quat('-Z', 'Y')
    o.rotation_mode = 'QUATERNION'
    o.rotation_quaternion = q @ Matrix.Rotation(math.radians(roll), 3, 'Z').to_quaternion()
    s.collection.objects.link(o)
    s.camera = o
    s.render.resolution_x, s.render.resolution_y = res
    bpy.context.view_layer.update()
    return o


def add_part(name, md, mat, px=3.0, res_k=1.0, shadow=True, silhouette=None):
    """Link a mesh with its ink hull. px is the line weight in output pixels."""
    s = bpy.context.scene
    cam = s.camera
    if silhouette:
        mat = ink_mat_flat(silhouette)
    o = to_obj(name, md, mat)
    o.visible_shadow = shadow
    if px <= 0:
        return o
    P, N = md['P'], md['N']
    if cam.data.type == 'ORTHO':
        w = np.full(len(P), cam.data.ortho_scale / s.render.resolution_x)
    else:
        M = np.array(cam.matrix_world.inverted())
        z = -(P @ M[2, :3] + M[2, 3])
        w = np.maximum(z, .05) * 36 / cam.data.lens / s.render.resolution_x
    side = np.clip(-(N @ STATE['L']) * .5 + .5, 0, 1)
    k = px * (.62 + .75 * side)
    h = dict(P=P + md.get('H', N) * (w * k)[:, None], N=-N, F=md['F'][:, ::-1])
    tri = md['F'][:, 3] == md['F'][:, 0]
    if tri.any():
        h['F'] = np.where(tri[:, None], md['F'][:, [0, 2, 1, 0]], h['F'])
    ho = to_obj(name + '_ink', h, ink_mat(silhouette or mat.get('ink', '#1a0b26')), normals=False)
    ho.visible_shadow = False
    return o


def ink_mat_flat(hexcol):
    n = 'flat' + hexcol
    if n in bpy.data.materials:
        return bpy.data.materials[n]
    m = ink_mat(hexcol).copy()
    m.name = n
    m.use_backface_culling = False
    return m


def project(pts):
    """World points -> output pixel coordinates (top-left origin) plus pixels per metre."""
    s = bpy.context.scene
    cam = s.camera
    out = {}
    rx, ry = s.render.resolution_x, s.render.resolution_y
    for k, p in pts.items():
        c = world_to_camera_view(s, cam, Vector(p))
        ppm = rx / cam.data.ortho_scale if cam.data.type == 'ORTHO' else rx * cam.data.lens / 36 / max(c.z, .01)
        out[k] = [round(c.x * rx, 1), round((1 - c.y) * ry, 1), round(ppm, 1)]
    return out


def render(path, anchors=None):
    s = bpy.context.scene
    s.render.filepath = path
    bpy.ops.render.render(write_still=True)
    if anchors:
        json.dump(project(anchors), open(path.replace('.png', '.json'), 'w'), indent=1)
