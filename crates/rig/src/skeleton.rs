//! The one place that lists the fighters. Each has its own module, and nothing else in the workspace names them.

use draw::{Atlas, DrawList};
use serde::Deserialize;

use crate::math::Vec2;
use crate::pose::{Face, P, Pose};

/// What the world does to the springs of a body during one substep.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Air {
    pub h: f32,
    /// Speed of the fighter's feet in paint units per second, X along the facing.
    pub velocity: Vec2,
    /// Height of the ground in the skeleton's space, or far below when there is none.
    pub floor: f32,
    /// The body was just placed here: springs start at rest.
    pub first: bool,
    /// Another animation started, so directions may have jumped by whole turns.
    pub fresh: bool,
}

pub(crate) trait Body {
    type Joints: Copy;
    /// How late a value reads its clip, in ticks.
    fn delay(p: P) -> f32;
    fn joints(q: &Pose) -> Self::Joints;
    /// Points of the body that must stay above the ground, with their radius.
    fn lowest(j: &Self::Joints, visit: impl FnMut(Vec2, f32));
    /// Always the same capsules in the same order.
    fn hurtboxes(q: &Pose, j: &Self::Joints, visit: impl FnMut(Vec2, Vec2, f32));
    fn point(q: &Pose, j: &Self::Joints, name: &str) -> Option<Vec2>;
    fn has_face(face: Face) -> bool;
}

pub(crate) trait Loose<B: Body>: Clone + Default {
    fn step(&mut self, q: &Pose, j: &B::Joints, air: &Air);
    /// Like `Body::point`, with the springs where they really are. `blend` goes from the last substep to this one.
    fn point(&self, q: &Pose, j: &B::Joints, name: &str, blend: f32) -> Option<Vec2>;
    /// Makes metal hang and hum after a blow.
    fn ring(&mut self, _strength: f32) {}
}

pub(crate) trait Look<B: Body, S>: Clone {
    fn new(atlas: &Atlas) -> Self;
    fn draw(&self, springs: &S, atlas: &Atlas, q: &Pose, j: &B::Joints, blend: f32, list: &mut DrawList);
}

macro_rules! skeletons {
    ($($id:ident $module:ident),* $(,)?) => {
        #[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
        #[serde(rename_all = "snake_case")]
        pub(crate) enum Skeleton { $($id),* }

        /// Joints of any body.
        #[derive(Clone, Copy, Debug)]
        pub(crate) enum Joints { $($id(<crate::$module::Body as Body>::Joints)),* }

        #[derive(Clone, Debug)]
        pub(crate) enum Springs { $($id(Box<crate::$module::Springs>)),* }

        #[derive(Clone, Debug)]
        pub(crate) enum Parts { $($id(Box<crate::$module::Parts>)),* }

        impl Skeleton {
            pub fn delay(self, p: P) -> f32 {
                match self { $(Skeleton::$id => crate::$module::Body::delay(p)),* }
            }
            pub fn has_face(self, face: Face) -> bool {
                match self { $(Skeleton::$id => crate::$module::Body::has_face(face)),* }
            }
            pub fn part_names(self) -> impl Iterator<Item = &'static str> {
                match self { $(Skeleton::$id => crate::$module::PARTS.iter().copied()),* }
            }
            pub fn joints(self, q: &Pose) -> Joints {
                match self { $(Skeleton::$id => Joints::$id(crate::$module::Body::joints(q))),* }
            }
            pub fn springs(self) -> Springs {
                match self { $(Skeleton::$id => Springs::$id(Box::default())),* }
            }
            pub fn parts(self, atlas: &Atlas) -> Parts {
                match self { $(Skeleton::$id => Parts::$id(Box::new(Look::new(atlas)))),* }
            }
        }

        impl Joints {
            pub fn lowest(&self, visit: impl FnMut(Vec2, f32)) {
                match self { $(Joints::$id(j) => crate::$module::Body::lowest(j, visit)),* }
            }
            pub fn hurtboxes(&self, q: &Pose, visit: impl FnMut(Vec2, Vec2, f32)) {
                match self { $(Joints::$id(j) => crate::$module::Body::hurtboxes(q, j, visit)),* }
            }
            pub fn point(&self, q: &Pose, name: &str) -> Option<Vec2> {
                match self { $(Joints::$id(j) => crate::$module::Body::point(q, j, name)),* }
            }
        }

        // A puppet only ever meets the skeleton it was made for; `Puppet` checks it.
        impl Springs {
            pub fn step(&mut self, q: &Pose, j: &Joints, air: &Air) {
                match (self, j) { $((Springs::$id(s), Joints::$id(j)) => s.step(q, j, air),)* _ => {} }
            }
            pub fn point(&self, q: &Pose, j: &Joints, name: &str, blend: f32) -> Option<Vec2> {
                match (self, j) { $((Springs::$id(s), Joints::$id(j)) => s.point(q, j, name, blend),)* _ => None }
            }
            pub fn ring(&mut self, strength: f32) {
                match self { $(Springs::$id(s) => s.ring(strength)),* }
            }
        }

        impl Parts {
            pub fn draw(&self, springs: &Springs, atlas: &Atlas, q: &Pose, j: &Joints, blend: f32, list: &mut DrawList) {
                match (self, springs, j) {
                    $((Parts::$id(p), Springs::$id(s), Joints::$id(j)) => p.draw(s, atlas, q, j, blend, list),)*
                    _ => {}
                }
            }
        }
    };
}
skeletons! { Zibel zibel, Ghanta ghanta, Brame brame }
