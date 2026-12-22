//! One computer player: what it wants, and how that becomes an input on each tick.

use crate::arsenal::Arsenal;
use crate::attack::{self, Blow, Hunt};
use crate::footwork::{floor_of, head_for};
use crate::lab::{Lab, World, is_busy, is_offstage, lag_left};
use crate::recover::{self, Return};
use crate::script::Script;
use crate::sight::{Foe, Memory, Shadow, Threat, imagine, incoming_shot};
use crate::skill::Skill;
use crate::suffer::{Pain, mash};
use sim::consts::TRIP_FRAMES;
use sim::data::Slot;
use sim::input::button::{ATTACK, JUMP, SHIELD, SPECIAL};
use sim::math::sign;
use sim::rng::Rng;
use sim::{Action, Fighter, GameData, Input, MAX_FIGHTERS, MatchState, NONE, Phase, Vec2, vec2};

/// Simulated ticks spent on trying attacks, per call.
const ATTACK_BUDGET: u32 = 260;
/// A press this close to the end of a move is kept by the buffer.
const BUFFERED: u16 = 6;
/// Without a hit for this long, everyone gets bolder.
const BORED: u16 = 420;
/// Least worth of an attack, in points of damage.
const WORTHWHILE: f32 = 3.5;
/// A shield this thin may break on the next strong hit.
const WORN: f32 = 20.0;
/// Opponents this far above or below stand on another floor.
const STOREY: f32 = 12.0;
/// Stick that chooses a direction without dashing or jumping.
const PUSH: f32 = 0.7;

/// What the player is up to between attacks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Intent {
    #[default]
    Wait,
    Approach,
    /// Stays just out of the opponent's reach.
    Space,
    Retreat,
    Guard,
    Hop,
    Shoot,
}

/// How to deal with an attack seen coming.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Answer {
    #[default]
    Ignore,
    Block,
    Parry,
    Dodge,
    Roll,
    Leap,
}

/// Everything that does not outlive a match.
#[derive(Clone, Copy, Debug)]
struct Mood {
    target: usize,
    /// Error on where the target is.
    blur: Vec2,
    script: Option<(Script, u16)>,
    /// Next attack to examine.
    cursor: u8,
    /// Ticks before the next attack is considered.
    wait: u16,
    intent: Intent,
    intent_left: u16,
    /// Runs to the opponent instead of walking.
    rush: bool,
    /// Where a retreat ends. Chosen once: near an edge the better side changes on every step.
    refuge: f32,
    way_back: Option<Return>,
    /// Serial of the last attack judged, and what was decided.
    judged: Option<(u32, Answer)>,
    /// Ticks to keep the shield up.
    guard_left: u16,
    /// Going after an opponent beyond the edge, decided once each time it leaves the stage.
    outing: Option<bool>,
    pain: Pain,
    /// Ticks to stay on the ledge, on the floor or on the respawn platform, decided once per stay.
    patience: Option<u16>,
    pummels: Option<u8>,
    /// Ticks before the next guess that an attack is coming.
    alarm: u16,
    /// Ticks before the next projectile, so two players never trade shots forever.
    reload: u16,
    /// Ticks since anyone was hurt, and the damage total it was measured on.
    calm: u16,
    hurt: f32,
    /// Last moves that hit nothing.
    missed: [u8; 4],
}

impl Default for Mood {
    fn default() -> Mood {
        Mood {
            target: 0,
            blur: Vec2::ZERO,
            script: None,
            cursor: 0,
            wait: 0,
            intent: Intent::Wait,
            intent_left: 0,
            rush: false,
            refuge: 0.0,
            way_back: None,
            judged: None,
            guard_left: 0,
            outing: None,
            pain: Pain::default(),
            patience: None,
            pummels: None,
            alarm: 0,
            reload: 0,
            calm: 0,
            hurt: 0.0,
            missed: [NONE; 4],
        }
    }
}

/// One computer player. Deterministic for a level and a seed.
#[derive(Clone, Debug)]
pub struct Cpu {
    level: u8,
    skill: Skill,
    rng: Rng,
    memory: Memory,
    arsenals: [Arsenal; MAX_FIGHTERS],
    mood: Mood,
}

impl Cpu {
    /// `level` goes from 1 to 9.
    pub fn new(level: u8, seed: u64) -> Cpu {
        let level = level.clamp(1, 9);
        let skill = Skill::of(level);
        Cpu {
            level,
            skill,
            rng: Rng::new(seed),
            memory: Memory::new(skill.delay),
            arsenals: [Arsenal::default(); MAX_FIGHTERS],
            mood: Mood::default(),
        }
    }

    pub fn level(&self) -> u8 {
        self.level
    }

    /// The input for the next tick, given the state after the last one.
    pub fn think(&mut self, data: &GameData, state: &MatchState, me: u8) -> Input {
        let me = usize::from(me);
        let Some(stage) = data.stages.get(usize::from(state.stage)) else { return Input::default() };
        if me >= state.players() {
            return Input::default();
        }
        if !self.memory.observe(state) {
            self.start_over(data, state);
        }
        if matches!(state.phase, Phase::Countdown | Phase::Over) {
            return Input::default();
        }
        self.feel_the_mood(state);

        let world = World { data, state, stage, me };
        let mut lab = Lab::new();
        let f = &state.fighters[me];
        if f.grounded() || f.action.is_on_ledge() || f.action == Action::Hitstun {
            self.mood.way_back = None;
        }
        if !matches!(f.action, Action::Lying | Action::Trip | Action::LedgeHang | Action::RespawnWait) {
            self.mood.patience = None;
        }
        if f.partner == NONE {
            self.mood.pummels = None;
        }
        match f.action {
            Action::Hitstun => {
                self.mood.script = None;
                self.mood.pain.drive(&world, &mut lab, &mut self.rng, &self.skill)
            }
            Action::Grabbed | Action::Dizzy => {
                self.mood.script = None;
                mash(state.tick, &self.skill)
            }
            Action::GrabHold => {
                self.mood.script = None;
                self.hold(&world)
            }
            // Between two pummels, there is nobody else to hit.
            Action::Move if f.partner != NONE => {
                self.mood.script = None;
                Input::default()
            }
            Action::Trip if f.frame <= TRIP_FRAMES => {
                self.mood.script = None;
                Input::default()
            }
            Action::Lying | Action::Trip => self.get_up(&world),
            Action::LedgeHang => self.hang(&world),
            Action::RespawnWait => self.leave_platform(&world),
            Action::Out
            | Action::Dead
            | Action::StarKo
            | Action::ScreenKo
            | Action::RespawnDescent
            | Action::Bounce
            | Action::JabLock
            | Action::BreakLaunch
            | Action::BreakStand
            | Action::LedgeSnap => {
                self.mood.script = None;
                Input::default()
            }
            _ => self.play(&world, &mut lab),
        }
    }

    fn start_over(&mut self, data: &GameData, state: &MatchState) {
        self.mood = Mood::default();
        for (arsenal, f) in self.arsenals.iter_mut().zip(&state.fighters) {
            if let Some(def) = data.fighters.get(usize::from(f.def)) {
                *arsenal = Arsenal::of(def);
            }
        }
    }

    fn feel_the_mood(&mut self, state: &MatchState) {
        let hurt = state.fighters.iter().map(|f| f.stats.taken).sum();
        let mood = &mut self.mood;
        if hurt == mood.hurt {
            mood.calm = mood.calm.saturating_add(1);
        } else {
            mood.hurt = hurt;
            mood.calm = 0;
        }
        mood.wait = mood.wait.saturating_sub(1);
        mood.intent_left = mood.intent_left.saturating_sub(1);
        mood.guard_left = mood.guard_left.saturating_sub(1);
        mood.reload = mood.reload.saturating_sub(1);
        mood.alarm = mood.alarm.saturating_sub(1);
        if state.tick.is_multiple_of(32) {
            let error = |rng: &mut Rng| (rng.below(2001) as f32 / 1000.0 - 1.0) * self.skill.blur;
            mood.blur = vec2(error(&mut self.rng), error(&mut self.rng) * 0.4);
        }
    }

    fn is_bored(&self) -> bool {
        self.mood.calm > BORED
    }

    fn can_shoot(&self) -> bool {
        self.mood.reload == 0 && self.mood.calm < BORED / 2
    }

    fn between(&mut self, low: u16, high: u16) -> u16 {
        low + self.rng.below(u32::from(high.saturating_sub(low)) + 1) as u16
    }

    fn chance(&mut self, percent: u8) -> bool {
        self.rng.chance(u32::from(percent))
    }

    fn pause(&mut self) -> u16 {
        let (low, high) = self.skill.pace;
        self.between(u16::from(low), u16::from(high))
    }

    fn start(&mut self, script: Script) -> Input {
        self.mood.script = Some((script, 1));
        script.at(0)
    }

    // ------------------------------------------------------------ the main loop

    fn play(&mut self, world: &World, lab: &mut Lab) -> Input {
        let me = &world.state.fighters[world.me];
        if let Some(input) = self.carry_on(me) {
            return input;
        }
        let stuck = is_busy(me) && lag_left(me).is_none_or(|left| left > BUFFERED);
        let outside = is_offstage(world.stage, me);
        if stuck && !outside && me.action != Action::ShieldStun {
            return self.hang_in_there(world, me);
        }

        let shadow = Shadow::cast(world, lab);
        let (foe, threat) = self.look_around(world, lab, &shadow);
        let Some(foe) = foe else {
            return if outside { self.come_back(world, lab) } else { self.relax(world, me) };
        };
        self.judge_outing(world, &foe);
        if outside {
            return self.outside(world, lab, me, &foe);
        }
        if matches!(me.action, Action::Shield | Action::ShieldStun) {
            return self.behind_shield(world, lab, me, &foe, threat);
        }
        let answer = threat.map_or(Answer::Ignore, |t| self.judge(me, &t));
        if me.action == Action::ShieldDrop && answer == Answer::Parry {
            return Input::default();
        }
        if threat.is_none() && self.expects_attack(me, &foe) {
            self.mood.guard_left = self.between(8, 20);
            return Input::new(Vec2::ZERO, SHIELD);
        }
        // Good players do not trade blows they saw coming.
        let noticed = threat.filter(|_| answer != Answer::Ignore || self.level >= 7);
        if let Some(input) = self.strike(world, lab, me, &foe, noticed) {
            return input;
        }
        if let Some(threat) = threat
            && let Some(input) = self.respond(world, me, &foe, &threat, answer)
        {
            return input;
        }
        if me.grounded() { self.roam(world, me, &foe) } else { self.glide(world, me, &foe) }
    }

    /// Goes on with the script in progress, until the next move can be buffered.
    fn carry_on(&mut self, me: &Fighter) -> Option<Input> {
        let (script, t) = self.mood.script.as_mut()?;
        let locked = me.action == Action::JumpSquat || lag_left(me).is_none_or(|left| left > BUFFERED);
        if *t < script.len() || locked {
            let input = script.at(*t);
            *t += 1;
            return Some(input);
        }
        self.mood.script = None;
        if me.connected {
            self.mood.missed = [NONE; 4];
        } else if me.action == Action::Move {
            self.mood.missed.rotate_right(1);
            self.mood.missed[0] = me.mv;
        }
        let follow = me.connected && self.chance(self.skill.chase);
        // Attacking without a break looks nervous, and is easy to punish.
        let breath = if me.connected { 0 } else { self.between(6, 24) };
        self.mood.wait = if follow { 0 } else { breath + self.between(0, u16::from(self.skill.rest)) };
        None
    }

    /// Busy without a script: only the drift matters.
    fn hang_in_there(&self, world: &World, me: &Fighter) -> Input {
        if me.grounded() { Input::default() } else { Input::new(vec2(inward(world, me), 0.0), 0) }
    }

    /// Everyone else, and the attack that will land first.
    fn look_around(&mut self, world: &World, lab: &mut Lab, shadow: &Shadow) -> (Option<Foe>, Option<Threat>) {
        let me = &world.state.fighters[world.me];
        let mut threat = incoming_shot(world, shadow, self.memory.delay());
        let mut chosen: Option<(f32, Foe)> = None;
        for id in 0..world.state.players() {
            if id == world.me || !self.memory.recall()[id].is_present() {
                continue;
            }
            let foe = imagine(world, lab, &self.memory, shadow, id, self.mood.blur);
            if let Some(t) = foe.threat
                && threat.is_none_or(|old| t.at < old.at)
            {
                threat = Some(t);
            }
            let away = (foe.now.pos - me.pos).length();
            let safe = if foe.now.invincible > 0 || foe.now.action.is_respawning() { 120.0 } else { 0.0 };
            let familiar = if id == self.mood.target { -20.0 } else { 0.0 };
            let rank = away + safe + familiar - foe.now.percent * 0.1;
            if chosen.as_ref().is_none_or(|(best, _)| rank < *best) {
                chosen = Some((rank, foe));
            }
        }
        let foe = chosen.map(|(_, foe)| foe);
        if let Some(foe) = &foe {
            self.mood.target = foe.id;
        }
        (foe, threat)
    }

    fn relax(&mut self, world: &World, me: &Fighter) -> Input {
        if me.grounded() {
            Input::new(head_for(world.stage, me, 0.0, false), 0)
        } else {
            Input::new(vec2(inward(world, me), 0.0), 0)
        }
    }

    // ------------------------------------------------------------ attacking

    fn strike(
        &mut self,
        world: &World,
        lab: &mut Lab,
        me: &Fighter,
        foe: &Foe,
        threat: Option<Threat>,
    ) -> Option<Input> {
        let combo = foe.free_at > 0 && self.skill.chase >= 60;
        if self.mood.wait > 0 && !combo {
            return None;
        }
        let shots = self.can_shoot();
        // Two players answering each other the same way would do it forever.
        let doubt = if self.is_bored() { self.skill.doubt.max(6.0) } else { self.skill.doubt };
        let arsenal = &self.arsenals[world.me];
        let hunt = Hunt { world, me, foe, arsenal, skill: &self.skill, shots, doubt, missed: self.mood.missed };
        let plan = attack::choose(&hunt, lab, &mut self.rng, &mut self.mood.cursor, ATTACK_BUDGET);
        let bar = if self.is_bored() { 0.0 } else { WORTHWHILE };
        // After a block, a good player only answers what cannot be blocked in turn.
        let strict =
            self.level >= 6 && (me.action == Action::ShieldStun || me.blocked_hits > 0 && me.action == Action::Shield);
        let Some(plan) =
            plan.filter(|p| p.score > bar && (p.sure || !strict) && threat.is_none_or(|t| p.hit_at < t.at))
        else {
            // Slow players do not look at every opening.
            self.mood.wait = self.between(0, u16::from(self.skill.pace.0) / 3);
            return None;
        };
        if self.is_bored() || self.chance(self.skill.zeal) {
            if plan.shot {
                self.mood.reload = self.between(50, 200);
            }
            return Some(self.start(plan.script));
        }
        self.mood.wait = self.pause();
        None
    }

    fn hold(&mut self, world: &World) -> Input {
        let me = &world.state.fighters[world.me];
        let Some(victim) = world.state.fighters.get(usize::from(me.partner)) else { return Input::default() };
        let pummels = match self.mood.pummels {
            Some(n) => n,
            None => self.rng.below(2 + (victim.percent / 45.0) as u32) as u8,
        };
        self.mood.pummels = Some(pummels);
        if me.frame < u16::from(self.skill.pace.0) / 2 {
            return Input::default();
        }
        if pummels > 0 {
            if me.input.holds(ATTACK) {
                return Input::default();
            }
            self.mood.pummels = Some(pummels - 1);
            return Input::new(Vec2::ZERO, ATTACK);
        }
        Input::new(self.best_throw(world, me, victim), 0)
    }

    fn best_throw(&mut self, world: &World, me: &Fighter, victim: &Fighter) -> Vec2 {
        let def = &world.data.fighters[usize::from(me.def)];
        let throws = [
            (Slot::ThrowForward, vec2(PUSH * me.facing, 0.0)),
            (Slot::ThrowBack, vec2(-PUSH * me.facing, 0.0)),
            (Slot::ThrowUp, vec2(0.0, 0.69)),
            (Slot::ThrowDown, vec2(0.0, -PUSH)),
        ];
        let mut best = (f32::MIN, throws[0].1);
        for (slot, stick) in throws {
            let Some(mv) = def.moves.get(slot as usize) else { continue };
            let Some(hitbox) = mv.hitboxes.first() else { continue };
            let direction = if hitbox.hit.direction == sim::data::Direction::Backward { -me.facing } else { me.facing };
            let blow = Blow { hit: &hitbox.hit, mv: slot as u8, direction, scale: 1.0 };
            let mut airborne = *victim;
            airborne.floor = NONE;
            let (damage, flight) = attack::launch(world, me, &airborne, victim.pos, &blow);
            let lag = f32::from(mv.total.saturating_sub(hitbox.frames.0));
            let near_edge = flight.to.x * sign(flight.to.x) - main_edge(world);
            let score = damage
                + if flight.kills { 50.0 } else { 0.0 }
                + if near_edge > 0.0 { 5.0 } else { 0.0 }
                + ((f32::from(flight.hitstun) - lag) * 0.3).clamp(-6.0, 6.0)
                + self.rng.below(1 + self.skill.doubt as u32 * 2) as f32;
            if score > best.0 {
                best = (score, stick);
            }
        }
        best.1
    }

    // ------------------------------------------------------------ defending

    /// Guesses that an opponent coming closer is about to attack. Fast moves cannot be seen coming.
    fn expects_attack(&mut self, me: &Fighter, foe: &Foe) -> bool {
        // An aerial in progress may still drift into me, whatever its path says.
        let diving = foe.now.action == Action::Move && !foe.now.grounded();
        let ready = foe.free_at <= 3 || diving;
        if self.mood.alarm > 0 || !me.grounded() || me.action == Action::Dash || !ready || me.shield < WORN + 5.0 {
            return false;
        }
        let gap = me.pos - foe.now.pos;
        let closing = foe.now.vel.x * sign(gap.x);
        let reach = self.arsenals[foe.id].poke + 5.0;
        // Coming in, or already there and facing me.
        let charging = closing >= 0.5 && gap.x.abs() < reach + closing * 10.0;
        let looming = gap.x.abs() < reach && foe.now.facing == sign(gap.x);
        if gap.y.abs() > 26.0 || !(charging || looming) {
            return false;
        }
        self.mood.alarm = 24;
        // Only good players guess, and a charge says more than a stare.
        let sense = self.skill.guard.saturating_sub(45);
        let odds = if charging { (f32::from(sense) * 1.5) as u8 } else { (f32::from(sense) * 0.5) as u8 };
        self.chance(odds)
    }

    /// Decides once per attack.
    fn judge(&mut self, me: &Fighter, threat: &Threat) -> Answer {
        if let Some((serial, answer)) = self.mood.judged
            && serial == threat.serial
        {
            return answer;
        }
        let answer = if !self.chance(self.skill.guard) {
            Answer::Ignore
        } else if !me.grounded() {
            if !me.air_dodged && self.chance(45) { Answer::Dodge } else { Answer::Ignore }
        } else if threat.grab {
            if self.chance(50) { Answer::Leap } else { Answer::Dodge }
        } else if me.shield < WORN {
            if self.chance(50) { Answer::Roll } else { Answer::Leap }
        } else if threat.at >= 4 && self.chance(self.skill.parry) {
            Answer::Parry
        } else {
            match self.rng.below(100) {
                0..62 => Answer::Block,
                62..76 => Answer::Dodge,
                76..88 => Answer::Roll,
                _ => Answer::Leap,
            }
        };
        self.mood.judged = Some((threat.serial, answer));
        answer
    }

    fn respond(&mut self, world: &World, me: &Fighter, foe: &Foe, threat: &Threat, answer: Answer) -> Option<Input> {
        if answer == Answer::Ignore {
            return None;
        }
        let new = Script::new();
        if !me.grounded() {
            // Intangible from its third frame.
            return (answer == Answer::Dodge && !me.air_dodged && (2..=12).contains(&threat.at))
                .then(|| self.start(new.then(Vec2::ZERO, SHIELD, 1)));
        }
        if threat.at > 11 {
            return Some(Input::default());
        }
        let away = self.way_out(world, me, foe);
        let answer = match answer {
            // No shield out of a dash.
            _ if me.action == Action::Dash => Answer::Leap,
            Answer::Dodge if threat.at < 4 => Answer::Block,
            Answer::Dodge if threat.at > 9 => return Some(Input::default()),
            other => other,
        };
        Some(match answer {
            Answer::Dodge => self.start(new.then(vec2(0.0, -1.0), SHIELD, 3)),
            Answer::Roll => {
                let loose = if me.input.stick.x * away >= 0.2 { 1 } else { 0 };
                self.start(new.then(Vec2::ZERO, SHIELD, loose).then(vec2(away, 0.0), SHIELD, 3))
            }
            Answer::Leap => self.start(new.then(vec2(away * PUSH, 0.0), JUMP, 5).drifting(away)),
            _ => {
                self.mood.guard_left = threat.until + 2;
                Input::new(Vec2::ZERO, SHIELD)
            }
        })
    }

    /// Side to flee to: away from the opponent, unless that leads off the stage.
    fn way_out(&self, world: &World, me: &Fighter, foe: &Foe) -> f32 {
        let dx = me.pos.x - foe.now.pos.x;
        let away = if dx == 0.0 { -me.facing } else { sign(dx) };
        let room = main_edge(world) - me.pos.x * away;
        if room < 38.0 { -away } else { away }
    }

    fn behind_shield(
        &mut self,
        world: &World,
        lab: &mut Lab,
        me: &Fighter,
        foe: &Foe,
        threat: Option<Threat>,
    ) -> Input {
        let hold = Input::new(Vec2::ZERO, SHIELD);
        if lag_left(me).is_none_or(|left| left > BUFFERED) {
            return hold;
        }
        let answer = threat.map_or(Answer::Ignore, |t| self.judge(me, &t));
        let near = threat.filter(|t| t.at <= 14 && answer != Answer::Ignore);
        if let Some(threat) = near {
            self.mood.guard_left = self.mood.guard_left.max(threat.until + 2);
            // The window is the first five frames of the drop.
            if answer == Answer::Parry && threat.at <= 4 && me.frame >= 3 && !threat.grab {
                return Input::default();
            }
        }
        if let Some(input) = self.strike(world, lab, me, foe, near) {
            return input;
        }
        let grabbed = near.is_some_and(|t| t.grab);
        if (self.mood.guard_left > 0 && me.shield > WORN && !grabbed) || me.frame < 3 {
            return hold;
        }
        let away = self.way_out(world, me, foe);
        let flat = me.input.stick.x.abs() < 0.2;
        match self.rng.below(100) {
            _ if grabbed => self.start(Script::new().then(vec2(away * PUSH, 0.0), JUMP, 5).drifting(away)),
            0..15 if flat => self.start(Script::new().then(vec2(away, 0.0), SHIELD, 3)),
            15..30 => self.start(Script::new().then(vec2(away * PUSH, 0.0), JUMP, 4).drifting(away)),
            _ => Input::default(),
        }
    }

    // ------------------------------------------------------------ beyond the edge

    fn judge_outing(&mut self, world: &World, foe: &Foe) {
        if !is_offstage(world.stage, &foe.now) {
            self.mood.outing = None;
        } else if self.mood.outing.is_none() {
            self.mood.outing = Some(self.chance(self.skill.edge_guard));
        }
    }

    fn come_back(&mut self, world: &World, lab: &mut Lab) -> Input {
        let way = self.mood.way_back.get_or_insert_default();
        way.drive(world, lab, &mut self.rng, self.skill.routes)
    }

    fn outside(&mut self, world: &World, lab: &mut Lab, me: &Fighter, foe: &Foe) -> Input {
        let hunting = self.mood.outing == Some(true) && self.mood.way_back.is_none() && lag_left(me) == Some(0);
        if !hunting || !recover::can_return(world, lab, me) {
            return self.come_back(world, lab);
        }
        if let Some(input) = self.strike(world, lab, me, foe, None) {
            return input;
        }
        let target = foe.at(12).body.center();
        let passed = (target.x - me.pos.x) * sign(me.pos.x) < -4.0;
        if passed || target.y < me.pos.y - 45.0 {
            return self.come_back(world, lab);
        }
        Input::new(vec2(sign(target.x - me.pos.x), 0.0), 0)
    }

    fn hang(&mut self, world: &World) -> Input {
        let me = &world.state.fighters[world.me];
        // A stick pushed before the hang began does nothing until it goes back to the centre.
        if !self.has_waited(2, u16::from(self.skill.pace.1) + 14) || me.input.stick != Vec2::ZERO {
            return Input::default();
        }
        let watched = self.memory.recall()[..world.state.players()]
            .iter()
            .enumerate()
            .any(|(id, f)| id != world.me && f.grounded() && (f.pos.x - me.pos.x).abs() < 34.0);
        let inward = vec2(me.facing * PUSH, 0.0);
        let odds = if watched { [15, 45, 75, 90] } else { [45, 65, 85, 90] };
        let roll = self.rng.below(100);
        if roll < odds[0] {
            Input::new(inward, 0)
        } else if roll < odds[1] {
            Input::new(Vec2::ZERO, SHIELD)
        } else if roll < odds[2] {
            self.start(Script::new().then(inward, JUMP, 2).drifting(me.facing))
        } else if roll < odds[3] || self.skill.edge_guard < 28 || me.ledge_grabs > 2 {
            Input::new(Vec2::ZERO, ATTACK)
        } else {
            // Lets go, then jumps back up.
            Input::new(-inward, 0)
        }
    }

    // ------------------------------------------------------------ waiting for the right time

    /// Counts down a wait drawn on the first call of each stay.
    fn has_waited(&mut self, low: u16, high: u16) -> bool {
        let left = match self.mood.patience {
            Some(left) => left,
            None => self.between(low, high),
        };
        self.mood.patience = Some(left.saturating_sub(1));
        left == 0
    }

    fn get_up(&mut self, world: &World) -> Input {
        self.mood.script = None;
        let me = &world.state.fighters[world.me];
        if !self.has_waited(1, u16::from(self.skill.pace.1)) {
            return Input::default();
        }
        let near = self.memory.recall()[..world.state.players()]
            .iter()
            .enumerate()
            .any(|(id, f)| id != world.me && f.is_present() && (f.pos - me.pos).length() < 20.0);
        match self.rng.below(100) {
            0..30 if near => Input::new(Vec2::ZERO, ATTACK),
            0..30 => Input::new(Vec2::ZERO, SHIELD),
            30..50 => Input::new(Vec2::ZERO, SHIELD),
            50..75 => Input::new(vec2(PUSH, 0.0), 0),
            _ => Input::new(vec2(-PUSH, 0.0), 0),
        }
    }

    fn leave_platform(&mut self, world: &World) -> Input {
        let me = &world.state.fighters[world.me];
        if !self.has_waited(8, 30 + u16::from(self.skill.pace.1)) {
            return Input::default();
        }
        let foe = &self.memory.recall()[self.mood.target];
        let side = if foe.is_present() { sign(foe.pos.x - me.pos.x) } else { me.facing };
        Input::new(vec2(if side == 0.0 { me.facing } else { side } * PUSH, 0.0), 0)
    }

    // ------------------------------------------------------------ moving around

    fn next_intent(&mut self, world: &World, me: &Fighter, foe: &Foe) -> (Intent, u16) {
        let gap = (foe.now.pos.x - me.pos.x).abs();
        self.mood.refuge = me.pos.x + self.way_out(world, me, foe) * 40.0;
        if foe.now.invincible > 20 || foe.now.action.is_respawning() {
            return (if gap < 45.0 { Intent::Retreat } else { Intent::Wait }, 20);
        }
        if foe.free_at > 8 && self.chance(self.skill.chase) {
            return (Intent::Approach, foe.free_at.min(30));
        }
        if self.is_bored() {
            return (Intent::Approach, 40);
        }
        // Slow players also take longer to make up their mind.
        let slack = self.pause() / 2;
        let shoots = self.arsenals[world.me].shot.is_some() && gap > 45.0 && self.can_shoot();
        let reach = self.arsenals[foe.id].poke;
        self.mood.rush = self.chance(if gap > 60.0 { 45 } else { 25 });
        let level = u32::from(self.level);
        // Wait, approach, space, retreat, guard, hop, shoot.
        let weights = [
            40 - level * 2,
            26 + level,
            if gap < 70.0 { 14 + level } else { 4 },
            if gap < reach + 12.0 { 9 } else { 0 },
            if gap < reach + 8.0 { 6 + (f32::from(self.skill.guard) / 4.0) as u32 } else { 0 },
            if gap < 55.0 { 10 } else { 3 },
            if shoots { 16 } else { 0 },
        ];
        let intents = [
            (Intent::Wait, self.between(12, 34) + slack),
            (Intent::Approach, self.between(24, 44) + slack),
            (Intent::Space, self.between(20, 44) + slack),
            (Intent::Retreat, self.between(14, 22)),
            (Intent::Guard, self.between(8, 20) + slack),
            (Intent::Hop, 10),
            (Intent::Shoot, 14),
        ];
        let mut roll = self.rng.below(weights.iter().sum());
        for (intent, weight) in intents.into_iter().zip(weights) {
            if roll < weight {
                return intent;
            }
            roll -= weight;
        }
        intents[0]
    }

    fn roam(&mut self, world: &World, me: &Fighter, foe: &Foe) -> Input {
        let stage = world.stage;
        let body = foe.at(8).body.center();
        let dx = body.x - me.pos.x;
        let side = if dx == 0.0 { me.facing } else { sign(dx) };
        let edge = main_edge(world);

        if is_offstage(stage, &foe.now) || foe.now.action.is_on_ledge() {
            return self.watch_the_edge(world, me, foe);
        }
        if self.mood.intent_left == 0 {
            (self.mood.intent, self.mood.intent_left) = self.next_intent(world, me, foe);
        }
        let poke = self.arsenals[world.me].poke;
        let climb = foe.now.pos.y - me.pos.y;
        let other_floor = foe.now.grounded() && climb.abs() > STOREY;
        match self.mood.intent {
            Intent::Approach | Intent::Hop if other_floor => self.change_floor(world, me, foe, climb),
            Intent::Approach => {
                let goal = body.x - side * poke * 0.6;
                if dx.abs() < poke * 0.7 {
                    // Arrived: stands its ground until the next decision.
                    self.mood.intent = Intent::Wait;
                    self.mood.intent_left = self.mood.intent_left.min(12);
                    return self.face(me, side);
                }
                let hurry = self.mood.rush || foe.free_at > 8 || self.is_bored();
                Input::new(head_for(stage, me, goal, hurry && dx.abs() > 34.0), 0)
            }
            Intent::Space => {
                let reach = self.arsenals[foe.id].poke + 9.0;
                let goal = body.x - side * reach;
                // Never backs into the edge.
                let goal = goal.clamp(-edge + 14.0, edge - 14.0);
                if (goal - me.pos.x).abs() < 4.0 {
                    return self.face(me, side);
                }
                // Walking keeps every answer open. Only someone caught too close runs.
                let caught = dx.abs() < reach - 12.0;
                Input::new(head_for(stage, me, goal, self.level >= 5 && caught), 0)
            }
            Intent::Retreat => {
                if (self.mood.refuge - me.pos.x).abs() < 6.0 {
                    return self.face(me, side);
                }
                Input::new(head_for(stage, me, self.mood.refuge, true), 0)
            }
            Intent::Guard => {
                self.mood.guard_left = self.mood.intent_left;
                self.mood.intent_left = 0;
                Input::new(Vec2::ZERO, SHIELD)
            }
            Intent::Hop => {
                self.mood.intent_left = 0;
                let high = self.chance(30);
                let toward = if self.chance(70) { side } else { self.way_out(world, me, foe) };
                self.start(
                    Script::new().then(vec2(toward * PUSH, 0.0), JUMP, if high { 5 } else { 1 }).drifting(toward),
                )
            }
            Intent::Shoot => self.shoot(world, me, side),
            Intent::Wait => self.face(me, side),
        }
    }

    /// Turns toward the opponent and stands still.
    fn face(&self, me: &Fighter, side: f32) -> Input {
        let turned = me.facing == side || matches!(me.action, Action::Turn | Action::Dash | Action::Run);
        if turned { Input::default() } else { Input::new(vec2(side * 0.5, 0.0), 0) }
    }

    fn shoot(&mut self, world: &World, me: &Fighter, side: f32) -> Input {
        self.mood.intent_left = 0;
        let Some(slot) = self.arsenals[world.me].shot else { return Input::default() };
        if me.facing != side && slot != Slot::SpecialSide {
            self.mood.intent_left = 3;
            return Input::new(vec2(side * 0.5, 0.0), 0);
        }
        let stick = match slot {
            Slot::SpecialSide => vec2(side * PUSH, 0.0),
            Slot::SpecialDown => vec2(0.0, -PUSH),
            _ => Vec2::ZERO,
        };
        self.mood.reload = self.between(50, 200);
        self.start(Script::new().then(stick, SPECIAL, 1))
    }

    fn change_floor(&mut self, world: &World, me: &Fighter, foe: &Foe, climb: f32) -> Input {
        let dx = foe.now.pos.x - me.pos.x;
        let soft = floor_of(world.stage, me).is_some_and(|f| f.soft);
        if climb < 0.0 {
            if soft && dx.abs() < 30.0 {
                // Dropping needs a flick from the centre.
                let ready = me.input.stick.y.abs() < 0.2 && me.action != Action::Crouch;
                return Input::new(if ready { vec2(0.0, -1.0) } else { Vec2::ZERO }, 0);
            }
            return Input::new(head_for(world.stage, me, foe.now.pos.x, true), 0);
        }
        if dx.abs() > 26.0 {
            return Input::new(head_for(world.stage, me, foe.now.pos.x - sign(dx) * 14.0, true), 0);
        }
        self.start(Script::new().then(vec2(dx * 0.02, 0.0), JUMP, 6).drifting((dx * 0.05).clamp(-1.0, 1.0)))
    }

    /// The opponent is beyond the edge or hanging from it.
    fn watch_the_edge(&mut self, world: &World, me: &Fighter, foe: &Foe) -> Input {
        let edge = main_edge(world);
        let out = sign(foe.now.pos.x);
        let hanging = foe.now.action.is_on_ledge();
        let keen = self.mood.outing == Some(true);
        let from_edge = edge - me.pos.x * out;
        let distance = (foe.now.pos.x - me.pos.x).abs();
        let depth = foe.at(14).body.center().y;
        let reachable = distance < 75.0 && depth > -45.0 && depth < 50.0;
        if keen && !hanging && from_edge < 16.0 && reachable && self.skill.edge_guard >= 40 {
            let hold = if depth > 12.0 { 5 } else { 1 };
            return self.start(Script::new().then(vec2(out * PUSH, 0.0), JUMP, hold).drifting(out));
        }
        let room = if hanging {
            self.arsenals[world.me].poke + 6.0
        } else if keen {
            7.0
        } else {
            30.0
        };
        let goal = out * (edge - room);
        if (goal - me.pos.x).abs() < 5.0 {
            return self.face(me, out);
        }
        Input::new(head_for(world.stage, me, goal, self.level >= 3), 0)
    }

    /// In the air above the stage, free to act.
    fn glide(&mut self, world: &World, me: &Fighter, foe: &Foe) -> Input {
        let to_stage = inward(world, me);
        let body = foe.at(10).body.center();
        let dx = body.x - me.pos.x;
        let climb = body.y - me.pos.y;
        let low = height(world, me) < 14.0;
        if me.action == Action::Tumble && low && me.vel.y < 0.0 && self.chance(self.skill.tech) {
            // Anything beats landing on the back.
            let button = if me.jumps_left > 0 { JUMP } else { ATTACK };
            if !me.input.holds(button) {
                return Input::new(vec2(to_stage, 0.0), button);
            }
        }
        let bold = matches!(self.mood.intent, Intent::Approach | Intent::Hop) || self.is_bored();
        let foe_grounded_above = foe.now.grounded() && climb > STOREY;
        if bold && foe_grounded_above && me.jumps_left > 0 && me.vel.y < 0.3 && dx.abs() < 24.0 && !me.input.holds(JUMP)
        {
            return Input::new(vec2(sign(dx), 0.0), JUMP);
        }
        let x = if to_stage != 0.0 {
            to_stage
        } else if bold || foe.free_at > 10 {
            (dx * 0.1).clamp(-1.0, 1.0)
        } else {
            // Comes down beside the opponent rather than on top of it.
            -sign(dx) * if dx.abs() < 40.0 { 1.0 } else { 0.0 }
        };
        let quick = self.level >= 4 && me.vel.y <= 0.0 && !me.fast_fall && !low && climb < 4.0;
        if quick && me.input.stick.y > -0.2 && self.chance(12) {
            return Input::new(vec2(x * 0.5, -1.0), 0);
        }
        Input::new(vec2(x, 0.0), 0)
    }
}

/// Half width of the solid ground.
fn main_edge(world: &World) -> f32 {
    world.stage.floors.iter().filter(|f| !f.soft).map(|f| f.x1.max(-f.x0)).fold(0.0, f32::max)
}

/// Stick that keeps an airborne fighter above the stage, or zero when it is well inside.
fn inward(world: &World, me: &Fighter) -> f32 {
    let room = main_edge(world) - (me.pos.x + me.vel.x * 14.0).abs();
    if room < 8.0 { -sign(me.pos.x) } else { 0.0 }
}

/// Distance to the ground below.
fn height(world: &World, me: &Fighter) -> f32 {
    let below = world.stage.floors.iter().filter(|f| me.pos.x > f.x0 && me.pos.x < f.x1 && f.y <= me.pos.y);
    below.map(|f| me.pos.y - f.y).fold(f32::MAX, f32::min)
}
