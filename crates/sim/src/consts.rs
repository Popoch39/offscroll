//! Global constants. `docs/mechanics.md` is the source: change a value there first, then here.

pub const TICKS_PER_SECOND: u32 = 60;
pub const MAX_FIGHTERS: usize = 4;
pub const MAX_PROJECTILES: usize = 16;

// --- Damage ---
pub const MAX_PERCENT: f32 = 999.0;
pub const SHORT_HOP_DAMAGE: f32 = 0.85;
pub const ONE_VS_ONE_DAMAGE: f32 = 1.2;
pub const STALE_REDUCTION: [f32; 9] = [0.09, 0.08545, 0.07635, 0.0679, 0.05945, 0.05035, 0.04255, 0.03345, 0.025];
pub const FRESH_BONUS: f32 = 1.05;
pub const STALE_ON_SHIELD: f32 = 0.85;

// --- Launch ---
pub const LAUNCH_SPEED: f32 = 0.03;
pub const LAUNCH_DECAY: f32 = 0.051;
pub const GROUNDED_LAUNCH_CAP: f32 = 8.3;
/// Share of its speed kept by a perfectly horizontal launch along the ground.
pub const FLAT_LAUNCH: f32 = 0.8;
pub const KNOCKBACK_CAP: f32 = 2500.0;
pub const TUMBLE_HITSTUN: f32 = 32.0;
pub const CROUCH_KNOCKBACK: f32 = 0.85;
pub const CROUCH_HITLAG: f32 = 0.67;
/// Fall speed shared by everyone while launched vertically (70 to 110 degrees).
pub const VERTICAL_LAUNCH_FALL_SPEED: f32 = 1.8;
pub const EARLY_AIR_DODGE: (u16, f32) = (40, 2.5);
pub const EARLY_AERIAL: (u16, f32) = (45, 2.0);

// --- DI, LSI, SDI ---
pub const DI_RADIANS: f32 = 0.17;
pub const LSI_UP: f32 = 0.095;
pub const LSI_DOWN: f32 = 0.08;
pub const SDI_DISTANCE: f32 = 2.0;
pub const SDI_THRESHOLD: f32 = 0.7;
/// Sine of 22.5 degrees: the share of a push that an axis needs, for eight directions of the same size.
pub const OCTANT: f32 = 0.382_683_43;
pub const SDI_FLICK: u8 = 4;
pub const SDI_INTERVAL: u8 = 4;
pub const SDI_MAX: u8 = 16;
pub const ASDI_DISTANCE: f32 = 1.3;
pub const SHIELD_SDI: f32 = 0.66;
/// More distance for every this many hits taken in a row.
pub const SDI_LONG_COMBO: (u8, f32) = (5, 1.15);
/// Hits in a row after which a grounded target can always SDI upward.
pub const SDI_LIFT_HITS: u8 = 20;
/// Sideways shift of a body that hits a ceiling without a tech.
pub const CEILING_SHIFT: f32 = 3.0;

// --- Hitlag ---
pub const HITLAG_CAP: u16 = 30;
pub const HITLAG_ELECTRIC: f32 = 1.5;
pub const HITLAG_SHIELD: f32 = 0.67;

// --- Shield ---
pub const SHIELD_MAX: f32 = 50.0;
pub const SHIELD_DAMAGE: f32 = 1.19;
pub const SHIELD_DECAY: f32 = 0.15;
pub const SHIELD_REGEN: f32 = 0.08;
pub const SHIELD_REGEN_DELAY: u8 = 10;
pub const SHIELD_AFTER_BREAK: f32 = 37.5;
pub const SHIELD_MIN_HOLD: u16 = 3;
pub const SHIELD_DROP: u16 = 11;
pub const SHIELDSTUN_CAP: u16 = 60;
pub const PARRY_WINDOW: u16 = 5;
pub const PARRY_LOCK_AFTER_STUN: u8 = 3;
/// Added to the hitlag of a block: for the attacker, then for the defender of each kind of attack.
pub const PARRY_HITLAG_ATTACKER: u16 = 14;
pub const PARRY_HITLAG_DIRECT: i16 = 11;
pub const PARRY_HITLAG_INDIRECT: i16 = 2;
pub const PARRY_HITLAG_PROJECTILE: i16 = -1;
pub const PARRY_PUSHBACK: f32 = 0.15;
/// Share of the radius left when the shield is about to break.
pub const SHIELD_MIN_SIZE: f32 = 0.15;
/// How far the stick moves the shield, as a share of its radius, and how fast it follows.
pub const SHIELD_TILT: f32 = 0.35;
pub const SHIELD_TILT_PACE: f32 = 0.25;
pub const SHIELD_BREAK_ANGLE: f32 = 80.0;
pub const SHIELD_BREAK_LAUNCH_INTANGIBLE: u16 = 20;
pub const SHIELD_BREAK_HEIGHT: f32 = 44.1;
pub const SHIELD_BREAK_STAND: u16 = 49;
pub const SHIELD_BREAK_INTANGIBLE: u16 = 31;
pub const SHIELD_BREAK_STUN: f32 = 400.0;
pub const SHIELD_BREAK_RECOVER: u16 = 33;
pub const MASH_STUN_STICK: f32 = 3.0;
pub const MASH_STUN_BUTTON: f32 = 5.4;
/// Blocked hits in a row after which shieldstun can be cancelled into a dodge.
pub const SHIELD_ESCAPE_HITS: u8 = 10;
/// Attackers are slowed more than defenders after a blocked hit.
pub const SHIELD_PUSH_ATTACKER_TRACTION: f32 = 1.1;
pub const SHIELD_PUSH_AIR_BRAKE: f32 = 0.05;
/// Extra startup of a grab bought straight out of shieldstun.
pub const GRAB_AFTER_SHIELDSTUN: u16 = 4;

// --- Dodges ---
pub const DODGE_STALE_MAX: u8 = 5;
/// What staling does to a dodge.
#[derive(Clone, Copy, Debug)]
pub struct DodgeStaling {
    /// Longer by this share at each level.
    pub longer: f32,
    /// At the last level, intangibility starts this much later and lasts this share of its frames.
    pub delay: u16,
    pub lasts: f32,
}
pub const SPOT_DODGE_STALING: DodgeStaling = DodgeStaling { longer: 0.06, delay: 3, lasts: 0.8 };
pub const ROLL_FORWARD_STALING: DodgeStaling = DodgeStaling { longer: 0.06, delay: 4, lasts: 0.6 };
pub const ROLL_BACK_STALING: DodgeStaling = DodgeStaling { longer: 0.1, delay: 4, lasts: 0.5 };
pub const AIR_DODGE_STALE_DELAY: u16 = 3;
/// Share of its distance that a directional air dodge loses at each level.
pub const AIR_DODGE_STALE_DISTANCE: f32 = 1.0 / 15.0;
/// Share of a roll after which it has covered its distance.
pub const ROLL_MOVES: f32 = 0.8;
pub const DODGE_RECOVERY: u16 = 120;
pub const DODGE_RECOVERY_AFTER_END: u16 = 60;
pub const SPOT_DODGE_CANCEL: u16 = 5;
pub const AIR_DODGE_LANDING: u16 = 10;
pub const AIR_DODGE_LANDING_DIRECTIONAL: (u16, u16) = (11, 19);
/// Frame from which a directional air dodge has its shortest landing lag.
pub const AIR_DODGE_LANDING_BEST: f32 = 45.0;
pub const AIR_DODGE_DISTANCE: f32 = 20.0;
pub const AIR_DODGE_WINDUP: u16 = 3;
pub const AIR_DODGE_WINDUP_SPEED: f32 = 0.25;
/// Long enough for the first frame to stay under `MAX_AIR_SPEED`.
pub const AIR_DODGE_BURST: u16 = 16;
/// A directional air dodge aimed at least this far down (sine of the angle) skips its windup, so a wavedash leaves at
/// once. The shallowest angle that passes slides the farthest.
pub const WAVEDASH_AIM: f32 = 0.2;
/// A directional air dodge that lands this early is a wavedash, with its own landing lag.
pub const WAVEDASH_FRAMES: u16 = 8;
pub const WAVEDASH_LANDING: u16 = 10;
/// Shield pressed at most this many ticks before a jump can still air dodge at takeoff.
pub const WAVEDASH_EARLY_SHIELD: u8 = 3;
pub const AIR_DODGE_LEDGE: u16 = 24;
pub const AIR_DODGE_TECH: u16 = 15;

// --- Grab ---
pub const GRAB_HOLD_BASE: f32 = 90.0;
pub const GRAB_HOLD_PER_PERCENT: f32 = 1.7;
pub const GRAB_MASH_STICK: f32 = 8.0;
pub const GRAB_MASH_BUTTON: f32 = 14.4;
pub const GRAB_MIN_HOLD: u16 = 19;
pub const GRAB_RELEASE: u16 = 29;
pub const GRAB_RELEASE_SPEED: f32 = 1.9;
/// Radius of a grab against an airborne target.
pub const GRAB_AIRBORNE_SIZE: f32 = 0.5;
/// Released upward, after this many jump presses or without ground.
pub const GRAB_RELEASE_JUMPS: u8 = 4;
pub const GRAB_RELEASE_AIR: Speed = Speed { x: 0.8, y: 2.0 };
pub const GRAB_IMMUNITY: u8 = 60;
/// A standing body dips this much under its floor at most: it still counts as above it.
pub const HELD_FLOOR_SLACK: f32 = 2.0;
pub const GRAB_CLASH: (u16, u16) = (10, 15);
pub const GRAB_CLASH_DAMAGE: f32 = 1.0;
pub const GRAB_CLASH_RECOIL: f32 = 0.8;
pub const GRAB_BREAK_SINGLE: f32 = 11.0;
pub const GRAB_BREAK_TOTAL: f32 = 10.0;
/// Taken by an attack that beats a grab on the same frame.
pub const GRAB_BEATEN_DAMAGE: f32 = 3.0;

// --- Tech and knockdown ---
pub const TECH_WINDOW: u8 = 11;
pub const TECH_LOCKOUT: u8 = 40;
pub const TECH_MAX_SPEED_WALL: f32 = 6.0;
pub const TECH_MAX_SPEED_FLOOR: f32 = 3.0;
pub const TECH_IN_PLACE: u16 = 26;
pub const TECH_ROLL: u16 = 40;
pub const TECH_INTANGIBLE: u16 = 20;
pub const TECH_CEILING: (u16, u16) = (17, 26);
/// Share of the roll distance covered by a tech roll or a getup roll.
pub const TECH_ROLL_DISTANCE: f32 = 0.9;
pub const TECH_WALL_FRAMES: u16 = 6;
/// Frames in which a jump press turns a wall tech into a wall jump.
pub const TECH_WALL_JUMP: u16 = 5;
pub const BOUNCE_SPEED_WALL: f32 = 1.0;
pub const BOUNCE_SPEED_FLOOR: f32 = 0.8;
pub const BOUNCE_KEEP_WALL: f32 = 0.95;
pub const BOUNCE_KEEP_FLOOR: f32 = 0.9;
pub const BOUNCE_HITSTUN: f32 = 0.8;
/// Freeze of a launched body that hits a surface: frames at rest, frames per unit of speed, and the most there can be.
pub const IMPACT_FREEZE: f32 = 2.0;
pub const IMPACT_FREEZE_PER_SPEED: f32 = 2.0;
pub const IMPACT_FREEZE_MAX: f32 = 20.0;
/// Share of the horizontal speed kept by a knockdown.
pub const KNOCKDOWN_SLIDE: f32 = 0.4;
/// Height of the body against ceilings and under a footstool, as a share of the standing one.
pub const CROUCH_HEIGHT: f32 = 0.65;
pub const LYING_HEIGHT: f32 = 0.35;
/// Fastest turn of a launched body, in degrees per tick.
pub const BODY_TURN: f32 = 11.0;
/// Speed toward its back that a launched body leans by. Lays it on its back at the top of a vertical launch.
pub const BODY_LEAN: f32 = 0.9;
/// A launch this fast spins the body head over heels.
pub const BODY_SPIN_SPEED: f32 = 4.2;
pub const KNOCKDOWN_BOUNCE: u16 = 25;
pub const LYING_MAX: u16 = 220;
pub const GETUP_STAND: (u16, u16) = (22, 29);
pub const GETUP_ROLL: (u16, u16) = (23, 35);
pub const JAB_LOCK_KB: f32 = 7.0;
pub const JAB_LOCK_LONG_KB: f32 = 15.0;
pub const JAB_LOCK_MAX: u8 = 2;
pub const JAB_LOCK_FRAMES: (u16, u16) = (24, 38);
pub const JAB_LOCK_SLIDE: f32 = 0.6;
pub const METEOR_ANGLES: (f32, f32) = (230.0, 310.0);
pub const METEOR_BOUNCE: f32 = 0.95;
pub const METEOR_KO_SPEED: f32 = 3.0;
pub const METEOR_KO_MARGIN: f32 = 25.0;

// --- Ledge ---
pub const LEDGE_SNAP: u16 = 19;
pub const LEDGE_HANG_MAX: u16 = 360;
pub const LEDGE_LOCKOUT_DROP: u8 = 44;
pub const LEDGE_LOCKOUT_HIT: u8 = 30;
pub const LEDGE_MAX_GRABS: u8 = 6;
pub const LEDGE_OPTION_INTANGIBILITY: [f32; 7] = [1.0, 1.0, 0.8, 0.5, 0.0, 0.0, 0.0];
pub const LEDGE_SNAP_SPEED: [f32; 7] = [1.0, 1.0, 1.0, 0.9375, 0.875, 0.8125, 0.75];
pub const LEDGE_GETUP: (u16, u16) = (33, 34);
pub const LEDGE_ROLL: (u16, u16) = (25, 45);
pub const LEDGE_JUMP: (u16, u16) = (12, 14);
pub const LEDGE_TRUMP: u16 = 28;
pub const LEDGE_TRUMP_SPEED: f32 = 0.9;
pub const LEDGE_TRUMP_RISE: f32 = 1.0;
/// Share of the reach that is left behind the fighter.
pub const LEDGE_REACH_BEHIND: f32 = 0.6;
/// Where each option puts the feet, from the corner.
pub const LEDGE_GETUP_DISTANCE: f32 = 7.0;
pub const LEDGE_ROLL_DISTANCE: f32 = 34.0;
pub const LEDGE_ATTACK_DISTANCE: f32 = 3.0;
pub const LEDGE_JUMP_DISTANCE: f32 = 1.0;
/// Share of the air speed that the stick gives to a ledge jump.
pub const LEDGE_JUMP_DRIFT: f32 = 0.6;
/// Share of a getup or a roll after which the fighter has reached its place.
pub const LEDGE_CLIMB: f32 = 0.85;

// --- Ground movement ---
pub const DASH_STICK: f32 = 0.85;
pub const DASH_FLICK: u8 = 3;
/// A stick let go springs past the center: this many ticks after a push to one side, a light tilt to the other side
/// turns nobody around.
pub const SPRING_BACK: u8 = 4;
pub const DASH_SPEED_CAP: f32 = 3.0;
pub const DASH_DANCE: u16 = 5;
pub const DASH_REPEAT: u16 = 15;
/// Longer by this much when it turns around.
pub const DASH_REVERSE: u16 = 2;
/// From this frame, down turns a dash into a crouch that slides. Later than the flick window of a smash.
pub const DASH_SLIDE: u16 = 7;
/// Frames of a dash dance reversal in which a smash is a pivot smash, and the share of the dash speed it slides with,
/// in the direction of the dash before.
pub const PIVOT_FRAMES: u16 = 3;
pub const PIVOT_SLIDE: f32 = 0.75;
/// Slowest run, as a share of the run speed.
pub const RUN_MIN: f32 = 0.5;
pub const RUN_STOP: u16 = 19;
/// From this frame of a skid, a flick forward dashes again.
pub const RUN_STOP_DASH: u16 = 5;
pub const RUN_TURN: u16 = 20;
/// From this frame a flick the other way dashes. Late enough to bring the stick back before the jump of a reverse
/// aerial rush, and within the buffer of a flick made on any earlier frame.
pub const RUN_TURN_DASH: u16 = 10;
/// Frames of the dash out of a turnaround in which a jump is still a reverse aerial rush.
pub const LATE_RUSH: u8 = 8;
/// Turnaround: speed it ends with, as a share of the run speed, and how much harder than traction it brakes.
pub const RUN_TURN_SPEED: f32 = 0.5;
pub const RUN_TURN_BRAKE: f32 = 1.6;
pub const TURN: u16 = 11;
/// A walk stops at an edge below this tilt, and a landing or a skid below this speed.
pub const WALK_OFF_STICK: f32 = 0.6;
pub const SLIDE_OFF_SPEED: f32 = 1.0;
/// Most that two overlapping fighters push each other in one tick.
pub const PUSH_APART: f32 = 0.45;
pub const CROUCH_STICK: f32 = -0.66;
pub const PLATFORM_DROP_STICK: f32 = -0.6875;
pub const PLATFORM_DROP_FLICK: u8 = 6;
pub const PLATFORM_DROP_SPEED: f32 = 0.5;
pub const PLATFORM_DROP_FRAMES: u16 = 2;
/// Frames during which the platform just left stays open.
pub const PLATFORM_DROP_OPEN: u8 = 12;

// --- Air movement ---
pub const JUMPSQUAT: u16 = 3;
pub const JUMP_RISE_FRAMES: u8 = 4;
pub const JUMP_RISE_PART: f32 = 0.55;
/// Horizontal speed of a jump: share of the ground speed it keeps, and what the stick adds.
pub const JUMP_KEEP: f32 = 0.85;
pub const JUMP_STICK: f32 = 0.25;
/// Horizontal speed of an air jump: share of the air speed with the stick, share of the current speed without.
pub const AIR_JUMP_STICK: f32 = 0.9;
pub const AIR_JUMP_KEEP: f32 = 0.5;
/// A jump pressed at most this many frames after an attack still comes before it, for a jump then an aerial.
pub const JUMP_ATTACK_TOGETHER: u8 = 2;
pub const FAST_FALL_STICK: f32 = -0.66;
pub const FAST_FALL_FLICK: u8 = 4;
pub const HARD_LANDING_FALL: u8 = 4;
pub const SOFT_LANDING: u16 = 1;
pub const HELPLESS_LANDING: u16 = 29;
/// For drift and momentum. A move that sets its own speed goes faster, see `Fighter::move_speed`.
pub const MAX_AIR_SPEED: Speed = Speed { x: 2.5, y: 10.0 };
pub const WALL_JUMP_STICK: f32 = 0.8;
pub const WALL_JUMP_FLICK: u8 = 3;
pub const WALL_JUMP_STARTUP: u16 = 5;
pub const WALL_JUMP_FRAMES: u16 = 20;
/// Farthest wall that can be jumped off.
pub const WALL_JUMP_REACH: f32 = 1.5;
pub const WALL_JUMP_NO_CONTROL: u8 = 4;
pub const WALL_JUMP_SPEED: Speed = Speed { x: 1.3, y: 2.3 };
pub const WALL_JUMP_DECAY: f32 = 0.96;
pub const FOOTSTOOL_LOCKOUT: u8 = 16;
/// Strokes a fighter has room for, see `Fighter::strokes`.
pub const MAX_STROKES: u8 = 16;
pub const FOOTSTOOL_DECAY: f32 = 0.75;
pub const FOOTSTOOL_HEIGHT: f32 = 24.0;
pub const FOOTSTOOL_STUN: u16 = 20;
/// How far the feet can be from the head: on each side of the body, below and above.
pub const FOOTSTOOL_REACH_X: f32 = 3.0;
pub const FOOTSTOOL_REACH_Y: (f32, f32) = (5.0, 4.0);
/// Not while rising faster than this.
pub const FOOTSTOOL_MAX_RISE: f32 = 1.0;
/// Speed at which an airborne victim is pushed down.
pub const FOOTSTOOL_PUSH: f32 = 1.0;

#[derive(Clone, Copy, Debug)]
pub struct Speed {
    pub x: f32,
    pub y: f32,
}

// --- Attacks ---
pub const CHARGE_FRAMES: u16 = 60;
pub const CHARGE_HOLD: u16 = 120;
pub const CHARGE_BONUS: f32 = 0.4;
pub const B_REVERSE_FRAMES: u16 = 4;
pub const B_REVERSE_FLICK: u8 = 3;
pub const TURNAROUND_SPECIAL: u8 = 9;
pub const CLANK_DIFFERENCE: f32 = 9.0;
pub const CLANK_REBOUND_CAP: f32 = 58.0;
pub const CLANK_RECOIL: f32 = 0.6;
/// Autolink angle: speed per unit of distance to the center of the hitbox, share of what the attacker
/// covered on this tick, and the knockback this can make.
pub const AUTOLINK_PULL: f32 = 0.12;
pub const AUTOLINK_FOLLOW: f32 = 0.9;
pub const AUTOLINK_KNOCKBACK: (f32, f32) = (12.0, 75.0);
pub const COUNTER_HITLAG: u16 = 12;
pub const COUNTER_INTANGIBLE: u16 = 8;
pub const MAX_REFLECTIONS: u8 = 7;
/// Stronger projectiles go through a reflector.
pub const REFLECT_MAX_DAMAGE: f32 = 50.0;
pub const PROJECTILE_SHIELDSTUN: f32 = 0.29;
/// Share of the vertical speed that a projectile keeps when it bounces.
pub const PROJECTILE_BOUNCE: f32 = 0.8;
pub const FINAL_SMASH_METER: u16 = 2000;
pub const FINAL_SMASH_HOLD: u16 = 1200;
/// Points per percent dealt and per percent taken, and ticks for each free point.
pub const METER_DEALT: f32 = 3.0;
pub const METER_TAKEN: f32 = 9.0;
pub const METER_TICKS: u32 = 15;
pub const TRIP_CHANCE: u32 = 7;
pub const TRIP_KB: f32 = 55.0;
pub const TRIP_COOLDOWN: u8 = 60;
/// Frames before the fighter can get up, then frame on which it gets up on its own.
pub const TRIP_FRAMES: u16 = 39;
pub const TRIP_MAX: u16 = 99;
pub const TRIP_INTANGIBLE: u16 = 5;
/// Getup options after a trip: intangible frames, total.
pub const TRIP_STAND: (u16, u16) = (16, 21);
pub const TRIP_ROLL: (u16, u16) = (9, 28);
pub const TRIP_ATTACK: (u16, u16) = (7, 49);
/// Share of the damage of the getup attack that the trip attack does.
pub const TRIP_ATTACK_POWER: f32 = 5.0 / 7.0;

// --- Input ---
pub const BUFFER: u8 = 9;
/// Attack and special pressed at most this many ticks apart are one press of both, for a smash attack.
pub const SMASH_SHORTCUT: u8 = 3;
pub const STICK_DEADZONE: i8 = 24;
pub const STICK_SATURATION: f32 = 120.0;
pub const TILT_STICK: f32 = 0.25;
pub const AERIAL_STICK: f32 = 0.4;
pub const SPECIAL_STICK: f32 = 0.5;
/// A diagonal is at most this much steeper or flatter than 45 degrees: the tangent of 22.5 degrees.
pub const DIAGONAL_STICK: f32 = 0.414_213_57;
pub const SMASH_STICK: f32 = 0.8;
pub const SMASH_FLICK_X: u8 = 6;
pub const SMASH_FLICK_Y: u8 = 4;
pub const TAP_JUMP_STICK: f32 = 0.7;
pub const TAP_JUMP_FLICK: u8 = 3;
pub const DODGE_STICK: f32 = 0.66;

// --- KO and respawn ---
pub const TOP_KO_SPEED: f32 = 2.4;
pub const STAR_KO_SPEED: f32 = 4.7;
pub const STAR_KO_FRAMES: u16 = 140;
/// Share of slow top KOs shown as a screen KO instead of a star KO, in percent.
pub const SCREEN_KO_CHANCE: u32 = 25;
pub const OFFSCREEN_DAMAGE_TICKS: u16 = 60;
pub const OFFSCREEN_DAMAGE_MAX: f32 = 150.0;
pub const OFFSCREEN_DAMAGE: f32 = 1.0;
pub const RESPAWN_DELAY: u16 = 60;
pub const RESPAWN_DESCENT: u16 = 60;
pub const RESPAWN_WAIT: u16 = 240;
pub const RESPAWN_INVINCIBLE: (u16, u16) = (120, 60);
/// Frames of waiting before that invincibility starts to shrink.
pub const RESPAWN_GRACE: u16 = 120;
pub const RESPAWN_LEAVE_STICK: f32 = 0.5;
pub const KO_CREDIT_TICKS: u32 = 10_800;
pub const SUDDEN_DEATH_PERCENT: f32 = 300.0;
/// "Ready" before the match, during which fighters cannot act.
pub const COUNTDOWN: u16 = 180;
/// Freeze between the last KO and the results.
pub const FINISH: u16 = 150;
