"""blender -b -P preview.py -- A|B pose out.png [w h samples cx cz height]"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import toykit as tk
from toykit import *
a = sys.argv[sys.argv.index("--") + 1:]
reset()
import figures, poses
who, pose, out = a[:3]
w, h, spp = [int(x) for x in a[3:6]] if len(a) > 5 else (560, 700, 24)
cx, cz, H = [float(x) for x in a[6:9]] if len(a) > 8 else (0.1, 1.3, 3.3)
(figures.build_plouf if who == "A" else figures.build_lumbar)((poses.A if who == "A" else poses.B)[pose])
world("#ffffff", .45)
cyclorama("#F2A28C" if who == "A" else "#9CCFC2", z=0 if pose == "idle" else -3)
T = (cx, 0, cz)
area((-3.5, -5, 5.5), T, 3, 420)
area((5, -3, 3), T, 2.5, 160)
area((1.5, 3.4, 5.5), T, 2.5, 320)
yaw = float(a[9]) if len(a) > 9 else 0
d = Matrix.Rotation(math.radians(yaw), 3, 'Z') @ V((0, -14, 1.6))
camera(V(T) + d, T, lens=36 * 14.09 / H * (h / max(w, h)) if h >= w else 36 * 14.09 / (H * w / h))
render(out, w, h, spp)
