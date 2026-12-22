//! Presents a match: interpolation, camera, effects, damage plates and the training overlay.
//!
//! [`View`] copies the match state after each tick and draws any moment between the last two. It never writes to
//! the state it is given, and allocates nothing once it is built.

mod actor;
mod camera;
mod effects;
mod fall;
mod hud;
mod label;
mod math;
mod meter;
mod overlay;
mod paint;
mod parts;
mod props;
mod react;
mod strike;
mod world;

pub use meter::{CELLS, Cell, Meter, MoveCount};
pub use overlay::Overlay;

use actor::{Actor, Moment};
use camera::{Camera, Subject};
use content::Content;
use draw::{DrawList, Pigment};
use effects::Effects;
use fall::Fall;
use hud::Hud;
use math::*;
use paint::Brush;
use parts::Parts;
use rig::PAINT_PER_UNIT;
use sim::{Action, Event, MAX_FIGHTERS, MatchState};

/// Longest time one frame advances the effects by, in seconds.
const LONGEST_FRAME: f32 = 0.1;

/// How a player appears, beyond the fighter itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerLook {
    /// Index into the fighter's palettes.
    pub palette: u8,
    /// Written over the fighter: "P1", "CPU 5".
    pub tag: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// Strength of the screen shake: 1 as designed, 0 for none.
    pub shake: f32,
    /// Turns the picture to its negative on a hit that will KO. Off for players sensitive to flashes.
    pub flash: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options { shake: 1.0, flash: true }
    }
}

/// One match on screen.
#[derive(Debug)]
pub struct View {
    pub options: Options,
    parts: Parts,
    brush: Brush,
    effects: Effects,
    camera: Camera,
    hud: Hud,
    meter: Meter,
    actors: [Actor; MAX_FIGHTERS],
    /// Fighters whose new hitboxes are still to be marked.
    striking: [bool; MAX_FIGHTERS],
    /// Where a fighter is drawn to measure it.
    scratch: DrawList,
    falls: [Option<Fall>; MAX_FIGHTERS],
    tags: [String; MAX_FIGHTERS],
    pigments: [Pigment; 8],
    before: MatchState,
    now: MatchState,
    /// What the last frame showed.
    seen: draw::View,
    time: f32,
    /// Seconds left in negative.
    negative: f32,
}

impl View {
    /// Built while the match loads. `looks` follows the order of the fighters.
    pub fn new(content: &Content, state: &MatchState, looks: &[PlayerLook; MAX_FIGHTERS]) -> View {
        let mut pigments = draw::pigment::ALL.map(|(_, p)| p);
        pigments[usize::from(world::SCENERY)] = draw::pigment::CINNABAR;
        for (i, look) in looks.iter().enumerate() {
            let palettes = &content.fighters[usize::from(state.fighters[i].def)].palettes;
            if let Some(palette) = palettes.get(usize::from(look.palette)) {
                pigments[i] = palette.pigment;
            }
        }
        View {
            options: Options::default(),
            parts: Parts::find(&content.atlas),
            brush: Brush::new(),
            effects: Effects::new(),
            camera: Camera::new(content.game.stages[usize::from(state.stage)].camera),
            hud: Hud::new(content, state),
            meter: Meter::default(),
            actors: std::array::from_fn(|i| {
                let f = &state.fighters[i];
                Actor::new(i as u8, &content.fighters[usize::from(f.def)], &content.atlas, f)
            }),
            striking: [false; MAX_FIGHTERS],
            scratch: DrawList::new(),
            falls: [None; MAX_FIGHTERS],
            tags: std::array::from_fn(|i| looks[i].tag.clone()),
            pigments,
            before: *state,
            now: *state,
            seen: draw::View { center: [0.0, -700.0], zoom: 0.5, size: [2560.0, 1440.0], time: 0.0 },
            time: 0.0,
            negative: 0.0,
        }
    }

    /// Call after every simulation tick, with the events of that tick. After a rollback, only for the newest one.
    pub fn tick(&mut self, content: &Content, state: &MatchState, events: &[Event]) {
        if state.tick != self.now.tick.wrapping_add(1) {
            self.reset(state);
        }
        self.before = std::mem::replace(&mut self.now, *state);
        self.striking = std::array::from_fn(|i| strike::advanced(&self.before.fighters[i], &state.fighters[i]));
        for event in events {
            self.react(content, event);
        }
        for (actor, (before, now)) in self.actors.iter_mut().zip(self.before.fighters.iter().zip(&self.now.fighters)) {
            if now.fast_fall && !before.fast_fall {
                actor.fast_fall();
            }
        }
        self.hud.tick(state, events);
        self.meter.tick(&content.game, state, events);
    }

    /// Jumps to another moment: training reset, replay seek. The camera glides there, all effects go.
    pub fn reset(&mut self, state: &MatchState) {
        self.before = *state;
        self.now = *state;
        self.effects.clear();
        for actor in &mut self.actors {
            actor.reset(&mut self.effects);
        }
        self.falls = [None; MAX_FIGHTERS];
        self.negative = 0.0;
        self.hud.reset(state);
        self.meter = Meter::default();
    }

    /// Frame data of the running match, for training mode.
    pub fn meter(&self) -> &Meter {
        &self.meter
    }

    /// Paints the moment `alpha` (0 to 1) between the last two ticks. `dt` is the real time since the last frame, 0
    /// while paused. `size` is in pixels. More can be drawn on top through `list.view()`.
    pub fn frame(
        &mut self,
        content: &Content,
        alpha: f32,
        dt: f32,
        size: [f32; 2],
        overlay: &Overlay,
        list: &mut DrawList,
    ) {
        let size = size.map(|s| s.max(1.0));
        let alpha = if alpha.is_finite() { alpha.clamp(0.0, 1.0) } else { 1.0 };
        let dt = if dt.is_finite() { dt.clamp(0.0, LONGEST_FRAME) } else { 0.0 };
        self.advance(content, alpha, dt, size);
        list.begin(self.seen);
        list.pigments = self.pigments;
        list.negative = if self.negative > 0.0 && self.options.flash { 1.0 } else { 0.0 };
        self.paint_match(content, alpha, overlay, list);
    }

    fn advance(&mut self, content: &Content, alpha: f32, dt: f32, size: P2) {
        self.time += dt;
        self.negative = (self.negative - dt).max(0.0);
        let stage = &content.game.stages[usize::from(self.now.stage)];
        let lowest = -stage.blast.bottom * PAINT_PER_UNIT;
        self.effects.step(&stage.floors, lowest, dt);
        for (i, actor) in self.actors.iter_mut().enumerate() {
            let moment = Moment {
                content,
                floors: &stage.floors,
                before: &self.before.fighters[i],
                now: &self.now.fighters[i],
                tick: self.now.tick,
                alpha,
                dt,
            };
            actor.step(&moment, &mut self.effects);
        }

        for i in 0..MAX_FIGHTERS {
            if std::mem::take(&mut self.striking[i]) {
                self.show_strikes(content, i);
            }
        }

        let mut subjects = [Subject::default(); MAX_FIGHTERS];
        let mut count = 0;
        for (actor, f) in self.actors.iter().zip(&self.now.fighters) {
            if f.is_present() {
                // A hit already tells where its victim will fly.
                let speed = if f.hitlag > 0 { f.launch } else { f.vel + f.launch };
                let velocity = paint(speed).map(|v| v * sim::TICKS_PER_SECOND as f32);
                subjects[count] = Subject { at: actor.at, velocity, reach: actor.reach, height: actor.height };
                count += 1;
            }
        }
        self.camera.step(&subjects[..count], size, dt);
        self.step_falls(content, alpha, dt);
        self.hud.step(dt);
        self.seen = self.camera.shot(self.options.shake).view(size, self.time);
    }

    fn paint_match(&mut self, content: &Content, alpha: f32, overlay: &Overlay, list: &mut DrawList) {
        let atlas = &content.atlas;
        let stage = usize::from(self.now.stage);
        world::draw_distance(list, atlas, &content.stages[stage]);
        self.draw_star_falls(content, list);
        self.effects.draw_washes(list);
        world::draw_ground(list, atlas, &content.stages[stage]);
        self.effects.draw_behind(list, atlas, &self.parts, &mut self.brush);
        self.draw_respawn_platforms(content, list);
        self.draw_shields(content, list);
        for i in self.painting_order() {
            if self.actors[i].visible {
                self.actors[i].draw(list, content, &self.now.fighters[i], self.time);
            }
        }
        self.draw_shots(content, alpha, list);
        self.effects.draw_front(list, atlas, &self.parts, &mut self.brush);
        for actor in &self.actors {
            actor.draw_glint(list);
        }
        if !overlay.no_hud {
            self.draw_tags(content, overlay.frames, list);
            self.draw_bubbles(content, list);
        }
        self.draw_screen_falls(content, list);
        self.draw_overlay(content, overlay, list);
        if !overlay.no_hud {
            self.hud.draw(list, content, &self.now, &self.parts, &mut self.brush);
        }
    }

    /// Held fighters at the back and attackers in front, so the move that matters is never covered.
    fn painting_order(&self) -> [usize; MAX_FIGHTERS] {
        let mut order = std::array::from_fn(|i| i);
        order.sort_unstable_by_key(|&i| {
            let rank = match self.now.fighters[i].action {
                Action::Grabbed => 0,
                Action::Move => 2,
                _ => 1,
            };
            (rank, i)
        });
        order
    }

    fn draw_overlay(&self, content: &Content, overlay: &Overlay, list: &mut DrawList) {
        let (data, stage) = (&content.game, usize::from(self.now.stage));
        if overlay.ledges {
            overlay::draw_ledges(list, data, stage);
        }
        for (actor, f) in self.actors.iter().zip(&self.now.fighters).filter(|(_, f)| f.is_present()) {
            overlay::draw_boxes(list, data, f, actor.at, overlay);
            if overlay.trajectory {
                overlay::draw_trajectory(list, data, stage, f);
            }
        }
        if overlay.hitboxes {
            overlay::draw_projectile_boxes(list, data, &self.now);
        }
        if overlay.frames {
            overlay::draw_meter(list, &content.atlas, &self.meter, self.now.players());
        }
        if overlay.inputs {
            overlay::draw_inputs(list, &content.atlas, &self.now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::events::Events;
    use sim::input::button;
    use sim::math::closest_on_segment;
    use sim::{Entrant, Fighter, Input, MatchSetup, Rules, vec2};
    use std::path::Path;

    const SIZE: P2 = [2560.0, 1440.0];

    fn load() -> Content {
        content::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).expect("the game data loads")
    }

    fn start(content: &Content, stage: u8, fighters: &[u8], rules: Rules) -> MatchState {
        let mut entrants = [None; MAX_FIGHTERS];
        for (slot, &fighter) in entrants.iter_mut().zip(fighters) {
            *slot = Some(Entrant { fighter, ..Entrant::default() });
        }
        sim::new_match(&content.game, &MatchSetup { stage, rules, entrants, seed: 3 })
    }

    /// Box around everything painted for one fighter: left, top, right, bottom.
    fn silhouette(view: &View, content: &Content, i: usize, list: &mut DrawList) -> [f32; 4] {
        list.begin(draw::View::default());
        view.actors[i].draw(list, content, &view.now.fighters[i], view.time);
        list.vertices().iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, v| {
            [b[0].min(v.pos[0]), b[1].min(v.pos[1]), b[2].max(v.pos[0]), b[3].max(v.pos[1])]
        })
    }

    #[test]
    fn nobody_inside_the_camera_bounds_is_cropped() {
        let content = load();
        let (mut list, mut probe, mut events) = (DrawList::new(), DrawList::new(), Events::default());
        for (stage, size) in [(0, SIZE), (1, [3440.0, 1440.0]), (0, [1280.0, 960.0])] {
            let rules = Rules { stocks: 9, ..Rules::default() };
            let mut state = start(&content, stage, &[0, 1, 0, 1], rules);
            let mut players: [ai::Cpu; 4] = std::array::from_fn(|i| ai::Cpu::new(9, i as u64 + 11));
            let mut view = View::new(&content, &state, &Default::default());
            let bounds = content.game.stages[usize::from(stage)].camera;
            let (from, to) = (paint(vec2(bounds.left, bounds.top)), paint(vec2(bounds.right, bounds.bottom)));
            let (mut inside, mut cropped, mut worst) = (0, 0, 0.0_f32);
            for _ in 0..3000 {
                let held = std::array::from_fn(|i| players[i].think(&content.game, &state, i as u8));
                events.clear();
                sim::step(&content.game, &mut state, &held, &mut events);
                view.tick(&content, &state, events.as_slice());
                view.frame(&content, 1.0, 1.0 / 60.0, size, &Overlay::default(), &mut list);
                // The shake is meant to move the picture.
                let shot = view.camera.shot(0.0).view(size, 0.0);
                let half = shot.half_extent();
                for i in 0..4 {
                    if !view.actors[i].visible {
                        continue;
                    }
                    let b = silhouette(&view, &content, i, &mut probe);
                    if b[0] < from[0] || b[1] < from[1] || b[2] > to[0] || b[3] > to[1] {
                        continue;
                    }
                    inside += 1;
                    let past = [
                        shot.center[0] - half[0] - b[0],
                        shot.center[1] - half[1] - b[1],
                        b[2] - shot.center[0] - half[0],
                        b[3] - shot.center[1] - half[1],
                    ];
                    let past = past.into_iter().fold(0.0, f32::max) / PAINT_PER_UNIT;
                    cropped += u32::from(past > 0.5);
                    worst = worst.max(past);
                }
            }
            let share = cropped as f32 / inside as f32;
            println!("stage {stage} {size:?}: {cropped} of {inside} cropped, {worst} units at worst");
            assert!(share < 0.003, "stage {stage} {size:?}: {:.2}% cropped, {worst} units at worst", share * 100.0);
        }
    }

    /// Plays one action from standing, straight from its data, and calls `look` on every frame drawn.
    fn act(content: &Content, fighter: u8, turned: bool, wanted: Fighter, mut look: impl FnMut(&View, &Fighter)) {
        let rules = Rules { training: true, ..Rules::default() };
        let mut state = start(content, 0, &[fighter, 0], rules);
        state.phase = sim::Phase::Fight;
        state.fighters[1].pos = vec2(70.0, 0.0);
        let f = &mut state.fighters[0];
        (f.action, f.floor, f.pos, f.facing) = (Action::Idle, 0, vec2(0.0, 0.0), 1.0);
        let mut view = View::new(content, &state, &Default::default());
        let mut show = |state: &MatchState, look: &mut dyn FnMut(&View, &Fighter)| {
            view.tick(content, state, &[]);
            for alpha in [0.5, 1.0] {
                view.advance(content, alpha, 1.0 / 120.0, SIZE);
                look(&view, &state.fighters[0]);
            }
        };
        for _ in 0..5 {
            state.tick += 1;
            state.fighters[0].frame += 1;
            show(&state, &mut |_, _| {});
        }
        let def = &content.game.fighters[usize::from(fighter)];
        let f = &mut state.fighters[0];
        (f.action, f.mv, f.floor, f.tumble) = (wanted.action, wanted.mv, wanted.floor, wanted.tumble);
        f.action_serial += 1;
        f.facing = if turned { -1.0 } else { 1.0 };
        f.length = match def.moves.get(usize::from(f.mv)) {
            Some(mv) => mv.total,
            None => def.animations[sim::pose::pose(f, def).anim].frames.max(2),
        };
        for frame in 1..=f.length {
            state.tick += 1;
            state.fighters[0].frame = frame;
            show(&state, &mut look);
        }
    }

    /// Every action a fighter can be seen in, and every move it has.
    fn everything(content: &Content, fighter: u8) -> Vec<(String, Fighter)> {
        use Action::*;
        let ground = [
            Idle,
            Walk,
            Dash,
            Run,
            RunStop,
            RunTurn,
            Turn,
            Crouch,
            JumpSquat,
            Land,
            GrabHold,
            Rebound,
            Shield,
            ShieldStun,
            ShieldDrop,
            SpotDodge,
            RollForward,
            RollBack,
            Hitstun,
            Bounce,
            Lying,
            JabLock,
            GetupStand,
            GetupRoll,
            TechPlace,
            TechRoll,
            Trip,
            Grabbed,
            GrabRelease,
            BreakStand,
            Dizzy,
            Taunt,
        ];
        let air = [
            Air,
            AirJump,
            PlatformDrop,
            WallJump,
            Helpless,
            AirDodge,
            Hitstun,
            Tumble,
            TechWall,
            TechCeiling,
            BreakLaunch,
            LedgeSnap,
            LedgeHang,
            LedgeGetup,
            LedgeRoll,
            LedgeJump,
            LedgeTrumped,
            RespawnDescent,
            RespawnWait,
        ];
        let state = |action, mv, floor| Fighter { action, mv, floor, tumble: floor == sim::NONE, ..Fighter::default() };
        let mut all: Vec<_> = ground.iter().map(|&a| (format!("{a:?}"), state(a, sim::NONE, 0))).collect();
        all.extend(air.iter().map(|&a| (format!("{a:?} in the air"), state(a, sim::NONE, sim::NONE))));
        for (i, mv) in content.game.fighters[usize::from(fighter)].moves.iter().enumerate() {
            let floor = if mv.kind == sim::data::MoveKind::Aerial { sim::NONE } else { 0 };
            all.push((mv.name.clone(), state(Move, i as u8, floor)));
        }
        all
    }

    /// A turning body may be seen edge-on for an instant, and a stroke of ink may replace it for 3 ticks. Nothing else
    /// takes a fighter off the screen.
    #[test]
    fn a_fighter_in_play_is_always_drawn() {
        let content = load();
        let mut probe = DrawList::new();
        let mut missing = Vec::new();
        for fighter in 0..content.fighters.len() as u8 {
            for (name, wanted) in everything(&content, fighter) {
                for turned in [false, true] {
                    let (mut thin, mut longest) = (0, 0);
                    let (mut hidden, mut longest_hidden) = (0, 0);
                    act(&content, fighter, turned, wanted, |view, _| {
                        let actor = &view.actors[0];
                        let b = silhouette(view, &content, 0, &mut probe);
                        let seen = b[2] - b[0] >= actor.reach * 0.25 && b[3] - b[1] >= actor.height * 0.1;
                        let inked = view.effects.slips.iter().any(|s| s.slot == 0 && s.cut.is_none());
                        thin = if seen || inked { 0 } else { thin + 1 };
                        longest = longest.max(thin);
                        hidden = if seen { 0 } else { hidden + 1 };
                        longest_hidden = longest_hidden.max(hidden);
                    });
                    // One picture is half a tick here.
                    if longest > 1 || longest_hidden > 6 {
                        missing.push(format!(
                            "{fighter} {name}, turned {turned}: gone for {longest} pictures, {longest_hidden} with ink"
                        ));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "{missing:#?}");
    }

    #[test]
    fn a_fast_fall_glints_once() {
        let content = load();
        let mut state = start(&content, 0, &[0, 1], Rules { training: true, ..Rules::default() });
        let f = &mut state.fighters[0];
        (f.action, f.floor, f.pos) = (Action::Air, sim::NONE, vec2(0.0, 90.0));
        f.last_pos = f.pos;
        let mut view = View::new(&content, &state, &Default::default());
        let (mut list, mut events) = (DrawList::new(), Events::default());
        let mut seen = Vec::new();
        for tick in 0..40 {
            let stick = if tick >= 5 { vec2(0.0, -1.0) } else { vec2(0.0, 0.0) };
            let idle = Input::default();
            events.clear();
            sim::step(&content.game, &mut state, &[Input::new(stick, 0), idle, idle, idle], &mut events);
            view.tick(&content, &state, events.as_slice());
            view.frame(&content, 1.0, 1.0 / 60.0, SIZE, &Overlay::default(), &mut list);
            let glints = list.vertices().iter().filter(|v| v.tag[0] == draw::Mode::Glint as u8).count() / 4;
            assert!(glints <= 1);
            if glints == 1 {
                seen.push(tick);
            }
        }
        assert_eq!(seen, (5..5 + seen.len()).collect::<Vec<_>>(), "it starts with the fast fall and shows once");
        assert!((12..=15).contains(&seen.len()), "shown for {} ticks", seen.len());
    }

    /// On a hit both fighters freeze. The limb must freeze on its hitbox, not where it was a tick before.
    #[test]
    fn the_limb_freezes_on_the_hitbox() {
        let content = load();
        let rules = Rules { training: true, ..Rules::default() };
        for attacker in 0..content.fighters.len() as u8 {
            let mut state = start(&content, 0, &[attacker, 0], rules);
            for (f, x) in state.fighters.iter_mut().zip([-8.0, 6.0]) {
                f.pos = vec2(x, 0.0);
                f.last_pos = f.pos;
            }
            let mut view = View::new(&content, &state, &Default::default());
            let (mut list, mut events) = (DrawList::new(), Events::default());
            for tick in 0..90 {
                let held = if tick == 3 { Input::new(vec2(1.0, 0.0), button::ATTACK) } else { Input::default() };
                events.clear();
                sim::step(&content.game, &mut state, &[held, Input::default(), held, held], &mut events);
                view.tick(&content, &state, events.as_slice());
                for alpha in [0.4, 0.8] {
                    view.frame(&content, alpha, 1.0 / 120.0, SIZE, &Overlay::default(), &mut list);
                }
                if state.fighters[0].hitlag > 0 {
                    break;
                }
            }
            let f = &state.fighters[0];
            assert!(f.hitlag > 0, "fighter {attacker} hit nothing");
            let look = &content.fighters[usize::from(f.def)];
            let anim = sim::pose::pose(f, &content.game.fighters[usize::from(f.def)]).anim;
            let trail = &look.rig.clip_info(look.clips[anim]).trails[0];
            let at = view.actors[0].point(look, &trail.point).expect("the point exists");
            let at = vec2(at[0] / PAINT_PER_UNIT, -at[1] / PAINT_PER_UNIT);
            let gap = sim::combat::visible_hitboxes(&content.game, f)
                .map(|(_, c)| (closest_on_segment(at, c.a, c.b) - at).length() - c.r)
                .fold(f32::MAX, f32::min);
            assert!(gap < 1.0, "fighter {attacker}: the limb is {gap} units away from its hitbox");
        }
    }
}
