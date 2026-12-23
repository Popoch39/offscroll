"""blender -b -P sheet.py -- A|B out.png [scale samples]   four poses on display stands"""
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
spp = int(a[3]) if len(a) > 3 else 72
W, H = int(2400 * k), int(1000 * k)
fn, lib = (figures.build_plouf, poses.A) if who == "A" else (figures.build_lumbar, poses.B)
base = plastic("#FFF6E6", .3, .5, .1)
trim = plastic("#FFC21A" if who == "A" else "#3E7BD6", .28, .5)
lab = plastic("#1D3F5C" if who == "A" else "#43306E", .35, .4, 0)
hh = .16


def stage(x, r, label):
    disc((x, .1, hh / 2), r, hh, base, bevel=.04)
    disc((x, .1, .035), r + .07, .07, trim, bevel=.025)
    w = .26 + .150 * len(label)
    box("tab", (x, -r - .16, .145), (w, .07, .30), base, .03)
    text(label, (x, -r - .202, .145), .21, lab, .010, bevel=.003)


if who == "A":
    xs = [-4.45, -1.65, 1.75, 4.35]
    stage(xs[0], .88, "IDLE")
    placed(fn, lib["idle"], at=(xs[0] - .05, .15, hh))
    stage(xs[1], .88, "FORWARD SMASH")
    placed(fn, lib["fsmash"], at=(xs[1], .1, hh))
    c = V((xs[1] + 1.36, -.42, hh + 1.92))
    burst(c + V((.06, .42, .02)), .62, "#FFB81A", seed=5)
    swoosh([c + V((-1.05, .5, -1.62)), c + V((-.45, .42, -1.50)), c + V((-.04, .46, -1.05)), c + V((.10, .52, -.35)), c + V((.02, .56, .35))], [.0, .07, .14, .17, .12], "#FFE9B0", side=V((.6, 0, -.8)), thick=.05, emit=.25, trans=.5)
    stage(xs[2], .88, "DOWN AIR")
    lift = .50
    placed(fn, lib["dair"], at=(xs[2] - .12, 0, hh + lift))
    stand((xs[2] - .55, .55, hh), (xs[2] - .16, .14, hh + lift + 1.9))
    tip = V((xs[2] + .34, -.10, hh + .44))
    burst(tip + V((0, .30, -.16)), .60, "#FFB81A", seed=9)
    for dx, zz, l, w in ((-.66, 1.15, .9, .035), (-.46, .70, .7, .03), (.46, 1.05, 1.0, .035), (.70, 1.5, .7, .03)):
        b = tip + V((dx, .15, zz))
        streak(b, (-.12, 0, l), w)
    stage(xs[3], .88, "UP SPECIAL")
    lift = .52
    placed(fn, lib["upb"], at=(xs[3] + .02, 0, hh + lift))
    splash((xs[3] - .12, .05, hh + .03), .72, .62, "#7FE3F7", emit=.22)
    hel = [V((xs[3] - .16 + .10 * i / 40 + math.cos(i / 40 * 11 + 2.2) * (.30 + .42 * i / 40), .05 + math.sin(i / 40 * 11 + 2.2) * (.30 + .42 * i / 40), hh + .25 + 1.62 * i / 40)) for i in range(41)]
    swoosh(hel, [.02, .07, .09, .09, .07, .0], "#7FE3F7", side=Z, thick=.03, emit=.22)
    HH, cz, col = 4.95, 2.14, "#5FBFE6"
else:
    xs = [-6.05, -1.95, 2.70, 5.95]
    stage(xs[0], 1.08, "IDLE")
    placed(fn, lib["idle"], at=(xs[0] - .12, .1, hh))
    stage(xs[1] - .3, 1.12, "FORWARD SMASH")
    placed(fn, lib["fsmash"], at=(xs[1] - .22, .1, hh))
    c = V((xs[1] + 2.02, .25, hh + 2.22))
    burst(c + V((.22, .60, 0)), 1.0, "#1FA9D6", seed=5)
    for dz, l, w in ((.60, .75, .045), (.12, .5, .05), (-.62, .9, .045)):
        b = c + V((-.62, .75, dz))
        streak(b, (-l, 0, 0), w)
    stage(xs[2], 1.08, "DOWN AIR")
    lift = .10
    placed(fn, lib["dair"], at=(xs[2] - .05, 0, hh + lift))
    stand((xs[2] - .50, .75, hh), (xs[2] - .35, .35, hh + lift + 1.75), .06)
    burst((xs[2] + .58, .1, hh + lift + .66), .95, "#1FA9D6", seed=9, sx=1.15)
    for dx, zz, l in ((1.12, 1.25, 1.1), (1.38, 1.0, .9), (-.32, .95, .55)):
        b = V((xs[2] + dx, .3, hh + zz))
        streak(b, (-.10, 0, l), .045)
    stage(xs[3], 1.08, "UP SPECIAL")
    lift = .18
    placed(fn, lib["upb"], at=(xs[3], 0, hh + lift))
    tw = fuzzy(figures.B_COL["cream"], scale=90, depth=.16, sheen=.3, stripes=(figures.B_COL["blue"], [(.70, .74), (.77, .85), (.88, .92)]), tag="canopy")
    canopy((xs[3] + .02, 0, hh + lift + 3.98), 1.36, .80, tw)
    rnd = random.Random(2)
    for i, (dx, dz, r) in enumerate(((-.42, .30, .20), (.30, .22, .24), (-.05, .12, .26), (.62, .14, .15), (-.75, .12, .14))):
        puff((xs[3] + dx, .1 - .1 * i, hh + dz), r, "#FFFFFF", i)
    HH, cz, col = 6.3, 2.70, "#FACB8B"
T = V((0, 0, cz))
studio(T, 1.45, col, z=0, back=6, wide=2.6, key=.62, rim=.62, fill=1.3, amb=.5, key_col="#FFEFDA" if who == "A" else "#ffffff")
frame_camera(T, W, H, HH, dist=34, rise=.10)
render(out, W, H, spp)
