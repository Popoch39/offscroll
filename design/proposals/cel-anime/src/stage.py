"""blender -b -P stage.py -- <out dir> : the match mock-up, rendered as a stage layer and a fighter layer."""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
import numpy as np
import json
import cel
import poses
import izzi
import bourdon
from sdf import *
from fig import *

out = sys.argv[sys.argv.index('--') + 1]
fine = float(sys.argv[sys.argv.index('--') + 2]) if len(sys.argv) > sys.argv.index('--') + 2 else .8
W, H, PPM, LENS = 2560, 1440, 131, 62
s = cel.reset(48)
dist = W * LENS / 36 / PPM
el = np.radians(4.5)
CZ = 1.95
cam = cel.camera((0, -dist * np.cos(el), CZ + dist * np.sin(el)), (0, 0, CZ), LENS, (W, H))
cel.set_light((-.42, -.62, .72), (.75, .45, .45), '#fff0cf', .8)

INK = '#2a1a4a'
STONE = ('#d9cdea', '#9c8cc6', '#7566a6')
DECK = ('#f2e6ee', '#b9a4d2', '#8f7bb4')
WOOD = ('#a884b8', '#74589a', '#574080')
DARK = ('#5b4a8c', '#43356f', '#352959')
GOLDM = ('#f0c878', '#bb8560', '#8d5f5c')
BRONZE = ('#7fb0b8', '#54789c', '#415a86')


def extr(o, y0, y1):
    """Extrude a convex outline [(x, z)...] along y with split normals and mitred hull normals."""
    o = np.asarray(o, float)
    n = len(o)
    c = o.mean(0)
    area = sum(o[i][0] * o[(i + 1) % n][1] - o[(i + 1) % n][0] * o[i][1] for i in range(n))
    if area < 0:
        o = o[::-1]
    en = np.array([[(o[(i + 1) % n] - o[i])[1], -(o[(i + 1) % n] - o[i])[0]] for i in range(n)])
    en /= np.linalg.norm(en, axis=1, keepdims=True)
    P, N, HN, F = [], [], [], []

    def add(p, nn, h):
        P.append(p)
        N.append(nn)
        HN.append(h)
        return len(P) - 1
    vh = [en[i - 1] + en[i] for i in range(n)]
    for i in range(n):
        j = (i + 1) % n
        q = []
        for k, y, sy in ((i, y0, -1), (j, y0, -1), (j, y1, 1), (i, y1, 1)):
            q.append(add((o[k][0], y, o[k][1]), (en[i][0], 0, en[i][1]), (vh[k][0], sy, vh[k][1])))
        F.append(q[::-1])
    for y, sy in ((y0, -1), (y1, 1)):
        ids = [add((o[k][0], y, o[k][1]), (0, sy, 0), (vh[k][0], sy, vh[k][1])) for k in range(n)]
        for i in range(1, n - 1):
            a, b, c_ = ids[0], ids[i], ids[i + 1]
            F.append([a, b, c_, a] if sy < 0 else [a, c_, b, a])
    return dict(P=np.array(P, float), N=np.array(N, float), H=np.array(HN, float), F=np.array(F), attrs={})


def bx(x0, x1, z0, z1, y0, y1):
    return extr([(x0, z0), (x1, z0), (x1, z1), (x0, z1)], y0, y1)


def M(n, c, **k):
    return cel.cel('st_' + n, c, ink=INK, rim=False, **k)


stage_objs = []


def put(name, m, mat, px=2.2):
    before = set(bpy.data.objects)
    cel.add_part(name, m, mat, px, shadow=False)
    stage_objs.extend(set(bpy.data.objects) - before)


XW, YD = 5.7, 1.35
put('deck', bx(-XW, XW, -.20, 0, -YD, YD), M('deck', DECK), 3)
put('lip', bx(-XW - .06, XW + .06, -.30, -.16, -YD - .07, YD), M('gold', GOLDM), 2.4)
put('frieze', bx(-XW + .1, XW - .1, -.78, -.30, -YD, YD), M('stone', STONE), 2.4)
put('base', bx(-XW + .02, XW - .02, -.92, -.78, -YD - .06, YD), M('stone', STONE), 2.4)
put('hull', extr([(-5.2, -.92), (5.2, -.92), (4.2, -1.55), (-4.2, -1.55)], -1.15, 1.1), M('dark', DARK), 2.4)
put('hull2', extr([(-3.5, -1.55), (3.5, -1.55), (2.3, -2.15), (-2.3, -2.15)], -.9, .9), M('dark2', WOOD), 2.4)
line = cel.ink_mat_flat('#a893c4')
for i, x in enumerate(np.linspace(-XW, XW, 20)[1:-1]):
    put('pl%d' % i, bx(x - .013, x + .013, .001, .003, -YD, YD), line, 0)
put('undershade', bx(-XW + .1, XW - .1, -.36, -.30, -YD - .008, -YD), M('ush', (STONE[1],) * 3), 0)
# rope swags and festival pennants
for i in range(6):
    x0, x1 = -5.4 + i * 1.8, -3.6 + i * 1.8
    t = np.linspace(0, 1, 40)
    C_ = np.stack([x0 + (x1 - x0) * t, 0 * t - YD - .10, -.86 - .30 * 4 * t * (1 - t)], 1)
    for k in range(2):
        ph = t * 34 + k * np.pi
        put('sw%d%d' % (i, k), sweep(C_ + np.stack([0 * t, np.cos(ph), np.sin(ph)], 1) * .022, .032, .032, (0, 0, 1), 'round', 10), M('rope%d' % k, (('#f2e4e6', '#b9a4d2', '#8f7bb4'), ('#c98aa8', '#8d6c97', '#6d5080'))[k]), 1.6)
    put('sk%d' % i, mesh(ell((x0, -YD - .10, -.86), (.075, .06, .075)), .008), M('gold', GOLDM), 1.8)
put('skE', mesh(ell((5.4, -YD - .10, -.86), (.075, .06, .075)), .008), M('gold', GOLDM), 1.8)
for i, x in enumerate((-3.6, -1.2, 1.2, 3.6)):
    put('bn%d' % i, extr([(x - .34, -.93), (x + .34, -.93), (x + .34, -1.62), (x, -1.90), (x - .34, -1.62)], -1.26, -1.24), M('ban%d' % (i % 2), (('#d98a9c', '#96648c', '#734c78'), ('#7fa6c4', '#5b7aa8', '#475f90'))[i % 2]), 2.0)
    put('bd%d' % i, extr([(x, -1.14), (x + .15, -1.36), (x, -1.58), (x - .15, -1.36)], -1.28, -1.262), M('gold', GOLDM), 0)
for i, x in enumerate(np.linspace(-5.2, 5.2, 21)):
    t = np.linspace(0, np.pi, 9)
    o = [(x - .15, -.74), (x + .15, -.74)] + [(x + .15 * np.cos(a), -.53 + .15 * np.sin(a)) for a in t]
    put('ar%d' % i, extr(o, -YD - .012, -YD), M('arch', (('#6f5f9f', '#54467f', '#43366a') if i % 2 else ('#c8a2b8', '#8d6c97', '#6d5080'))), 1.4)
# the great bronze bell hanging below the quay
prof, nb = bourdon.profile()
put('keelbell', lathe(np.asarray(prof) * 1.0, (0, -.2, -2.62), np.eye(3), 96), M('bronze', BRONZE), 2.4)
for sx in (-1, 1):
    put('post%d' % sx, bx(sx * 5.2 - .09, sx * 5.2 + .09, 0, .95, .75, .93), M('wood', WOOD), 2.2)
    put('cap%d' % sx, mesh(ell((sx * 5.2, .84, 1.05), (.17, .17, .17)), .012), M('lamp', ('#ffd98c', '#e9a06a', '#c47a64')), 2.2)

PLAT = [(-3.35, 2.35), (3.35, 2.35), (0, 4.55)]
for k, (x, z) in enumerate(PLAT):
    put('p%d' % k, bx(x - 1.42, x + 1.42, z - .10, z, -.75, .75), M('deck', DECK), 2.6)
    put('pg%d' % k, bx(x - 1.46, x + 1.46, z - .19, z - .09, -.80, .75), M('gold', GOLDM), 2.2)
    put('pb%d' % k, extr([(x - 1.15, z - .19), (x + 1.15, z - .19), (x + .75, z - .38), (x - .75, z - .38)], -.55, .5), M('dark', DARK), 2.2)
    put('pl%dL' % k, mesh(ell((x, -.1, z - .60), (.21, .21, .19)), .012), M('lamp', ('#ffd98c', '#e9a06a', '#c47a64')), 2.2)
    for j, xx in enumerate((x - .7, x, x + .7)):
        put('pp%d%d' % (k, j), bx(xx - .012, xx + .012, z + .001, z + .003, -.75, .75), line, 0)

anchors = {'plat%d' % i: (x, 0, z) for i, (x, z) in enumerate(PLAT)}
anchors.update(edgeL=(-XW, 0, 0), edgeR=(XW, 0, 0), ground=(0, 0, 0))
before = set(bpy.data.objects)
pa = dict(poses.IZZI['fsmash'], fine=fine)
fa = izzi.build(pa).place(pos=(-2.38, -.15, .01))
fa.emit('A_', line=.62)
pb = dict(poses.BOURDON['hurt'], fine=fine)
fb = bourdon.build(pb).mirror().place(pos=(1.55, -.15, 1.15), pitch=16, k=.88, pivot=(0, 0, 1.2))
fb.emit('B_', line=.62)
fighters = [o for o in bpy.data.objects if o not in before]
anchors.update({'A_' + k: q for k, q in fa.anchors.items()})
anchors.update({'B_' + k: q for k, q in fb.anchors.items()})
for o in fighters:
    o.visible_camera = False
cel.render(out + '/stage.png', anchors)
for o in fighters:
    o.visible_camera = True
for o in stage_objs:
    o.hide_render = True
cel.render(out + '/fighters.png')
print('stage done')
