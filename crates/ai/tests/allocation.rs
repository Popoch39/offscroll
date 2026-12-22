//! Thinking must never touch the heap. Alone in its binary, because it replaces the global allocator.

#[path = "cpu/roster.rs"]
mod roster;

use ai::Cpu;
use sim::{Events, Input, Phase, Rules, step};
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
fn thinking_never_allocates() {
    let data = roster::game();
    let mut events = Events::default();
    for level in [1, 5, 9] {
        let mut state = roster::versus(&data, 0, &[0, 1, 2, 0], Rules::default(), 3);
        let mut cpus = [0, 1, 2, 3].map(|i| Cpu::new(level, i));
        let before = ALLOCATIONS.get();
        for _ in 0..5000 {
            let mut inputs = [Input::default(); 4];
            for (i, (cpu, input)) in cpus.iter_mut().zip(&mut inputs).enumerate() {
                *input = cpu.think(&data, &state, i as u8);
            }
            step(&data, &mut state, &inputs, &mut events);
        }
        let count = ALLOCATIONS.get() - before;
        assert_eq!(count, 0, "level {level} allocates");
        assert!(state.phase != Phase::Countdown && state.fighters[0].stats.taken > 0.0);
    }
}
