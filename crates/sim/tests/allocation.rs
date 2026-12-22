//! A tick must never touch the heap. Alone in its binary, because it replaces the global allocator.

mod fixture;

use sim::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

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
fn a_tick_never_allocates() {
    let before = ALLOCATIONS.get();
    drop(std::hint::black_box(Box::new(1)));
    assert!(ALLOCATIONS.get() > before, "the counter does not count");

    let data = fixture::data();
    let mut events = Events::default();
    for seed in 0..20 {
        let entrants = [0, 1, 2, 0].map(|fighter| Some(Entrant { fighter, ..Entrant::default() }));
        let rules = Rules { stocks: 5, final_smash: true, ..Rules::default() };
        let mut state = new_match(&data, &MatchSetup { stage: 0, rules, entrants, seed });
        let mut rng = rng::Rng::new(seed);
        let mut inputs = [Input::default(); MAX_FIGHTERS];
        let before = ALLOCATIONS.get();
        for tick in 0..6000 {
            if tick % 6 == 0 {
                inputs = inputs.map(|_| Input::from_bits(rng.draw()));
            }
            step(&data, &mut state, &inputs, &mut events);
            std::hint::black_box(state.hash());
        }
        assert_eq!(ALLOCATIONS.get() - before, 0, "seed {seed}");
    }
}
