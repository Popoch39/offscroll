//! Fighters: turns a data file and a rig into the simulation's moves, with every shape sampled once per tick.

use rig::{ClipId, ClipInfo, Motion, PAINT_PER_UNIT, Pose, Puppet, Rig};
use sim::data::*;
use sim::math::{Capsule, Vec2, vec2};

use crate::schema::{EventFile, FighterFile, HitboxFile, HoldFile, MechanicFile, MoveFile, ProjectileFile, ThrowFile};
use crate::{Error, FighterLook, PALETTES, Palette, Portrait, Report, Timeline};

pub(crate) fn build(
    file: FighterFile,
    rig: Rig,
    atlas: &draw::Atlas,
    report: Report,
) -> Result<(FighterDef, FighterLook), Error> {
    check_attributes(&file.attributes, report)?;
    let moves = in_slot_order(file.moves, report)?;
    let names = Names {
        moves: moves.iter().map(|m| m.id.clone()).collect(),
        projectiles: file.projectiles.iter().map(|p| p.name.clone()).collect(),
        report,
    };

    let mut baker = Baker { rig: &rig, atlas, pose: Pose::default(), shown: Vec::new(), capsules: Vec::new(), report };
    let mut clips = Vec::with_capacity(Anim::COUNT + moves.len());
    let mut timelines = Vec::with_capacity(clips.capacity());
    let mut animations = Vec::with_capacity(clips.capacity());
    for name in file.animations.keys() {
        let known = Anim::ALL.iter().any(|a| a.name() == name);
        report.check(known, format!("animations.{name}"), "no such animation")?;
    }
    for anim in Anim::ALL {
        let clip_name = file.animations.get(anim.name()).cloned().unwrap_or_else(|| snake_case(anim.name()));
        let clip = baker.clip(&clip_name, format!("animations.{}", anim.name()))?;
        let info = rig.clip_info(clip);
        let (timeline, frames) = match anim {
            Anim::Walk | Anim::Run => stride(info.len),
            _ => (Timeline::natural(), info.len),
        };
        animations.push(baker.animation(clip, &timeline, frames, info.looping));
        clips.push(clip);
        timelines.push(timeline);
    }

    let mut cues = Vec::new();
    let mut defs = Vec::with_capacity(moves.len());
    for m in moves {
        let field = |name: &str| format!("moves.{}.{name}", m.id);
        let clip = baker.clip(&m.clip, field("clip"))?;
        let timeline = timeline(&m, rig.clip_info(clip), &field, report)?;
        animations.push(baker.animation(clip, &timeline, m.total, false));
        baker.play(clip, &timeline, m.total);
        defs.push(build_move(&m, &baker, &names, &mut cues)?);
        clips.push(clip);
        timelines.push(timeline);
    }

    for (mv, id) in defs.iter().zip(&names.moves) {
        let grabs = mv.kind == MoveKind::Special && mv.hitboxes.iter().any(|h| h.kind == HitKind::Grab);
        let throws = mv.follow_up.is_some_and(|f| defs[usize::from(f.next)].kind == MoveKind::Throw);
        report.check(!grabs || throws, format!("moves.{id}.follow_up"), "a command grab must lead to a throw")?;
        if let Some(aim) = mv.aim_down {
            let next = &defs[usize::from(aim.next)];
            let first = |m: &MoveDef| m.hitboxes.iter().map(|h| h.frames.0).min().unwrap_or(0);
            let early = aim.until >= 1 && aim.until < first(mv).min(first(next));
            report.check(
                early && next.kind == mv.kind,
                format!("moves.{id}.aim_down"),
                "must lead to a move of its kind, before the first hit of either",
            )?;
        }
        if let Some(c) = mv.choice {
            let field = format!("moves.{id}.throw.choice");
            // First frame on which a throw does something to its victim.
            let acts = |m: &MoveDef| {
                let act = m.events.iter().find(|e| matches!(e.kind, EventKind::Blow(_) | EventKind::Release));
                act.map_or(0, |e| e.frame)
            };
            let (first, last) = c.window;
            let early = first >= 1 && first <= last && last < acts(mv);
            report.check(early, &field, "must close before the first blow")?;
            let joins = [c.back, c.up, c.down].iter().all(|entry| {
                let next = &defs[usize::from(entry.next)];
                next.kind == MoveKind::Throw && entry.from >= 1 && entry.from <= acts(next)
            });
            report.check(joins, &field, "must join throws, no later than their first blow")?;
        }
    }

    let mut projectiles = Vec::with_capacity(file.projectiles.len());
    for p in &file.projectiles {
        projectiles.push(build_projectile(p, report)?);
    }
    let mechanic = match file.mechanic {
        MechanicFile::None => Mechanic::None,
        MechanicFile::Signature { strokes, damage, knockback } => Mechanic::Signature { strokes, damage, knockback },
        MechanicFile::Echo { projectile } => {
            Mechanic::Echo { projectile: names.projectile(&projectile, "mechanic.projectile".to_owned())? }
        }
    };

    report.check(file.palettes.len() == PALETTES, "palettes", format!("needs {PALETTES} of them"))?;
    let mut palettes: Vec<Palette> = Vec::with_capacity(PALETTES);
    for (i, p) in file.palettes.into_iter().enumerate() {
        let field = format!("palettes[{i}].pigment");
        let pigment = draw::pigment::named(&p.pigment)
            .ok_or_else(|| report.error(&field, format!("no pigment named {:?}", p.pigment)))?;
        report.check(palettes.iter().all(|q| q.pigment != pigment), field, "is used twice")?;
        palettes.push(Palette { name: p.name, pigment });
    }

    let mut portrait = Vec::with_capacity(file.portrait.len());
    for piece in file.portrait {
        let part = atlas.part(&piece.part);
        let part =
            part.ok_or_else(|| report.error("portrait.part", format!("no part {:?} in the atlas", piece.part)))?;
        portrait.push(Portrait { part, at: piece.at.into(), angle: piece.angle, scale: piece.scale.into() });
    }

    let def =
        FighterDef { name: file.name, attributes: file.attributes, moves: defs, projectiles, animations, mechanic };
    Ok((def, FighterLook { rig, clips, timelines, palettes, title: file.title, portrait, cues }))
}

/// Ticks per frame of a walk or a run. The clips plant their feet for a body 4/3 as large in the world as it is, so
/// their legs turn that much faster to keep up with the ground.
const STRIDE: f32 = PAINT_PER_UNIT / 36.0;

/// How a walk or a run of `len` ticks plays, and its length in whole frames, so that it still loops.
fn stride(len: u16) -> (Timeline, u16) {
    let frames = (f32::from(len) / STRIDE).round().max(1.0);
    (Timeline::steady(f32::from(len) / frames), frames as u16)
}

/// `TiltForward` to `tilt_forward`.
fn snake_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for c in name.chars() {
        if c.is_ascii_uppercase() && !out.is_empty() {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

fn check_attributes(a: &Attributes, report: Report) -> Result<(), Error> {
    let positive = [
        ("weight", a.weight),
        ("walk_speed", a.walk_speed),
        ("walk_accel", a.walk_accel),
        ("dash_speed", a.dash_speed),
        ("run_speed", a.run_speed),
        ("run_accel", a.run_accel),
        ("traction", a.traction),
        ("air_speed", a.air_speed),
        ("gravity", a.gravity),
        ("fall_speed", a.fall_speed),
        ("full_hop", a.full_hop),
        ("short_hop", a.short_hop),
        ("air_jump", a.air_jump),
        ("shield_radius", a.shield_radius),
        ("launch_gravity", a.launch_gravity),
        ("half_width", a.half_width),
        ("height", a.height),
    ];
    for (name, value) in positive {
        report.check(value.is_finite() && value > 0.0, format!("attributes.{name}"), "must be above zero")?;
    }
    let faster = a.fast_fall_speed > a.fall_speed;
    report.check(faster, "attributes.fast_fall_speed", "must be above fall_speed")?;
    report.check(a.full_hop > a.short_hop, "attributes.full_hop", "must be above short_hop")?;
    report.check(a.dash_frames > 0, "attributes.dash_frames", "must be above zero")?;
    let d = &a.dodge;
    let dodges = [("spot", d.spot), ("roll_forward", d.roll_forward), ("roll_back", d.roll_back), ("air", d.air)];
    for (name, frames) in dodges {
        let (first, last) = frames.intangible;
        let fits = first >= 1 && first <= last && last <= frames.total;
        report.check(fits, format!("attributes.dodge.{name}"), "intangible frames must fit in the total")?;
    }
    Ok(())
}

/// Every slot once, then the extra moves.
fn in_slot_order(moves: Vec<MoveFile>, report: Report) -> Result<Vec<MoveFile>, Error> {
    let mut slots: Vec<Option<MoveFile>> = Slot::ALL.iter().map(|_| None).collect();
    let mut extras: Vec<MoveFile> = Vec::new();
    for m in moves {
        let slot = Slot::ALL.iter().position(|s| s.name() == m.id);
        let twice = match slot {
            Some(i) => slots[i].is_some(),
            None => extras.iter().any(|e| e.id == m.id),
        };
        report.check(!twice, format!("moves.{}", m.id), "is defined twice")?;
        match slot {
            Some(i) => slots[i] = Some(m),
            None => extras.push(m),
        }
    }
    let mut all = Vec::with_capacity(Slot::COUNT + extras.len());
    for (slot, m) in Slot::ALL.iter().zip(slots) {
        all.push(m.ok_or_else(|| report.error(format!("moves.{}", slot.name()), "is missing"))?);
    }
    all.extend(extras);
    report.check(all.len() < usize::from(sim::NONE), "moves", "too many moves")?;
    Ok(all)
}

struct Names<'a> {
    moves: Vec<String>,
    projectiles: Vec<String>,
    report: Report<'a>,
}

impl Names<'_> {
    fn mv(&self, name: &str, field: String) -> Result<u8, Error> {
        self.find(&self.moves, name, field, "move")
    }

    fn projectile(&self, name: &str, field: String) -> Result<u8, Error> {
        self.find(&self.projectiles, name, field, "projectile")
    }

    fn find(&self, list: &[String], name: &str, field: String, what: &str) -> Result<u8, Error> {
        let index = list.iter().position(|n| n == name).and_then(|i| u8::try_from(i).ok());
        index.ok_or_else(|| self.report.error(field, format!("no {what} named {name:?}")))
    }
}

// ---------------------------------------------------------------- sampling

fn to_sim(p: [f32; 2]) -> Vec2 {
    vec2(p[0] / PAINT_PER_UNIT, -p[1] / PAINT_PER_UNIT)
}

struct Baker<'a> {
    rig: &'a Rig,
    pose: Pose,
    atlas: &'a draw::Atlas,
    /// The move being built, frame by frame, with the loose parts where the player sees them.
    shown: Vec<(Pose, Puppet)>,
    capsules: Vec<([f32; 2], [f32; 2], f32)>,
    report: Report<'a>,
}

impl Baker<'_> {
    fn clip(&self, name: &str, field: String) -> Result<ClipId, Error> {
        self.rig.clip(name).ok_or_else(|| self.report.error(field, format!("no clip named {name:?}")))
    }

    fn animation(&mut self, clip: ClipId, timeline: &Timeline, frames: u16, looping: bool) -> Animation {
        let mut hurtboxes = Vec::new();
        let mut parts = 0;
        for frame in 1..=frames {
            self.rig.sample(clip, timeline.tick(f32::from(frame)), &mut self.pose);
            self.capsules.clear();
            self.rig.hurtboxes(&self.pose, &mut self.capsules);
            parts = self.capsules.len();
            hurtboxes.extend(self.capsules.iter().map(|&(a, b, r)| Capsule {
                a: to_sim(a),
                b: to_sim(b),
                r: r / PAINT_PER_UNIT,
            }));
        }
        Animation { frames, looping, parts, hurtboxes }
    }

    /// Plays a move once, for `point`.
    fn play(&mut self, clip: ClipId, timeline: &Timeline, frames: u16) {
        let ground = (!self.rig.clip_info(clip).air).then_some(0.0);
        let motion = Motion { position: [0.0, 0.0], facing: 1.0, ground };
        let mut puppet = Puppet::new(self.rig, self.atlas);
        self.shown.clear();
        for frame in 1..=frames {
            self.rig.sample(clip, timeline.tick(f32::from(frame)), &mut self.pose);
            puppet.step(self.rig, &self.pose, &motion, 1.0 / sim::TICKS_PER_SECOND as f32);
            self.shown.push((self.pose, puppet.clone()));
        }
    }

    /// Position of a rig point on one frame of the move, in game units from the feet.
    fn point(&self, frame: u16, name: &str, field: &str) -> Result<Vec2, Error> {
        let (pose, puppet) = &self.shown[usize::from(frame) - 1];
        let point = puppet.point(self.rig, pose, name);
        point.map(to_sim).ok_or_else(|| self.report.error(field, format!("no rig point named {name:?}")))
    }
}

// ---------------------------------------------------------------- timing

/// Frames on which something comes out: hitboxes, or failing that the first projectile, throw or stance.
fn windows(m: &MoveFile) -> Vec<(u16, u16)> {
    let mut frames: Vec<(u16, u16)> = m.hits.iter().map(|h| h.frames).collect();
    if let Some(t) = &m.throw {
        frames.push((t.release, t.release));
    }
    if frames.is_empty() {
        let first = m.events.iter().find_map(|(frame, e)| match e.split().1 {
            EventFile::Projectile { .. } => Some((*frame, *frame)),
            EventFile::Counter { frames, .. } | EventFile::Reflect { frames, .. } => Some((*frame, frame + frames - 1)),
            _ => None,
        });
        frames.extend(first);
    }
    frames.sort_unstable();
    let mut merged: Vec<(u16, u16)> = Vec::new();
    for (a, b) in frames {
        match merged.last_mut() {
            Some(last) if a <= last.1 + 1 => last.1 = last.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    merged
}

/// Plays the clip at whatever speed makes its active frames fall on the move's.
fn timeline(m: &MoveFile, info: &ClipInfo, field: &impl Fn(&str) -> String, report: Report) -> Result<Timeline, Error> {
    // Frame 1 of a clip is tick 0.
    let tick = |clip_frame: u16| f32::from(clip_frame) - 1.0;
    let mut pairs = vec![(1.0, 0.0), (f32::from(m.total), tick(info.len))];
    pairs.extend(m.sync.iter().map(|&(frame, tick)| (f32::from(frame), tick)));
    let mut windows = windows(m);
    if m.sync.is_empty() && !windows.is_empty() && !info.active.is_empty() {
        if info.active.len() == 1 {
            // One long window in the clip covers a whole series of hits.
            windows = vec![(windows[0].0, windows[windows.len() - 1].1)];
        }
        report.check(
            windows.len() == info.active.len(),
            field("hits"),
            format!("{} active windows, but clip {:?} has {}", windows.len(), m.clip, info.active.len()),
        )?;
        for (&(first, last), &(from, to)) in windows.iter().zip(&info.active) {
            pairs.push((f32::from(first), tick(from)));
            pairs.push((f32::from(last + 1), tick(to + 1)));
        }
    }
    if let Some(frame) = m.charge {
        let first = m.hits.iter().map(|h| h.frames.0).min().unwrap_or(0);
        report.check(frame >= 1 && frame < first, field("charge"), "must come before the first hit")?;
        pairs.extend(info.charge.map(|(_, held)| (f32::from(frame), tick(held))));
    }
    Timeline::through(pairs).map_err(|e| report.error(field("clip"), format!("cannot follow {:?}: {e}", m.clip)))
}

// ---------------------------------------------------------------- moves

fn slot_kind(slot: Slot) -> MoveKind {
    use Slot::*;
    match slot {
        Jab | DashAttack | TiltForward | TiltUp | TiltDown => MoveKind::Ground,
        SmashForward | SmashUp | SmashDown => MoveKind::Smash,
        AirNeutral | AirForward | AirBack | AirUp | AirDown => MoveKind::Aerial,
        SpecialNeutral | SpecialSide | SpecialUp | SpecialDown | FinalSmash => MoveKind::Special,
        Grab | DashGrab | PivotGrab => MoveKind::Grab,
        Pummel => MoveKind::Pummel,
        ThrowForward | ThrowBack | ThrowUp | ThrowDown => MoveKind::Throw,
        GetupAttack => MoveKind::Getup,
        LedgeAttack => MoveKind::LedgeAttack,
    }
}

fn build_move(m: &MoveFile, baker: &Baker, names: &Names, cues: &mut Vec<String>) -> Result<MoveDef, Error> {
    let report = baker.report;
    let field = |name: &str| format!("moves.{}.{name}", m.id);
    let slot = Slot::ALL.iter().find(|s| s.name() == m.id);
    let kind = match (slot, m.kind) {
        (Some(slot), None) => slot_kind(*slot),
        (None, Some(kind)) => kind.0,
        (Some(_), Some(_)) => return Err(report.error(field("kind"), "is implied by the slot")),
        (None, None) => return Err(report.error(field("kind"), "is required for an extra move")),
    };
    let inside = |frame: u16| frame >= 1 && frame <= m.total;
    let window = |(a, b): (u16, u16)| inside(a) && inside(b) && a <= b;
    report.check(m.total > 0, field("total"), "must be above zero")?;

    let mut hitboxes = Vec::with_capacity(m.hits.len() + 1);
    if let Some(t) = &m.throw {
        report.check(inside(t.release), field("throw.release"), "is outside the move")?;
        check_hit(&t.hit, &field("throw.hit"), report)?;
        // Never active by itself: the simulation reads it on release.
        hitboxes.push(HitboxDef {
            id: 0,
            group: 0,
            frames: (0, 0),
            when: When::Any,
            rehit: 0,
            shapes: vec![Capsule::default()],
            hit: t.hit,
            kind: HitKind::Strike,
        });
        for (i, (frame, blow)) in t.blows.iter().enumerate() {
            let field = format!("moves.{}.throw.blows[{i}]", m.id);
            report.check(*frame >= 1 && *frame < t.release, &field, "must come before the release")?;
            report.check(blow.damage > 0.0, &field, "must hurt")?;
            let still = HitDef { growth: 0.0, base: 0.0, ..HitDef::default() };
            let hit = HitDef { damage: blow.damage, hitlag: blow.hitlag, effect: blow.effect, ..still };
            check_hit(&hit, &field, report)?;
            hitboxes.push(HitboxDef { hit, ..hitboxes[0].clone() });
        }
    }
    let carry = m.throw.as_ref().map_or(Ok(Vec::new()), |t| build_carry(t, baker, &field("throw.holds")))?;
    for (i, h) in m.hits.iter().enumerate() {
        let field = |name: &str| format!("moves.{}.hits[{i}]{name}", m.id);
        report.check(window(h.frames), field(".frames"), format!("must fit in 1..={}", m.total))?;
        hitboxes.push(build_hitbox(h, i, baker, &field)?);
    }

    let mut events = Vec::with_capacity(m.events.len() + 1);
    for (i, (frame, e)) in m.events.iter().enumerate() {
        let field = format!("moves.{}.events[{i}]", m.id);
        report.check(inside(*frame), &field, format!("frame {frame} is outside the move"))?;
        let (when, e) = e.split();
        let kind = build_event(e, *frame, baker, names, cues, &field)?;
        events.push(MoveEvent { frame: *frame, when, kind });
    }
    if let Some(t) = &m.throw {
        let blows = t.blows.iter().zip(1..).map(|((frame, _), hitbox)| (*frame, EventKind::Blow(hitbox)));
        events.extend(blows.map(|(frame, kind)| MoveEvent { frame, when: When::Any, kind }));
        events.push(MoveEvent { frame: t.release, when: When::Any, kind: EventKind::Release });
    }
    events.sort_by_key(|e| e.frame);

    let follow_up = match &m.follow_up {
        Some(f) => {
            report.check(window(f.window), field("follow_up.window"), "is outside the move")?;
            Some(FollowUp { next: names.mv(&f.next, field("follow_up.next"))?, window: f.window, trigger: f.trigger })
        }
        None => None,
    };
    let choice = match m.throw.as_ref().and_then(|t| t.choice.as_ref()) {
        Some(c) => {
            let entry = |(next, from): &(String, u16)| -> Result<ThrowEntry, Error> {
                Ok(ThrowEntry { next: names.mv(next, field("throw.choice"))?, from: *from })
            };
            Some(ThrowChoice { window: c.window, back: entry(&c.back)?, up: entry(&c.up)?, down: entry(&c.down)? })
        }
        None => None,
    };
    let def = MoveDef {
        name: m.name.clone(),
        kind,
        total: m.total,
        hitboxes,
        events,
        landing_lag: m.landing_lag,
        autocancel: m.autocancel.unwrap_or((0, u16::MAX)),
        charge: m.charge,
        follow_up,
        landing: m.landing,
        helpless: m.helpless,
        ledge_from: m.ledge_from,
        carry,
        choice,
        once_per_air: m.once_per_air,
        on_ground: m.on_ground.as_ref().map(|next| names.mv(next, field("on_ground"))).transpose()?,
        aim_down: match &m.aim_down {
            Some((next, until)) => Some(AimDown { next: names.mv(next, field("aim_down"))?, until: *until }),
            None => None,
        },
    };
    check_move(&def, m, &field, report)?;
    Ok(def)
}

/// Where a throw holds its victim, on each frame until the release.
fn build_carry(t: &ThrowFile, baker: &Baker, field: &str) -> Result<Vec<Carry>, Error> {
    let report = baker.report;
    let rising = t.holds.windows(2).all(|w| w[0].0 < w[1].0);
    let starts = t.holds.first().is_some_and(|h| h.0 == 1);
    report.check(starts && rising, field, "must start on frame 1 and go up")?;
    let place = |frame: u16, h: &HoldFile| -> Result<Vec2, Error> {
        let hand = h.by.as_ref().map_or(Ok(Vec2::ZERO), |by| baker.point(frame, by, field))?;
        Ok(hand + h.offset)
    };
    let middle = |h: &HoldFile| f32::from(h.grip == Grip::Carried);
    let mut carry = Vec::with_capacity(usize::from(t.release));
    for frame in 1..=t.release {
        let next = t.holds.partition_point(|h| h.0 <= frame);
        let (start, from) = &t.holds[next - 1];
        // The last hold lasts until the release.
        let (end, to) = t.holds.get(next).unwrap_or(&t.holds[next - 1]);
        let u = if end > start { to.ease.at(f32::from(frame - start) / f32::from(end - start)) } else { 0.0 };
        // A body leaves the floor, or its feet, as soon as it moves.
        let grip = if u > 0.0 && to.grip == Grip::Carried { to.grip } else { from.grip };
        carry.push(Carry {
            at: place(frame, from)?.lerp(place(frame, to)?, u),
            middle: middle(from) + (middle(to) - middle(from)) * u,
            grip,
            turn: (from.turn + (to.turn - from.turn) * u).rem_euclid(360.0),
        });
    }
    Ok(carry)
}

/// Rules that depend on the kind of move.
fn check_move(def: &MoveDef, m: &MoveFile, field: &impl Fn(&str) -> String, report: Report) -> Result<(), Error> {
    let kind = def.kind;
    let grabs = def.hitboxes.iter().filter(|h| h.kind == HitKind::Grab).count();
    let all_grab = grabs == def.hitboxes.len() && grabs > 0;
    let throws = def.follow_up.is_some_and(|f| f.trigger == Trigger::Hit);
    let only_grab = match kind {
        MoveKind::Grab => all_grab,
        MoveKind::Special => grabs == 0 || (all_grab && throws),
        _ => grabs == 0,
    };
    let rule = "grab hitboxes belong to grabs, and to specials that follow up with a throw on a hit, with nothing else";
    report.check(only_grab, field("hits"), rule)?;
    report.check(
        (kind == MoveKind::Throw) == m.throw.is_some(),
        field("throw"),
        "belongs to throws, and to all of them",
    )?;

    let aerial = kind == MoveKind::Aerial;
    report.check(aerial == m.autocancel.is_some(), field("autocancel"), "belongs to aerials, and to all of them")?;
    if aerial {
        let (before, from) = def.autocancel;
        let first = def.hitboxes.iter().map(|h| h.frames.0).min().unwrap_or(0);
        let last = def.hitboxes.iter().map(|h| h.frames.1).max().unwrap_or(0);
        let coherent = before >= 1 && before <= first && from > last && from <= def.total + 1;
        report.check(coherent, field("autocancel"), "must leave every active frame in the landing lag window")?;
        report.check(def.landing_lag > 0, field("landing_lag"), "is required for an aerial")?;
    }

    report.check(
        (kind == MoveKind::Smash) == m.charge.is_some(),
        field("charge"),
        "belongs to smashes, and to all of them",
    )?;
    let after_end = def.ledge_from > def.total;
    report.check(!after_end, field("ledge_from"), "is outside the move")?;
    if kind == MoveKind::Pummel {
        let still = def.hitboxes.iter().all(|h| h.hit.growth == 0.0 && h.hit.base == 0.0 && h.hit.set == 0.0);
        report.check(still, field("hits"), "a pummel must not launch")?;
    }
    Ok(())
}

fn check_hit(hit: &HitDef, field: &str, report: Report) -> Result<(), Error> {
    let numbers = [
        ("damage", hit.damage),
        ("growth", hit.growth),
        ("base", hit.base),
        ("set", hit.set),
        ("hitlag", hit.hitlag),
        ("sdi", hit.sdi),
        ("shield_damage", hit.shield_damage),
        ("shieldstun", hit.shieldstun),
        ("hitstun", hit.hitstun),
    ];
    for (name, value) in numbers {
        report.check(value.is_finite() && value >= 0.0, format!("{field}.{name}"), "must be zero or more")?;
    }
    report.check(hit.angle <= 368, format!("{field}.angle"), "must be 0 to 368")
}

fn build_hitbox(
    h: &HitboxFile,
    index: usize,
    baker: &Baker,
    field: &impl Fn(&str) -> String,
) -> Result<HitboxDef, Error> {
    let report = baker.report;
    report.check(h.radius.is_finite() && h.radius > 0.0, field(".radius"), "must be above zero")?;
    report.check(h.group < 8, field(".group"), "must be below 8")?;
    check_hit(&h.hit, &field(".hit"), report)?;
    let damages = h.kind != HitKind::Strike || h.hit.damage > 0.0;
    report.check(damages, field(".hit.damage"), "a strike needs damage")?;
    let mut shapes = Vec::with_capacity(usize::from(h.frames.1 - h.frames.0) + 1);
    for frame in h.frames.0..=h.frames.1 {
        let a = baker.point(frame, &h.point, &field(".point"))? + h.offset;
        let b = match &h.to {
            Some(to) => baker.point(frame, to, &field(".to"))? + h.offset,
            None => a,
        };
        shapes.push(Capsule { a, b: b + h.reach, r: h.radius });
    }
    Ok(HitboxDef {
        id: h.id.unwrap_or(index as u8),
        group: h.group,
        frames: h.frames,
        when: h.when,
        rehit: h.rehit,
        shapes,
        hit: h.hit,
        kind: h.kind,
    })
}

/// Units per frame, about a tenth of the main floor.
const FASTEST: f32 = 15.0;

fn build_event(
    e: &EventFile,
    frame: u16,
    baker: &Baker,
    names: &Names,
    cues: &mut Vec<String>,
    field: &str,
) -> Result<EventKind, Error> {
    // The simulation follows whatever the data says, so a slip of the keyboard has to stop here.
    let speed = |v: f32| v.is_finite() && v.abs() <= FASTEST;
    let factor = |v: f32| v.is_finite() && v >= 0.0;
    let sound = match *e {
        EventFile::Velocity { x, y } => x.is_none_or(speed) && y.is_none_or(speed),
        EventFile::Aim { speed: v, angle, spread } => speed(v) && v >= 0.0 && angle.is_finite() && factor(spread),
        EventFile::Air { gravity, drift } => factor(gravity) && factor(drift),
        EventFile::Traction(k) => factor(k),
        EventFile::Reflect { damage, speed, lifetime, .. } => factor(damage) && factor(speed) && factor(lifetime),
        EventFile::Counter { multiplier, min, max, .. } => factor(multiplier) && factor(min) && factor(max),
        EventFile::Projectile { angle, .. } => angle.is_finite(),
        _ => true,
    };
    baker.report.check(sound, field, format!("has a number out of range (speeds go up to {FASTEST})"))?;
    Ok(match *e {
        EventFile::Velocity { x, y } => EventKind::Velocity { x, y },
        EventFile::Aim { speed, angle, spread } => EventKind::Aim { speed, angle, spread },
        EventFile::Air { gravity, drift } => EventKind::Air { gravity, drift },
        EventFile::Traction(k) => EventKind::Traction(k),
        EventFile::Intangible(frames) => EventKind::Intangible(frames),
        EventFile::Armor { frames, armor } => EventKind::Armor { frames, armor },
        EventFile::Reflect { frames, damage, speed, lifetime } => {
            EventKind::Reflect { frames, damage, speed, lifetime }
        }
        EventFile::Counter { frames, multiplier, min, max, ref next } => {
            baker.report.check(min <= max, field, "min is above max")?;
            EventKind::Counter { frames, multiplier, min, max, next: names.mv(next, format!("{field}.next"))? }
        }
        EventFile::Projectile { ref name, ref point, offset, angle } => EventKind::Projectile {
            id: names.projectile(name, format!("{field}.name"))?,
            offset: baker.point(frame, point, &format!("{field}.point"))? + offset,
            angle,
        },
        EventFile::Flip => EventKind::Flip,
        EventFile::Cue(ref name) => {
            let index = cues.iter().position(|c| c == name).unwrap_or_else(|| {
                cues.push(name.clone());
                cues.len() - 1
            });
            EventKind::Cue(u8::try_from(index).map_err(|_| baker.report.error(field, "too many cues"))?)
        }
        EventFile::OnGround(_) | EventFile::InAir(_) => {
            return Err(baker.report.error(field, "has two conditions, ground or air is enough"));
        }
    })
}

fn build_projectile(p: &ProjectileFile, report: Report) -> Result<ProjectileDef, Error> {
    let field = |name: &str| format!("projectiles.{}.{name}", p.name);
    check_hit(&p.hit, &field("hit"), report)?;
    report.check(p.lifetime > 0, field("lifetime"), "must be above zero")?;
    report.check(p.radius + p.growth * f32::from(p.lifetime) > 0.0, field("radius"), "must be above zero")?;
    report.check(p.length >= 0.0 && p.speed >= 0.0, field("speed"), "speed and length must be zero or more")?;
    Ok(ProjectileDef {
        hit: p.hit,
        radius: p.radius,
        length: p.length,
        speed: p.speed,
        gravity: p.gravity,
        friction: p.friction,
        lifetime: p.lifetime,
        delay: p.delay,
        growth: p.growth,
        on_ground: p.on_ground,
        pierces: p.pierces,
        rehit: p.rehit,
        reflectable: p.reflectable,
        max_active: p.max_active,
        look: p.look as u8,
    })
}
