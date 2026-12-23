"""blender -b -P hud.py -- out.png [scale samples]   moulded damage plates, transparent, 2560x400"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from toykit import *
a = sys.argv[sys.argv.index("--") + 1:]
reset()
import figures, poses
from setpieces import *
k = float(a[1]) if len(a) > 1 else 1
W, H = int(2560 * k), int(400 * k)
ink = plastic("#241C3A", .35, .4, 0)
cream = plastic("#FFF6E6", .3, .4, .1)


def plate(x, rim, name, pct, pcol, stocks):
    box("rim", (x, 0, 1.02), (5.9, .5, 1.72), rim, .24)
    box("face", (x, -.24, 1.02), (5.6, .12, 1.42), ink, .05)
    for sx in (-2.78, 2.78):
        ellipsoid("rivet", (x + sx, -.27, 1.72), (.07, .04, .07), cream)
    text(name, (x + 1.05, -.36, .53), .32, cream, .015, bevel=.006)
    text(pct, (x + 1.05, -.40, 1.24), 1.32, plastic(pcol, .2, .8, .1, emit=.25), .06, bevel=.022)
    for i in range(3):
        c = V((x - 2.3 + i * .54, -.42, .62))
        stocks(c, i)


def flower_stock(c, i):
    flower_col = figures.A_COL["yellow"]
    figures.flower(c, (0, -1, .15), .25, plastic(flower_col, .28, .5, .1), plastic("#FF5A1F", .24, .7), 6, .5)


def towel_stock(c, i):
    if i == 2:                                  # lost stock: an empty peg
        ring("peg", [c + V((math.cos(t) * .16, 0, math.sin(t) * .13)) for t in figures._circ(32)], .022, plastic("#6A5F8A", .5, 0, 0))
        return
    for j in range(3):
        box("t", c + V((0, 0, -.11 + j * .11)), (.40, .16, .105), cream, .045)
        box("s", c + V((-.08, -.072, -.11 + j * .11)), (.07, .03, .10), plastic("#3E7BD6", .4, .2), .012)


for x, fn, ps, s, dz, dx in ((-5.6, figures.build_plouf, poses.A["idle"], 1.0, .32, -1.75), (5.6, figures.build_lumbar, poses.B["hero"], .80, .42, -1.75)):
    placed(fn, ps, at=(x + dx, 1.4, dz), scale=s)
plate(-5.6, plastic("#FFC21A", .28, .5, .1), "MADAME PLOUF", "37%", "#FFE27A", flower_stock)
plate(5.6, plastic("#8D6BE0", .28, .5, .1), "LUMBAR", "112%", "#FF6A3D", towel_stock)
world("#ffffff", .7)
area((-9, -14, 12), (0, 0, 1), 9, 2600)
area((12, -9, 6), (0, 0, 1), 6, 700)
area((0, 7, 9), (0, 0, 1), 12, 1500, sy=3)
camera((0, -40, 2.0), (0, 0, 2.0), ortho=25.6)
render(a[0], W, H, int(a[2]) if len(a) > 2 else 64, transparent=True)
