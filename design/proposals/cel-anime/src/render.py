"""blender -b -P render.py -- <izzi|bourdon> <pose> <out.png> [key=value ...]
Keys: w h lens dist cz cx yaw pitch(cam height) fine samples line sil"""
import os
import sys
import time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import cel
import poses

a = sys.argv[sys.argv.index('--') + 1:]
who, pose, out = a[:3]
o = dict(w=600, h=1000, lens=85, ppm=440, cx=0, cz=.95, yaw=0, elev=5, fine=.7, samples=24, line=1.0, key=1, sil='')
for kv in a[3:]:
    k, val = kv.split('=')
    o[k] = val if k == 'sil' else float(val)
t = time.time()
mod = __import__(who)
P = dict(getattr(poses, who.upper())[pose])
P['fine'] = o['fine']
s = cel.reset(int(o['samples']))
fig = mod.build(P)
if o['yaw']:
    fig.place(yaw=o['yaw'])
w, h = int(o['w']), int(o['h'])
dist = w * o['lens'] / 36 / o['ppm']
el = np.radians(o['elev'])
if pose == 'hero':
    loc, tgt, lens, roll = poses.HERO_CAM[who]
else:
    loc, tgt, lens, roll = (o['cx'], -dist * np.cos(el), o['cz'] + dist * np.sin(el)), (o['cx'], 0, o['cz']), o['lens'], 0
cam = cel.camera(loc, tgt, lens, (w, h), roll)
# key light and rim are fixed to the camera so shadow shapes stay designed in every shot
cr, cu, cb = np.array(cam.matrix_world)[:3, :3].T
key = cr * .42 + cu * .66 + cb * .62 if o['key'] > 0 else -cr * .42 + cu * .66 + cb * .62
cel.set_light(key, -cr * .75 * np.sign(o['key']) + cu * .45 - cb * .45, dict(izzi='#fff0b8', bourdon='#9ff5e4')[who], .85)
fig.emit(line=o['line'], silhouette=o['sil'] or None)
cel.render(out, fig.anchors)
print('done', who, pose, round(time.time() - t, 1), 's')
