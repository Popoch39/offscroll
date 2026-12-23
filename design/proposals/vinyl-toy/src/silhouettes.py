"""blender -b -P silhouettes.py -- out.png   transparent black shapes, idle and forward smash"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import toykit
from toykit import *
a = sys.argv[sys.argv.index("--") + 1:]
reset()
BLACK["on"] = True
import figures, poses
from setpieces import placed
from studio import frame_camera
for x, fn, p in ((-5.75, figures.build_plouf, poses.A["idle"]), (-3.0, figures.build_plouf, poses.A["fsmash"]),
                 (-.05, figures.build_lumbar, poses.B["idle"]), (3.88, figures.build_lumbar, poses.B["fsmash"])):
    placed(fn, p, at=(x, 0, 0))
world("#ffffff", 1)
frame_camera((.02, 0, 1.50), 1600, 900, 8.0, dist=34, rise=.05)
render(a[0], 1600, 900, 32, transparent=True, view='Standard')
