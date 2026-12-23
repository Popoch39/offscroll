//! One fighter on screen: its puppet, and the marks its own movement leaves.

use crate::effects::{Effects, Tint, TrailId, TrailStyle};
use crate::math::*;
use crate::react::bulk;
use content::{Content, FighterLook};
use draw::{Atlas, DrawList, Mode, Transform};
use rig::{Limp, Motion, PAINT_PER_UNIT, Pose, Puppet};
use sim::consts::BODY_TURN;
use sim::data::{Anim, Armor, FighterDef, Floor, Grip, MoveKind, Slot};
use sim::pose::{HEADING_FRAMES, pose};
use sim::{Action, Fighter};

/// Most strokes one clip leaves at the same time.
const LIMBS: usize = 4;
/// Longest step a fighter makes on the first tick of an action, in simulation units. Past it, it was moved.
const TELEPORT: f32 = 12.0;
/// Seconds the glint of a fast fall lasts.
const GLINT: f32 = 0.24;

#[derive(Debug)]
pub struct Actor {
    pub slot: u8,
    puppet: Puppet,
    pose: Pose,
    /// Feet on screen, in paint space, without shake.
    pub at: P2,
    pub facing: f32,
    pub visible: bool,
    serial: u16,
    anim: usize,
    /// Clip tick last shown, for strokes and cues.
    tick: f32,
    limbs: [Option<TrailId>; LIMBS],
    launch: Option<TrailId>,
    launch_tint: u8,
    /// Way flown since the last billow left behind, in launch speed times seconds.
    since_wake: f32,
    since_charge: f32,
    /// Side stretch of the body, positive when squashed.
    squash: Wobble,
    /// Inertia of the limbs while the fighter is thrown around.
    limp: Limp,
    /// Stretch along the flight of a launched body: its direction times its strength.
    smear: P2,
    since_scrape: f32,
    /// How far the last hit shakes the body, in paint units, and how much of it is left.
    hit: f32,
    jolt: f32,
    fade: Option<Fade>,
    swing: Option<Swing>,
    /// In someone's hands on the last frame.
    held: bool,
    /// The move whose dash line is being drawn: its serial and index.
    slip: Option<(u16, u8)>,
    /// Seconds since a fast fall started, while its glint shows.
    glint: Option<f32>,
    /// In hitlag, with every loose part already where the hit caught it.
    frozen: bool,
    /// How far between two ticks the last frame was.
    shown: f32,
    /// Size of the standing fighter as painted, tail and horns included: to each side of the feet, and above.
    pub reach: f32,
    pub height: f32,
}

/// The end of the previous animation, still leaving the body.
#[derive(Clone, Copy, Debug)]
struct Fade {
    from: Pose,
    /// Tick on which the new animation started.
    start: u32,
    ticks: f32,
    /// Share of the new animation shown at once.
    at_once: f32,
}

/// What is left of the way a throw held the body. The released body takes its new pose at once, but turns to its flight
/// at the pace of any launched body.
#[derive(Clone, Copy, Debug)]
struct Swing {
    /// Degrees from the new direction back to the old one.
    gap: f32,
    /// Tick of the release.
    start: u32,
}

/// What an actor needs to know about the frame.
#[derive(Clone, Copy, Debug)]
pub struct Moment<'a> {
    pub content: &'a Content,
    pub floors: &'a [Floor],
    pub before: &'a Fighter,
    pub now: &'a Fighter,
    pub tick: u32,
    /// Position between the two ticks, 0 to 1.
    pub alpha: f32,
    pub dt: f32,
}

/// Position between two ticks. A fighter that was put somewhere goes there at once.
pub fn feet(before: &Fighter, now: &Fighter, alpha: f32) -> P2 {
    if is_cut(before, now) { paint(now.pos) } else { mix(paint(before.pos), paint(now.pos), alpha) }
}

fn is_cut(before: &Fighter, now: &Fighter) -> bool {
    let changed = before.action_serial != now.action_serial;
    let placed = matches!(now.action, Action::LedgeSnap | Action::RespawnDescent | Action::Grabbed);
    let moved = (now.pos - before.pos).length();
    changed && (placed || before.action.is_absent() || (moved > TELEPORT && now.action != Action::Hitstun))
}

/// A hit shows its contact at once instead of easing into it.
fn blend(before: &Fighter, now: &Fighter, alpha: f32) -> f32 {
    if now.hitlag > 0 && before.hitlag == 0 { 1.0 } else { alpha }
}

impl Actor {
    pub fn new(slot: u8, look: &FighterLook, atlas: &Atlas, f: &Fighter) -> Actor {
        let mut pose = Pose::default();
        look.sample(sim::state::Pose::new(Anim::Idle, 1.0), &mut pose);
        let mut puppet = Puppet::new(&look.rig, atlas);
        puppet.step(&look.rig, &pose, &Motion { position: [0.0; 2], facing: 1.0, ground: Some(0.0) }, 0.0);
        let mut picture = DrawList::new();
        puppet.draw(&look.rig, atlas, &pose, &mut picture);
        puppet.snap();
        let (reach, height) =
            picture.vertices().iter().fold((0.0_f32, 0.0_f32), |(x, y), v| (x.max(v.pos[0].abs()), y.max(-v.pos[1])));
        Actor {
            slot,
            puppet,
            pose,
            at: paint(f.pos),
            facing: f.facing,
            visible: false,
            serial: f.action_serial,
            anim: usize::MAX,
            tick: 0.0,
            limbs: [None; LIMBS],
            launch: None,
            launch_tint: slot,
            since_wake: 0.0,
            since_charge: 0.0,
            squash: Wobble::default(),
            limp: Limp::default(),
            smear: [0.0; 2],
            since_scrape: 0.0,
            hit: 0.0,
            jolt: 0.0,
            fade: None,
            swing: None,
            held: false,
            slip: None,
            glint: None,
            frozen: false,
            shown: 1.0,
            reach,
            // Boxes are a little larger than what is painted in them.
            height: height * 0.93,
        }
    }

    /// Forgets all motion, after the match jumped to another moment.
    pub fn reset(&mut self, fx: &mut Effects) {
        self.puppet.snap();
        self.end_strokes(fx);
        (self.hit, self.jolt) = (0.0, 0.0);
        self.fade = None;
        self.swing = None;
        self.held = false;
        self.glint = None;
        self.anim = usize::MAX;
        self.squash = Wobble::default();
        self.limp.stiffen();
        self.smear = [0.0; 2];
    }

    pub fn squash(&mut self, amount: f32) {
        self.squash.speed = (self.squash.speed + amount * 34.0).clamp(-9.0, 9.0);
    }

    pub fn hit(&mut self, shake: f32) {
        self.hit = shake;
    }

    pub fn ring(&mut self, strength: f32) {
        self.puppet.ring(strength);
    }

    pub fn fast_fall(&mut self) {
        self.glint = Some(0.0);
    }

    /// The glint of a fast fall stays on the body, which would leave it behind at once.
    pub fn draw_glint(&self, list: &mut DrawList) {
        if let Some(age) = self.glint.filter(|_| self.visible) {
            list.pigment = self.slot;
            let at = [self.at[0], self.at[1] - self.height * 0.5];
            list.shape(Mode::Glint, at, [140.0, 200.0], 0.0, [age / GLINT, 0.0, 0.0]);
        }
    }

    /// A strong hit leaves a stroke behind the fighter it sends away.
    pub fn launched_by(&mut self, slot: u8, bulk: f32, fx: &mut Effects) {
        if let Some(id) = self.launch.take() {
            fx.end_trail(id);
        }
        self.launch_tint = slot;
        self.launch = Some(fx.start_trail(TrailStyle {
            width: 78.0 * bulk,
            tint: Tint::ink(self.slot),
            core: Some(slot),
            dry: 0.3,
            rate: 1.5,
        }));
    }

    pub fn step(&mut self, m: &Moment, fx: &mut Effects) {
        let f = m.now;
        let look = &m.content.fighters[usize::from(f.def)];
        let def = &m.content.game.fighters[usize::from(f.def)];
        let alpha = blend(m.before, f, m.alpha);
        self.visible = f.is_present();
        self.glint = self.glint.map(|age| age + m.dt).filter(|&age| age < GLINT);
        if !self.visible {
            self.glint = None;
            self.puppet.snap();
            self.end_strokes(fx);
            self.serial = f.action_serial;
            self.anim = usize::MAX;
            return;
        }
        let cut = self.anim == usize::MAX || (is_cut(m.before, f) && self.serial != f.action_serial);
        if cut {
            self.puppet.snap();
            self.limp.stiffen();
            self.end_strokes(fx);
        }
        let last = self.at;
        self.at = feet(m.before, f, alpha);
        let flown = if cut || m.dt <= 0.0 { [0.0; 2] } else { sub(self.at, last).map(|d| d / m.dt) };
        let turned = self.facing != f.facing;
        self.facing = f.facing;
        self.squash.step(38.0, 13.0, m.dt);

        let to = pose(f, def);
        let same = m.before.action_serial == f.action_serial;
        let from = pose(m.before, def);
        let turns = to.anim == Anim::Launched as usize || to.anim == Anim::Carried as usize;
        let frame = if from.anim == to.anim && turns {
            // A direction, which turns either way.
            let turn = to.frame - from.frame;
            let turn = turn - (turn / HEADING_FRAMES).round() * HEADING_FRAMES;
            (to.frame - turn * (1.0 - alpha) - 1.0).rem_euclid(HEADING_FRAMES) + 1.0
        } else if same && from.anim == to.anim && from.frame <= to.frame {
            lerp(from.frame, to.frame, alpha)
        } else {
            to.frame
        };
        let fresh = self.serial != f.action_serial || self.anim != to.anim;
        let lean = look.rig.lean(&self.pose);
        let released = self.held && is_thrown(f) && !cut;
        self.held = f.action == Action::Grabbed;
        if self.serial != f.action_serial {
            self.swing = None;
        }
        if fresh {
            self.end_limbs(fx);
            self.tick = -1.0;
            let (ticks, at_once) = match fade_ticks(f, def) {
                _ if cut => (0.0, 1.0),
                // The body was already flying, or leaves the freeze of the hit: nothing new to read at once.
                _ if is_thrown(f) && self.serial == f.action_serial => (5.0, 0.0),
                // Moved by the hands that hold it, until the floor stops it dead.
                _ if f.action == Action::Grabbed => (if f.grip == Grip::Crushed { 1.0 } else { 4.0 }, 0.0),
                ticks if is_thrown(f) => (ticks, 0.0),
                // Between two ways of standing or moving nothing has to be read at once: the body flows.
                ticks if flows(f) => (ticks + 3.0, 0.25),
                ticks => (ticks, 0.5),
            };
            self.fade = (ticks > 0.0).then_some(Fade { from: self.pose, start: m.tick, ticks, at_once });
        }
        (self.serial, self.anim) = (f.action_serial, to.anim);
        look.sample(sim::state::Pose { anim: to.anim, frame }, &mut self.pose);
        if released {
            let lean = if turned { 180.0 - lean } else { lean };
            self.swing = Some(Swing { gap: half_turn(lean - look.rig.lean(&self.pose)), start: m.tick });
        }
        if let Some(Swing { gap, start }) = self.swing {
            let turn = BODY_TURN * since(m.tick.wrapping_sub(start), alpha);
            if turn >= gap.abs() {
                self.swing = None;
            } else {
                look.rig.roll(&mut self.pose, gap - turn * gap.signum());
            }
        }
        // Some clips turn the body themselves, others start on the new side. Halfway between two sides a body is
        // edge-on, which hides it, so the old pose always joins the side the new one is on.
        if let Some(fade) = self.fade.as_mut().filter(|_| turned || fresh)
            && side(&fade.from) * side(&self.pose) < 0.0
        {
            fade.from.turn_around();
        }
        if let Some(fade) = &self.fade {
            let t = fade_share(m.tick.wrapping_sub(fade.start), alpha, fade.ticks, fade.at_once);
            if t >= 1.0 {
                self.fade = None;
            } else if is_thrown(f) || f.action == Action::Grabbed {
                self.pose.blend_thrown(&fade.from, t);
            } else {
                self.pose.blend(&fade.from, t);
            }
        }
        self.fling(m, look, flown);

        if f.hitlag > 0 {
            let left = f32::from(f.hitlag) / sim::TICKS_PER_SECOND as f32;
            self.jolt = self.hit * (left * 9.0).min(1.0);
        } else {
            (self.hit, self.jolt) = (0.0, 0.0);
        }
        // A body stopped by a wall or a floor is not frozen: its limbs whip into the surface.
        let frozen = f.hitlag > 0 && !is_slammed(f);
        if !(frozen && self.frozen) {
            // The picture jumps to the moment of contact, and what hangs or whips has to get there too.
            let ticks_skipped = 2.0 - self.shown;
            let dt = if frozen { ticks_skipped / sim::TICKS_PER_SECOND as f32 } else { m.dt };
            // An attack from the ledge is on the stage at once, while the body still climbs from below its floor.
            let climbs = |ground: f32| {
                let below = |foot| look.rig.point(&self.pose, foot).is_some_and(|p| p[1] > ground);
                f.action == Action::Move && f.mv == Slot::LedgeAttack as u8 && (below("foot") || below("farFoot"))
            };
            let ground = ground_below(m.floors, self.at).filter(|ground| !climbs(*ground));
            let motion = Motion { position: self.at, facing: self.facing, ground };
            self.puppet.step(&look.rig, &self.pose, &motion, dt);
        }
        (self.frozen, self.shown) = (frozen, alpha);
        let tick = look.timelines[to.anim].tick(frame);
        self.paint_limbs(look, to.anim, tick, fx);
        self.play_cues(look, to.anim, tick, def.attributes.weight, (f.action_serial, f.mv), fx);
        self.tick = tick;
        if self.slip.is_some_and(|dash| dash != (f.action_serial, f.mv) || f.action != Action::Move) {
            self.end_slip(fx);
        }
        fx.stretch_slip([self.at[0], self.at[1] - 190.0], self.slot, !self.pose.is_visible());
        self.charge(f, look, m.dt, fx);
        self.trail_launch(f, look, m.dt, fx);
        self.scrape(f, m.dt, fx);
    }

    /// What the flight does to the body: limbs that lag behind, a stretch along the way, and no part below the floor.
    fn fling(&mut self, m: &Moment, look: &FighterLook, flown: P2) {
        let f = m.now;
        let mut wanted = [0.0; 2];
        if is_thrown(f) && !f.pending_di || is_carried(f) {
            let slack = match f.action {
                Action::Hitstun => 1.0,
                Action::Tumble => 0.75,
                Action::Bounce => 0.7,
                Action::Grabbed => 0.6,
                _ => 0.2,
            };
            self.limp.step(&mut self.pose, [flown[0] * self.facing, flown[1]], slack, m.dt);
            if let Some(ground) = ground_below(m.floors, self.at) {
                look.rig.keep_above(&mut self.pose, ground);
            }
            let speed = length(flown);
            if f.action == Action::Hitstun && f.hitlag == 0 && speed > 1.0 {
                let strength = 0.13 * smoothstep(5000.0, 14000.0, speed);
                wanted = [flown[0] / speed * strength, flown[1] / speed * strength];
            }
        } else {
            self.limp.stiffen();
        }
        // Gone at once on contact, where the squash takes over.
        let keep = if f.hitlag > 0 { 0.0 } else { (-m.dt * 26.0).exp() };
        self.smear = mix(wanted, self.smear, keep);
    }

    /// A named point of the body, in the world.
    pub fn point(&self, look: &FighterLook, name: &str) -> Option<P2> {
        self.puppet.point(&look.rig, &self.pose, name).map(|p| [self.at[0] + p[0] * self.facing, self.at[1] + p[1]])
    }

    fn end_limbs(&mut self, fx: &mut Effects) {
        for limb in &mut self.limbs {
            if let Some(id) = limb.take() {
                fx.end_trail(id);
            }
        }
    }

    fn end_slip(&mut self, fx: &mut Effects) {
        self.slip = None;
        fx.end_slip(self.slot);
    }

    fn end_strokes(&mut self, fx: &mut Effects) {
        self.end_limbs(fx);
        self.end_slip(fx);
        if let Some(id) = self.launch.take() {
            fx.end_trail(id);
        }
    }

    /// The strokes written next to the clip, along the path the limb really takes.
    fn paint_limbs(&mut self, look: &FighterLook, anim: usize, tick: f32, fx: &mut Effects) {
        let info = look.rig.clip_info(look.clips[anim]);
        for (k, trail) in info.trails.iter().take(LIMBS).enumerate() {
            let on = tick >= trail.from && tick <= trail.to;
            let over = tick > trail.to;
            if self.limbs[k].is_none() && on {
                self.limbs[k] = Some(fx.start_trail(TrailStyle {
                    width: trail.width,
                    tint: Tint { slot: self.slot, ink: trail.ink },
                    core: None,
                    dry: trail.dry,
                    rate: trail.rate,
                }));
            }
            let Some(id) = self.limbs[k] else { continue };
            if let Some(at) = self.point(look, &trail.point) {
                fx.extend_trail(id, at);
            }
            if over {
                fx.end_trail(id);
                self.limbs[k] = None;
            }
        }
    }

    /// Effects written next to the clip. Steps, jumps and landings come from the simulation's events instead.
    fn play_cues(
        &mut self,
        look: &FighterLook,
        anim: usize,
        tick: f32,
        weight: f32,
        dash: (u16, u8),
        fx: &mut Effects,
    ) {
        let info = look.rig.clip_info(look.clips[anim]);
        let own_dust = anim >= Anim::COUNT || anim == Anim::Run as usize;
        for cue in &info.cues {
            let every = if info.looping { f32::from(info.len) } else { f32::MAX };
            if !passes(self.tick, tick, cue.tick, every) {
                continue;
            }
            let bulk = bulk(weight);
            match cue.name.as_str() {
                "dust" if own_dust && info.looping => fx.stride(self.at, cue.strength * bulk, -self.facing),
                "dust" if own_dust => fx.dust(self.at, cue.strength * bulk, 0.0),
                "puddle" if own_dust => fx.puddle(self.at, self.slot),
                "charge" => self.gather(look, fx),
                "slip" => {
                    self.end_slip(fx);
                    fx.start_slip([self.at[0], self.at[1] - 190.0], self.facing, self.slot);
                    self.slip = Some(dash);
                }
                // "cut", "crack" and "roar" are painted along the hitbox they belong to.
                "toll" => {
                    let at = self.weapon(look).unwrap_or(self.at);
                    fx.toll(at, self.slot);
                    self.puppet.ring(1.0);
                }
                "ring" => self.puppet.ring(cue.strength),
                "splash" => fx.splash(self.at, cue.strength, self.slot),
                "whirl" => fx.whirl([self.at[0], self.at[1] - 190.0 * cue.strength], cue.strength, self.slot),
                "crown" => fx.crown([self.at[0], self.at[1] - 300.0], cue.strength, self.slot),
                "burst" => {
                    if let Some(at) = self.weapon(look) {
                        fx.flare(at, cue.strength, self.slot);
                    }
                }
                _ => {}
            }
        }
    }

    /// Where the fighter's attacks come from: the limb of the current stroke, or its brush hand.
    fn weapon(&self, look: &FighterLook) -> Option<P2> {
        let info = look.rig.clip_info(look.clips[self.anim]);
        let point = info.trails.first().map(|t| t.point.as_str());
        let point = point.or(info.boxes.first().map(|b| b.0.as_str()));
        point.and_then(|p| self.point(look, p)).or_else(|| self.point(look, "tail"))
    }

    fn gather(&self, look: &FighterLook, fx: &mut Effects) {
        if let Some(at) = self.weapon(look) {
            fx.ring(at, (230.0, 20.0), 14.0, 0.22, Tint::pigment(self.slot));
            fx.gather(at, 300.0, 14, self.slot);
        }
    }

    fn charge(&mut self, f: &Fighter, look: &FighterLook, dt: f32, fx: &mut Effects) {
        if !f.charging {
            self.since_charge = 1.0;
            return;
        }
        self.since_charge += dt;
        if self.since_charge > 0.16 {
            self.since_charge = 0.0;
            self.gather(look, fx);
        }
    }

    fn trail_launch(&mut self, f: &Fighter, look: &FighterLook, dt: f32, fx: &mut Effects) {
        let Some(id) = self.launch else { return };
        if f.hitlag > 0 {
            return;
        }
        let speed = f.launch.length();
        if f.action != Action::Hitstun || speed < 1.3 {
            fx.end_trail(id);
            self.launch = None;
            return;
        }
        let at = self.point(look, "body").unwrap_or(self.at);
        fx.extend_trail(id, at);
        // One billow every so often along the way, however fast the body flies or the screen refreshes.
        self.since_wake += dt * speed;
        if self.since_wake > 0.08 {
            self.since_wake = 0.0;
            fx.wake(at, -sim::math::angle_of(f.launch), speed, self.launch_tint);
        }
    }

    /// Dust under a body that slides on its back after a fall.
    fn scrape(&mut self, f: &Fighter, dt: f32, fx: &mut Effects) {
        self.since_scrape += dt;
        if f.action == Action::Bounce && f.vel.x.abs() > 0.35 && self.since_scrape > 0.06 {
            self.since_scrape = 0.0;
            fx.dust(self.at, (f.vel.x.abs() * 0.5).min(0.8), -0.6 * f.vel.x.signum());
        }
    }

    // ------------------------------------------------------------ drawing

    /// Moves the brush to the fighter's feet, mirrored to its facing.
    fn place(&self, list: &mut DrawList, clock: f32) {
        let shake = [(clock * 260.0).sin() * self.jolt, (clock * 190.0).cos() * self.jolt * 0.35];
        let s = self.squash.at.clamp(-0.2, 0.2);
        let scale = [self.facing * (1.0 + s * 0.6), 1.0 - s];
        let body = Transform::new(add(self.at, shake), 0.0, scale);
        let smear = length(self.smear);
        list.transform = if smear < 1e-3 {
            body
        } else {
            let along = angle_of(self.smear);
            let pivot = add(self.at, [0.0, -150.0]);
            let turn = Transform::new([0.0; 2], -along, [1.0, 1.0]);
            let back = Transform::new([-pivot[0], -pivot[1]], 0.0, [1.0, 1.0]);
            let stretch = Transform::new(pivot, along, [1.0 + smear, 1.0 - smear * 0.7]);
            stretch.then_inner(&turn).then_inner(&back).then_inner(&body)
        };
    }

    pub fn draw(&self, list: &mut DrawList, content: &Content, f: &Fighter, clock: f32) {
        self.place(list, clock);
        list.pigment = self.slot;
        list.to_pigment = glow(f, &content.game.fighters[usize::from(f.def)], clock);
        let look = &content.fighters[usize::from(f.def)];
        self.puppet.draw(&look.rig, &content.atlas, &self.pose, list);
        list.transform = Transform::IDENTITY;
        list.reset();
    }

    /// The same drawing somewhere else: in a bubble, in the sky, against the screen.
    pub fn draw_at(&self, list: &mut DrawList, content: &Content, f: &Fighter, place: Transform) {
        list.transform = place;
        list.pigment = self.slot;
        let look = &content.fighters[usize::from(f.def)];
        self.puppet.draw(&look.rig, &content.atlas, &self.pose, list);
        list.transform = Transform::IDENTITY;
    }

    /// The body where a tick of the simulation had it, with no fade, stretch or shake.
    pub fn draw_as_simulated(&self, list: &mut DrawList, content: &Content, f: &Fighter) {
        let look = &content.fighters[usize::from(f.def)];
        let mut exact = self.pose;
        look.sample(pose(f, &content.game.fighters[usize::from(f.def)]), &mut exact);
        list.transform = Transform::new(paint(f.pos), 0.0, [f.facing, 1.0]);
        self.puppet.draw(&look.rig, &content.atlas, &exact, list);
        list.transform = Transform::IDENTITY;
    }

    /// Poses the puppet for the flight of a star KO or a screen KO, which the simulation does not move.
    pub fn tumble(&mut self, content: &Content, f: &Fighter, frame: f32, dt: f32) {
        let look = &content.fighters[usize::from(f.def)];
        look.sample(sim::state::Pose::new(Anim::Tumble, 1.0 + frame), &mut self.pose);
        let motion = Motion { position: [0.0, 0.0], facing: self.facing, ground: None };
        self.puppet.step(&look.rig, &self.pose, &motion, dt);
    }
}

/// Ticks the previous animation takes to leave the body. None when the new one must be read at once: being hit,
/// blocking, or a move about to strike.
fn fade_ticks(f: &Fighter, def: &FighterDef) -> f32 {
    use Action::*;
    match f.action {
        Bounce => 3.0,
        Tumble => 9.0,
        Lying => 6.0,
        Hitstun | ShieldStun | JabLock | BreakLaunch | Grabbed | Trip | TechPlace | TechRoll | TechWall
        | TechCeiling | LedgeSnap | LedgeTrumped | RespawnDescent => 0.0,
        Move => {
            let strikes = def
                .moves
                .get(usize::from(f.mv))
                .and_then(|m| m.hitboxes.iter().filter(|h| h.when.allows(f.grounded())).map(|h| h.frames.0).min());
            // The picture slides toward the first active frame during the tick before it.
            let room = strikes.map_or(3, |first| first.saturating_sub(f.frame.max(1) + 1));
            f32::from(room.min(3))
        }
        _ => 4.0,
    }
}

/// Positive when the body faces where the fighter does, negative when its clip shows it turned away.
fn side(pose: &Pose) -> f32 {
    pose.placement().0[0]
}

/// How much of the new animation shows. An action the player chose is already half there on the first tick, so it reads
/// at once.
fn fade_share(ticks: u32, alpha: f32, length: f32, at_once: f32) -> f32 {
    // Fast at first, then settles into the new pose.
    let left = 1.0 - (since(ticks, alpha) / length).min(1.0);
    at_once + (1.0 - at_once) * (1.0 - left * left)
}

/// Standing, moving on the ground or falling, with nothing to announce to the opponent.
fn flows(f: &Fighter) -> bool {
    use Action::*;
    matches!(f.action, Idle | Walk | Run | RunStop | RunTurn | Turn | Crouch | Land | Air)
}

/// Ticks shown since the end of the one that started something, `ticks` ago.
fn since(ticks: u32, alpha: f32) -> f32 {
    (ticks as f32 - 1.0 + alpha).max(0.0)
}

/// The same angle within half a turn of zero.
fn half_turn(degrees: f32) -> f32 {
    degrees - (degrees / 360.0).round() * 360.0
}

/// Thrown around or lying where it fell, with no say in how its body moves.
fn is_thrown(f: &Fighter) -> bool {
    f.tumble && matches!(f.action, Action::Hitstun | Action::Tumble)
        || matches!(f.action, Action::Bounce | Action::Lying)
}

/// Hanging from someone's hands, or crushed under them.
fn is_carried(f: &Fighter) -> bool {
    f.action == Action::Grabbed && f.grip != Grip::Upright
}

/// Stopped for a few ticks by the floor, a wall or the ceiling it was thrown into.
fn is_slammed(f: &Fighter) -> bool {
    f.action == Action::Hitstun && f.tumble && f.hitlag > 0 && !f.pending_di
}

/// Whether the time from `last` to `now` goes over `at`, which comes back `every` so many ticks.
fn passes(last: f32, now: f32, at: f32, every: f32) -> bool {
    ((now - at) / every).floor() > ((last - at) / every).floor() && now >= at
}

/// How much of the fighter's ink turns to pigment, to show that it charges or cannot be hurt.
fn glow(f: &Fighter, def: &FighterDef, clock: f32) -> f32 {
    let beat = |hz: f32| 0.5 + 0.5 * (clock * hz * std::f32::consts::TAU).sin();
    if f.charging {
        let full = (f32::from(f.charge) / 60.0).min(1.0);
        return (0.15 + 0.5 * full) * beat(lerp(7.0, 14.0, full));
    }
    // Everyone sees that a throw goes on, and it is over before the thrower can be hit.
    let mv = def.moves.get(usize::from(f.mv));
    let throwing = f.action == Action::Move && mv.is_some_and(|m| m.kind == MoveKind::Throw);
    if (f.intangible > 0 || f.invincible > 0) && !throwing {
        return 0.12 + 0.42 * beat(7.0);
    }
    if f.armor != Armor::None {
        return 0.35;
    }
    0.0
}

/// Distance from the feet down to the nearest floor.
pub fn ground_below(floors: &[Floor], at: P2) -> Option<f32> {
    let x = at[0] / PAINT_PER_UNIT;
    floors
        .iter()
        .filter(|f| x >= f.x0 && x <= f.x1)
        .map(|f| -f.y * PAINT_PER_UNIT - at[1])
        .filter(|d| *d >= -1.0)
        .min_by(f32::total_cmp)
        .map(|d| d.max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::vec2;

    fn fighter(action: Action, serial: u16, x: f32) -> Fighter {
        Fighter { action, action_serial: serial, pos: vec2(x, 0.0), ..Fighter::default() }
    }

    #[test]
    fn walks_smoothly_between_ticks() {
        let (a, b) = (fighter(Action::Run, 1, 0.0), fighter(Action::Run, 1, 2.0));
        assert_eq!(feet(&a, &b, 0.25)[0], 0.5 * PAINT_PER_UNIT);
    }

    #[test]
    fn fast_launches_are_not_teleports() {
        let (a, b) = (fighter(Action::Hitstun, 1, 0.0), fighter(Action::Hitstun, 1, 30.0));
        assert_eq!(feet(&a, &b, 0.5)[0], 15.0 * PAINT_PER_UNIT);
    }

    #[test]
    fn snaps_to_ledges_respawns_and_teleports() {
        let from = fighter(Action::Air, 1, 0.0);
        for to in [
            fighter(Action::LedgeSnap, 2, 3.0),
            fighter(Action::RespawnDescent, 2, 40.0),
            fighter(Action::Air, 2, 20.0),
        ] {
            assert_eq!(feet(&from, &to, 0.1), paint(to.pos), "{:?}", to.action);
        }
    }

    #[test]
    fn a_fade_is_over_before_the_move_strikes() {
        use sim::data::{HitboxDef, MoveDef};
        for first in 1..20u16 {
            let hitbox = HitboxDef { frames: (first, first + 2), ..HitboxDef::default() };
            let mv = MoveDef { total: 40, hitboxes: vec![hitbox], ..MoveDef::default() };
            let def = FighterDef { moves: vec![mv], ..FighterDef::default() };
            let f = Fighter { action: Action::Move, mv: 0, frame: 1, ..Fighter::default() };
            let ticks = fade_ticks(&f, &def);
            assert!(ticks <= 3.0);
            // Frame n is reached n - 1 ticks after the start, at the end of that tick.
            if ticks > 0.0 {
                let before_strike = u32::from(first) - 1;
                assert_eq!(fade_share(before_strike, 0.0, ticks, 0.5), 1.0, "strikes on frame {first}");
            }
        }
    }

    #[test]
    fn a_new_action_shows_at_least_half_on_its_first_tick() {
        assert_eq!(fade_share(0, 0.0, 4.0, 0.5), 0.5);
        assert!(fade_share(1, 1.0, 4.0, 0.5) > 0.6);
        assert_eq!(fade_share(5, 0.0, 4.0, 0.5), 1.0);
    }

    #[test]
    fn a_body_thrown_down_lands_on_the_floor_and_never_sinks_into_it() {
        use sim::math::angle_of;
        let content = content::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).expect("loads");
        for (fighter, look) in content.fighters.iter().enumerate() {
            for launch in [vec2(0.0, -3.4), vec2(2.0, -2.6), vec2(-2.0, -2.6), vec2(1.5, -1.0)] {
                let mut entrants = [None; sim::MAX_FIGHTERS];
                entrants[0] = Some(sim::Entrant { fighter: fighter as u8, ..Default::default() });
                let setup = sim::MatchSetup { stage: 0, rules: sim::Rules::default(), entrants, seed: 3 };
                let mut state = sim::new_match(&content.game, &setup);
                state.phase = sim::Phase::Fight;
                let f = &mut state.fighters[0];
                f.start_late(Action::Hitstun, 60);
                f.pos = vec2(0.0, 20.0);
                f.last_pos = f.pos;
                f.floor = sim::NONE;
                f.tumble = true;
                f.launch = launch;
                f.launch_speed = launch.length();
                f.launch_decay = sim::knockback::launch_decay(launch);
                f.clock = sim::knockback::HitstunClock::steady();
                f.heading = angle_of(launch.faced(f.facing) - vec2(0.9, 0.0));
                let mut view = crate::View::new(&content, &state, &Default::default());
                let (mut list, mut events) = (DrawList::new(), sim::events::Events::default());
                let (mut slams, mut body) = (0, Vec::new());
                for _ in 0..90 {
                    events.clear();
                    sim::step(&content.game, &mut state, &Default::default(), &mut events);
                    view.tick(&content, &state, events.as_slice());
                    let f = state.fighters[0];
                    let slammed = events.as_slice().iter().any(|e| matches!(e, sim::Event::Bounced { .. }));
                    if slammed && f.pos.y < 1.0 {
                        slams += 1;
                        let def = &content.game.fighters[fighter];
                        let low = sim::combat::hurtboxes(&content.game, &f).map(|c| c.a.y.min(c.b.y) - c.r);
                        let low = low.fold(f32::MAX, f32::min);
                        assert!(low.abs() < 1.5, "{} bounces {low} above the floor", def.name);
                    }
                    for alpha in [0.4, 1.0] {
                        let overlay = crate::Overlay::default();
                        view.frame(&content, alpha, 1.0 / 144.0, [1280.0, 720.0], &overlay, &mut list);
                        if !is_thrown(&f) {
                            continue;
                        }
                        body.clear();
                        look.rig.hurtboxes(&view.actors[0].pose, &mut body);
                        let low = body.iter().map(|(a, b, r)| a[1].max(b[1]) + r).fold(f32::MIN, f32::max);
                        let low = view.actors[0].at[1] + low;
                        // The capsules are a little thicker than the drawing: less than one unit of the simulation.
                        assert!(low < 30.0, "sinks by {low} in {:?} after {launch:?}", f.action);
                    }
                }
                assert!(slams > 0, "never met the floor after {launch:?}");
            }
        }
    }

    /// Plays the four throws of each fighter on the other, and shows the victim before and after each quarter of a tick.
    fn each_throw(mut look_at: impl FnMut(&Content, &str, &crate::View, &sim::MatchState)) {
        use sim::input::button::GRAB;
        let content = content::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).expect("loads");
        for (thrower, stick) in (0..2).flat_map(|f| [[127, 0], [-127, 0], [0, 127], [0, -127]].map(|s| (f, s))) {
            let throw = format!("{} throwing toward {stick:?}", content.game.fighters[usize::from(thrower)].name);
            let mut entrants = [None; sim::MAX_FIGHTERS];
            entrants[0] = Some(sim::Entrant { fighter: thrower, ..Default::default() });
            entrants[1] = Some(sim::Entrant { fighter: 1 - thrower, ..Default::default() });
            let setup = sim::MatchSetup { stage: 0, rules: sim::Rules::default(), entrants, seed: 3 };
            let mut state = sim::new_match(&content.game, &setup);
            state.phase = sim::Phase::Fight;
            for (f, (x, facing)) in state.fighters.iter_mut().zip([(-6.0, 1.0), (4.0, -1.0)]) {
                (f.pos, f.last_pos, f.facing) = (vec2(x, 0.0), vec2(x, 0.0), facing);
            }
            state.fighters[1].percent = 60.0;
            let mut view = crate::View::new(&content, &state, &Default::default());
            let (mut list, mut events) = (DrawList::new(), sim::events::Events::default());
            let mut released = false;
            for tick in 0..140 {
                let mut inputs = [sim::Input::default(); sim::MAX_FIGHTERS];
                inputs[0].buttons = if tick == 3 { GRAB } else { 0 };
                inputs[0].stick = if (30..34).contains(&tick) { stick } else { [0; 2] };
                sim::step(&content.game, &mut state, &inputs, &mut events);
                view.tick(&content, &state, events.as_slice());
                released |= is_thrown(&state.fighters[1]);
                for alpha in [0.25, 0.5, 0.75, 1.0] {
                    view.frame(&content, alpha, 1.0 / 240.0, [1280.0, 720.0], &crate::Overlay::default(), &mut list);
                    look_at(&content, &throw, &view, &state);
                }
            }
            assert!(released, "{throw} never let go");
        }
    }

    #[test]
    fn a_released_body_turns_away_from_how_it_was_held() {
        let (mut last, mut released): (Option<(Action, f32)>, Option<u32>) = (None, None);
        each_throw(|content, throw, view, state| {
            if state.tick < 5 {
                (last, released) = (None, None);
            }
            let (f, actor) = (&state.fighters[1], &view.actors[1]);
            let look = &content.fighters[usize::from(f.def)];
            let [hip, chest] = ["hip", "chest"].map(|p| look.rig.point(&actor.pose, p).expect("every body has one"));
            let lean = angle_of([(chest[0] - hip[0]) * actor.facing, chest[1] - hip[1]]);
            if let Some((before, from)) = last.replace((f.action, lean))
                && before == Action::Grabbed
                && is_thrown(f)
            {
                let turn = half_turn(lean - from);
                assert!(turn.abs() < 5.0, "{throw} turns the body by {turn} degrees at once");
                released = Some(state.tick);
            }
            // Half a turn at most, at the pace of a launched body.
            if released.is_some_and(|start| state.tick == start + 17) {
                assert!(actor.swing.is_none(), "{throw} is still turning");
            }
        });
    }

    #[test]
    fn a_held_body_stays_above_the_floor() {
        let mut body = Vec::new();
        each_throw(|content, throw, view, state| {
            let (f, actor) = (&state.fighters[1], &view.actors[1]);
            if !is_carried(f) {
                return;
            }
            body.clear();
            content.fighters[usize::from(f.def)].rig.hurtboxes(&actor.pose, &mut body);
            let low = body.iter().map(|(a, b, r)| a[1].max(b[1]) + r).fold(f32::MIN, f32::max) + actor.at[1];
            // The capsules are a little thicker than the drawing.
            assert!(low < 24.0, "{throw}: {low} below the floor, {:?}", f.grip);
        });
    }

    /// The simulation moves the fighter onto the stage at once, and the clip climbs there.
    #[test]
    fn nothing_jumps_when_a_fighter_attacks_from_the_ledge() {
        let content = content::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).expect("loads");
        for (fighter, loose) in [(0, "tail"), (1, "bell")] {
            let mut entrants = [None; sim::MAX_FIGHTERS];
            entrants[0] = Some(sim::Entrant { fighter, ..Default::default() });
            let setup = sim::MatchSetup { stage: 0, rules: sim::Rules::default(), entrants, seed: 3 };
            let mut state = sim::new_match(&content.game, &setup);
            state.phase = sim::Phase::Fight;
            let ledge = content.game.stages[0].ledges[0];
            let f = &mut state.fighters[0];
            f.start(Action::Air, 0);
            f.pos = vec2(ledge.corner.x - 6.0 * ledge.inward, ledge.corner.y - 16.0);
            (f.last_pos, f.facing, f.floor) = (f.pos, ledge.inward, sim::NONE);
            let look = &content.fighters[usize::from(fighter)];
            let mut view = crate::View::new(&content, &state, &Default::default());
            let (mut list, mut events) = (DrawList::new(), sim::events::Events::default());
            let (mut last, mut attacked) = (None::<[P2; 3]>, false);
            for tick in 0..90 {
                let mut inputs = [sim::Input::default(); sim::MAX_FIGHTERS];
                inputs[0].buttons = if tick == 50 { sim::input::button::ATTACK } else { 0 };
                events.clear();
                sim::step(&content.game, &mut state, &inputs, &mut events);
                view.tick(&content, &state, events.as_slice());
                let f = &state.fighters[0];
                attacked |= f.action == Action::Move;
                for alpha in [0.25, 0.5, 0.75, 1.0] {
                    view.frame(&content, alpha, 1.0 / 240.0, [1280.0, 720.0], &crate::Overlay::default(), &mut list);
                    let actor = &view.actors[0];
                    let now = ["hip", "head", loose].map(|name| {
                        let p = actor.puppet.point(&look.rig, &actor.pose, name).expect("every body has one");
                        [actor.at[0] + p[0] * actor.facing, actor.at[1] + p[1]]
                    });
                    // Until the strike itself, which is meant to be fast.
                    if (40..66).contains(&tick)
                        && let Some(last) = last
                    {
                        for (now, last) in now.iter().zip(last) {
                            let gap = length([now[0] - last[0], now[1] - last[1]]);
                            assert!(gap < 110.0, "{loose}: {gap} at once, tick {tick}, frame {}", f.frame);
                        }
                    }
                    last = Some(now);
                }
            }
            assert!(attacked, "never attacked from the ledge");
        }
    }

    #[test]
    fn being_hit_never_fades() {
        for action in [Action::Hitstun, Action::ShieldStun, Action::LedgeSnap, Action::Grabbed] {
            let f = Fighter { action, frame: 1, ..Fighter::default() };
            assert_eq!(fade_ticks(&f, &FighterDef::default()), 0.0);
        }
    }

    #[test]
    fn a_looping_clip_plays_its_cues_on_every_turn() {
        let mut count = 0;
        let mut last = -1.0;
        for i in 0..=600 {
            let now = i as f32 * 0.25;
            count += usize::from(passes(last, now, 16.0, 30.0));
            last = now;
        }
        assert_eq!(count, 5);
        assert!(!passes(-1.0, 0.0, 16.0, 30.0));
        assert!(passes(-1.0, 0.0, 0.0, f32::MAX));
    }

    #[test]
    fn finds_the_nearest_floor_below() {
        let floors =
            [Floor { x0: -80.0, x1: 80.0, y: 0.0, soft: false }, Floor { x0: -10.0, x1: 10.0, y: 20.0, soft: true }];
        let at = |x: f32, y: f32| ground_below(&floors, paint(vec2(x, y)));
        assert_eq!(at(0.0, 30.0), Some(10.0 * PAINT_PER_UNIT));
        assert_eq!(at(0.0, 10.0), Some(10.0 * PAINT_PER_UNIT));
        assert_eq!(at(50.0, 0.0), Some(0.0));
        assert_eq!(at(100.0, 5.0), None);
    }
}
