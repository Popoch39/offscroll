"""blender -b -P gameplay.py -- out.png [scale samples] [hud]"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from toykit import *
a = sys.argv[sys.argv.index("--") + 1:]
reset()
import figures, poses
from setpieces import *
from studio import *
out = a[0]
k = float(a[1]) if len(a) > 1 else 1
spp = int(a[2]) if len(a) > 2 else 72
W, H = int(2560 * k), int(1440 * k)
cream = plastic("#FFF6E6", .32, .4, .1)
coral = plastic("#F26B5E", .3, .4, .1)
teal = plastic("#18A7B5", .3, .5)
yellow = plastic("#FFC21A", .28, .5, .1)


def rbox(x0, x1, z0, z1, y0, y1, mat, b=.12):
    return box("part", ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2), (x1 - x0, y1 - y0, z1 - z0), mat, b)


def main_stage():
    """A lido that folds up into a carrying case."""
    L = 9.6
    rbox(-L, L, -.42, 0, -2.0, 2.4, cream, .16)                      # deck
    rbox(-L + .12, L - .12, -.62, -.40, -1.86, 2.2, yellow, .08)
    rbox(-L + .5, L - .5, -2.75, -.58, -1.6, 2.0, coral, .34)        # case shell
    rbox(-L + 1.5, L - 1.5, -3.35, -2.6, -1.3, 1.7, plastic("#D9544A", .32, .4, .1), .30)
    rbox(-L + 1.15, L - 1.15, -2.30, -.84, -1.70, -1.5, cream, .10)  # pool window
    rbox(-L + 1.32, L - 1.32, -2.14, -1.0, -1.735, -1.6, resin("#6FE0F2", .05, .55, trans=.35), .05)
    tile = plastic("#BDF3F5", .2, .6, 0, emit=.12)
    for i in range(33):                                              # tile joints seen through the water
        x = -L + 1.6 + i * (2 * L - 3.2) / 32
        rbox(x - .018, x + .018, -2.12, -1.02, -1.745, -1.70, tile, .008)
    for z in (-1.38, -1.76):
        rbox(-L + 1.34, L - 1.34, z - .018, z + .018, -1.745, -1.70, tile, .008)
    for i in range(48):                                              # lane rope
        x = -L + 1.55 + i * (2 * L - 3.1) / 47
        ellipsoid("bead", (x, -1.80, -1.16), (.105, .075, .075), coral if (i // 3) % 2 else cream, None, 20)
    for x in (-L + 1.0, L - 1.0):                                    # latches
        rbox(x - .20, x + .20, -1.05, -.45, -2.06, -1.55, yellow, .07)
        ellipsoid("rivet", (x, -2.08, -.62), (.07, .04, .07), cream)
    for x in (-L + .75, L - .75):
        for z in (-1.6, -2.3):
            ellipsoid("screw", (x, -1.62, z), (.09, .05, .09), plastic("#D9544A", .32, .4, .1))
    for i in range(24):                                              # deck tiles along the front lip
        x = -L + .42 + i * (2 * L - .84) / 23
        rbox(x - .30, x + .30, -.33, -.10, -2.035, -1.95, teal if i % 2 else plastic("#8ADDE2", .3, .5), .03)
    handle = [V((-1.1, .2, -3.3)), V((-1.0, .2, -3.75)), V((0, .2, -3.95)), V((1.0, .2, -3.75)), V((1.1, .2, -3.3))]
    sweep("handle", handle, [.13] * 5, yellow, segs=20)


def lilo(x, z, w, c1, c2):
    """Floating platform: a flat inflatable mattress with a moulded top lip."""
    n = 9
    for i in range(n):
        y = -1.05 + i * 2.1 / (n - 1)
        sweep("tube", [(x - w / 2 + .12, y, z - .17), (x + w / 2 - .12, y, z - .17)], [.17, .17], c1 if i % 2 == 0 else c2, side=Y, segs=24, rings=16)
    sweep("pillow", [(x + w / 2 - .02, -1.05, z - .17), (x + w / 2 - .02, 1.05, z - .17)], [.17, .17], c2, side=X, segs=24, rings=12)
    sweep("pillow", [(x - w / 2 + .02, -1.05, z - .17), (x - w / 2 + .02, 1.05, z - .17)], [.17, .17], c2, side=X, segs=24, rings=12)
    ellipsoid("valve", (x + w / 2 - .5, -1.22, z - .17), (.06, .05, .06), yellow)


def backdrop():
    """Pale, low-contrast hotel front and beach huts, kept behind the depth of field."""
    p = lambda c: plastic(c, .5, .1, 0, peel=0)
    wall, trim, win = p("#CDE2E6"), p("#E3EFEE"), p("#B9D6DE")
    y = 16
    for x, w, h in ((-8, 8.0, 9.5), (0, 8.6, 13), (8, 8.0, 9.5)):
        rbox(x - w / 2, x + w / 2, -9, h - 3.5, y, y + 4, wall, .25)
        rbox(x - w / 2 - .25, x + w / 2 + .25, h - 3.7, h - 3.1, y - .3, y + 4.2, trim, .18)
        for i in range(3):
            for j in range(int(h / 2.6)):
                xx, zz = x + (i - 1) * w / 3.3, h - 5.6 - j * 2.6
                rbox(xx - .62, xx + .62, zz - .8, zz + .8, y - .1, y + .1, win, .12)
                rbox(xx - .8, xx + .8, zz - 1.05, zz - .82, y - .4, y + .1, trim, .08)
    disc((0, y + .5, 11.0), 1.7, .5, trim, bevel=.1).rotation_euler.x = math.pi / 2
    disc((0, y + .2, 11.0), 1.35, .5, win, bevel=.1).rotation_euler.x = math.pi / 2
    cols = ["#E8C9C2", "#EDDFBD", "#B9D9D6", "#D2CBE0"]
    for i, x in enumerate((-20.5, -17.4, -14.3, 14.3, 17.4, 20.5)):
        c = p(cols[i % 4])
        rbox(x - 1.25, x + 1.25, -9, .2, y - 3, y, c, .12)
        for s in (-.75, 0, .75):
            rbox(x + s - .16, x + s + .16, -8.9, .1, y - 3.06, y - 2.9, trim, .05)
        for sg in (-1, 1):
            box("roof", (x + sg * .78, y - 1.5, .75), (2.05, 3.7, .24), trim, .1, Matrix.Rotation(sg * .72, 3, 'Y'))
    for i, (x, z, s) in enumerate(((-15, 7.6, 1.25), (13.5, 9.0, 1.4), (-9.5, 11.2, .9), (19.5, 5.4, .9))):
        puff((x, y + 2, z), s, "#F4F3EE", i, emit=0)
        ellipsoid("puff", (x + s * 1.3, y + 2, z - s * .2), s * .7, p("#F4F3EE")); ellipsoid("puff", (x - s * 1.3, y + 2, z - s * .25), s * .65, p("#F4F3EE"))
    rbox(-60, 60, -14, -8.6, 6, 40, p("#A5D8DE"), .3)


main_stage()
lilo(-5.35, 3.55, 4.6, coral, cream)
lilo(5.35, 3.55, 4.6, coral, cream)
lilo(0, 7.05, 4.6, coral, cream)
backdrop()

ax = -5.6
placed(figures.build_plouf, poses.A["fsmash"], at=(ax, -.2, 0))
hit = V((ax + 1.62, .55, 1.92))                           # behind the flipper: effects never hide a limb
burst(hit, 1.3, "#FFB000", "#FFF8E0", n=14, seed=5)
c = V((ax + 1.36, -.2, 1.72))
swoosh([c + V((-1.15, .3, -1.55)), c + V((-.50, .22, -1.48)), c + V((-.04, .3, -1.05)), c + V((.10, .4, -.35)), c + V((.02, .5, .35))], [.0, .08, .16, .19, .12], "#FFF1C4", side=V((.6, 0, -.8)), thick=.05, emit=.4, trans=.4)
bpos = V((1.30, -.2, 2.50))
placed(figures.build_lumbar, poses.B["hurt"], at=bpos, tilt=-.16)
end = bpos + V((-.55, .7, 1.55))
rnd = random.Random(11)
for i in range(13):                                      # launch trail: soft plastic smoke
    t = (i + 1.6) / 14
    q = hit.lerp(end, t) + V((0, .4, .34 * math.sin(t * math.pi)))
    puff(q + V((0, 0, .12 * (rnd.random() - .5))), .20 + .36 * t, "#FFFFFF" if i % 3 else "#FFE2A0", i, emit=.12)
d = (end - hit).normalized(); nn = V((-d.z, 0, d.x))
for off, s0, l in ((.95, .30, 1.9), (-.95, .34, 1.7), (1.35, .55, 1.3), (-1.3, .62, 1.1)):
    b = hit.lerp(end, s0) + nn * off
    streak(b + d * l * .5 + Y * .4, -d * l, .07, "#FFFFFF")

T = V((0, 0, 1.75))
world("#EAF6FF", .62)
cyclorama("#BFE0E8", y=34, z=-14, width=160, depth=30, height=60, rough=.8)
area((-13, -17, 19), (0, 0, 1), 9, 9500, sy=9)
area((17, -12, 7), (0, 0, 2), 7, 2300, "#FFF1E0", sy=9)
area((3, 9, 17), (0, 0, 2), 12, 4200, sy=5)
area((0, 2, 26), (0, 20, 2), 14, 6500, sy=8)
c = frame_camera(T, W, H, 17.0, dist=52, rise=.07, fstop=.075, focus=51.5)
render(out, W, H, spp)
