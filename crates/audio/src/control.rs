//! The main thread's end: turns what happened in a tick into sounds.

use sim::data::{Effect, FighterDef, HitKind, HitboxDef, Mechanic, MoveDef, MoveKind, Slot};
use sim::events::Knockout;
use sim::rng::Rng;
use sim::{Action, Event, Fighter, GameData, MAX_FIGHTERS, MatchState, TICKS_PER_SECOND, Vec2};

use crate::cast::{self, Kit, Steps, Voice, When};
use crate::link::{Play, Sender};
use crate::sound::Sound;
use crate::{Track, Volumes};

/// A tick this much older than the latest one is a rollback being replayed. Anything older is another match.
const ROLLBACK: u32 = 16;
/// How far a replayed event can move and still count as the one already heard.
const NEARBY: u32 = 4;
/// Online, only the newest tick is shown after a correction, which reaches this far back. So the start of anything can
/// be found this late, and may still move by as much.
const REACH: u16 = 8;
/// Actions remembered per fighter: more than a correction can swap.
const RUNS: usize = 4;
/// Events remembered to recognise those that a rollback replays.
const HEARD: usize = 192;
/// The same sound twice in a tick is a crowd. More is only louder.
const SAME_AT_ONCE: u8 = 2;
/// Ticks between two dash sounds of one fighter. A dash dance turns around every few ticks and would chatter.
const DASH_GAP: u32 = 30;
/// Ticks between two cries of pain of one fighter, so a multi-hit does not make it stutter.
const PAIN_GAP: u32 = 22;
/// Level of the blows that a throw gives before it lets go: the release has the last word.
const HELD: f32 = 0.8;
/// Reference for sizes: a middleweight sounds as recorded.
const MIDDLEWEIGHT: f32 = 98.0;
/// Pitch of the voices of two, three or four identical fighters, so each one is recognised.
const TWINS: [f32; MAX_FIGHTERS] = [1.0, 0.92, 1.08, 0.85];
/// D, F, A: the first strokes of a signature climb the notes of the countdown.
const CLIMB: [f32; 3] = [1.0, 1.1892, 1.4983];

/// One performance of an action, recognised even when a correction moves it or takes it away for a while.
#[derive(Clone, Copy, Debug, Default)]
struct Run {
    /// The action and its move. `None` for a free place.
    what: Option<(Action, u8)>,
    /// Tick of its frame 0. Later by one for every tick on which its frame was held.
    origin: u32,
    /// Last frame, or last step, that had its sounds. A correction can go back behind it: they are not repeated.
    done: u16,
    released: bool,
    cried: bool,
}

/// Strokes that are not new if a correction takes them away and gives them back.
#[derive(Clone, Copy, Debug, Default)]
struct Painted {
    by: u8,
    /// The first and the last.
    ranks: (u8, u8),
    /// When all of them were there.
    tick: u32,
}

/// What a fighter was doing on the last tick, for sounds that follow the state.
#[derive(Clone, Copy, Debug, Default)]
struct Watch {
    runs: [Run; RUNS],
    /// Action of the last tick.
    serial: u16,
    /// Strokes painted on this fighter.
    strokes: u8,
    painted: Painted,
    /// Origin of the last waiting projectile that was heard, as in `Run`.
    waiting: Option<u32>,
    taunting: bool,
    /// Tick of the last cry of pain.
    pain: Option<u32>,
    charging: bool,
    /// Tick of the last dash that was heard.
    dash: Option<u32>,
}

/// The main thread's end.
#[derive(Debug)]
pub struct Control {
    sender: Sender,
    rng: Rng,
    /// Per fighter definition: the name of each cue.
    cues: Vec<Vec<String>>,
    last_take: Vec<u8>,
    /// How many times each sound started in this tick.
    started: Vec<u8>,
    /// Bit per choke group that started a sound in this tick.
    struck: u32,
    /// Share left to each ordinary sound when many fighters make them.
    room: f32,
    latest: u32,
    replaying: bool,
    /// Recently heard events: tick and identity.
    heard: [(u32, u32); HEARD],
    heard_at: usize,
    watch: [Watch; MAX_FIGHTERS],
}

/// How one sound is played.
#[derive(Clone, Copy, Debug)]
struct Shape {
    gain: f32,
    pitch: f32,
    pan: f32,
    duck: f32,
    choke: u8,
    /// Seconds.
    delay: f32,
    /// Part of a lethal hit: it never steps back in a crowd.
    lethal: bool,
}

const PLAIN: Shape = Shape { gain: 1.0, pitch: 1.0, pan: 0.0, duck: 0.0, choke: 0, delay: 0.0, lethal: false };

impl Control {
    pub(crate) fn new(sender: Sender) -> Control {
        Control {
            sender,
            rng: Rng::new(0x1aab),
            cues: Vec::new(),
            last_take: vec![0; Sound::ALL.len()],
            started: vec![0; Sound::ALL.len()],
            struck: 0,
            room: 1.0,
            latest: 0,
            replaying: false,
            heard: [(0, u32::MAX); HEARD],
            heard_at: 0,
            watch: [Watch::default(); MAX_FIGHTERS],
        }
    }

    /// Names of the cues of the fighter at `def` in `GameData::fighters`, as in `FighterLook::cues`.
    /// A cue plays the sound its fighter has for it, or the sound of that name (see `Sound::named`). Other names
    /// belong to other systems.
    pub fn cues(&mut self, def: usize, names: &[String]) {
        if self.cues.len() <= def {
            self.cues.resize(def + 1, Vec::new());
        }
        self.cues[def] = names.to_vec();
    }

    /// Call after every tick, even with no events: attack whooshes are timed from the state. Online, ticks may be
    /// missing: a sound whose frame was skipped is caught up, unless it is too late for it.
    /// Ticks replayed by a rollback only add the sounds that were not heard the first time.
    pub fn events(&mut self, data: &GameData, state: &MatchState, events: &[Event]) {
        let tick = state.tick;
        self.replaying = tick <= self.latest && self.latest - tick <= ROLLBACK;
        if tick < self.latest && !self.replaying {
            self.heard = [(0, u32::MAX); HEARD];
            self.watch = Default::default();
        }
        if !self.replaying {
            self.latest = tick;
        }
        self.started.fill(0);
        self.struck = 0;
        self.room = crowd(state);

        for event in events {
            if self.is_new(tick, identity(event)) {
                self.event(data, state, event);
            }
        }
        for i in 0..state.fighters.len() {
            self.follow(data, state, i);
        }
        for shot in state.projectiles.iter().filter(|p| p.active && (1..=1 + REACH).contains(&p.age)) {
            let waiting = data.fighters.get(usize::from(shot.source)).and_then(|d| cast::kit(&d.name).waiting);
            let Some((_, sound)) = waiting.filter(|(rank, _)| *rank == shot.def) else { continue };
            let Some(watch) = self.watch.get_mut(usize::from(shot.owner)) else { continue };
            let born = origin(state, shot.age);
            if watch.waiting.replace(born).is_none_or(|last| last.abs_diff(born) > u32::from(REACH)) {
                // It swells until the strike, so it starts where it should be by now.
                self.emit(sound, Shape { pan: pan(data, state, shot.pos), delay: late(shot.age - 1), ..PLAIN });
            }
        }
    }

    /// The place of what a fighter is doing now. `fresh` when it is known to have just begun.
    fn run(&mut self, state: &MatchState, i: usize, fresh: bool) -> &mut Run {
        let f = &state.fighters[i];
        let what = Some((f.action, f.mv));
        let origin = origin(state, f.frame);
        let runs = &mut self.watch[i].runs;
        let place = (0..RUNS).min_by_key(|&k| (runs[k].what != what, runs[k].origin)).unwrap_or(0);
        let run = &mut runs[place];
        if fresh || run.what != what || run.origin.abs_diff(origin) > ROLLBACK {
            *run = Run { what, ..Run::default() };
        }
        run.origin = origin;
        run
    }

    /// For menus.
    pub fn play(&mut self, sound: Sound) {
        self.started.fill(0);
        self.struck = 0;
        self.room = 1.0;
        self.emit(sound, PLAIN);
    }

    /// For menus: a fighter was chosen. `fighter` is `FighterDef::name`.
    pub fn pick(&mut self, fighter: &str) {
        self.play(cast::kit(fighter).pick);
    }

    /// For the results: a fighter won, at the start of its victory animation.
    pub fn cheer(&mut self, fighter: &str) {
        self.play(cast::kit(fighter).cheer);
    }

    /// Changes the music. The track that was playing fades out first. `None` stops it.
    pub fn music(&mut self, track: Option<Track>) {
        self.sender.track(track);
    }

    pub fn volumes(&mut self, volumes: Volumes) {
        self.sender.volumes(volumes);
    }

    /// Fades out every effect, for leaving a match.
    pub fn silence(&mut self) {
        self.sender.silence();
    }

    fn is_new(&mut self, tick: u32, id: u32) -> bool {
        if self.replaying && self.heard.iter().any(|(t, i)| *i == id && t.abs_diff(tick) <= NEARBY) {
            return false;
        }
        self.heard[self.heard_at] = (tick, id);
        self.heard_at = (self.heard_at + 1) % self.heard.len();
        true
    }

    fn emit(&mut self, sound: Sound, shape: Shape) {
        // A swing that connects at once is a cue and a hit, or several hits: one stroke, which must not cut itself.
        let group = if shape.choke > 0 { 1 << shape.choke } else { 0 };
        if self.struck & group != 0 {
            return;
        }
        self.struck |= group;
        let started = &mut self.started[sound as usize];
        *started += 1;
        if *started > SAME_AT_ONCE || !(shape.gain.is_finite() && shape.pitch.is_finite() && shape.pan.is_finite()) {
            return;
        }
        let room = if shape.lethal { 1.0 } else { self.room.powf(sound.yields()) };
        let gain = shape.gain * room / f32::from(*started);
        let takes = sound.takes() as u32;
        let last = &mut self.last_take[sound as usize];
        // Never the same variation twice in a row.
        *last = ((u32::from(*last) + 1 + self.rng.below(takes.saturating_sub(1))) % takes) as u8;
        let detune = 1.0 + (self.rng.below(2001) as f32 / 1000.0 - 1.0) * sound.looseness();
        // A full ring means that the audio device has stopped: there is nobody to hear it.
        self.sender.play(Play {
            sound,
            take: *last,
            gain,
            pan: shape.pan,
            rate: shape.pitch * detune,
            delay: shape.delay,
            duck: shape.duck,
            choke: shape.choke,
        });
    }

    fn event(&mut self, data: &GameData, state: &MatchState, event: &Event) {
        let pan = |at: Vec2| pan(data, state, at);
        let at = |fighter: u8| state.fighters.get(usize::from(fighter)).map_or(0.0, |f| pan(f.pos));
        let size = |fighter: u8| size(data, state, fighter);
        // Its own sounds already have its size.
        let body = |fighter: u8| if kit_of(data, state, fighter).tailored { 1.0 } else { size(fighter) };
        let kit = |fighter: u8| kit_of(data, state, fighter);
        match *event {
            Event::Hit { attacker, victim, at, damage, knockback, effect, lethal, signed, .. } => {
                let shape = Shape { pitch: size(attacker).sqrt(), pan: pan(at), ..PLAIN };
                if damage <= 0.0 {
                    self.emit(Sound::Gust, Shape { gain: 0.6, ..shape });
                    return;
                }
                // Only the release of a throw launches.
                let held = knockback <= 0.0 && throwing(data, state, attacker);
                let shape = Shape { gain: if held { HELD } else { 1.0 }, ..shape };
                let power = (0.6 * damage / 18.0 + 0.4 * knockback / 130.0).clamp(0.0, 1.0);
                let (touch, bell) = (touch(data, state, attacker), bell(data, state, attacker, effect));
                self.hit(shape, power, effect, lethal, touch, bell);
                self.pain(data, state, victim, power, lethal);
                if signed {
                    // The signature is spent: the next strokes are new, even within the same attack.
                    if let Some(watch) = self.watch.get_mut(usize::from(victim)) {
                        watch.painted.ranks.0 = watch.painted.ranks.1;
                    }
                    self.emit(Sound::Seal, Shape { gain: 1.0, pitch: 1.0, duck: 0.45, ..shape });
                }
            }
            Event::Shielded { at, damage, .. } => {
                let x = (damage / 20.0).clamp(0.0, 1.0);
                self.emit(Sound::Guard, Shape { gain: 0.6 + 0.7 * x, pitch: 1.12 - 0.3 * x, pan: pan(at), ..PLAIN });
            }
            Event::Parried { at, .. } => self.emit(Sound::Parry, Shape { pan: pan(at), duck: 0.55, ..PLAIN }),
            Event::Armored { at, .. } => self.emit(Sound::Armor, Shape { pan: pan(at), ..PLAIN }),
            Event::Countered { at, .. } => self.emit(Sound::Counter, Shape { pan: pan(at), duck: 0.45, ..PLAIN }),
            Event::Reflected { at, .. } => self.emit(Sound::Reflect, Shape { pan: pan(at), duck: 0.2, ..PLAIN }),
            Event::Clanked { at, damage } => {
                let x = (damage / 20.0).clamp(0.0, 1.0);
                self.emit(Sound::Clank, Shape { gain: 0.7 + 0.4 * x, pitch: 1.1 - 0.25 * x, pan: pan(at), ..PLAIN });
            }
            Event::ShieldBroken { at, .. } => {
                self.emit(Sound::GuardBreak, Shape { pan: pan(at), duck: 0.55, ..PLAIN });
            }
            Event::MoveStarted { fighter, mv } => {
                // This one is not a move already followed that a correction shifted: those are not announced again.
                if let Some(watch) = self.watch.get_mut(usize::from(fighter)) {
                    for run in watch.runs.iter_mut().filter(|r| r.what == Some((Action::Move, mv))) {
                        *run = Run::default();
                    }
                }
                let pan = at(fighter);
                if mv == Slot::FinalSmash as u8 {
                    self.emit(Sound::FinalSmash, Shape { pan: pan * 0.5, duck: 0.7, ..PLAIN });
                    self.emit(kit(fighter).charge, Shape { gain: 1.6, pan, choke: fighter + 1, ..PLAIN });
                    self.say(data, state, fighter, |v| v.shout, 0.9, 0.25);
                    return;
                }
                let kind = move_of(data, state, fighter, mv).map_or(MoveKind::Ground, |m| m.kind);
                let gain =
                    if matches!(kind, MoveKind::Smash | MoveKind::Special | MoveKind::Throw) { 1.0 } else { 0.55 };
                if let Some(rustle) = kit(fighter).rustle {
                    self.emit(rustle, Shape { gain, pitch: size(fighter), pan, ..PLAIN });
                }
                // The cry of a swing comes with the swing.
                if matches!(kind, MoveKind::Special | MoveKind::Throw) && self.chance(75) {
                    self.say(data, state, fighter, |v| v.effort, 1.0, 0.03);
                }
            }
            Event::ChargeStarted { fighter } => {
                let i = usize::from(fighter);
                if state.fighters.get(i).is_some_and(|f| !f.charging) {
                    // Found late, and already released: `follow` only plays the release.
                    self.watch[i].charging = true;
                    return;
                }
                let shape = Shape { pitch: body(fighter), pan: at(fighter), choke: fighter + 1, ..PLAIN };
                self.emit(kit(fighter).charge, shape);
            }
            Event::Cue { fighter, cue } => {
                let def = state.fighters.get(usize::from(fighter)).map_or(usize::MAX, |f| usize::from(f.def));
                let name = self.cues.get(def).and_then(|c| c.get(usize::from(cue)));
                let own = name.and_then(|name| kit(fighter).cues.iter().find(|(n, _)| n == name)).map(|(_, s)| *s);
                if let Some(sound) = own.or_else(|| name.and_then(|name| Sound::named(name))) {
                    // What is in tune with the music stays in tune, whatever the size of the fighter.
                    let tuned = own.is_some() || sound.looseness() < 0.01;
                    let pitch = if tuned { 1.0 } else { size(fighter).sqrt() };
                    let choke = if sound == Sound::GreatToll { bell_group(fighter, true) } else { 0 };
                    self.emit(sound, Shape { pitch, pan: at(fighter), choke, ..PLAIN });
                }
            }
            Event::Jumped { fighter, at, in_air } => {
                let sound = if in_air { kit(fighter).air_jump } else { kit(fighter).jump };
                self.emit(sound, Shape { pitch: body(fighter), pan: pan(at), ..PLAIN });
            }
            Event::WallJumped { fighter, at } => {
                self.emit(Sound::WallJump, Shape { pitch: size(fighter), pan: pan(at), ..PLAIN });
            }
            Event::Footstooled { at, .. } => self.emit(Sound::Footstool, Shape { pan: pan(at), ..PLAIN }),
            Event::Landed { fighter, at, hard } => {
                let sound = if hard { kit(fighter).land_hard } else { kit(fighter).land };
                let size = body(fighter);
                self.emit(sound, Shape { gain: 1.0 / size, pitch: size, pan: pan(at), ..PLAIN });
            }
            Event::Dashed { fighter, at } => {
                let Some(watch) = self.watch.get_mut(usize::from(fighter)) else { return };
                if watch.dash.is_some_and(|last| last.abs_diff(state.tick) < DASH_GAP) {
                    return;
                }
                watch.dash = Some(state.tick);
                self.emit(kit(fighter).dash, Shape { pitch: body(fighter), pan: pan(at), ..PLAIN });
            }
            Event::Skidded { fighter, at } => {
                self.emit(kit(fighter).skid, Shape { pitch: body(fighter), pan: pan(at), ..PLAIN });
            }
            Event::Dodged { fighter, at } => {
                self.emit(kit(fighter).dodge, Shape { pitch: body(fighter), pan: pan(at), ..PLAIN });
            }
            Event::Teched { at, .. } => self.emit(Sound::Tech, Shape { pan: pan(at), ..PLAIN }),
            Event::Bounced { fighter, at, speed } => {
                let x = (speed / 4.0).clamp(0.0, 1.0);
                let shape =
                    Shape { gain: 0.55 + 0.6 * x, pitch: size(fighter) * (1.1 - 0.2 * x), pan: pan(at), ..PLAIN };
                self.emit(Sound::Bounce, shape);
            }
            Event::LedgeGrabbed { fighter, at } => {
                self.emit(Sound::LedgeGrab, Shape { pitch: size(fighter), pan: pan(at), ..PLAIN });
            }
            Event::Grabbed { attacker, at, .. } => {
                self.emit(Sound::Grab, Shape { pitch: size(attacker), pan: pan(at), ..PLAIN });
            }
            Event::GrabBroken { at, .. } => self.emit(Sound::GrabBreak, Shape { pan: pan(at), ..PLAIN }),
            Event::Fired { fighter, projectile, at } => {
                if let Some((fired, _)) = kit(fighter).shots.get(usize::from(projectile)) {
                    if let Some(sound) = *fired {
                        self.emit(sound, Shape { pan: pan(at), ..PLAIN });
                    }
                    return;
                }
                let def = state
                    .fighters
                    .get(usize::from(fighter))
                    .and_then(|f| data.fighters.get(usize::from(f.def)))
                    .and_then(|d| d.projectiles.get(usize::from(projectile)));
                let (effect, damage) = def.map_or((Effect::Normal, 5.0), |p| (p.hit.effect, p.hit.damage));
                let sound = match effect {
                    Effect::Normal | Effect::Slash => Sound::Shot,
                    Effect::Electric => Sound::ShotSpark,
                    Effect::Toll => Sound::ShotToll,
                };
                let x = (damage / 15.0).clamp(0.0, 1.0);
                self.emit(sound, Shape { gain: 0.75 + 0.45 * x, pitch: 1.12 - 0.27 * x, pan: pan(at), ..PLAIN });
            }
            Event::ProjectileEnded { owner, look, at } => {
                let shots = def_of(data, state, owner).map_or(&[][..], |d| &d.projectiles);
                let ended = shots.iter().position(|p| p.look == look).and_then(|i| kit(owner).shots.get(i));
                if let Some(sound) = ended.map_or(Some(Sound::Drip), |(_, ended)| *ended) {
                    self.emit(sound, Shape { pan: pan(at), ..PLAIN });
                }
            }
            Event::Knockout { fighter, at, kind, .. } => {
                let sound = match kind {
                    Knockout::Side => Sound::KoSide,
                    Knockout::Bottom => Sound::KoBottom,
                    Knockout::Top => Sound::KoTop,
                    Knockout::Star => Sound::KoStar,
                    Knockout::Screen => Sound::KoScreen,
                };
                self.emit(sound, Shape { pan: pan(at), duck: 0.6, ..PLAIN });
                // Behind the blast, except from the sky, where the voice is all that is left.
                let (gain, delay) = if kind == Knockout::Star { (0.9, 0.0) } else { (0.7, 0.05) };
                self.say(data, state, fighter, |v| v.fall, gain, delay);
            }
            Event::Respawned { at, .. } => self.emit(Sound::Respawn, Shape { pan: pan(at), ..PLAIN }),
            Event::Countdown(0) => self.emit(Sound::Go, Shape { duck: 0.4, ..PLAIN }),
            Event::Countdown(n) => {
                // D, F, A, then the octave on "go".
                let pitch = match n {
                    1 => 1.5,
                    2 => 1.189,
                    _ => 1.0,
                };
                self.emit(Sound::Count, Shape { pitch, duck: 0.35, ..PLAIN });
            }
            Event::SuddenDeath => self.emit(Sound::SuddenDeath, Shape { duck: 0.65, ..PLAIN }),
            Event::MatchEnded { .. } => self.emit(Sound::GameEnd, Shape { duck: 0.7, ..PLAIN }),
        }
    }

    /// A hit is a body chosen by its power, plus a layer for its effect.
    fn hit(&mut self, shape: Shape, power: f32, effect: Effect, lethal: bool, touch: Touch, bell: Option<Bell>) {
        let shape = Shape { lethal, ..shape };
        let size = shape.pitch;
        let (blow, edge, clang, own) = match touch {
            Touch::Body(kit) => (kit.blow, kit.edge, kit.clang, kit.tailored),
            Touch::Shot(sound) => (sound, sound, sound, true),
        };
        // Under a bell the body steps back, or its thump covers the bronze.
        let room = if bell.is_some() { 0.7 } else { 1.0 };
        if lethal {
            self.emit(Sound::Finish, Shape { gain: room, pan: shape.pan * 0.5, duck: 0.65, ..shape });
        } else {
            let (body, from, to) = match power {
                ..0.22 => (Sound::HitLight, 0.0, 0.22),
                ..0.55 => (Sound::HitMedium, 0.22, 0.55),
                _ => (Sound::HitHeavy, 0.55, 1.0),
            };
            let x = (power - from) / (to - from);
            let duck = if power > 0.5 { 0.35 * power } else { 0.0 };
            let gain = (0.78 + 0.3 * x) * room * shape.gain;
            self.emit(body, Shape { gain, pitch: size * (1.09 - 0.17 * x), duck, ..shape });
        }
        let mut pitch = if own { 1.06 - 0.14 * power } else { size * (1.16 - 0.32 * power) };
        let mut choke = 0;
        let layer = match (bell, effect) {
            (Some(bell), _) => {
                let great = bell.smash || lethal || power > 0.55;
                // The bell has one note whoever swings it, so it stays in tune with the music. A new stroke takes
                // over from the last one of the same strength: a combo rings clear and does not pile up.
                pitch = 1.0;
                choke = bell_group(bell.owner, great);
                if great { Sound::GreatToll } else { Sound::Toll }
            }
            (None, Effect::Normal) => blow,
            (None, Effect::Toll) => clang,
            (None, Effect::Slash) => edge,
            (None, Effect::Electric) => Sound::Spark,
        };
        self.emit(layer, Shape { gain: (0.5 + 0.6 * power) * shape.gain, pitch, choke, ..shape });
    }

    fn chance(&mut self, percent: u32) -> bool {
        self.rng.below(100) < percent
    }

    /// Lets a fighter cry out. It has one throat: a new cry ends the last one.
    fn say(
        &mut self,
        data: &GameData,
        state: &MatchState,
        fighter: u8,
        line: fn(&Voice) -> Sound,
        gain: f32,
        delay: f32,
    ) {
        let Some(f) = state.fighters.get(usize::from(fighter)) else { return };
        let Some(voice) = &kit_of(data, state, fighter).voice else { return };
        let twins = state.fighters[..usize::from(fighter)].iter().filter(|o| o.action != Action::Out && o.def == f.def);
        let shape = Shape {
            gain: gain * crowd(state),
            pitch: TWINS[twins.count()],
            pan: pan(data, state, f.pos),
            choke: 3 * MAX_FIGHTERS as u8 + 1 + fighter,
            delay,
            ..PLAIN
        };
        self.emit(line(voice), shape);
    }

    /// The cry comes after the blow, which has to be heard first.
    fn pain(&mut self, data: &GameData, state: &MatchState, victim: u8, power: f32, lethal: bool) {
        let Some(watch) = self.watch.get(usize::from(victim)) else { return };
        if lethal {
            self.say(data, state, victim, |v| v.cry, 1.0, 0.12);
        } else {
            let recent = watch.pain.is_some_and(|last| last.abs_diff(state.tick) < PAIN_GAP);
            // A taunt never survives a hit.
            let odds = if power > 0.22 { 80 } else { 35 };
            if !watch.taunting && (recent || !self.chance(odds)) {
                return;
            }
            // The long cry is kept for blows that nearly end a stock.
            let line: fn(&Voice) -> Sound = if power > 0.85 { |v| v.cry } else { |v| v.hurt };
            self.say(data, state, victim, line, 0.75 + 0.35 * power, 0.05);
        }
        self.watch[usize::from(victim)].pain = Some(state.tick);
    }

    /// Feet, from the turn of the walk or run animation.
    fn steps(&mut self, data: &GameData, state: &MatchState, i: usize, steps: &Steps) {
        use sim::data::Anim;
        let f = &state.fighters[i];
        let (anim, contact, turn, gain) = match f.action {
            Action::Walk => (Anim::Walk, steps.walk, f.stride, 0.75),
            Action::Run => (Anim::Run, steps.run, f32::from(f.frame), 1.0),
            _ => return,
        };
        let animation = def_of(data, state, i as u8).and_then(|d| d.animations.get(anim as usize));
        let half = animation.map_or(0.0, |a| f32::from(a.frames) * 0.5);
        // Nothing announces a walk or a run, and one can follow another closely.
        let fresh = f.frame <= 1 && f.action_serial != self.watch[i].serial;
        let run = self.run(state, i, fresh);
        if half < 1.0 || f.hitlag > 0 || turn < contact {
            return;
        }
        let count = ((turn - contact) / half) as u16 + 1;
        if count <= run.done {
            return;
        }
        run.done = count;
        if self.is_new(state.tick, 0xfd00_0000 | (i as u32) << 16) {
            let gain = gain * crowd(state);
            self.emit(steps.sound, Shape { gain, pan: pan(data, state, f.pos), ..PLAIN });
        }
    }

    /// Strokes of a signature painted on this fighter, each a note above the last.
    fn strokes(&mut self, data: &GameData, state: &MatchState, i: usize) {
        let f = &state.fighters[i];
        let count = f.stroke_count();
        let before = std::mem::replace(&mut self.watch[i].strokes, count);
        let Some((stroke, sealed)) = kit_of(data, state, f.strokes_by).strokes else { return };
        let Some(Mechanic::Signature { strokes: needed, .. }) = def_of(data, state, f.strokes_by).map(|d| d.mechanic)
        else {
            return;
        };
        let last = &mut self.watch[i].painted;
        let recent = last.by == f.strokes_by && last.tick.abs_diff(state.tick) <= u32::from(REACH);
        if recent && (last.ranks.0..=last.ranks.1).contains(&count) {
            if count == last.ranks.1 {
                last.tick = state.tick;
            }
            return;
        }
        if count == 0 {
            return;
        }
        *last = Painted { by: f.strokes_by, ranks: (1, count), tick: state.tick };
        if count <= before || count > needed {
            return;
        }
        let shape = Shape { pan: pan(data, state, f.pos), delay: 0.07, ..PLAIN };
        if count == needed {
            self.emit(sealed, Shape { duck: 0.15, ..shape });
        } else {
            self.emit(stroke, Shape { pitch: CLIMB[usize::from(count - 1).min(2)], ..shape });
        }
    }

    /// Sounds that depend on what a fighter is doing and not on an event.
    fn follow(&mut self, data: &GameData, state: &MatchState, i: usize) {
        let f = &state.fighters[i];
        let id = i as u8;
        let kit = kit_of(data, state, id);
        if let Some(steps) = &kit.step {
            self.steps(data, state, i, steps);
        }
        self.watch[i].serial = f.action_serial;
        self.strokes(data, state, i);
        let line: Option<fn(&Voice) -> Sound> = match f.action {
            Action::Taunt => Some(|v| v.taunt),
            Action::Dizzy => Some(|v| v.daze),
            _ => None,
        };
        self.watch[i].taunting = f.action == Action::Taunt;
        if let Some(line) = line {
            let run = self.run(state, i, false);
            if (1..=1 + REACH).contains(&f.frame) && run.done == 0 {
                run.done = 1;
                self.say(data, state, id, line, 1.0, 0.0);
            }
        }
        let mv = if f.action == Action::Move { move_of(data, state, id, f.mv) } else { None };
        let pan = pan(data, state, f.pos);
        let size = if kit.tailored { 1.0 } else { size(data, state, id) };

        // A correction can move a charge back before its start: it is still to come.
        let ahead = mv.and_then(|m| m.charge).is_some_and(|frame| f.frame < frame);
        let charging = f.charging || self.watch[i].charging && ahead;
        if std::mem::replace(&mut self.watch[i].charging, charging) && !charging {
            // Released, or hit out of it: the swell must stop either way.
            let again = mv.is_some() && std::mem::replace(&mut self.run(state, i, false).released, true);
            if !again {
                let gain = if mv.is_some() { 1.0 } else { 0.0 };
                self.emit(kit.release, Shape { gain, pitch: size, pan, choke: id + 1, ..PLAIN });
            }
        }

        let Some(mv) = mv else { return };
        // Even on a held frame, or the move would be taken for another one after a long charge.
        let run = self.run(state, i, false);
        if f.charging || f.hitlag > 0 || f.frame <= run.done {
            return;
        }
        let first = (run.done + 1).max(f.frame.saturating_sub(REACH));
        run.done = f.frame;
        for frame in first..=f.frame {
            self.reach(data, state, i, mv, frame);
        }
    }

    /// The sounds due on a frame of a move, which is the current one unless it was found late.
    fn reach(&mut self, data: &GameData, state: &MatchState, i: usize, mv: &MoveDef, frame: u16) {
        let f = &state.fighters[i];
        let id = i as u8;
        let kit = kit_of(data, state, id);
        let pan = pan(data, state, f.pos);
        let size = if kit.tailored { 1.0 } else { size(data, state, id) };
        let behind = f.frame - frame;
        // What announces a blow is worse than silence once the blow has landed.
        let landed = |group: u8| behind > 0 && f.hit_mask[usize::from(group & 7)] != 0;
        for beat in kit.beats.iter().filter(|b| b.slot as u8 == f.attack && moment(mv, f, b.when) == Some(frame)) {
            if !matches!(beat.when, When::Opens(group) if landed(group)) {
                self.emit(beat.sound, Shape { pan, ..PLAIN });
            }
        }
        let Some(swing) = swing(mv, f, frame) else { return };
        if f.frame > swing.start || hitboxes(mv, f).any(|h| h.frames.0 == swing.start && landed(h.group)) {
            return;
        }
        let (sound, tone) = match swing.kind {
            HitKind::Wind => (Sound::Gust, 1.0),
            _ if swing.armed => kit.weapon[swing.class],
            _ => kit.limbs[swing.class],
        };
        let pitch = swing.pitch * tone * size;
        self.emit(sound, Shape { gain: swing.gain, pitch, pan, delay: late(behind), ..PLAIN });
        if swing.kind != HitKind::Strike || matches!(mv.kind, MoveKind::Special | MoveKind::Throw | MoveKind::Pummel) {
            return;
        }
        // One cry per move at most, and not for every small one: it is what makes the big ones count.
        if !std::mem::replace(&mut self.run(state, i, false).cried, true) {
            let odds = [22.0, 45.0, 75.0][swing.class] * crowd(state);
            if mv.kind == MoveKind::Smash || self.chance(odds as u32) {
                let line: fn(&Voice) -> Sound = if swing.class == 2 { |v| v.shout } else { |v| v.effort };
                self.say(data, state, id, line, 1.0, 0.0);
            }
        }
    }
}

/// Choke group of a fighter's bell strokes, after the groups that charges use.
fn bell_group(fighter: u8, great: bool) -> u8 {
    (1 + u8::from(great)) * MAX_FIGHTERS as u8 + 1 + fighter
}

/// A hit that rings.
#[derive(Clone, Copy, Debug)]
struct Bell {
    owner: u8,
    smash: bool,
}

/// The bell is kept for smashes and for specials made with it. On every hit it would tire the ear and mean nothing.
fn bell(data: &GameData, state: &MatchState, attacker: u8, effect: Effect) -> Option<Bell> {
    let Touch::Body(kit) = touch(data, state, attacker) else { return None };
    let f = state.fighters.get(usize::from(attacker)).filter(|f| f.action == Action::Move)?;
    let toll = effect == Effect::Toll;
    match move_of(data, state, attacker, f.mv)?.kind {
        MoveKind::Smash if toll || kit.smashes_ring => Some(Bell { owner: attacker, smash: true }),
        MoveKind::Special if toll => Some(Bell { owner: attacker, smash: false }),
        _ => None,
    }
}

/// What touched the victim.
#[derive(Clone, Copy, Debug)]
enum Touch {
    Body(&'static Kit),
    Shot(Sound),
}

fn throwing(data: &GameData, state: &MatchState, fighter: u8) -> bool {
    let Some(f) = state.fighters.get(usize::from(fighter)) else { return false };
    f.action == Action::Move && move_of(data, state, fighter, f.mv).is_some_and(|m| m.kind == MoveKind::Throw)
}

/// A limb stops when it connects. Its owner goes on moving when a projectile does.
fn touch(data: &GameData, state: &MatchState, attacker: u8) -> Touch {
    let kit = kit_of(data, state, attacker);
    let Some(f) = state.fighters.get(usize::from(attacker)) else { return Touch::Body(kit) };
    match kit.shot_hit {
        Some(sound) if f.hitlag == 0 && !throwing(data, state, attacker) => Touch::Shot(sound),
        _ => Touch::Body(kit),
    }
}

/// The hitboxes a move has while its user is where it is: on the ground or in the air.
fn hitboxes<'a>(mv: &'a MoveDef, f: &Fighter) -> impl Iterator<Item = &'a HitboxDef> + use<'a> {
    let grounded = f.grounded();
    mv.hitboxes.iter().filter(move |h| h.when.allows(grounded))
}

/// The frame a beat falls on.
fn moment(mv: &MoveDef, f: &Fighter, when: When) -> Option<u16> {
    let frames = |group| hitboxes(mv, f).filter(move |h| h.group == group).map(|h| h.frames);
    match when {
        When::Opens(group) => frames(group).map(|f| f.0).min(),
        When::Closes(group) => frames(group).map(|f| f.1 + 1).max(),
    }
}

/// A limb or a weapon on its way.
#[derive(Clone, Copy, Debug)]
struct Swing {
    /// First active frame.
    start: u16,
    /// Light, medium or heavy.
    class: usize,
    gain: f32,
    pitch: f32,
    /// Made with the weapon.
    armed: bool,
    kind: HitKind,
}

/// Tick of frame 0 of something that is on this frame. Shifted so it stays positive.
fn origin(state: &MatchState, frame: u16) -> u32 {
    state.tick + u32::from(u16::MAX) - u32::from(frame)
}

/// Delay of a sound that should have started some ticks ago.
fn late(ticks: u16) -> f32 {
    -f32::from(ticks) / TICKS_PER_SECOND as f32
}

/// The whoosh to start on this frame, so that it is loudest when the hitbox comes out.
fn swing(mv: &MoveDef, f: &Fighter, frame: u16) -> Option<Swing> {
    for first in hitboxes(mv, f).filter(|h| h.frames.0 >= frame) {
        let start = first.frames.0;
        // Part of a swing that is already under way.
        if hitboxes(mv, f).any(|h| h.frames.0 < start && h.frames.1 + 4 >= start) {
            continue;
        }
        let together = || hitboxes(mv, f).filter(|h| h.frames.0 == start);
        let damage = together().map(|h| h.hit.damage).fold(0.0, f32::max);
        let (class, lead, gain, pitch) = match first.kind {
            HitKind::Grab => (0, 3, 0.8, 0.8),
            HitKind::Wind => (2, 8, 0.8, 1.0),
            HitKind::Strike if damage >= 12.0 => (2, 7, 0.9 + 0.02 * (damage - 12.0), 1.0),
            HitKind::Strike if damage >= 6.0 || mv.kind == MoveKind::Smash => {
                (1, 5, 0.8 + 0.04 * (damage - 6.0).max(0.0), 1.0)
            }
            HitKind::Strike => (0, 3, 0.75 + 0.05 * damage, 1.1 - 0.02 * damage),
        };
        if frame == start.saturating_sub(lead).max(1) {
            let armed = together().any(|h| h.hit.effect != Effect::Normal);
            return Some(Swing { start, class, gain: gain.min(1.2), pitch, armed, kind: first.kind });
        }
    }
    None
}

fn move_of<'a>(data: &'a GameData, state: &MatchState, fighter: u8, mv: u8) -> Option<&'a MoveDef> {
    let f = state.fighters.get(usize::from(fighter))?;
    data.fighters.get(usize::from(f.def))?.moves.get(usize::from(mv))
}

fn def_of<'a>(data: &'a GameData, state: &MatchState, fighter: u8) -> Option<&'a FighterDef> {
    state.fighters.get(usize::from(fighter)).and_then(|f| data.fighters.get(usize::from(f.def)))
}

fn kit_of(data: &GameData, state: &MatchState, fighter: u8) -> &'static Kit {
    cast::kit(def_of(data, state, fighter).map_or("", |d| &d.name))
}

/// Voices and steps step back when there are many of them.
fn crowd(state: &MatchState) -> f32 {
    (2.0 / state.players().max(2) as f32).sqrt()
}

/// Pitch factor of a fighter: heavy ones sound lower.
fn size(data: &GameData, state: &MatchState, fighter: u8) -> f32 {
    def_of(data, state, fighter)
        .map_or(1.0, |d| (MIDDLEWEIGHT / d.attributes.weight.max(1.0)).powf(0.7).clamp(0.75, 1.25))
}

/// Side of the screen, kept away from the extremes so a sound is never in one ear only.
fn pan(data: &GameData, state: &MatchState, at: Vec2) -> f32 {
    let camera = data.stages.get(usize::from(state.stage)).map(|s| s.camera).unwrap_or_default();
    let half = (camera.right - camera.left) * 0.5;
    if half <= 0.0 {
        return 0.0;
    }
    ((at.x - (camera.left + camera.right) * 0.5) / half).clamp(-1.0, 1.0) * 0.7
}

/// Tells two events apart when a rollback replays them. Positions and strengths may change a little.
fn identity(event: &Event) -> u32 {
    let (kind, a, b) = match *event {
        Event::Hit { attacker, victim, .. } => (0, attacker, victim),
        Event::Shielded { attacker, victim, .. } => (1, attacker, victim),
        Event::Parried { attacker, victim, .. } => (2, attacker, victim),
        Event::Armored { victim, .. } => (3, victim, 0),
        Event::Countered { fighter, .. } => (4, fighter, 0),
        Event::Reflected { fighter, .. } => (5, fighter, 0),
        Event::Clanked { .. } => (6, 0, 0),
        Event::ShieldBroken { fighter, .. } => (7, fighter, 0),
        Event::MoveStarted { fighter, mv } => (8, fighter, mv),
        Event::ChargeStarted { fighter } => (9, fighter, 0),
        Event::Cue { fighter, cue } => (10, fighter, cue),
        Event::Jumped { fighter, in_air, .. } => (11, fighter, u8::from(in_air)),
        Event::WallJumped { fighter, .. } => (12, fighter, 0),
        Event::Footstooled { fighter, victim, .. } => (13, fighter, victim),
        Event::Landed { fighter, .. } => (14, fighter, 0),
        Event::Dashed { fighter, .. } => (15, fighter, 0),
        Event::Skidded { fighter, .. } => (16, fighter, 0),
        Event::Dodged { fighter, .. } => (17, fighter, 0),
        Event::Teched { fighter, .. } => (18, fighter, 0),
        Event::Bounced { fighter, .. } => (19, fighter, 0),
        Event::LedgeGrabbed { fighter, .. } => (20, fighter, 0),
        Event::Grabbed { attacker, victim, .. } => (21, attacker, victim),
        Event::GrabBroken { fighter, .. } => (22, fighter, 0),
        Event::Fired { fighter, projectile, .. } => (23, fighter, projectile),
        Event::ProjectileEnded { owner, look, .. } => (24, owner, look),
        Event::Knockout { fighter, .. } => (25, fighter, 0),
        Event::Respawned { fighter, .. } => (26, fighter, 0),
        Event::Countdown(n) => (27, n, 0),
        Event::SuddenDeath => (28, 0, 0),
        Event::MatchEnded { .. } => (29, 0, 0),
    };
    kind << 16 | u32::from(a) << 8 | u32::from(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link::{Receiver, link};
    use sim::data::{Attributes, Bounds, HitDef, ProjectileDef, StageDef};
    use sim::vec2;

    fn data() -> GameData {
        let hitbox =
            |frames, damage| HitboxDef { frames, hit: HitDef { damage, ..Default::default() }, ..Default::default() };
        let smash = MoveDef {
            kind: MoveKind::Smash,
            total: 60,
            charge: Some(10),
            hitboxes: vec![hitbox((20, 22), 16.0), hitbox((23, 25), 9.0), hitbox((40, 41), 3.0)],
            ..Default::default()
        };
        let fighter = |weight| FighterDef {
            attributes: Attributes { weight, ..Default::default() },
            moves: vec![smash.clone()],
            projectiles: vec![ProjectileDef::default()],
            ..Default::default()
        };
        let camera = Bounds { left: -100.0, right: 100.0, top: 100.0, bottom: -50.0 };
        GameData {
            fighters: vec![fighter(98.0), fighter(130.0)],
            stages: vec![StageDef { camera, ..Default::default() }],
        }
    }

    fn setup() -> (Control, Receiver, GameData, MatchState) {
        let (tx, rx) = link();
        let mut state = MatchState { tick: 100, ..Default::default() };
        state.fighters[1].def = 1;
        (Control::new(tx), rx, data(), state)
    }

    fn heard(rx: &mut Receiver) -> Vec<Sound> {
        std::iter::from_fn(|| rx.next()).map(|p| p.sound).collect()
    }

    fn hit(damage: f32, effect: Effect, lethal: bool) -> Event {
        Event::Hit {
            attacker: 0,
            victim: 1,
            at: vec2(0.0, 0.0),
            damage,
            knockback: damage * 6.0,
            angle: 40.0,
            effect,
            hitlag: 5,
            lethal,
            signed: false,
        }
    }

    #[test]
    fn every_event_makes_a_sound() {
        let (mut control, mut rx, data, mut state) = setup();
        control.cues(0, &["nothing_known".into(), "guard_break".into()]);
        let (fighter, attacker, victim, by, at) = (0, 0, 1, 1, vec2(3.0, 4.0));
        let mut events = vec![
            Event::Shielded { attacker, victim, at, damage: 5.0 },
            Event::Parried { attacker, victim, at },
            Event::Armored { victim, at },
            Event::Countered { fighter, at },
            Event::Reflected { fighter, at },
            Event::Clanked { at, damage: 8.0 },
            Event::ShieldBroken { fighter, at },
            Event::MoveStarted { fighter, mv: 0 },
            Event::MoveStarted { fighter, mv: Slot::FinalSmash as u8 },
            Event::ChargeStarted { fighter },
            Event::Cue { fighter, cue: 1 },
            Event::Jumped { fighter, at, in_air: false },
            Event::Jumped { fighter, at, in_air: true },
            Event::WallJumped { fighter, at },
            Event::Footstooled { fighter, victim, at },
            Event::Landed { fighter, at, hard: false },
            Event::Landed { fighter, at, hard: true },
            Event::Dashed { fighter, at },
            Event::Skidded { fighter, at },
            Event::Dodged { fighter, at },
            Event::Teched { fighter, at },
            Event::Bounced { fighter, at, speed: 3.0 },
            Event::LedgeGrabbed { fighter, at },
            Event::Grabbed { attacker, victim, at },
            Event::GrabBroken { fighter, at },
            Event::Fired { fighter, projectile: 0, at },
            Event::ProjectileEnded { owner: 0, look: 0, at },
            Event::Respawned { fighter, at },
            Event::Countdown(3),
            Event::Countdown(0),
            Event::SuddenDeath,
            Event::MatchEnded { winner: 0 },
        ];
        for kind in [Knockout::Side, Knockout::Bottom, Knockout::Top, Knockout::Star, Knockout::Screen] {
            events.push(Event::Knockout { fighter, by, at, kind });
        }
        for effect in [Effect::Normal, Effect::Slash, Effect::Electric, Effect::Toll] {
            events.extend([hit(0.0, effect, false), hit(3.0, effect, false), hit(20.0, effect, true)]);
        }
        state.fighters[0].charging = true;
        for event in events {
            state.tick += 1;
            control.events(&data, &state, &[event]);
            assert!(!heard(&mut rx).is_empty(), "{event:?} is silent");
        }
        // A cue meant for another system stays silent, and so do numbers out of range.
        for event in
            [Event::Cue { fighter, cue: 0 }, Event::Cue { fighter, cue: 9 }, Event::Cue { fighter: 200, cue: 1 }]
        {
            state.tick += 1;
            control.events(&data, &state, &[event]);
            assert_eq!(heard(&mut rx), []);
        }
    }

    #[test]
    fn hits_grow_with_damage() {
        let (mut control, mut rx, data, mut state) = setup();
        let mut last = 0.0;
        for damage in 1..=25 {
            state.tick += 1;
            control.events(&data, &state, &[hit(damage as f32, Effect::Normal, false)]);
            let plays: Vec<Play> = std::iter::from_fn(|| rx.next()).collect();
            assert_eq!(plays.len(), 2);
            let class = match plays[0].sound {
                Sound::HitLight => 1.0,
                Sound::HitMedium => 2.0,
                Sound::HitHeavy => 3.0,
                other => panic!("{other:?} is not a body"),
            };
            let strength = class + plays[0].gain * 0.5;
            assert!(strength >= last - 1e-6, "{damage}% is weaker than the hit before");
            last = strength;
        }
        assert!(last > 3.0);
        state.tick += 1;
        doing(&mut state.fighters[0], Action::Move, Some(Slot::Jab), 21);
        control.events(&data, &state, &[hit(20.0, Effect::Toll, true)]);
        assert_eq!(heard(&mut rx), [Sound::Finish, Sound::GreatToll]);
    }

    #[test]
    fn a_rollback_only_adds_what_was_missed() {
        let (mut control, mut rx, data, mut state) = setup();
        let jump = Event::Jumped { fighter: 0, at: vec2(0.0, 0.0), in_air: false };
        for tick in 101..=108 {
            state.tick = tick;
            let events: &[Event] = if tick == 104 { &[jump] } else { &[] };
            control.events(&data, &state, events);
        }
        assert_eq!(heard(&mut rx), [Sound::Jump]);
        // The same ticks again: the jump moved by a tick, and a grab was missing.
        let grab = Event::Grabbed { attacker: 1, victim: 0, at: vec2(0.0, 0.0) };
        for tick in 103..=108 {
            state.tick = tick;
            let events: &[Event] = match tick {
                105 => &[jump],
                107 => &[grab],
                _ => &[],
            };
            control.events(&data, &state, events);
        }
        assert_eq!(heard(&mut rx), [Sound::Grab]);
        // Later, the same event is a new one. So is the first tick of a rematch.
        for tick in [109, 1] {
            state.tick = tick;
            control.events(&data, &state, &[jump]);
            assert_eq!(heard(&mut rx), [Sound::Jump]);
        }
    }

    /// Both sets on the same stage: fighter 0 and 2 are scribes, 1 and 3 are ferrywomen.
    fn cast_match() -> (Control, Receiver, GameData, MatchState) {
        let (control, rx, mut data, mut state) = setup();
        let animations = vec![sim::data::Animation { frames: 20, looping: true, ..Default::default() }; 8];
        for (def, name) in data.fighters.iter_mut().zip(["Zibel", "Ghanta"]) {
            def.name = name.into();
            def.animations = animations.clone();
        }
        data.fighters[0].mechanic = Mechanic::Signature { strokes: 4, damage: 1.3, knockback: 1.1 };
        for (i, f) in state.fighters.iter_mut().enumerate() {
            f.def = i as u8 % 2;
            f.action = Action::Idle;
        }
        (control, rx, data, state)
    }

    fn plays(rx: &mut Receiver) -> Vec<Play> {
        std::iter::from_fn(|| rx.next()).collect()
    }

    #[test]
    fn a_fighter_sounds_like_itself() {
        let (mut control, mut rx, data, mut state) = cast_match();
        let at = vec2(0.0, 0.0);
        for (fighter, jump, land) in
            [(0, Sound::ScribeJump, Sound::ScribeLand), (1, Sound::FerryJump, Sound::FerryLand)]
        {
            state.tick += 1;
            let events = [Event::Jumped { fighter, at, in_air: false }, Event::Landed { fighter, at, hard: false }];
            control.events(&data, &state, &events);
            let heard = plays(&mut rx);
            assert_eq!(heard.iter().map(|p| p.sound).collect::<Vec<_>>(), [jump, land]);
            // Recorded at its size: only the usual wander of the pitch is left.
            assert!(heard.iter().all(|p| (p.rate - 1.0).abs() < 0.05), "{heard:?}");
        }
    }

    #[test]
    fn feet_are_heard_twice_per_turn_and_never_again_after_a_rollback() {
        let (mut control, mut rx, data, mut state) = cast_match();
        let base = state.tick;
        let mut run = |control: &mut Control, from: u16, to: u16| {
            for frame in from..=to {
                state.tick = base + u32::from(frame);
                let f = &mut state.fighters[0];
                (f.action, f.action_serial, f.frame) = (Action::Run, 9, frame);
                control.events(&data, &state, &[]);
            }
            heard(&mut rx)
        };
        assert_eq!(run(&mut control, 1, 40), [Sound::ScribeStep; 4]);
        assert_eq!(run(&mut control, 33, 40), []);
        assert_eq!(run(&mut control, 41, 50), [Sound::ScribeStep; 1]);
    }

    #[test]
    fn strokes_climb_to_the_seal() {
        let (mut control, mut rx, data, mut state) = cast_match();
        state.fighters[1].strokes_by = 0;
        let mut last = 0.0;
        for count in 1..=5u32 {
            state.tick += 10;
            // A byte per stroke, see `Fighter::strokes`.
            state.fighters[1].strokes = (0..count).map(|k| 7u128 << (8 * k)).sum();
            control.events(&data, &state, &[]);
            let heard = plays(&mut rx);
            match count {
                1..=3 => {
                    assert_eq!(heard.iter().map(|p| p.sound).collect::<Vec<_>>(), [Sound::ScribeStroke]);
                    assert!(heard[0].rate > last);
                    last = heard[0].rate;
                }
                4 => assert_eq!(heard[0].sound, Sound::ScribeSealed),
                _ => assert!(heard.is_empty()),
            }
        }
    }

    #[test]
    fn a_fighter_has_one_throat_and_a_multi_hit_does_not_make_it_stutter() {
        let (mut control, mut rx, data, mut state) = cast_match();
        let mut cries = Vec::new();
        for _ in 0..200 {
            state.tick += 1;
            // Hit on every tick by a blow in the middle of the scale.
            control.events(&data, &state, &[hit(8.0, Effect::Normal, false)]);
            let voices = plays(&mut rx).into_iter().filter(|p| p.sound == Sound::FerryHurt);
            cries.extend(voices.map(|p| (state.tick, p.choke)));
        }
        assert!(cries.len() >= 5, "{cries:?}");
        assert!(cries.windows(2).all(|w| w[1].0 - w[0].0 >= PAIN_GAP && w[1].1 == w[0].1), "{cries:?}");
    }

    #[test]
    fn only_smashes_and_bell_specials_ring() {
        let rings = |kind, effect, attacker: u8, damage| {
            let (mut control, mut rx, mut data, mut state) = moves_match(&[]);
            for def in &mut data.fighters {
                def.moves[0].kind = kind;
            }
            let f = &mut state.fighters[usize::from(attacker)];
            doing(f, Action::Move, Some(Slot::Jab), 5);
            f.hitlag = 5;
            let mut event = hit(damage, effect, false);
            if let Event::Hit { attacker: a, victim, .. } = &mut event {
                (*a, *victim) = (attacker, 1 - attacker);
            }
            control.events(&data, &state, &[event]);
            heard(&mut rx).into_iter().find(|s| matches!(s, Sound::Toll | Sound::GreatToll))
        };
        for damage in [4.0, 22.0] {
            // Her smashes, horns included, but not those of the scribe.
            for effect in [Effect::Toll, Effect::Normal] {
                assert_eq!(rings(MoveKind::Smash, effect, 1, damage), Some(Sound::GreatToll));
            }
            assert_eq!(rings(MoveKind::Smash, Effect::Normal, 0, damage), None);
            assert!(rings(MoveKind::Special, Effect::Toll, 1, damage).is_some());
            assert_eq!(rings(MoveKind::Special, Effect::Normal, 1, damage), None);
            for kind in [MoveKind::Ground, MoveKind::Aerial, MoveKind::Throw] {
                assert_eq!(rings(kind, Effect::Toll, 1, damage), None, "{kind:?}");
            }
        }
    }

    #[test]
    fn a_waiting_echo_is_heard_once_from_its_birth() {
        let (mut control, mut rx, data, mut state) = cast_match();
        state.projectiles[2] = sim::state::Projectile { active: true, owner: 1, source: 1, ..Default::default() };
        let mut sounds = Vec::new();
        for tick in [100, 101, 102, 100, 101, 102] {
            state.tick = tick;
            state.projectiles[2].age = tick as u16 - 99;
            control.events(&data, &state, &[]);
            sounds.extend(heard(&mut rx));
        }
        assert_eq!(sounds, [Sound::FerryEcho]);
    }

    /// Slot, first and last active frames, group, damage, effect.
    type Blow = (Slot, (u16, u16), u8, f32, Effect);

    /// A match where every slot is empty but the given ones.
    fn moves_match(moves: &[Blow]) -> (Control, Receiver, GameData, MatchState) {
        let (control, rx, mut data, state) = cast_match();
        for def in &mut data.fighters {
            def.moves = vec![MoveDef { total: 60, ..Default::default() }; Slot::COUNT];
            for &(slot, frames, group, damage, effect) in moves {
                let hit = HitDef { damage, effect, ..Default::default() };
                def.moves[slot as usize].hitboxes = vec![HitboxDef { frames, group, hit, ..Default::default() }];
            }
        }
        (control, rx, data, state)
    }

    fn doing(f: &mut Fighter, action: Action, mv: Option<Slot>, frame: u16) {
        (f.action, f.mv, f.frame, f.action_serial) = (action, mv.map_or(sim::NONE, |s| s as u8), frame, 1);
        f.attack = f.mv;
    }

    #[test]
    fn what_a_late_look_skipped_is_heard_exactly_once() {
        type Put = fn(&mut MatchState, u16);
        let put: [(Sound, Put); 8] = [
            (Sound::ScribeSwishHeavy, |s, frame| {
                doing(&mut s.fighters[0], Action::Move, Some(Slot::TiltForward), frame)
            }),
            (Sound::ScribeStamp, |s, frame| doing(&mut s.fighters[0], Action::Move, Some(Slot::FinalSmash), frame)),
            (Sound::FerryReel, |s, frame| doing(&mut s.fighters[1], Action::Move, Some(Slot::SpecialSide), frame)),
            (Sound::ScribeTaunt, |s, frame| doing(&mut s.fighters[0], Action::Taunt, None, frame)),
            (Sound::FerryDaze, |s, frame| doing(&mut s.fighters[1], Action::Dizzy, None, frame)),
            (Sound::ScribeStep, |s, frame| doing(&mut s.fighters[0], Action::Run, None, frame)),
            (Sound::FerryStep, |s, frame| {
                doing(&mut s.fighters[1], Action::Walk, None, frame);
                s.fighters[1].stride = f32::from(frame);
            }),
            (Sound::FerryEcho, |s, frame| {
                let shot =
                    sim::state::Projectile { active: true, owner: 1, source: 1, age: frame, ..Default::default() };
                s.projectiles[3] = shot;
            }),
        ];
        for delay in 0..8 {
            for (sound, put) in put {
                let (mut control, mut rx, data, mut state) = moves_match(&[
                    (Slot::TiltForward, (8, 9), 0, 14.0, Effect::Slash),
                    (Slot::FinalSmash, (2, 3), 1, 16.0, Effect::Slash),
                    (Slot::SpecialSide, (1, 2), 0, 5.0, Effect::Normal),
                ]);
                let mut heard = Vec::new();
                for frame in 1 + delay..=12 {
                    state.tick += 1;
                    put(&mut state, frame);
                    control.events(&data, &state, &[]);
                    heard.extend(plays(&mut rx).into_iter().filter(|p| p.sound == sound));
                }
                assert_eq!(heard.len(), 1, "{sound:?} found {delay} ticks late");
                // What leads up to a moment still reaches it in time.
                if matches!(sound, Sound::ScribeSwishHeavy | Sound::FerryEcho) {
                    assert_eq!(heard[0].delay, -f32::from(delay) / 60.0, "{sound:?}");
                }
            }
        }
    }

    #[test]
    fn a_whoosh_is_not_heard_after_its_blow() {
        for delay in 0..8u16 {
            for connects in [false, true] {
                let (mut control, mut rx, data, mut state) =
                    moves_match(&[(Slot::Jab, (4, 5), 0, 2.0, Effect::Normal)]);
                let mut count = 0;
                // The hit freezes frame 4 for six ticks more.
                let frames = (1..=4).chain([4; 6].into_iter().filter(|_| connects)).chain(5..=19);
                for (tick, frame) in (1u16..).zip(frames).skip(usize::from(delay)) {
                    state.tick += 1;
                    let f = &mut state.fighters[0];
                    doing(f, Action::Move, Some(Slot::Jab), frame);
                    let struck = connects && tick >= 4;
                    f.hit_mask[0] = if struck { 2 } else { 0 };
                    f.hitlag = if struck { 10u16.saturating_sub(tick) } else { 0 };
                    control.events(&data, &state, &[]);
                    count += heard(&mut rx).iter().filter(|s| **s == Sound::ScribePaw).count();
                }
                let in_time = if connects { delay < 3 } else { delay < 4 };
                assert_eq!(count, usize::from(in_time), "{delay} ticks late, connects: {connects}");
            }
        }
    }

    #[test]
    fn a_correction_does_not_repeat_a_move_and_a_new_move_is_heard() {
        let (mut control, mut rx, data, mut state) = moves_match(&[
            (Slot::Jab, (4, 5), 0, 2.0, Effect::Normal),
            (Slot::TiltForward, (8, 9), 0, 14.0, Effect::Slash),
        ]);
        let mut look = |slot: Slot, serial: u16, frame: u16, announced: bool| {
            state.tick += 1;
            doing(&mut state.fighters[0], Action::Move, Some(slot), frame);
            state.fighters[0].action_serial = serial;
            let start = [Event::MoveStarted { fighter: 0, mv: slot as u8 }];
            control.events(&data, &state, if announced { &start } else { &[] });
            let whoosh = |s: &Sound| matches!(s, Sound::ScribePaw | Sound::ScribeSwishHeavy);
            heard(&mut rx).into_iter().filter(whoosh).collect::<Vec<_>>()
        };
        let (jab, tilt) = (Slot::Jab, Slot::TiltForward);
        assert_eq!(look(jab, 5, 1, true), [Sound::ScribePaw]);
        assert_eq!(look(jab, 5, 2, false), []);
        // The prediction was wrong: it was a tilt.
        assert_eq!(look(tilt, 5, 3, true), [Sound::ScribeSwishHeavy]);
        // And then a jab after all, started by another count of actions.
        assert_eq!(look(jab, 6, 3, false), []);
        assert_eq!(look(tilt, 6, 5, false), []);
        // The same jab, started later.
        for frame in 1..=19 {
            assert_eq!(look(jab, 7, frame, false), []);
        }
        // Again, at once: this one is real.
        assert_eq!(look(jab, 8, 1, true), [Sound::ScribePaw]);
        assert_eq!(look(jab, 9, 2, true), [Sound::ScribePaw]);
    }

    #[test]
    fn a_charge_found_after_its_release_is_released_once() {
        let (mut control, mut rx, mut data, mut state) = setup();
        // The whoosh falls on the frame that the charge holds.
        data.fighters[0].moves[0].charge = Some(13);
        let mut look = |frame: u16, charging: bool, events: &[Event]| {
            state.tick += 1;
            doing(&mut state.fighters[0], Action::Move, Some(Slot::Jab), frame);
            state.fighters[0].charging = charging;
            control.events(&data, &state, events);
            plays(&mut rx).into_iter().filter(|p| p.gain > 0.0).map(|p| p.sound).collect::<Vec<_>>()
        };
        let (start, charge) = (Event::MoveStarted { fighter: 0, mv: 0 }, Event::ChargeStarted { fighter: 0 });
        assert_eq!(look(12, false, &[start]), [Sound::Effort]);
        assert_eq!(look(15, false, &[charge]), [Sound::Release, Sound::WhooshHeavy]);
        // A correction holds it a little longer.
        assert_eq!(look(13, true, &[]), []);
        assert_eq!(look(14, false, &[]), []);
        // Held as long as possible and seen on every tick.
        assert_eq!(look(12, false, &[start]), [Sound::Effort]);
        assert_eq!(look(13, true, &[charge]), [Sound::Charge]);
        for _ in 0..80 {
            assert_eq!(look(13, true, &[]), []);
        }
        assert_eq!(look(14, false, &[]), [Sound::Release, Sound::WhooshHeavy]);
        assert_eq!(look(15, false, &[]), []);
    }

    #[test]
    fn strokes_given_back_by_a_correction_are_not_new() {
        let (mut control, mut rx, data, mut state) = cast_match();
        state.fighters[1].strokes_by = 0;
        let mut look = |count: u32, events: &[Event]| {
            state.tick += 1;
            state.fighters[1].strokes = (0..count).map(|k| 7u128 << (8 * k)).sum();
            control.events(&data, &state, events);
            let own = |s: &Sound| matches!(s, Sound::ScribeStroke | Sound::ScribeSealed);
            heard(&mut rx).into_iter().filter(own).collect::<Vec<_>>()
        };
        assert_eq!(look(3, &[]), [Sound::ScribeStroke]);
        assert_eq!(look(4, &[]), [Sound::ScribeSealed]);
        assert_eq!(look(3, &[]), []);
        for _ in 0..30 {
            assert_eq!(look(4, &[]), []);
        }
        let mut signed = hit(12.0, Effect::Slash, false);
        if let Event::Hit { signed, .. } = &mut signed {
            *signed = true;
        }
        // Spent by a hit that did not happen, then by one that did, whose next blow paints again.
        assert_eq!(look(0, &[signed]), []);
        assert_eq!(look(4, &[]), []);
        assert_eq!(look(0, &[signed]), []);
        assert_eq!(look(1, &[]), [Sound::ScribeStroke]);
    }

    #[test]
    fn twins_do_not_share_a_voice() {
        let (mut control, mut rx, data, mut state) = cast_match();
        let mut rates = Vec::new();
        for fighter in [0, 2] {
            state.tick += 1;
            let ko = Event::Knockout { fighter, by: 1, at: vec2(0.0, 0.0), kind: Knockout::Side };
            control.events(&data, &state, &[ko]);
            rates.extend(plays(&mut rx).iter().filter(|p| p.sound == Sound::ScribeFall).map(|p| p.rate));
        }
        assert!(rates.len() == 2 && (rates[0] - rates[1]).abs() > 0.03, "{rates:?}");
    }

    #[test]
    fn a_projectile_does_not_sound_like_a_fist() {
        let (mut control, mut rx, data, mut state) = cast_match();
        control.events(&data, &state, &[hit(5.0, Effect::Slash, false)]);
        assert!(heard(&mut rx).contains(&Sound::ScribeSplash));
        state.tick += 1;
        state.fighters[0].hitlag = 5;
        control.events(&data, &state, &[hit(5.0, Effect::Slash, false)]);
        assert!(heard(&mut rx).contains(&Sound::ScribeEdge));
    }

    #[test]
    fn the_blows_of_a_throw_are_heard_and_lighter_than_its_release() {
        for thrower in [0, 1] {
            let (mut control, mut rx, mut data, mut state) = moves_match(&[]);
            for def in &mut data.fighters {
                def.moves[Slot::ThrowForward as usize].kind = MoveKind::Throw;
            }
            let mut strike = |damage: f32, knockback: f32, hitlag: u16| {
                state.tick += 20;
                let f = &mut state.fighters[usize::from(thrower)];
                doing(f, Action::Move, Some(Slot::ThrowForward), 26);
                f.hitlag = hitlag;
                let mut event = hit(damage, Effect::Normal, false);
                if let Event::Hit { attacker, victim, knockback: k, .. } = &mut event {
                    (*attacker, *victim, *k) = (thrower, 1 - thrower, knockback);
                }
                control.events(&data, &state, &[event]);
                let voice = |s: Sound| matches!(s, Sound::ScribeHurt | Sound::FerryHurt);
                plays(&mut rx).into_iter().filter(|p| !voice(p.sound)).map(|p| p.gain).collect::<Vec<_>>()
            };
            // The heaviest blow in the game, and a release that has little left to give.
            let (blow, release) = (strike(7.0, 0.0, 17), strike(5.0, 80.0, 0));
            assert_eq!((blow.len(), release.len()), (2, 2));
            assert!(blow.iter().zip(&release).all(|(b, r)| *b > 0.4 && *b < 0.85 * r), "{blow:?} {release:?}");
        }
    }

    #[test]
    fn whooshes_lead_the_hitbox_and_wait_for_a_charge() {
        let (mut control, mut rx, data, mut state) = setup();
        let mut when = Vec::new();
        state.fighters[0].action = Action::Move;
        state.fighters[0].mv = 0;
        state.fighters[0].action_serial = 5;
        let mut tick = |state: &mut MatchState, frame: u16, charging: bool| {
            state.tick += 1;
            state.fighters[0].frame = frame;
            state.fighters[0].charging = charging;
            control.events(&data, state, &[]);
            when.extend(heard(&mut rx).into_iter().map(|s| (frame, s)));
        };
        for frame in 1..=10 {
            tick(&mut state, frame, false);
        }
        for _ in 0..30 {
            tick(&mut state, 10, true);
        }
        for frame in 10..=60 {
            tick(&mut state, frame, false);
        }
        // Frame 20 is the first active one. Frame 23 belongs to the same swing, frame 40 does not.
        assert_eq!(when, [(10, Sound::Release), (13, Sound::WhooshHeavy), (35, Sound::WhooshMedium)]);
    }

    #[test]
    fn sounds_follow_the_stage_from_left_to_right() {
        let (mut control, mut rx, data, mut state) = setup();
        let mut last = -1.0;
        for x in [-500.0, -100.0, -50.0, 0.0, 50.0, 100.0] {
            state.tick += 1;
            control.events(&data, &state, &[Event::Teched { fighter: 0, at: vec2(x, 0.0) }]);
            let play = rx.next().expect("a sound");
            assert!(play.pan >= last && play.pan.abs() <= 0.7);
            last = play.pan;
        }
        // A broken position must not reach the audio thread.
        state.tick += 1;
        control.events(&data, &state, &[Event::Teched { fighter: 0, at: vec2(f32::NAN, 0.0) }]);
        assert_eq!(rx.next(), None);
    }

    #[test]
    fn a_bell_that_connects_is_not_weaker_than_one_that_misses() {
        let (mut control, mut rx, data, mut state) = setup();
        control.cues(0, &["toll".into()]);
        // Move 0 is a smash.
        for f in &mut state.fighters[..2] {
            doing(f, Action::Move, Some(Slot::Jab), 0);
        }
        let mut strokes = |events: &[Event]| {
            state.tick += 1;
            control.events(&data, &state, events);
            std::iter::from_fn(|| rx.next()).filter(|p| p.sound == Sound::GreatToll).collect::<Vec<_>>()
        };
        let cue = Event::Cue { fighter: 0, cue: 0 };
        let missed = strokes(&[cue]);
        // The cue and two victims on the same tick are still one stroke.
        let connected = strokes(&[cue, hit(20.0, Effect::Toll, true), hit(20.0, Effect::Toll, true)]);
        assert_eq!((missed.len(), connected.len()), (1, 1));
        assert!(connected[0].gain >= missed[0].gain);
        // Two fighters have two bells.
        let mut other = hit(20.0, Effect::Toll, true);
        if let Event::Hit { attacker, .. } = &mut other {
            *attacker = 1;
        }
        assert_eq!(strokes(&[cue, other]).len(), 2);
    }

    #[test]
    fn dash_dancing_does_not_chatter() {
        let (mut control, mut rx, data, mut state) = setup();
        let dash = |fighter| Event::Dashed { fighter, at: vec2(0.0, 0.0) };
        let mut when = Vec::new();
        for i in 0..120 {
            state.tick += 1;
            let events: &[Event] = if i % 6 == 0 { &[dash(0)] } else { &[] };
            control.events(&data, &state, events);
            when.extend(heard(&mut rx).into_iter().map(|_| i));
        }
        assert_eq!(when, [0, 30, 60, 90]);
        // The other fighter has its own count, and a rematch starts afresh.
        for (tick, fighter) in [(state.tick, 1), (1, 0)] {
            state.tick = tick;
            control.events(&data, &state, &[dash(fighter)]);
            assert_eq!(heard(&mut rx), [Sound::Dash]);
        }
    }

    #[test]
    fn a_crowd_is_not_a_wall_of_noise() {
        let (mut control, mut rx, data, mut state) = setup();
        state.tick += 1;
        control.events(&data, &state, &[Event::Clanked { at: vec2(0.0, 0.0), damage: 5.0 }; 12]);
        let gains: Vec<f32> = std::iter::from_fn(|| rx.next()).map(|p| p.gain).collect();
        assert_eq!(gains.len(), 2);
        assert!(gains[1] < gains[0]);
    }

    #[test]
    fn a_move_is_announced_only_by_the_hitboxes_of_where_its_user_is() {
        let swings = |grounded: bool| {
            let (mut control, mut rx, mut data, mut state) = setup();
            let boxes = &mut data.fighters[0].moves[0].hitboxes;
            boxes.truncate(2);
            (boxes[0].when, boxes[1].when) = (sim::data::When::Ground, sim::data::When::Air);
            boxes[1].frames = (40, 42);
            let f = &mut state.fighters[0];
            (f.action, f.action_serial, f.mv) = (Action::Move, 1, 0);
            f.floor = if grounded { 0 } else { sim::state::NONE };
            let mut frames = Vec::new();
            for frame in 1..60 {
                state.tick += 1;
                state.fighters[0].frame = frame;
                control.events(&data, &state, &[]);
                if heard(&mut rx).iter().any(|s| s.name().starts_with("Whoosh")) {
                    frames.push(frame);
                }
            }
            frames
        };
        assert_eq!(swings(true), [13]);
        assert_eq!(swings(false), [35]);
    }

    #[test]
    fn four_fighters_leave_the_decisive_sounds_at_full_strength() {
        let gains = |players: u8, event: Event| {
            let (mut control, mut rx, data, mut state) = setup();
            state.rules.players = players;
            control.events(&data, &state, &[event]);
            std::iter::from_fn(|| rx.next()).map(|p| p.gain).collect::<Vec<_>>()
        };
        let parry = Event::Parried { attacker: 0, victim: 1, at: vec2(0.0, 0.0) };
        for decisive in [parry, hit(20.0, Effect::Toll, true)] {
            assert_eq!(gains(4, decisive), gains(2, decisive));
        }
        for ordinary in [hit(8.0, Effect::Toll, false), Event::Dashed { fighter: 0, at: vec2(0.0, 0.0) }] {
            let (four, two) = (gains(4, ordinary), gains(2, ordinary));
            assert!(!four.is_empty() && four.iter().zip(&two).all(|(a, b)| a < b));
        }
    }

    #[test]
    fn names_from_data_find_their_sound() {
        for &sound in Sound::ALL {
            assert_eq!(Sound::named(sound.name()), Some(sound));
        }
        assert_eq!(Sound::named("guard_break"), Some(Sound::GuardBreak));
        assert_eq!(Sound::named(""), None);
    }

    #[test]
    fn every_cue_in_the_fighter_files_has_a_sound() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/fighters");
        let mut count = 0;
        for file in std::fs::read_dir(folder).expect("the fighter files") {
            let path = file.expect("a file").path();
            let text = std::fs::read_to_string(&path).expect("a readable file");
            for cue in text.split("Cue(\"").skip(1) {
                let name = cue.split('"').next().unwrap_or_default();
                assert!(Sound::named(name).is_some(), "{}: no sound for the cue {name}", path.display());
                count += 1;
            }
        }
        assert!(count > 0);
    }
}
