//! What a skeleton looks like at one instant: a fixed set of numbers and three drawings.

use crate::ClipId;
use crate::math::near_zero;

macro_rules! params {
    ($($id:ident $name:literal),* $(,)?) => {
        /// Every number a clip can animate. The meaning of each one is written at the top of `data/clips/*.ron`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        #[repr(u8)]
        pub(crate) enum P { $($id),* }
        pub(crate) const PARAMS: &[(&str, P)] = &[$(($name, P::$id)),*];
    };
}
params! {
    Hx "hx", Hy "hy", A1 "a1", A2 "a2", A3 "a3", St "st", Hd "hd",
    NA "nA", NR "nR", NH "nH", NB "nB", FA "fA", FR "fR", FH "fH", FB "fB",
    Lx "lx", Ly "ly", La "la", Lb "lb", Rx "rx", Ry "ry", Ra "ra", Rb "rb",
    TA "tA", TB "tB", TC "tC", TD "tD", Tk "tk", Tl "tl", Tw "tw", Tf "tf",
    Px "px", Py "py", Body "body", Nx "nx", Ny "ny", HeadAng "headAng", Fg "fg",
    BA "bA", Rl "rl", Bx "bx", By "by", Bp "bp", Bo "bo", Cape "cape", Tail "tail",
    K1 "k1", K2 "k2", Jw "jw", Ear "ear", Br "br", Wd "wd",
    SA "sA", Az "az", Aw "aw", Sp "sp", Gp "gp", Fo "fo", Pl "pl", Plx "plx", Sb "sb", Gd "gd",
    Rot "rot", Sx "sx", Sy "sy", Yaw "yaw", Vis "vis", Mx "mx", My "my",
}

impl P {
    pub fn parse(name: &str) -> Option<P> {
        PARAMS.iter().find(|(n, _)| *n == name).map(|&(_, p)| p)
    }

    fn is_angle(self) -> bool {
        use P::*;
        matches!(
            self,
            A1 | A2
                | A3
                | Hd
                | NA
                | FA
                | NH
                | FH
                | La
                | Ra
                | TA
                | TB
                | TC
                | TD
                | Rot
                | Body
                | HeadAng
                | BA
                | Cape
                | K1
                | K2
                | SA
                | Az
                | Aw
        )
    }
}

macro_rules! words {
    ($type:ident { $($id:ident $name:literal),* $(,)? }) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub enum $type { #[default] $($id),* }
        impl $type {
            pub(crate) const ALL: &'static [($type, &'static str)] = &[$(($type::$id, $name)),*];
            pub(crate) fn parse(name: &str) -> Option<$type> {
                Self::ALL.iter().find(|(_, n)| *n == name).map(|&(v, _)| v)
            }
        }
    };
}
words!(Face {
    Calm "head", Blink "headBlink", Hurt "headHurt",
    Fierce "headFierce", Focus "headFocus", Wide "headWide",
    Grit "headGrit", Roar "headRoar",
    Hard "headHard", Pain "headPain", Shut "headShut",
});
words!(Hand { Fist "fist", Claw "claw", Open "open" });

/// A sampled pose. Cheap to copy; reuse one to sample into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub(crate) values: [f32; PARAMS.len()],
    pub face: Face,
    pub near_hand: Hand,
    pub far_hand: Hand,
    /// Where the pose comes from. The springs use it to notice a new animation.
    pub clip: ClipId,
    pub tick: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Pose {
            values: [0.0; PARAMS.len()],
            face: Face::default(),
            near_hand: Hand::default(),
            far_hand: Hand::default(),
            clip: ClipId::default(),
            tick: 0.0,
        }
    }
}

impl Pose {
    pub(crate) fn get(&self, p: P) -> f32 {
        self.values[p as usize]
    }

    pub(crate) fn set(&mut self, p: P, v: f32) {
        self.values[p as usize] = v;
    }

    /// Eases out of another animation: at `t` 0 the body is posed as in `from`, at 1 this pose is unchanged. Angles
    /// take the shortest way. Root motion, drawings, clip and tick stay those of this pose.
    ///
    /// For drawing only: hitboxes and hurtboxes come from unblended poses.
    pub fn blend(&mut self, from: &Pose, t: f32) {
        let left = 1.0 - t;
        for &(_, p) in PARAMS {
            if matches!(p, P::Mx | P::My) {
                continue;
            }
            let gap = from.get(p) - self.get(p);
            let gap = if p.is_angle() { near_zero(gap) } else { gap };
            self.set(p, self.get(p) + gap * left);
        }
    }

    /// Turns the body around on the spot. After a change of facing, the pose shown before it looks the same on screen
    /// once turned, so `blend` starts from there without a jump.
    pub fn turn_around(&mut self) {
        self.set(P::Yaw, -self.get(P::Yaw));
        self.set(P::Mx, -self.get(P::Mx));
    }

    /// False while the fighter is only a stroke, during a dash special.
    pub fn is_visible(&self) -> bool {
        self.get(P::Vis) >= 0.02
    }

    /// Scale and shift that the pose applies to the whole body, about the feet.
    pub fn placement(&self) -> ([f32; 2], [f32; 2]) {
        ([self.get(P::Sx) * self.get(P::Yaw), self.get(P::Sy)], [self.get(P::Mx), self.get(P::My)])
    }

    /// Height of the ground in the skeleton's own space, `ground` being how far below the feet it is.
    pub(crate) fn floor(&self, ground: f32) -> f32 {
        let (scale, shift) = self.placement();
        (ground - shift[1]) / scale[1].max(0.1)
    }

    /// From the skeleton's own space to paint space around the fighter's feet.
    pub(crate) fn place(&self, p: [f32; 2]) -> [f32; 2] {
        let (scale, shift) = self.placement();
        [p[0] * scale[0] + shift[0], p[1] * scale[1] + shift[1]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_around_cancels_a_change_of_facing() {
        let (from, _) = pair();
        let mut turned = from;
        turned.turn_around();
        for p in [[0.0, 0.0], [120.0, -300.0]] {
            let (before, after) = (from.place(p), turned.place(p));
            assert_eq!([-after[0], after[1]], before);
        }
    }

    /// Two poses that differ everywhere, with the same angle written a turn apart.
    fn pair() -> (Pose, Pose) {
        let mut from = Pose { face: Face::Hurt, near_hand: Hand::Open, tick: 7.0, ..Pose::default() };
        let mut to = Pose { face: Face::Fierce, near_hand: Hand::Claw, tick: 2.0, ..Pose::default() };
        for (i, &(_, p)) in PARAMS.iter().enumerate() {
            from.set(p, i as f32 * 3.0);
            to.set(p, 40.0 - i as f32);
        }
        from.set(P::Rot, 350.0);
        to.set(P::Rot, 10.0);
        (from, to)
    }

    #[test]
    fn a_finished_blend_changes_nothing() {
        let (from, to) = pair();
        let mut pose = to;
        pose.blend(&from, 1.0);
        assert_eq!(pose, to);
    }

    #[test]
    fn a_starting_blend_shows_the_previous_body_and_keeps_the_rest() {
        let (from, to) = pair();
        let mut pose = to;
        pose.blend(&from, 0.0);
        for &(name, p) in PARAMS {
            if matches!(p, P::Mx | P::My) {
                assert_eq!(pose.get(p), to.get(p), "{name}");
            } else {
                let gap = pose.get(p) - from.get(p);
                let gap = if p.is_angle() { near_zero(gap) } else { gap };
                assert!(gap.abs() < 1e-4, "{name}: {} instead of {}", pose.get(p), from.get(p));
            }
        }
        assert_eq!((pose.face, pose.near_hand, pose.clip, pose.tick), (to.face, to.near_hand, to.clip, to.tick));
    }

    #[test]
    fn angles_blend_across_a_full_turn_by_the_shortest_way() {
        let (from, to) = pair();
        let mut pose = to;
        pose.blend(&from, 0.25);
        assert!((pose.get(P::Rot) - -5.0).abs() < 1e-4, "{}", pose.get(P::Rot));
    }
}
