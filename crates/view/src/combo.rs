//! Counts true combos for training mode: hits in a row on a victim that had no way out in between, neither a tick to
//! act nor a surface to tech.

use sim::consts::{EARLY_AERIAL, EARLY_AIR_DODGE, TECH_MAX_SPEED_FLOOR, TECH_MAX_SPEED_WALL, TRIP_FRAMES};
use sim::{Action, Event, Fighter, MAX_FIGHTERS, MatchState};

/// The last combo a fighter took.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Combo {
    pub hits: u16,
    pub damage: f32,
    /// Who landed the last hit.
    pub attacker: u8,
    /// The victim still has no way out: another hit now belongs to the combo.
    pub running: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Combos([Combo; MAX_FIGHTERS]);

impl Combos {
    /// Indexed by victim.
    pub fn all(&self) -> &[Combo; MAX_FIGHTERS] {
        &self.0
    }

    pub fn tick(&mut self, before: &MatchState, state: &MatchState, events: &[Event]) {
        for (i, (combo, f)) in self.0.iter_mut().zip(&state.fighters).enumerate() {
            for event in events {
                match *event {
                    Event::Hit { attacker, victim, damage, .. } if usize::from(victim) == i && damage > 0.0 => {
                        if !combo.running {
                            *combo = Combo { running: true, ..Combo::default() };
                        }
                        combo.hits += 1;
                        combo.damage += damage;
                        combo.attacker = attacker;
                    }
                    Event::Bounced { fighter, .. } if usize::from(fighter) == i => {
                        combo.running &= !could_tech(&before.fighters[i], f);
                    }
                    _ => {}
                }
            }
            let stuck = is_stuck(f, combo.running);
            if stuck && !combo.running {
                // A grab opens a combo of its own.
                *combo = Combo::default();
            }
            combo.running = stuck;
        }
    }
}

/// The fighter cannot act on the next tick, whatever it presses. With `was` false it had a way out since the last hit,
/// and only a grab holds it again.
fn is_stuck(f: &Fighter, was: bool) -> bool {
    let lasts = f.hitlag > 0 || f.frame < f.length;
    match f.action {
        Action::Grabbed => true,
        Action::Hitstun => was && lasts && !can_escape(f),
        Action::Trip => was && (f.hitlag > 0 || f.frame < TRIP_FRAMES),
        // Landing does not end hitstun: the landing lasts as long.
        Action::JabLock | Action::Bounce | Action::Land => was && lasts,
        _ => false,
    }
}

/// Late in a long hitstun, an air dodge or an aerial gets out early.
fn can_escape(f: &Fighter) -> bool {
    let (next, speed) = (f.frame + 1, f.launch.length());
    let after = |(frames, slower): (u16, f32)| next > frames && speed < slower;
    f.hitlag == 0 && f.tumble && !f.grounded() && (after(EARLY_AERIAL) || after(EARLY_AIR_DODGE) && !f.air_dodged)
}

/// The fighter just bounced on a surface that a tech would have caught.
fn could_tech(before: &Fighter, now: &Fighter) -> bool {
    let speed = before.launch.length();
    let floor = now.action == Action::Bounce || before.launch.y < 0.0 && now.launch.y > 0.0;
    !before.untechable && if floor { speed <= TECH_MAX_SPEED_FLOOR } else { speed < TECH_MAX_SPEED_WALL }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ai::{Cpu, Drill, Dummy};
    use sim::events::Events;
    use sim::{Entrant, Input, MatchSetup, Phase, Rules, Vec2, vec2};
    use std::path::Path;

    fn training() -> (content::Content, MatchState) {
        let content = content::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).expect("the game data loads");
        let mut entrants = [None; MAX_FIGHTERS];
        entrants[..2].fill(Some(Entrant::default()));
        let rules = Rules { training: true, ..Rules::default() };
        let state = sim::new_match(&content.game, &MatchSetup { stage: 0, rules, entrants, seed: 3 });
        (content, state)
    }

    fn hit(damage: f32) -> Event {
        Event::Hit {
            attacker: 0,
            victim: 1,
            at: vec2(0.0, 0.0),
            damage,
            knockback: 50.0,
            angle: 45.0,
            effect: Default::default(),
            hitlag: 0,
            lethal: false,
            signed: false,
        }
    }

    fn victim(action: Action, frame: u16, length: u16) -> MatchState {
        let mut state = MatchState::default();
        state.fighters[1] = Fighter { action, frame, length, ..Fighter::default() };
        state
    }

    fn tick(combos: &mut Combos, state: &MatchState, events: &[Event]) {
        combos.tick(&MatchState::default(), state, events);
    }

    /// Hits, waits until `frame` of a hitstun of 20, then hits again.
    fn hits_after(frame: u16) -> u16 {
        let mut combos = Combos::default();
        tick(&mut combos, &victim(Action::Hitstun, 0, 20), &[hit(5.0)]);
        for i in 1..=frame {
            tick(&mut combos, &victim(Action::Hitstun, i, 20), &[]);
        }
        tick(&mut combos, &victim(Action::Hitstun, 0, 20), &[hit(5.0)]);
        combos.all()[1].hits
    }

    #[test]
    fn a_combo_is_true_to_the_exact_frame() {
        assert_eq!(hits_after(19), 2);
        // The victim acts on frame 21, the very tick of the second hit.
        assert_eq!(hits_after(20), 1);
    }

    #[test]
    fn a_landing_keeps_the_combo_only_out_of_hitstun() {
        let mut combos = Combos::default();
        tick(&mut combos, &victim(Action::Hitstun, 0, 20), &[hit(5.0)]);
        tick(&mut combos, &victim(Action::Land, 0, 12), &[]);
        tick(&mut combos, &victim(Action::Hitstun, 0, 20), &[hit(4.0)]);
        assert_eq!((combos.all()[1].hits, combos.all()[1].damage), (2, 9.0));
        tick(&mut combos, &victim(Action::Air, 1, 0), &[]);
        assert!(!combos.all()[1].running && combos.all()[1].hits == 2, "the last combo stays readable");
        tick(&mut combos, &victim(Action::Land, 0, 12), &[]);
        tick(&mut combos, &victim(Action::Hitstun, 0, 20), &[hit(4.0)]);
        assert_eq!(combos.all()[1].hits, 1);
    }

    #[test]
    fn a_grab_starts_over_and_its_throw_counts() {
        let mut combos = Combos::default();
        tick(&mut combos, &victim(Action::Hitstun, 0, 20), &[hit(5.0)]);
        tick(&mut combos, &victim(Action::Idle, 1, 0), &[]);
        tick(&mut combos, &victim(Action::Grabbed, 0, 0), &[]);
        assert_eq!(combos.all()[1].hits, 0);
        tick(&mut combos, &victim(Action::Grabbed, 9, 0), &[hit(1.0)]);
        tick(&mut combos, &victim(Action::Hitstun, 0, 20), &[hit(7.0)]);
        assert_eq!(combos.all()[1].hits, 2);
    }

    /// Hits, lets the victim meet the floor with this launch, then hits again on the first tick or `later`.
    fn hits_on_a_bounce(launch: Vec2, untechable: bool, later: u16) -> (Action, u16) {
        let (content, mut state) = training();
        while state.phase != Phase::Fight {
            sim::step(&content.game, &mut state, &Default::default(), &mut Events::default());
        }
        let f = &mut state.fighters[1];
        f.start_late(Action::Hitstun, 60);
        (f.floor, f.tumble, f.launch, f.untechable) = (sim::NONE, true, launch, untechable);
        f.pos.y += 5.0;
        let (mut combos, mut events) = (Combos::default(), Events::default());
        tick(&mut combos, &state, &[hit(5.0)]);
        let mut since = None;
        while since != Some(later) {
            let before = state;
            events.clear();
            sim::step(&content.game, &mut state, &Default::default(), &mut events);
            combos.tick(&before, &state, events.as_slice());
            let bounced = events.as_slice().iter().any(|e| matches!(e, Event::Bounced { fighter: 1, .. }));
            since = since.map(|t| t + 1).or(bounced.then_some(0));
            assert!(state.fighters[1].frame < 60, "it never met the floor");
        }
        let met = state.fighters[1].action;
        tick(&mut combos, &victim(Action::Hitstun, 0, 20), &[hit(5.0)]);
        (met, combos.all()[1].hits)
    }

    #[test]
    fn a_missed_tech_ends_the_combo() {
        // Knocked down, then sent back up by a harder landing.
        assert_eq!(hits_on_a_bounce(vec2(1.0, -0.5), false, 0), (Action::Bounce, 1));
        assert_eq!(hits_on_a_bounce(vec2(1.0, -0.5), false, 20), (Action::Bounce, 1));
        assert_eq!(hits_on_a_bounce(vec2(0.5, -2.0), false, 0), (Action::Hitstun, 1));
        assert_eq!(hits_on_a_bounce(vec2(0.5, -2.0), false, 10), (Action::Hitstun, 1));
    }

    #[test]
    fn a_bounce_nobody_could_tech_keeps_the_combo() {
        assert_eq!(hits_on_a_bounce(vec2(1.0, -0.5), true, 0), (Action::Bounce, 2));
        // The victim lies down on tick 26 of the bounce, and can act.
        assert_eq!(hits_on_a_bounce(vec2(1.0, -0.5), true, 24), (Action::Bounce, 2));
        assert_eq!(hits_on_a_bounce(vec2(1.0, -0.5), true, 25), (Action::Bounce, 1));
        // Too fast.
        assert_eq!(hits_on_a_bounce(vec2(0.5, -4.0), false, 0), (Action::Hitstun, 2));
    }

    #[test]
    fn a_row_stays_in_place_whoever_else_is_hit() {
        let (content, _) = training();
        let mut state = victim(Action::Hitstun, 0, 20);
        state.fighters[2] = state.fighters[1];
        let mut combos = Combos::default();
        let mut paint = |victims: &[u8]| {
            for &to in victims {
                let mut event = hit(5.0);
                if let Event::Hit { victim, .. } = &mut event {
                    *victim = to;
                }
                tick(&mut combos, &state, &[event, event]);
            }
            let mut list = draw::DrawList::new();
            list.begin(draw::View { size: [1280.0, 720.0], zoom: 1.0, ..Default::default() });
            crate::overlay::draw_combos(&mut list, &content.atlas, &combos);
            list.vertices().to_vec()
        };
        let alone = paint(&[2]);
        let both = paint(&[1]);
        assert!(!alone.is_empty() && both.len() > alone.len() && both.ends_with(&alone));
    }

    /// The counter and the rules agree on when a launched victim is free: a dummy that dodges as soon as it can does
    /// so on the tick the combo ends, and never sooner.
    #[test]
    fn a_dodging_dummy_gets_out_exactly_when_the_combo_ends() {
        let (content, mut state) = training();
        let mut cpu = Cpu::new(9, 5);
        let mut dummy = Dummy::new(Drill { air_dodge: true, ..Drill::default() }, 7);
        let (mut combos, mut events) = (Combos::default(), Events::default());
        let mut dodges = 0;
        // A bounce the dummy could have teched ends the combo too, but leaves it in hitstun.
        let mut bounced = false;
        for _ in 0..20_000 {
            let last = state;
            let before = last.fighters[1];
            let stuck = combos.all()[1].running;
            let inputs = [cpu.think(&content.game, &state, 0), dummy.think(&content.game, &state, 1)];
            events.clear();
            sim::step(
                &content.game,
                &mut state,
                &[inputs[0], inputs[1], Input::default(), Input::default()],
                &mut events,
            );
            combos.tick(&last, &state, events.as_slice());
            let f = &state.fighters[1];
            for event in events.as_slice() {
                match event {
                    Event::Hit { victim: 1, .. } => bounced = false,
                    Event::Bounced { fighter: 1, .. } => bounced = true,
                    _ => {}
                }
            }
            if before.action != Action::Hitstun {
                bounced = false;
                continue;
            }
            let dodged = f.action == Action::AirDodge;
            assert!(!(stuck && dodged), "out too early on tick {}", state.tick);
            let left_alone = !f.grounded() && f.is_present() && f.hitlag == 0 && f.action != Action::LedgeSnap && !bounced;
            if !stuck && !before.grounded() && !before.air_dodged && left_alone {
                assert!(dodged, "{:?} instead of a dodge on tick {}", f.action, state.tick);
                dodges += 1;
            }
        }
        assert!(dodges > 20, "only {dodges} dodges");
    }
}
