//! Showing a match must never touch the heap. Alone in its binary, because it replaces the global allocator.

use draw::DrawList;
use sim::events::Events;
use sim::{Entrant, MatchSetup, Rules};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::path::Path;
use view::{Overlay, View};

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

#[expect(unsafe_code, reason = "GlobalAlloc is an unsafe trait, and only counting allocations proves there are none")]
// SAFETY: every call goes to the system allocator unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.set(ALLOCATIONS.get() + 1);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

#[test]
fn showing_a_match_never_allocates() {
    let content = content::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).expect("the game data loads");
    let entrants = std::array::from_fn(|i| Some(Entrant { fighter: i as u8 % 2, ..Entrant::default() }));
    let rules = Rules { stocks: 9, final_smash: true, ..Rules::default() };
    let mut state = sim::new_match(&content.game, &MatchSetup { stage: 0, rules, entrants, seed: 5 });
    let mut players: [ai::Cpu; 4] = std::array::from_fn(|i| ai::Cpu::new(9, i as u64 + 1));
    let mut view = View::new(&content, &state, &Default::default());
    let (mut list, mut events) = (DrawList::new(), Events::default());
    let overlay =
        Overlay { hitboxes: true, hurtboxes: true, frames: true, inputs: true, combos: true, ..Overlay::default() };
    let mut allocated = 0;
    for _ in 0..3600 {
        let held = std::array::from_fn(|i| players[i].think(&content.game, &state, i as u8));
        events.clear();
        sim::step(&content.game, &mut state, &held, &mut events);
        let before = ALLOCATIONS.get();
        view.tick(&content, &state, events.as_slice());
        for alpha in [0.5, 1.0] {
            view.frame(&content, alpha, 1.0 / 120.0, [2560.0, 1440.0], &overlay, &mut list);
        }
        allocated += ALLOCATIONS.get() - before;
    }
    assert!(ALLOCATIONS.get() > 0, "the counter does not count");
    assert_eq!(allocated, 0);
}
