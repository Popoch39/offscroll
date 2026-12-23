//! Which animation frame a fighter shows. Hurtboxes and the renderer both read it, so they always agree.

use crate::consts::BODY_SPIN_SPEED;
use crate::data::{Anim, FighterDef, Grip};
use crate::state::{Action, Fighter, Pose};

pub fn pose(f: &Fighter, def: &FighterDef) -> Pose {
    let frame = f32::from(f.frame.max(1));
    let frames_of = |anim: Anim| def.animations.get(anim as usize).map_or(1.0, |a| f32::from(a.frames.max(1)));
    // Plays once at its own speed and holds the last frame.
    let once = |anim: Anim| Pose::new(anim, frame);
    // Stretched over the whole action, whatever its length.
    let fitted = |anim: Anim| {
        let length = f32::from(f.length.max(1));
        Pose::new(anim, (1.0 + (frame - 1.0) / length * frames_of(anim)).min(frames_of(anim)))
    };
    let rolls_back = f.roll_direction * f.facing < 0.0;
    match f.action {
        Action::Idle | Action::Out | Action::Dead => once(Anim::Idle),
        Action::Walk => Pose::new(Anim::Walk, f.stride),
        Action::Dash => fitted(Anim::Dash),
        Action::Run => once(Anim::Run),
        Action::RunStop => fitted(Anim::RunStop),
        Action::RunTurn => fitted(Anim::RunTurn),
        Action::Turn => fitted(Anim::Turn),
        Action::Crouch => once(Anim::Crouch),
        Action::JumpSquat => fitted(Anim::JumpSquat),
        Action::Land => fitted(Anim::Land),
        Action::Rebound | Action::GrabRelease => fitted(Anim::GrabRelease),
        Action::Air | Action::PlatformDrop | Action::LedgeTrumped => {
            // The arc follows the speed: rising, hanging at the top, falling.
            let speed = f.vel.y;
            if speed > 0.0 {
                Pose::new(Anim::Rise, 1.0 + (1.0 - (speed / 2.5).min(1.0)) * (frames_of(Anim::Rise) - 1.0))
            } else {
                let fall = (-speed / def.attributes.fall_speed.max(0.1)).min(1.0);
                Pose::new(Anim::Fall, 1.0 + fall * (frames_of(Anim::Fall) - 1.0))
            }
        }
        Action::AirJump => {
            let jump = if f.jumps_back { Anim::AirJumpBack } else { Anim::AirJump };
            if frame <= frames_of(jump) {
                once(jump)
            } else {
                let fall = (-f.vel.y / def.attributes.fall_speed.max(0.1)).clamp(0.0, 1.0);
                Pose::new(Anim::Fall, 1.0 + fall * (frames_of(Anim::Fall) - 1.0))
            }
        }
        Action::WallJump => once(Anim::WallJump),
        Action::Helpless => once(Anim::Helpless),
        Action::Move => Pose { anim: def.move_animation(f.mv), frame },
        Action::GrabHold => once(Anim::GrabHold),
        Action::Shield | Action::ShieldStun | Action::ShieldDrop => once(Anim::Shield),
        Action::SpotDodge => fitted(Anim::SpotDodge),
        Action::RollForward => fitted(Anim::RollForward),
        Action::RollBack => fitted(Anim::RollBack),
        Action::AirDodge => fitted(Anim::AirDodge),
        Action::Hitstun if f.tumble => thrown(f),
        Action::Hitstun => fitted_hurt(f, Anim::HurtLight, frames_of(Anim::HurtLight)),
        Action::Tumble => once(Anim::Tumble),
        Action::Bounce => fitted(Anim::Bounce),
        Action::Lying => once(Anim::Lying),
        Action::JabLock => fitted(Anim::Bounce),
        Action::GetupStand if f.tripped => {
            let t = (frame - 1.0) / f32::from(f.length.max(1));
            Pose::new(Anim::Trip, TRIP_SEATED + t * (frames_of(Anim::Trip) - TRIP_SEATED).max(0.0))
        }
        Action::GetupStand | Action::BreakStand => fitted(Anim::GetupStand),
        Action::GetupRoll if rolls_back => fitted(Anim::GetupRollBack),
        Action::GetupRoll => fitted(Anim::GetupRoll),
        Action::TechPlace | Action::TechCeiling => fitted(Anim::Tech),
        Action::TechRoll if rolls_back => fitted(Anim::TechRollBack),
        Action::TechRoll => fitted(Anim::TechRoll),
        Action::TechWall => fitted(Anim::TechWall),
        Action::Trip => Pose::new(Anim::Trip, frame.min(TRIP_SEATED)),
        Action::Grabbed => match f.grip {
            Grip::Upright => once(Anim::Grabbed),
            Grip::Carried => Pose::new(Anim::Carried, 1.0 + f.turn * (HEADING_FRAMES / 360.0)),
            Grip::Crushed => Pose::new(Anim::Bounce, 1.0),
        },
        Action::BreakLaunch | Action::StarKo | Action::ScreenKo => once(Anim::Tumble),
        Action::Dizzy => once(Anim::Dizzy),
        Action::LedgeSnap => fitted(Anim::LedgeSnap),
        Action::LedgeHang => once(Anim::LedgeHang),
        Action::LedgeGetup => fitted(Anim::LedgeGetup),
        Action::LedgeRoll => fitted(Anim::LedgeRoll),
        Action::LedgeJump => fitted(Anim::LedgeJump),
        Action::RespawnDescent | Action::RespawnWait => once(Anim::Respawn),
        Action::Taunt => once(Anim::Taunt),
    }
}

/// Frame of `Anim::Trip` on which the fighter sits. It falls before, and stands up after.
const TRIP_SEATED: f32 = 13.0;

/// Frames of `Anim::Launched`, one full turn of `Fighter::heading`, and of `Anim::Carried`, one of `Fighter::turn`.
pub const HEADING_FRAMES: f32 = 72.0;

/// Holds the recoil while the hit freezes the body, then follows the flight: the clip has a pose for every direction, and
/// its lowest point is the position of the fighter, so the body itself meets the ground.
fn thrown(f: &Fighter) -> Pose {
    if f.pending_di && f.untechable {
        // Crushed against the floor it is about to bounce off.
        return Pose::new(Anim::Bounce, 1.0);
    }
    if f.pending_di && !f.meteor {
        return Pose::new(Anim::HurtHeavy, 1.0);
    }
    if f.launch.y > 0.0 && f.launch.length() >= BODY_SPIN_SPEED && f.hitlag == 0 {
        return Pose::new(Anim::Spin, f32::from(f.frame.max(1)));
    }
    Pose::new(Anim::Launched, 1.0 + f.heading * (HEADING_FRAMES / 360.0))
}

/// The recoil is held during hitlag, then plays through hitstun.
fn fitted_hurt(f: &Fighter, anim: Anim, frames: f32) -> Pose {
    let t = f32::from(f.frame) / f32::from(f.length.max(1));
    Pose::new(anim, 1.0 + t.min(1.0) * (frames - 1.0))
}
