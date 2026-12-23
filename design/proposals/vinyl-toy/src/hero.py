"""blender -b -P hero.py -- A|B out.png [scale samples]"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from toykit import *
a = sys.argv[sys.argv.index("--") + 1:]
reset()
import figures, poses
from setpieces import *
from studio import *
who, out = a[:2]
k = float(a[2]) if len(a) > 2 else 1
spp = int(a[3]) if len(a) > 3 else 80
W, H = int(1600 * k), int(2000 * k)

if who == "A":
    # she stands on her starting block, in a puddle of resin
    bz = .46
    placed(figures.build_plouf, poses.A["hero"], at=(0, 0, bz))
    white = plastic("#FFF8EA", .25, .6)
    box("block", (-.12, .02, bz / 2 - .02), (1.30, 1.12, bz - .05), white, .09)
    box("grip", (-.12, .02, bz - .045), (1.20, 1.02, .085), plastic("#12B5C9", .55, 0), .035)
    text("74", (-.12, -.56, bz / 2 - .035), .34, plastic("#FF5A1F", .22, .6), .02)
    disc((0, .1, -.06), 1.60, .12, plastic("#FFC21A", .28, .5), bevel=.05)
    disc((0, .1, .0), 1.44, .03, white, bevel=.012)
    ellipsoid("puddle", (.02, .06, .01), (1.36, 1.24, .035), resin("#7FE3F7", .04, .25, trans=.8), seg=64)
    for x, y, r in ((1.02, -.58, .10), (1.18, -.35, .055), (-1.04, -.66, .075), (.82, -.86, .045), (-1.22, -.3, .05)):
        ellipsoid("drop", (x, y, r * .7), r, resin("#58CDEB", .04, .06, trans=.85))
    disc((.25, 3.3, 2.05), 2.05, .16, plastic("#8FD6EE", .45, 0, 0), bevel=.06).rotation_euler.x = math.pi / 2
    # the kick throws a ribbon of water
    wat = resin("#C9F6FF", .03, .22, trans=.8)
    arc = [V((.30, -.30, .55)), V((.98, -.40, .72)), V((1.36, -.42, 1.30)), V((1.42, -.38, 2.0)), V((1.30, -.34, 2.62)), V((1.12, -.32, 2.98))]
    sweep("ribbon", arc, [(.004, .004), (.05, .025), (.085, .035), (.08, .035), (.045, .03), (.004, .004)], wat,
          side=[V((0, 0, 1)), V((-.35, 0, 1)), V((-1, 0, .45)), V((-1, 0, 0)), V((-1, 0, -.3)), V((-.8, 0, -.6))], segs=24, rings=90)
    for x, z, r in ((1.22, 3.12, .05), (1.02, 3.22, .035), (1.52, 2.52, .045), (1.55, 1.75, .035), (1.36, 2.92, .028), (.62, .82, .04)):
        ellipsoid("drop", (x, -.36, z), r, wat)
    T = (.03, 0, 1.78)
    studio(T, 1.05, "#5FBFE6", z=-.12, back=6.5, rim=1.1, fill=1.9, amb=.5, key_col="#FFEBD0")
    frame_camera(T, W, H, 4.3)
else:
    bz = .30
    placed(figures.build_lumbar, poses.B["hero"], at=(0, 0, bz))
    stone = plastic("#FFF3E2", .3, .5, .1)
    disc((0, .1, bz / 2), 1.62, bz, stone, bevel=.07, sides=8)
    disc((0, .1, .07), 1.74, .15, plastic("#3E7BD6", .25, .6), bevel=.05, sides=8)
    foam = plastic("#FFFFFF", .35, .4, .3, peel=0)
    # soap and foam
    R = Matrix.Rotation(-.35, 3, 'Z')
    box("soap", (1.20, -1.42, .12), (.52, .34, .22), plastic("#8FE0C0", .22, .6, .2), .09, R)
    rnd = random.Random(4)
    for i in range(16):
        r = .05 + .08 * rnd.random()
        ellipsoid("foam", (.95 + .56 * rnd.random(), -1.66 + .22 * rnd.random(), r * .8), r, foam)
    # copper bath bowl
    cop = plastic("#E08A4A", .22, .4, 0, metal=.85, peel=.01)
    b = sweep("bowl", [(-1.36, -1.42, .02), (-1.36, -1.42, .10), (-1.36, -1.42, .24), (-1.36, -1.42, .34)], [.16, .27, .345, .36], cop, side=X, segs=48, rings=24, open_ends=True)
    m = b.modifiers.new("s", "SOLIDIFY"); m.thickness = .025
    disc((-1.36, -1.42, .02), .17, .035, cop, bevel=.012)
    ellipsoid("bw", (-1.36, -1.42, .25), (.32, .32, .02), resin("#58CDEB", .04, .06, trans=.8))
    disc((-.05, 3.4, 2.1), 2.25, .16, plastic("#FFE6BE", .5, 0, 0), bevel=.06).rotation_euler.x = math.pi / 2
    T = (-.05, 0, 1.74)
    studio(T, 1.1, "#FACB8B", z=0, back=6.5, rim=1.25, key=1.05)
    frame_camera(T, W, H, 4.6)
render(out, W, H, spp)
