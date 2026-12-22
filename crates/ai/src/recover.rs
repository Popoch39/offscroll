//! Finds a way back to the stage by trying sequences of jumps and specials on a copy of the fighter.

use crate::lab::{Lab, World, is_busy};
use sim::data::{EventKind, Slot};
use sim::input::button::{JUMP, SHIELD, SPECIAL};
use sim::math::{angle_of, polar, sign};
use sim::rng::Rng;
use sim::{Action, Fighter, Input, Vec2, vec2};

/// Longest way back examined.
const PATIENCE: u16 = 200;
const ACTS: usize = 4;
/// Below the smash, dash and tap jump thresholds, above the one of specials.
const SPECIAL_TILT: f32 = 0.62;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Jump,
    /// Aimed `lean` degrees from the vertical toward the stage. `turn` flicks back first to face it.
    Up {
        lean: f32,
        turn: bool,
    },
    Side,
    /// Directional air dodge, `lift` degrees above the straight line to the ledge.
    Dodge {
        lift: f32,
    },
}

/// Acts, each with the ticks to wait once the previous one is over.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Route {
    acts: [Option<(Act, u8)>; ACTS],
}

/// Progress along a route.
#[derive(Clone, Copy, Debug, Default)]
struct Walk {
    route: Route,
    next: usize,
    waited: u8,
    /// Act in progress and its age.
    current: Option<(Act, u8)>,
}

impl Walk {
    fn new(route: Route) -> Walk {
        Walk { route, ..Walk::default() }
    }

    fn drive(&mut self, world: &World, f: &Fighter) -> Input {
        let steer = steer(world, f);
        let inward = -sign(f.pos.x);
        if let Some((act, age)) = self.current {
            let input = follow_through(world, f, act, age, inward);
            self.current = input.map(|_| (act, age + 1));
            if let Some(input) = input {
                return input;
            }
        }
        if is_busy(f) {
            return Input::new(steer, 0);
        }
        let Some((act, wait)) = self.route.acts.get(self.next).copied().flatten() else {
            return Input::new(steer, 0);
        };
        let button = match act {
            Act::Jump => JUMP,
            Act::Up { .. } | Act::Side => SPECIAL,
            Act::Dodge { .. } => SHIELD,
        };
        // A button still held has to come up before it can go down again.
        if self.waited < wait || f.input.holds(button) {
            self.waited = self.waited.saturating_add(1);
            return Input::new(steer, 0);
        }
        self.next += 1;
        self.waited = 0;
        self.current = Some((act, 1));
        let stick = match act {
            Act::Jump => steer,
            Act::Up { .. } => vec2(0.0, SPECIAL_TILT),
            Act::Side => vec2(inward * SPECIAL_TILT, 0.0),
            Act::Dodge { lift } => polar(angle_of(ledge_side(world, f) - f.pos) + lift * inward, 1.0),
        };
        Input::new(stick, button)
    }
}

/// Stick on the ticks after the press, while it still matters.
fn follow_through(world: &World, f: &Fighter, act: Act, age: u8, inward: f32) -> Option<Input> {
    let Act::Up { lean, turn } = act else { return None };
    if f.action != Action::Move {
        return None;
    }
    if turn && age == 1 {
        return Some(Input::new(vec2(inward, 0.0), 0));
    }
    let mv = world.data.fighters[usize::from(f.def)].moves.get(usize::from(f.mv))?;
    let aim = mv
        .events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Aim { .. }) && e.when.allows(f.grounded()))
        .map(|e| e.frame)
        .max()?;
    (f.frame < aim).then(|| Input::new(polar(90.0 - lean * inward, SPECIAL_TILT), 0))
}

/// Where the feet should go to grab the closest ledge.
fn ledge_side(world: &World, f: &Fighter) -> Vec2 {
    let a = &world.data.fighters[usize::from(f.def)].attributes;
    closest_ledge(world, f)
        .map_or(Vec2::ZERO, |(corner, inward)| corner + vec2(-inward * a.half_width, -a.ledge_reach.y * 0.5))
}

fn closest_ledge(world: &World, f: &Fighter) -> Option<(Vec2, f32)> {
    let distance = |c: Vec2| (c - f.pos).length_squared();
    let ledges = world.stage.ledges.iter().map(|l| (l.corner, l.inward));
    ledges.min_by(|a, b| distance(a.0).total_cmp(&distance(b.0)))
}

/// Drifts to the stage from above, and stays clear of its underside from below.
fn steer(world: &World, f: &Fighter) -> Vec2 {
    let Some((corner, inward)) = closest_ledge(world, f) else { return vec2(-sign(f.pos.x), 0.0) };
    let a = &world.data.fighters[usize::from(f.def)].attributes;
    // Outside distance to the ledge.
    let gap = (corner.x - f.pos.x) * inward;
    if f.pos.y >= corner.y {
        // Landing right on the corner may miss it.
        return vec2(if gap > -a.half_width { inward } else { inward * 0.3 }, 0.0);
    }
    let wanted = a.half_width + 0.8;
    vec2(((gap - wanted) * 0.6).clamp(-1.0, 1.0) * inward, 0.0)
}

/// Points for arriving safely, or how close the attempt came, below zero.
fn rate(world: &World, lab: &mut Lab, from: &Fighter, mut walk: Walk) -> f32 {
    let mut f = *from;
    let blast = world.stage.blast;
    let goal = ledge_side(world, &f);
    let mut closest = f32::MAX;
    for t in 0..PATIENCE {
        let input = walk.drive(world, &f);
        lab.tick(world, &mut f, world.me, input);
        if f.grounded() || f.action.is_on_ledge() {
            let kept = f32::from(from.jumps_left.min(f.jumps_left)) * 6.0;
            let slow = if f.action == Action::Land { f32::from(f.length) * 0.7 } else { 0.0 };
            let spent = walk.route.acts[..walk.next].iter().flatten().fold(0.0, |sum, (act, _)| {
                sum + match act {
                    Act::Jump => 4.0,
                    Act::Side => 8.0,
                    Act::Up { .. } => 14.0,
                    Act::Dodge { .. } => 24.0,
                }
            });
            // A jump still in hand keeps opponents guessing.
            let held = walk.route.acts[0].map_or(0.0, |(_, wait)| f32::from(wait.min(30)) * 0.6);
            return 300.0 + kept + held - spent - slow - f32::from(t) * 0.5;
        }
        if f.pos.y < blast.bottom + 2.0 || f.pos.x < blast.left + 2.0 || f.pos.x > blast.right - 2.0 {
            break;
        }
        closest = closest.min((f.pos - goal).length());
    }
    -closest
}

fn route(acts: &[(Act, u8)]) -> Route {
    let mut route = Route::default();
    for (slot, act) in route.acts.iter_mut().zip(acts) {
        *slot = Some(*act);
    }
    route
}

const BASICS: usize = 12;
/// Ways tried in vain before following the least bad one.
const DESPAIR: usize = 90;

fn basic(i: usize) -> Route {
    let up = |lean: f32| Act::Up { lean, turn: false };
    match i {
        0 => route(&[]),
        1 => route(&[(Act::Jump, 0)]),
        2 => route(&[(Act::Jump, 0), (up(35.0), 24)]),
        3 => route(&[(up(35.0), 0)]),
        4 => route(&[(Act::Jump, 0), (up(10.0), 10)]),
        5 => route(&[(Act::Jump, 0), (Act::Side, 14), (up(40.0), 0)]),
        6 => route(&[(up(70.0), 0)]),
        7 => route(&[(Act::Side, 0), (Act::Jump, 0), (up(35.0), 24)]),
        8 => route(&[(Act::Jump, 0), (up(60.0), 30)]),
        9 => route(&[(Act::Dodge { lift: 0.0 }, 0)]),
        10 => route(&[(Act::Side, 0), (up(40.0), 0)]),
        _ => route(&[(Act::Jump, 12), (Act::Dodge { lift: 10.0 }, 16)]),
    }
}

fn is_usable(f: &Fighter, act: Act) -> bool {
    let unspent = |slot: Slot| f.specials_spent & 1 << (slot as u8 - Slot::SpecialNeutral as u8) == 0;
    match act {
        Act::Jump => f.jumps_left > 0,
        Act::Up { .. } => unspent(Slot::SpecialUp),
        Act::Side => unspent(Slot::SpecialSide),
        Act::Dodge { .. } => !f.air_dodged,
    }
}

fn wild(rng: &mut Rng, f: &Fighter) -> Route {
    let mut acts = [
        (Act::Jump, 80),
        (Act::Up { lean: rng.below(90) as f32, turn: rng.chance(25) }, 85),
        (Act::Side, 60),
        (Act::Dodge { lift: rng.below(70) as f32 - 20.0 }, 30),
    ];
    for i in (1..acts.len()).rev() {
        acts.swap(i, rng.below(i as u32 + 1) as usize);
    }
    let mut route = Route::default();
    let chosen = acts.into_iter().filter(|(act, odds)| is_usable(f, *act) && rng.chance(*odds));
    let waits = chosen.map(|(act, _)| act).zip(route.acts.iter_mut());
    for (act, slot) in waits {
        *slot = Some((act, 0));
    }
    for (_, wait) in route.acts.iter_mut().flatten() {
        // Short waits are the useful ones most of the time.
        *wait = if rng.chance(50) { rng.below(8) } else { rng.below(44) } as u8;
    }
    route
}

/// A small change to a route that nearly works.
fn tweak(rng: &mut Rng, f: &Fighter, mut route: Route) -> Route {
    let acts = route.acts.iter().flatten().count();
    if acts == 0 {
        return wild(rng, f);
    }
    if let Some((act, wait)) = &mut route.acts[rng.below(acts as u32) as usize] {
        match act {
            Act::Up { lean, .. } if rng.chance(50) => *lean = (*lean + rng.below(41) as f32 - 20.0).clamp(0.0, 95.0),
            Act::Dodge { lift } if rng.chance(50) => *lift += rng.below(41) as f32 - 20.0,
            _ => *wait = (*wait + rng.below(13) as u8).saturating_sub(6),
        }
    }
    route
}

/// Whether some simple way back exists from there.
pub(crate) fn can_return(world: &World, lab: &mut Lab, f: &Fighter) -> bool {
    [2, 0, 3, 4, 8].into_iter().any(|i| !lab.is_tired() && rate(world, lab, f, Walk::new(basic(i))) > 0.0)
}

/// The way back being followed. Keeps looking for a better one until it lands.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Return {
    best: Option<(Walk, f32)>,
    tried: usize,
}

impl Return {
    pub fn drive(&mut self, world: &World, lab: &mut Lab, rng: &mut Rng, tries: u8) -> Input {
        let f = &world.state.fighters[world.me];
        if let Some((walk, score)) = &mut self.best {
            // Opponents may have disturbed the plan.
            *score = rate(world, lab, f, *walk);
        }
        // Falling to its death, anyone thinks faster.
        let lost = self.best.is_none_or(|(_, score)| score < 0.0);
        for _ in 0..if lost { tries * 2 } else { tries } {
            if lab.is_tired() {
                break;
            }
            let route = match self.best {
                _ if self.tried < BASICS => basic(self.tried),
                // Once on a good way, only a change for the better is worth the hesitation.
                Some((_, score)) if score > 0.0 => break,
                Some((walk, _)) if walk.next == 0 && rng.chance(50) => tweak(rng, f, walk.route),
                _ => wild(rng, f),
            };
            self.tried += 1;
            if route.acts.iter().flatten().any(|(act, _)| !is_usable(f, *act)) {
                continue;
            }
            let walk = Walk::new(route);
            // The small random part varies the way back when several are as good.
            let score = rate(world, lab, f, walk) + rng.below(9) as f32;
            if self.best.is_none_or(|(_, best)| score > best + 3.0) {
                self.best = Some((walk, score));
            }
        }
        let drift = Input::new(steer(world, f), 0);
        let Some((walk, score)) = &mut self.best else { return drift };
        if *score < 0.0 && walk.next == 0 && self.tried < DESPAIR {
            // Nothing is spent on a way that leads nowhere until enough others were tried.
            return drift;
        }
        if self.tried < BASICS && *score > 0.0 && walk.next == 0 {
            // No hurry: a cheaper way may exist.
            let mut later = *walk;
            if let Some((_, wait)) = &mut later.route.acts[0] {
                *wait += 5;
                if rate(world, lab, f, later) > 0.0 {
                    return drift;
                }
            }
        }
        walk.drive(world, f)
    }
}
