"""Softbox studio shared by all pictures."""
from toykit import *


def studio(target, k=1.0, floor="#F2A28C", z=0.0, back=4.5, rim=1.0, fill=1.0, key=1.0, amb=.45, wide=1.0, key_col="#ffffff"):
    """k scales distances (power follows), wide stretches the boxes for line-ups."""
    T = V(target)
    world("#ffffff", amb)
    if floor:
        cyclorama(floor, y=back, z=z, width=80, depth=20, height=40)
    p = k * k
    area(T + V((-3.6, -5.2, 4.4)) * k, T, 3 * k * wide, 430 * p * key * wide, key_col, sy=3 * k)
    area(T + V((5, -3.2, 1.8)) * k, T, 2.4 * k, 150 * p * fill, "#FFF1E0", sy=3 * k)
    area(T + V((1.6, 3.2, 4.4)) * k, T, 2.6 * k * wide, 330 * p * rim * wide, sy=2.2 * k)


def frame_camera(T, w, h, H, dist=14, rise=.115, yaw=0, fstop=None, focus=None):
    """H: world height covered at the target plane."""
    T = V(T)
    d = Matrix.Rotation(math.radians(yaw), 3, 'Z') @ V((0, -dist, dist * rise))
    side = H if h >= w else H * w / h
    c = camera(T + d, T, lens=36 * d.length / side)
    if fstop:
        c.data.dof.use_dof = True; c.data.dof.focus_distance = focus or d.length; c.data.dof.aperture_fstop = fstop
    return c
