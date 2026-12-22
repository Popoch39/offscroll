//! The training partner.

use crate::roster;
use ai::{Drill, Dummy, Influence, Stance, Tech};
use sim::data::{Direction, HitDef};
use sim::{Action, Events, GameData, Input, MatchState, Rules, step};

struct Lesson {
    data: GameData,
    state: MatchState,
    dummy: Dummy,
    events: Events,
}

impl Lesson {
    /// The teacher stands next to the dummy with a jab that launches at `angle`.
    fn new(drill: Drill, percent: f32, angle: u16) -> Lesson {
        let mut data = roster::game();
        let jab = &mut data.fighters[0].moves[0].hitboxes[0].hit;
        *jab =
            HitDef { damage: 8.0, angle, growth: 90.0, base: 40.0, direction: Direction::Forward, ..HitDef::default() };
        let mut state = roster::versus(&data, 1, &[0, 0], Rules { training: true, ..Rules::default() }, 1);
        for (f, x) in state.fighters.iter_mut().zip([-5.0, 5.0]) {
            f.pos.x = x;
        }
        state.fighters[1].percent = percent;
        Lesson { data, state, dummy: Dummy::new(drill, 9), events: Events::default() }
    }

    fn tick(&mut self, teacher: Input) -> Action {
        let input = self.dummy.think(&self.data, &self.state, 1);
        step(&self.data, &mut self.state, &[teacher, input, Input::default(), Input::default()], &mut self.events);
        self.state.fighters[1].action
    }

    fn run(&mut self, ticks: usize) -> Vec<Action> {
        (0..ticks).map(|_| self.tick(Input::default())).collect()
    }

    fn punch(&mut self) {
        self.tick(Input { buttons: sim::input::button::ATTACK, ..Input::default() });
    }
}

fn stance(stance: Stance) -> Drill {
    Drill { stance, ..Drill::default() }
}

#[test]
fn holds_its_stance() {
    let seen = |s| Lesson::new(stance(s), 0.0, 45).run(300);
    assert!(seen(Stance::Stand).iter().all(|a| *a == Action::Idle));
    assert!(seen(Stance::Crouch)[2..].iter().all(|a| *a == Action::Crouch));
    let jumps = seen(Stance::Jump);
    assert!(jumps.contains(&Action::JumpSquat) && jumps.contains(&Action::Land));
    assert!(!jumps.contains(&Action::AirJump));
    // Long enough to break a shield that is never lowered.
    let shield = Lesson::new(stance(Stance::Shield), 0.0, 45).run(1500);
    assert!(!shield.contains(&Action::BreakLaunch));
    assert!(shield.iter().filter(|a| **a == Action::Shield).count() > 500);
}

#[test]
fn influence_bends_the_launch() {
    let end = |influence| {
        let mut lesson = Lesson::new(Drill { influence, ..Drill::default() }, 60.0, 55);
        lesson.punch();
        (0..60).for_each(|_| _ = lesson.tick(Input::default()));
        lesson.state.fighters[1].pos
    };
    let straight = end(Influence::None);
    // The teacher is on the left.
    assert!(end(Influence::In).x < straight.x - 3.0);
    assert!(end(Influence::Away).x > straight.x + 3.0);
}

#[test]
fn techs_as_told() {
    // Launched low, it meets the ground before hitstun ends.
    let landing = |tech| {
        let mut lesson = Lesson::new(Drill { tech, ..Drill::default() }, 60.0, 25);
        lesson.punch();
        let actions = lesson.run(200);
        (actions, lesson.state.fighters[1].pos.x)
    };
    let (missed, _) = landing(Tech::Miss);
    assert!(missed.contains(&Action::Bounce) && missed.contains(&Action::GetupStand));
    assert_eq!(missed.last(), Some(&Action::Idle));
    let (placed, still) = landing(Tech::InPlace);
    assert!(placed.contains(&Action::TechPlace), "{placed:?}");
    let ((back, near), (away, far)) = (landing(Tech::RollIn), landing(Tech::RollAway));
    assert!(back.contains(&Action::TechRoll) && away.contains(&Action::TechRoll));
    assert!(near < still && still < far, "{near} {still} {far}");
}

/// From a high launch the dummy tumbles after hitstun, and still has to tech.
#[test]
fn techs_out_of_a_tumble() {
    let mut lesson = Lesson::new(Drill { tech: Tech::InPlace, ..Drill::default() }, 60.0, 80);
    lesson.punch();
    let actions = lesson.run(300);
    assert!(actions.contains(&Action::Tumble));
    assert!(
        actions.contains(&Action::TechPlace),
        "{:?}",
        actions.iter().fold(vec![], |mut seen, a| {
            if seen.last() != Some(&a) {
                seen.push(a);
            }
            seen
        })
    );
}

#[test]
fn random_choices_change_between_hits() {
    let mut lesson = Lesson::new(Drill { tech: Tech::Random, ..Drill::default() }, 60.0, 25);
    let mut seen = Vec::new();
    for _ in 0..24 {
        for (f, x) in lesson.state.fighters.iter_mut().zip([-5.0, 5.0]) {
            f.pos = sim::vec2(x, 0.0);
            f.percent = 60.0;
            f.stale = Default::default();
        }
        lesson.punch();
        seen.extend(lesson.run(260));
    }
    for action in [Action::Bounce, Action::TechPlace, Action::TechRoll] {
        assert!(seen.contains(&action), "never {action:?}");
    }
}

#[test]
fn air_dodges_as_soon_as_hitstun_ends() {
    // A light hit that only pops it up, then a launch into tumble.
    for percent in [0.0, 60.0] {
        let run = |air_dodge| {
            let mut lesson = Lesson::new(Drill { air_dodge, ..Drill::default() }, percent, 80);
            lesson.punch();
            lesson.run(200)
        };
        let (still, dodging) = (run(false), run(true));
        assert!(!still.contains(&Action::AirDodge));
        let free = still.iter().rposition(|a| *a == Action::Hitstun).expect("it was hit") + 1;
        assert!(matches!(still[free], Action::Air | Action::Tumble), "{:?}", still[free]);
        assert_eq!(dodging[free - 1], Action::Hitstun);
        assert_eq!(dodging[free], Action::AirDodge);
        // Once per hit: it falls and lands on its own afterwards.
        assert_eq!(dodging.windows(2).filter(|w| w[0] != w[1] && w[1] == Action::AirDodge).count(), 1);
        assert_eq!(dodging.last(), Some(&Action::Idle));
    }
}
