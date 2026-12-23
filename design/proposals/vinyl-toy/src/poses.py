"""Pose library. Positions are world units for a figure standing at the origin, facing +X."""
from figures import P, V

F = V((.80, -.60, 0))          # body turned three-quarters to the camera
S = V((.60, .80, 0))           # its left side

A = {}
B = {}

A["idle"] = dict(
    pelvis=(-.03, 0, 1.02), chest=(.03, 0, 1.36), neck=(.06, 0, 1.56), head=(.13, -.03, 2.06),
    hips=S, shoulders=(.45, .89, 0), look=(.62, -.78, .02), hup=(.10, 0, 1),
    armR=dict(at=(.30, -.52, 1.32), pole=(-.6, -.8, -.6), fwd=(.55, -.35, .75), back=(.5, -.85, 0), curl=[.1, .06, .1, .2], spread=.16),
    armL=dict(at=(.62, .22, 1.52), pole=(.2, .6, -1), fwd=(.55, .0, .85), back=(-.5, .5, .4), curl=[.1, .06, .1, .2], spread=.16),
    legR=dict(at=(-.20, -.20, .115), pole=(1, -.5, 0), toe=(.62, -.78, 0), top=(0, 0, 1)),
    legL=dict(at=(.22, .16, .115), pole=(1, -.2, 0), toe=(.93, -.36, 0), top=(0, 0, 1)),
    face=dict(mouth="grin", gaze=(.18, .02), upper=.32, lower=-.72, tilt=.16),
)

B["idle"] = dict(
    pelvis=(-.05, 0, .98), chest=(.02, 0, 1.78), head=(.22, -.12, 2.42),
    hips=(.50, .87, 0), shoulders=(.45, .89, 0), look=(.66, -.75, -.02), hup=(.04, 0, 1),
    armR=dict(at=(.74, -.86, 1.26), pole=(-.5, -.8, -.6), fwd=(.90, -.12, .30), back=(-.25, -.55, .80), curl=[.10, .20, .30], spread=.26),
    armL=dict(at=(1.16, .30, 1.74), pole=(.2, .8, -.8), fwd=(.72, -.08, .70), back=(-.55, -.35, .75), curl=[.26, .14, .06], spread=.26),
    legR=dict(at=(-.22, -.40, .385), pole=(1, -.6, 0), toe=(.72, -.69, 0), top=(0, 0, 1)),
    legL=dict(at=(.30, .34, .385), pole=(1, 0, 0), toe=(.90, -.43, 0), top=(0, 0, 1)),
)

A["hero"] = dict(
    pelvis=(-.10, 0, 1.06), chest=(-.24, -.02, 1.38), neck=(-.27, -.03, 1.58), head=(-.24, -.10, 2.08),
    hips=(.75, .66, .22), shoulders=(.80, .60, .05), look=(.34, -.94, .06), hup=(-.10, 0, 1),
    armR=dict(at=(-.74, -.30, 1.10), pole=(-1, -.3, .5), fwd=(-.75, -.25, -.45), back=(-.3, -.6, .75), curl=[.02, .12, .22], spread=.2),
    armL=dict(at=(.38, -.20, 1.62), pole=(.5, .2, -1), fwd=(.75, -.15, .65), back=(-.5, -.5, .6), curl=[.2, .1, .02], spread=.2),
    legR=dict(at=(-.16, -.10, .115), pole=(.3, -1, 0), toe=(.30, -.95, 0), top=(0, 0, 1)),
    legL=dict(at=(.80, -.22, 1.50), pole=(-.2, -1, .5), toe=(.22, -.20, .95), top=(-.62, -.76, .0), bend=-.25),
    face=dict(mouth="grin", gaze=(.05, .0), upper=.36, lower=-.74, tilt=.14, brow=.01),
)
B["hero"] = dict(
    pelvis=(.05, 0, .98), chest=(.0, -.02, 1.76), head=(.02, -.20, 2.40),
    hips=(.90, .43, 0), shoulders=(.95, .30, .06), look=(.22, -.97, .0), hup=(.05, 0, 1),
    armR=dict(at=(-1.02, -.78, 1.98), pole=(-1, .1, -1), fwd=(-.12, -.05, 1), back=(.05, 1, .1), curl=[.02, .03, .05], spread=.3, thumb=(.1, .15), tout=.95),
    armL=dict(at=(1.30, -.50, 1.46), pole=(1, .7, .2), fwd=(-.02, -.16, -1), back=(.30, -.95, .1), curl=[.10, .14, .20], spread=.30, tout=1.0, thumb=(.1, .15)),
    legR=dict(at=(-.40, -.22, .385), pole=(-.2, -1, 0), toe=(-.25, -.97, 0), top=(0, 0, 1)),
    legL=dict(at=(.46, .02, .385), pole=(.3, -1, 0), toe=(.45, -.89, 0), top=(0, 0, 1)),
    tuck=-.52, emblem=-.02,
)

# ------------------------------------------------------------------ attacks
A["fsmash"] = dict(                       # Barracuda: a full-extension side kick, flipper sole first
    pelvis=(-.08, 0, 1.10), chest=(-.40, -.02, 1.30), neck=(-.57, -.03, 1.42), head=(-.80, -.12, 1.86),
    hips=(.45, .80, -.30), shoulders=(.40, .90, .10), look=(.80, -.60, -.02), hup=(-.36, 0, .93), lag=(-.6, 0, .3),
    armR=dict(at=(-1.02, -.46, 1.00), pole=(-.6, -.2, -.6), fwd=(-.85, -.2, -.35), back=(-.3, -.5, .8), curl=[.02, .1, .2], spread=.24),
    armL=dict(at=(-.02, .12, 1.72), pole=(.6, .3, -.8), fwd=(.55, -.1, .85), back=(-.6, -.4, .5), curl=[.2, .1, .02], spread=.24),
    legR=dict(at=(.94, -.28, 1.46), pole=(0, -.5, 1), toe=(.30, -.16, .95), top=(-.72, -.66, .12), bend=-.30),
    legL=dict(at=(.02, .06, .115), pole=(.7, -.7, 0), toe=(.60, -.80, 0), top=(0, 0, 1)),
    face=dict(mouth="shout", gaze=(.22, -.04), upper=.30, lower=-.70, tilt=-.18, browtilt=.03),
)
A["dair"] = dict(                         # Pencil dive: breath held, both flippers straight down
    pelvis=(-.02, 0, 1.92), chest=(-.13, 0, 2.24), neck=(-.17, 0, 2.44), head=(-.18, -.08, 2.94),
    hips=(.62, .78, 0), shoulders=(.62, .78, 0), look=(.58, -.80, -.14), hup=(-.10, 0, 1), lag=(0, 0, 1.2), frill=1.12,
    armR=dict(at=(-.68, -.36, 2.76), pole=(-.6, -.6, -.6), fwd=(-.45, -.1, .9), back=(-.4, .5, -.4), curl=[.02, .06, .14], spread=.26),
    armL=dict(at=(.42, .16, 2.78), pole=(.7, .2, -.7), fwd=(.45, .0, .9), back=(.4, .5, -.4), curl=[.14, .06, .02], spread=.26),
    legR=dict(at=(.14, -.14, .925), pole=(1, -.4, 0), toe=(.26, -.12, -.95), top=(.80, -.60, .20), bend=.22),
    legL=dict(at=(.34, .08, .99), pole=(1, -.2, 0), toe=(.40, -.06, -.92), top=(.80, -.60, .30), bend=.22),
    face=dict(mouth="purse", puff=1, gaze=(.12, -.24), upper=.62, lower=-.9, tilt=.10, brow=.03),
)
A["upb"] = dict(                          # Geyser: a corkscrew stroke out of the water
    pelvis=(.0, 0, 1.52), chest=(.17, 0, 1.82), neck=(.24, 0, 2.00), head=(.22, -.10, 2.49),
    hips=(.72, .70, -.05), shoulders=(.66, .66, .34), look=(.50, -.80, .30), hup=(.10, .20, 1), lag=(-.3, 0, -.9), frill=.86,
    armR=dict(at=(-.32, -.40, 1.62), pole=(-.6, -.3, .4), fwd=(-.75, -.2, -.60), back=(-.4, -.8, .4), curl=.10, spread=.12),
    armL=dict(at=(.98, -.02, 2.14), pole=(.5, .2, -.8), fwd=(.86, -.05, .5), back=(-.3, -.75, .5), curl=.05, spread=.06),
    legR=dict(at=(-.42, -.16, .80), pole=(1, -.6, 0), toe=(-.32, -.20, -.93), top=(.62, -.76, 0), bend=-.45),
    legL=dict(at=(-.02, .10, .92), pole=(1, .1, .4), toe=(-.10, -.25, -.95), top=(.70, -.70, .1), bend=-.35),
    face=dict(mouth="purse", puff=.9, gaze=(.10, .20), upper=.55, lower=-.85, tilt=.12, brow=.02),
)
B["fsmash"] = dict(                       # The Adjustment: open palm thrust with the whole back behind it
    pelvis=(-.22, 0, .96), chest=(.20, 0, 1.62), head=(.55, -.24, 2.16),
    hips=(.62, .78, 0), shoulders=(.70, .70, .0), look=(.62, -.78, -.02), hup=(.18, 0, 1),
    armR=dict(at=(-1.10, -.52, 1.36), pole=(-.6, -.6, .8), fwd=(-.10, -.35, -.75), back=(-.75, -.6, .2), curl=.68, spread=.05, thumb=(.1, .7)),
    armL=dict(at=(1.92, .0, 1.78), pole=(.2, .4, -1), fwd=(.18, .02, 1), back=(-.66, .74, .1), curl=[.0, .02, .05], spread=.30, thumb=(.1, .15), tout=.95, size=.92),
    legR=dict(at=(-.86, -.20, .385), pole=(-.2, -1, .4), toe=(.45, -.90, 0), top=(0, 0, 1)),
    legL=dict(at=(.42, .10, .385), pole=(1, -.3, .4), toe=(.88, -.47, 0), top=(0, 0, 1)),
    face=dict(mouth="smile", brow=.03), sway=(-.10, 0, .02), flare=1.0, hang=.62, hatroll=-.05,
)
B["dair"] = dict(                         # Percussion: both fists come down like a mallet
    pelvis=(-.42, 0, 2.00), chest=(.02, 0, 2.56), head=(.50, -.20, 2.94),
    hips=(.62, .78, 0), shoulders=(.62, .78, 0), look=(.58, -.76, -.30), hup=(.36, .0, .93),
    armR=dict(at=(.44, -.60, 1.52), pole=(-.7, -.8, 0), fwd=(.10, .10, -1), back=(-.35, -.93, -.1), curl=.68, spread=.04, thumb=(.1, .7), size=.92),
    armL=dict(at=(.98, -.02, 1.56), pole=(.9, .6, 0), fwd=(-.02, .0, -1), back=(.80, .5, 0), curl=.68, spread=.04, thumb=(.1, .7), size=.92),
    legR=dict(at=(-1.06, -.36, 1.62), pole=(.3, -.6, -1), toe=(-.35, -.45, -.82), top=(-.75, -.5, .55)),
    legL=dict(at=(-.62, .30, 1.42), pole=(.7, 0, -1), toe=(.10, -.45, -.88), top=(.4, -.7, .4)),
    face=dict(mouth="smile", brow=.04), sway=(-.10, 0, .10), flare=1.08, no_tuck=True, hat=(0, .02, .52), hatroll=.10,
)
B["upb"] = dict(                          # Hot towel: hangs from his own steam-filled towel
    pelvis=(-.04, 0, 1.20), chest=(.0, 0, 1.98), head=(.06, -.22, 2.56), no_towel=True,
    hips=(.86, .50, .06), shoulders=(.96, .28, 0), look=(.36, -.90, .20), hup=(.06, 0, 1),
    armR=dict(at=(-1.02, -.20, 2.98), pole=(-1, -.2, -.4), fwd=(-.05, .0, 1), back=(-.3, -.95, .1), curl=.68, spread=.05, thumb=(.1, .7), size=.78),
    armL=dict(at=(1.06, .16, 2.98), pole=(1, -.1, -.4), fwd=(.05, .0, 1), back=(.3, -.95, .1), curl=.68, spread=.05, thumb=(.1, .7), size=.78),
    legR=dict(at=(-.50, -.18, .52), pole=(-.3, -1, 0), toe=(-.30, -.80, -.45), top=(0, -.4, 1)),
    legL=dict(at=(.44, -.20, .70), pole=(.3, -1, .3), toe=(.42, -.86, .10), top=(0, 0, 1)),
    face=dict(mouth="smile", eyeL="open", eyeR="open", gaze=(.05, .30), upper=.62, tilt=.1, brow=.06), hatroll=-.1,
)

B["hurt"] = dict(                         # launched: the one moment he stops smiling
    pelvis=(.10, 0, 1.45), chest=(-.12, 0, 2.18), head=(-.42, -.22, 2.70),
    hips=(.70, .70, .1), shoulders=(.74, .66, -.10), look=(-.40, -.90, .12), hup=(-.42, 0, .9),
    armR=dict(at=(-1.42, -.50, 1.70), pole=(-.3, -.3, 1), fwd=(-.90, -.2, -.35), back=(-.3, -.5, .8), curl=[.05, .10, .2], spread=.30, size=.80),
    armL=dict(at=(.98, -.15, 2.70), pole=(.5, .3, -.8), fwd=(.55, -.1, .85), back=(.35, .9, .1), curl=[.2, .1, .05], spread=.30, size=.80),
    legR=dict(at=(-.02, -.40, .72), pole=(1, -.6, 0), toe=(.35, -.75, -.40), top=(.5, -.2, .8)),
    legL=dict(at=(.80, -.05, 1.02), pole=(.8, -.3, .8), toe=(.75, -.55, .35), top=(-.3, .0, .9)),
    face=dict(mouth="haa", eyeL="open", eyeR="open", gaze=(.1, -.1), upper=.80, tilt=.1, brow=.07), sway=(.20, 0, -.08), flare=1.10,
    hat=(-.10, .05, .74), hatroll=-.55,
)
