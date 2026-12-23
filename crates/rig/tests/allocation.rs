//! Animating and painting a fighter must never touch the heap. Alone in its binary, because it replaces the global
//! allocator.

use draw::{Atlas, DrawList, View};
use rig::{Motion, Pose, Puppet, Rig};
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
fn a_frame_never_allocates() {
    let read = |file: String| std::fs::read_to_string(format!("{}/../../{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let atlas = Atlas::parse(&read("assets/atlas.ron".into())).unwrap();
    let mut list = DrawList::new();
    for fighter in ["zibel", "ghanta", "brame"] {
        let rig = Rig::parse(&read(format!("data/clips/{fighter}.ron"))).unwrap();
        let clips: Vec<_> = rig.clips().map(|(_, id)| id).collect();
        let mut puppet = Puppet::new(&rig, &atlas);
        let (mut pose, mut last) = (Pose::default(), Pose::default());
        let mut boxes = Vec::with_capacity(64);
        // The first pass lets the draw list grow to its working size, as the loading screen does.
        for pass in 0..2 {
            let before = ALLOCATIONS.get();
            for &clip in &clips {
                for frame in 0..200 {
                    list.begin(View { center: [0.0; 2], zoom: 1.0, size: [2560.0, 1440.0], time: 0.0 });
                    boxes.clear();
                    rig.sample(clip, frame as f32 * 0.4, &mut pose);
                    rig.hurtboxes(&pose, &mut boxes);
                    pose.blend(&last, 0.5);
                    last = pose;
                    let motion = Motion { position: [frame as f32 * 9.0, 0.0], facing: 1.0, ground: Some(0.0) };
                    puppet.step(&rig, &pose, &motion, 1.0 / 144.0);
                    puppet.draw(&rig, &atlas, &pose, &mut list);
                }
            }
            assert!(pass == 0 || ALLOCATIONS.get() == before, "{fighter}: {}", ALLOCATIONS.get() - before);
        }
    }
    assert!(ALLOCATIONS.get() > 0, "the counter does not count");
}
