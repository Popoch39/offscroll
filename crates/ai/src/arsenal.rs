//! What a fighter's data says about its moves, measured once per match.

use sim::data::{EventKind, FighterDef, HitKind, MoveDef, Slot};

/// The box a move covers, in the fighter's space, facing right.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Reach {
    pub back: f32,
    pub front: f32,
    pub low: f32,
    pub high: f32,
    pub first: u16,
    pub last: u16,
    /// How far the move itself can carry its user before the last hit.
    pub travel: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Arsenal {
    /// By slot, used in the air and on the ground.
    reach: [[Option<Reach>; Slot::COUNT]; 2],
    /// Distance from which grounded pokes and short hops threaten.
    pub poke: f32,
    /// Special that throws something.
    pub shot: Option<Slot>,
}

impl Default for Arsenal {
    fn default() -> Arsenal {
        Arsenal { reach: [[None; Slot::COUNT]; 2], poke: 15.0, shot: None }
    }
}

const POKES: [Slot; 5] = [Slot::Jab, Slot::TiltForward, Slot::TiltDown, Slot::AirForward, Slot::AirNeutral];
const SPECIALS: [Slot; 3] = [Slot::SpecialNeutral, Slot::SpecialSide, Slot::SpecialDown];

impl Arsenal {
    pub fn of(def: &FighterDef) -> Arsenal {
        let mut arsenal = Arsenal::default();
        for (grounded, moves) in [false, true].into_iter().zip(&mut arsenal.reach) {
            for (reach, mv) in moves.iter_mut().zip(&def.moves) {
                let other = mv.on_ground.filter(|_| grounded).and_then(|id| def.moves.get(usize::from(id)));
                let mv = other.unwrap_or(mv);
                *reach = measure(def, mv, grounded);
            }
        }
        let front = |slot: &Slot| arsenal.get(*slot, true).map(|r| r.front);
        arsenal.poke = POKES.iter().filter_map(front).fold(10.0, f32::max);
        arsenal.shot = SPECIALS.into_iter().find(|s| def.moves.get(*s as usize).is_some_and(shoots));
        arsenal
    }

    pub fn get(&self, slot: Slot, grounded: bool) -> Option<&Reach> {
        self.reach[usize::from(grounded)][slot as usize].as_ref()
    }
}

pub(crate) fn shoots(mv: &MoveDef) -> bool {
    mv.events.iter().any(|e| matches!(e.kind, EventKind::Projectile { .. }))
}

fn measure(def: &FighterDef, mv: &MoveDef, grounded: bool) -> Option<Reach> {
    let mut reach: Option<Reach> = None;
    for h in mv.hitboxes.iter().filter(|h| h.kind != HitKind::Wind && h.when.allows(grounded)) {
        let (first, last) = h.frames;
        let r = reach.get_or_insert(Reach {
            back: f32::MAX,
            front: f32::MIN,
            low: f32::MAX,
            high: f32::MIN,
            first,
            last,
            travel: 0.0,
        });
        (r.first, r.last) = (r.first.min(first), r.last.max(last));
        for c in &h.shapes {
            r.back = r.back.min(c.a.x.min(c.b.x) - c.r);
            r.front = r.front.max(c.a.x.max(c.b.x) + c.r);
            r.low = r.low.min(c.a.y.min(c.b.y) - c.r);
            r.high = r.high.max(c.a.y.max(c.b.y) + c.r);
        }
    }
    let mut reach = reach?;
    // Chained moves hit later and further than their first part.
    if let Some(next) = mv.follow_up.and_then(|f| def.moves.get(usize::from(f.next)))
        && mv.hitboxes.is_empty()
    {
        reach.last += next.total;
    }
    for e in mv.events.iter().filter(|e| e.frame <= reach.last && e.when.allows(grounded)) {
        let speed = match e.kind {
            EventKind::Velocity { x, y } => x.unwrap_or(0.0).abs().max(y.unwrap_or(0.0).abs()),
            EventKind::Aim { speed, .. } => speed,
            _ => 0.0,
        };
        reach.travel = reach.travel.max(speed * f32::from(reach.last - e.frame));
    }
    Some(reach)
}
