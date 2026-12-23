//! Plays scripted scenes in the real simulation and saves pictures of them.
//!
//!     cargo run -p view --example paint_match -- <directory> [scene] [width]x[height]

use std::error::Error;
use std::path::{Path, PathBuf};

use ai::Cpu;
use content::Content;
use draw::DrawList;
use render::{AtlasImage, Renderer};
use sim::events::Events;
use sim::input::button::*;
use sim::{Entrant, Input, MatchSetup, MatchState, Rules, vec2};
use view::{Overlay, PlayerLook, View};

/// Buttons and sticks held by a player from one tick to another, both included.
struct Hold(usize, u32, u32, [f32; 2], u16);

struct Scene {
    name: &'static str,
    seed: u64,
    stage: u8,
    fighters: &'static [u8],
    rules: Rules,
    prepare: fn(&mut MatchState),
    script: Vec<Hold>,
    /// Computer players take over the inputs.
    cpus: bool,
    overlay: Overlay,
    /// Ticks to save. Those between are played at two frames per tick.
    shots: Vec<u32>,
}

const N: [f32; 2] = [0.0, 0.0];
const R: [f32; 2] = [1.0, 0.0];
const L: [f32; 2] = [-1.0, 0.0];
const U: [f32; 2] = [0.0, 1.0];
const D: [f32; 2] = [0.0, -1.0];

fn training() -> Rules {
    Rules { training: true, ..Rules::default() }
}

fn place(state: &mut MatchState, spots: &[(f32, f32)]) {
    for (f, &(x, facing)) in state.fighters.iter_mut().zip(spots) {
        f.pos = vec2(x, 0.0);
        f.last_pos = f.pos;
        f.facing = facing;
    }
}

/// The second fighter leaves slowly through the top. Chance decides between a star KO and a screen KO, so this picks
/// a seed that gives the one asked for.
fn slow_ko(name: &'static str, screen: bool) -> Scene {
    let share = sim::consts::SCREEN_KO_CHANCE;
    let seed = (1..100).find(|&s| sim::rng::Rng::new(s).chance(share) == screen).unwrap_or_default();
    Scene {
        name,
        seed,
        stage: 0,
        fighters: &[0, 1],
        rules: Rules { training: false, ..Rules::default() },
        prepare: |s| {
            place(s, &[(-30.0, 1.0), (30.0, -1.0)]);
            s.phase = sim::Phase::Fight;
            let f = &mut s.fighters[1];
            f.pos.y = 186.0;
            f.floor = sim::NONE;
            f.action = sim::Action::Hitstun;
            f.tumble = true;
            f.launch = vec2(0.0, 3.5);
            f.launch_speed = 3.5;
            f.clock.total = 60.0;
            f.clock.left = 60.0;
        },
        script: vec![],
        cpus: false,
        overlay: Overlay::default(),
        shots: vec![4, 10, 20, 30, 34, 40, 60, 80, 90, 100, 106, 115, 130, 145, 170],
    }
}

/// Two of the same fighter, up close, around the tick a smash attack started on tick 5 connects.
fn versus(name: &'static str, prepare: fn(&mut MatchState), script: Vec<Hold>) -> Scene {
    Scene {
        name,
        seed: 7,
        stage: 0,
        fighters: &[0, 0],
        rules: training(),
        prepare,
        script,
        cpus: false,
        overlay: Overlay::default(),
        shots: (18..=48).step_by(3).collect(),
    }
}

/// The first fighter watches the second one crash: launched from `height` with `speed`, until it stands again.
fn crash(name: &'static str, fighters: &'static [u8], prepare: fn(&mut MatchState)) -> Scene {
    Scene {
        name,
        seed: 7,
        stage: 0,
        fighters,
        rules: training(),
        prepare,
        script: vec![Hold(1, 100, 101, U, 0)],
        cpus: false,
        overlay: Overlay { no_hud: true, ..Overlay::default() },
        shots: (1..=140).step_by(2).collect(),
    }
}

/// The first fighter grabs the second one, pummels it once, then throws it toward `stick`.
fn throw(name: &'static str, fighters: &'static [u8], stick: [f32; 2]) -> Scene {
    Scene {
        script: vec![Hold(0, 3, 4, N, GRAB), Hold(0, 24, 24, N, ATTACK), Hold(0, 44, 48, stick, 0)],
        shots: (6..=170).step_by(2).collect(),
        ..crash(name, fighters, |s| {
            place(s, &[(-6.0, 1.0), (4.0, -1.0)]);
            s.fighters[1].percent = 60.0;
        })
    }
}

/// Zibel uses a special next to a standing victim, or over it.
fn special(name: &'static str, airborne: bool, stick: [f32; 2]) -> Scene {
    let prepare: fn(&mut MatchState) = if airborne {
        |s| {
            place(s, &[(-30.0, 1.0), (0.0, -1.0)]);
            let f = &mut s.fighters[0];
            f.pos.y = 38.0;
            f.last_pos = f.pos;
            f.floor = sim::NONE;
            f.action = sim::Action::Air;
        }
    } else {
        |s| place(s, &[(-10.0, 1.0), (2.0, -1.0)])
    };
    Scene {
        script: vec![Hold(0, 3, 4, stick, SPECIAL)],
        shots: (4..=60).step_by(2).collect(),
        ..crash(name, &[0, 1], prepare)
    }
}

/// Ghanta uses a special on a victim that stands close, or at the end of her rope.
fn ferry(name: &'static str, far: bool, stick: [f32; 2]) -> Scene {
    let prepare: fn(&mut MatchState) =
        if far { |s| place(s, &[(-30.0, 1.0), (8.0, -1.0)]) } else { |s| place(s, &[(-12.0, 1.0), (6.0, -1.0)]) };
    Scene {
        script: vec![Hold(0, 3, 4, stick, SPECIAL)],
        shots: (4..=76).step_by(2).collect(),
        ..crash(name, &[1, 0], prepare)
    }
}

/// Brame uses a move on Ghanta, from where `prepare` puts them.
fn king(name: &'static str, prepare: fn(&mut MatchState), stick: [f32; 2], button: u16) -> Scene {
    Scene {
        script: vec![Hold(0, 3, 4, stick, button)],
        shots: (4..=76).step_by(3).collect(),
        ..crash(name, &[2, 1], prepare)
    }
}

/// Brame uses a special, then presses the button again on tick `second` for the blow that follows it.
fn again(name: &'static str, stick: [f32; 2], second: u32) -> Scene {
    Scene {
        script: vec![Hold(0, 3, 4, stick, SPECIAL), Hold(0, second, second + 2, N, SPECIAL)],
        shots: (4..=94).step_by(3).collect(),
        ..king(name, close, stick, SPECIAL)
    }
}

/// Both fighters stand within reach of a sword.
fn close(state: &mut MatchState) {
    place(state, &[(-14.0, 1.0), (6.0, -1.0)]);
    state.fighters[1].percent = 90.0;
}

/// The first fighter is above the second one.
fn above(state: &mut MatchState) {
    place(state, &[(-8.0, 1.0), (4.0, -1.0)]);
    let f = &mut state.fighters[0];
    f.pos.y = 34.0;
    f.last_pos = f.pos;
    f.floor = sim::NONE;
    f.action = sim::Action::Air;
}

/// Reels the second fighter in, then throws it toward `stick`.
fn aimed(name: &'static str, stick: [f32; 2]) -> Scene {
    let mooring = ferry(name, true, R);
    Scene {
        script: vec![Hold(0, 3, 4, R, SPECIAL), Hold(0, 20, 60, stick, 0)],
        shots: (30..=90).step_by(2).collect(),
        ..mooring
    }
}

/// Ghanta casts her hook down from the air, then throws whoever it caught toward `stick`.
fn sounding(name: &'static str, stick: [f32; 2]) -> Scene {
    let down = [0.71, -0.71];
    Scene {
        script: vec![Hold(0, 3, 4, down, SPECIAL), Hold(0, 5, 17, down, 0), Hold(0, 22, 60, stick, 0)],
        shots: (4..=76).step_by(2).collect(),
        ..crash(name, &[1, 0], |s| {
            above(s);
            s.fighters[1].pos.x = 14.0;
            s.fighters[1].last_pos.x = 14.0;
        })
    }
}

/// The first fighter closes its hands on nothing: standing, out of a run, then out of a turnaround.
fn grabs(name: &'static str, fighters: &'static [u8]) -> Scene {
    Scene {
        script: vec![
            Hold(0, 3, 4, N, GRAB),
            Hold(0, 50, 72, R, 0),
            Hold(0, 72, 73, R, GRAB),
            Hold(0, 130, 152, L, 0),
            Hold(0, 153, 155, R, 0),
            Hold(0, 155, 156, R, GRAB),
        ],
        shots: (4..=200).step_by(2).collect(),
        ..crash(name, fighters, |s| place(s, &[(-45.0, 1.0), (70.0, -1.0)]))
    }
}

/// Sends the second fighter flying, as a hit of that knockback does once its hitlag is over.
fn launch(state: &mut MatchState, x: f32, height: f32, velocity: [f32; 2], knockback: f32) {
    place(state, &[(-45.0, 1.0), (x, -1.0)]);
    let f = &mut state.fighters[1];
    f.pos.y = height;
    f.last_pos = f.pos;
    f.floor = sim::NONE;
    f.percent = 90.0;
    f.action = sim::Action::Hitstun;
    f.length = sim::knockback::hitstun(knockback, 0.0, false);
    f.tumble = true;
    f.launch = vec2(velocity[0], velocity[1]);
    f.launch_speed = f.launch.length();
    f.launch_decay = sim::knockback::launch_decay(f.launch);
    f.clock = sim::knockback::HitstunClock::tumble(knockback, 0.0);
    f.heading = sim::math::angle_of(f.launch.faced(f.facing) - vec2(sim::consts::BODY_LEAN, 0.0));
}

fn scenes() -> Vec<Scene> {
    let all = Overlay {
        hitboxes: true,
        hurtboxes: true,
        ledges: true,
        trajectory: true,
        frames: true,
        inputs: true,
        combos: true,
        no_hud: false,
    };
    vec![
        Scene {
            name: "start",
            seed: 7,
            stage: 0,
            fighters: &[0, 1],
            rules: Rules::default(),
            prepare: |_| {},
            script: vec![Hold(0, 185, 230, R, 0), Hold(1, 185, 230, L, 0)],
            cpus: false,
            overlay: Overlay::default(),
            shots: vec![1, 8, 40, 70, 130, 184, 192, 205, 225],
        },
        Scene {
            name: "moves",
            seed: 7,
            stage: 0,
            fighters: &[0, 1],
            rules: training(),
            prepare: |s| place(s, &[(-40.0, 1.0), (40.0, -1.0)]),
            script: vec![
                Hold(0, 5, 40, R, 0),
                Hold(1, 5, 30, L, 0),
                Hold(0, 60, 64, N, JUMP),
                Hold(0, 85, 88, N, JUMP),
                Hold(1, 60, 110, N, SHIELD),
                Hold(0, 140, 142, U, ATTACK),
                Hold(0, 200, 202, D, ATTACK),
                Hold(1, 140, 142, N, SPECIAL),
                Hold(1, 230, 232, U, SPECIAL),
                Hold(0, 260, 262, N, SPECIAL),
            ],
            cpus: false,
            overlay: Overlay::default(),
            shots: vec![12, 20, 32, 46, 66, 80, 92, 104, 148, 154, 165, 206, 212, 240, 250, 268, 280, 290],
        },
        Scene {
            name: "hits",
            seed: 7,
            stage: 0,
            fighters: &[0, 1],
            rules: training(),
            prepare: |s| {
                place(s, &[(-8.0, 1.0), (4.0, -1.0)]);
                s.fighters[1].percent = 60.0;
            },
            script: vec![Hold(0, 5, 6, N, ATTACK), Hold(0, 90, 91, R, ATTACK)],
            cpus: false,
            overlay: Overlay::default(),
            shots: vec![8, 9, 10, 11, 13, 16, 20, 30, 100, 104, 108, 112, 116, 120, 126, 134, 150, 170],
        },
        Scene {
            name: "ko",
            seed: 7,
            stage: 0,
            fighters: &[0, 1],
            rules: Rules { training: false, time: 0, ..Rules::default() },
            prepare: |s| {
                place(s, &[(50.0, 1.0), (62.0, -1.0)]);
                s.phase = sim::Phase::Fight;
                s.fighters[1].percent = 165.0;
            },
            script: vec![Hold(0, 5, 6, R, ATTACK)],
            cpus: false,
            overlay: Overlay::default(),
            shots: vec![12, 20, 23, 25, 28, 32, 36, 42, 50, 60, 70, 80, 95, 110, 140, 170, 200, 240],
        },
        Scene {
            name: "four",
            seed: 7,
            stage: 0,
            fighters: &[0, 1, 0, 1],
            rules: Rules { training: false, final_smash: true, ..Rules::default() },
            prepare: |s| {
                place(s, &[(-55.0, 1.0), (-40.0, -1.0), (30.0, 1.0), (46.0, -1.0)]);
                s.phase = sim::Phase::Fight;
                for (f, p) in s.fighters.iter_mut().zip([12.0, 88.0, 134.0, 47.0]) {
                    f.percent = p;
                    f.meter = (p * 14.0) as u16;
                }
            },
            script: vec![
                Hold(0, 5, 6, R, ATTACK),
                Hold(3, 5, 6, L, ATTACK),
                Hold(2, 5, 60, N, SHIELD),
                Hold(1, 60, 64, N, JUMP),
                Hold(0, 70, 74, N, JUMP),
                Hold(0, 82, 84, D, ATTACK),
            ],
            cpus: false,
            overlay: Overlay::default(),
            shots: vec![4, 20, 24, 28, 34, 40, 48, 60, 76, 90, 100, 120],
        },
        Scene {
            name: "training",
            seed: 7,
            stage: 0,
            fighters: &[0, 1],
            rules: training(),
            prepare: |s| {
                place(s, &[(-8.0, 1.0), (4.0, -1.0)]);
                s.fighters[1].percent = 70.0;
            },
            script: vec![Hold(0, 5, 7, R, ATTACK), Hold(1, 90, 91, N, ATTACK), Hold(1, 60, 80, L, 0)],
            cpus: false,
            overlay: all,
            shots: vec![4, 14, 22, 26, 32, 40, 70, 100],
        },
        Scene { name: "training_throw", overlay: all, ..throw("training_throw", &[0, 1], R) },
        Scene {
            name: "match",
            seed: 7,
            stage: 0,
            fighters: &[0, 1, 0, 1],
            rules: Rules { final_smash: true, ..Rules::default() },
            prepare: |_| {},
            script: vec![],
            cpus: true,
            overlay: Overlay::default(),
            shots: vec![
                4, 60, 190, 300, 420, 500, 640, 800, 1000, 1200, 1500, 1800, 2100, 2400, 2700, 3000, 3300, 3600,
            ],
        },
        crash("spike_ghanta", &[0, 1], |s| launch(s, 10.0, 45.0, [0.6, -3.4], 115.0)),
        crash("spike_zibel", &[1, 0], |s| launch(s, 10.0, 45.0, [0.6, -3.4], 115.0)),
        // Straight into the floor from a standing start: the grounded meteor, then a throw.
        Scene {
            script: vec![Hold(0, 3, 4, N, GRAB), Hold(0, 24, 26, D, 0)],
            shots: (6..=125).step_by(2).collect(),
            ..crash("throw_ghanta", &[0, 1], |s| {
                place(s, &[(-6.0, 1.0), (2.0, -1.0)]);
                s.fighters[1].percent = 90.0;
            })
        },
        Scene {
            script: vec![Hold(0, 3, 4, N, GRAB), Hold(0, 24, 26, D, 0)],
            shots: (6..=125).step_by(2).collect(),
            ..crash("throw_zibel", &[1, 0], |s| {
                place(s, &[(-6.0, 1.0), (4.0, -1.0)]);
                s.fighters[1].percent = 90.0;
            })
        },
        grabs("grabs_ghanta", &[1, 0]),
        grabs("grabs_zibel", &[0, 1]),
        special("side_ground", false, R),
        special("side_air", true, R),
        special("up_ground", false, U),
        special("up_air", true, U),
        special("down_ground", false, D),
        special("down_air", true, D),
        ferry("ghanta_toll", true, N),
        ferry("ghanta_mooring", true, R),
        ferry("ghanta_mooring_close", false, R),
        ferry("ghanta_maelstrom", false, D),
        sounding("ghanta_sounding", N),
        sounding("ghanta_sounding_back", L),
        aimed("ghanta_mooring_back", L),
        aimed("ghanta_mooring_up", U),
        aimed("ghanta_mooring_down", D),
        Scene {
            script: vec![Hold(0, 3, 4, N, ATTACK)],
            shots: (4..=60).step_by(2).collect(),
            ..crash("neutral_air", &[0, 1], |s| {
                place(s, &[(-10.0, 1.0), (0.0, -1.0)]);
                for f in &mut s.fighters[..2] {
                    f.pos.y = 30.0;
                    f.last_pos = f.pos;
                    f.floor = sim::NONE;
                    f.action = sim::Action::Air;
                }
            })
        },
        throw("ghanta_forward", &[1, 0], R),
        throw("ghanta_back", &[1, 0], L),
        throw("ghanta_up", &[1, 0], U),
        throw("ghanta_down", &[1, 0], D),
        throw("zibel_forward", &[0, 1], R),
        throw("zibel_back", &[0, 1], L),
        throw("zibel_up", &[0, 1], U),
        throw("zibel_down", &[0, 1], D),
        king("brame_bellow", close, N, SPECIAL),
        again("brame_answer", N, 34),
        king("brame_rut", |s| place(s, &[(-40.0, 1.0), (10.0, -1.0)]), R, SPECIAL),
        king("brame_growth", close, U, SPECIAL),
        king("brame_oak", above, D, SPECIAL),
        king("brame_planted", close, D, SPECIAL),
        again("brame_uproot", D, 34),
        king("brame_verdict", close, R, ATTACK),
        king("brame_crown", close, U, ATTACK),
        king("brame_banks", close, D, ATTACK),
        Scene { shots: (6..=30).collect(), ..king("brame_rings", above, N, ATTACK) },
        king("brame_canopy", above, R, ATTACK),
        king("brame_scythe", above, D, ATTACK),
        Scene {
            rules: Rules { training: false, final_smash: true, ..Rules::default() },
            shots: (4..=110).step_by(4).collect(),
            ..king(
                "brame_final",
                |s| {
                    close(s);
                    s.phase = sim::Phase::Fight;
                    s.fighters[0].meter_ready = 600;
                },
                N,
                SPECIAL,
            )
        },
        throw("brame_forward", &[2, 1], R),
        throw("brame_back", &[2, 0], L),
        throw("brame_up", &[2, 1], U),
        throw("brame_down", &[2, 0], D),
        Scene {
            name: "trio",
            seed: 11,
            stage: 0,
            fighters: &[2, 0, 1, 2],
            rules: Rules { final_smash: true, ..Rules::default() },
            prepare: |_| {},
            script: vec![],
            cpus: true,
            overlay: Overlay::default(),
            shots: (200..3600).step_by(170).collect(),
        },
        crash("arc_ghanta", &[0, 1], |s| launch(s, -10.0, 4.0, [2.2, 2.2], 105.0)),
        crash("arc_zibel", &[1, 0], |s| launch(s, -10.0, 4.0, [2.2, 2.2], 105.0)),
        Scene {
            name: "strikes",
            seed: 7,
            stage: 0,
            fighters: &[0, 1],
            rules: training(),
            prepare: |s| place(s, &[(-50.0, 1.0), (45.0, 1.0)]),
            script: vec![
                Hold(0, 5, 6, R, SPECIAL),
                Hold(0, 90, 91, D, ATTACK),
                Hold(1, 5, 6, N, SPECIAL),
                Hold(1, 100, 101, R, ATTACK),
                Hold(1, 180, 181, D, SPECIAL),
            ],
            cpus: false,
            overlay: Overlay { hitboxes: true, ..Overlay::default() },
            shots: vec![18, 20, 22, 24, 26, 28, 32, 36, 38, 40, 44, 52, 118, 122, 124, 130, 184, 188, 194, 200],
        },
        versus(
            "parry",
            |s| place(s, &[(-8.0, 1.0), (6.0, -1.0)]),
            vec![Hold(0, 5, 6, R, ATTACK), Hold(1, 1, 18, N, SHIELD)],
        ),
        versus(
            "break",
            |s| {
                place(s, &[(-8.0, 1.0), (6.0, -1.0)]);
                s.fighters[1].shield = 3.0;
            },
            vec![Hold(1, 1, 60, N, SHIELD)],
        ),
        versus(
            "clank",
            |s| place(s, &[(-13.0, 1.0), (13.0, -1.0)]),
            vec![Hold(0, 5, 6, R, ATTACK), Hold(1, 5, 6, L, ATTACK)],
        ),
        Scene {
            fighters: &[1, 0],
            shots: (14..=46).step_by(4).collect(),
            ..versus(
                "reflect",
                |s| place(s, &[(-25.0, 1.0), (30.0, -1.0)]),
                vec![Hold(0, 5, 6, N, SPECIAL), Hold(1, 5, 6, N, SPECIAL)],
            )
        },
        Scene {
            fighters: &[1, 0],
            ..versus(
                "armor",
                |s| place(s, &[(-8.0, 1.0), (10.0, -1.0)]),
                vec![Hold(0, 5, 6, D, SPECIAL), Hold(1, 5, 6, L, ATTACK)],
            )
        },
        Scene {
            shots: vec![4, 7, 10, 13, 16, 24, 40, 46, 56],
            ..versus(
                "ledge",
                |s| {
                    place(s, &[(-89.0, 1.0), (89.0, -1.0)]);
                    for f in &mut s.fighters[..2] {
                        f.pos.y = 4.0;
                        f.last_pos = f.pos;
                        f.floor = sim::NONE;
                        f.action = sim::Action::Air;
                    }
                },
                vec![Hold(0, 40, 42, U, 0), Hold(1, 40, 42, N, ATTACK)],
            )
        },
        Scene {
            shots: vec![60, 66, 72, 90, 130],
            rules: Rules::default(),
            ..versus(
                "time",
                |s| {
                    place(s, &[(-40.0, 1.0), (40.0, -1.0)]);
                    s.phase = sim::Phase::Fight;
                    s.time_left = 60;
                    s.fighters[1].stocks = 2;
                },
                vec![],
            )
        },
        Scene {
            shots: vec![60, 76, 80, 84, 100, 150],
            rules: Rules::default(),
            ..versus(
                "game",
                |s| {
                    place(s, &[(50.0, 1.0), (62.0, -1.0)]);
                    s.phase = sim::Phase::Fight;
                    s.fighters[1].percent = 165.0;
                    s.fighters[1].stocks = 1;
                },
                vec![Hold(0, 5, 6, R, ATTACK)],
            )
        },
        Scene {
            shots: vec![2, 20, 60, 140, 150, 160, 200],
            rules: Rules { training: false, final_smash: true, ..Rules::default() },
            ..versus(
                "sudden",
                |s| {
                    place(s, &[(-40.0, 1.0), (40.0, -1.0)]);
                    s.phase = sim::Phase::Fight;
                    s.time_left = 130;
                    s.fighters[0].meter = 0;
                    s.fighters[0].meter_ready = 600;
                },
                vec![],
            )
        },
        Scene {
            fighters: &[0, 1],
            shots: (5..=20).collect(),
            ..versus(
                "fast_fall",
                |s| {
                    place(s, &[(-20.0, 1.0), (20.0, -1.0)]);
                    for f in &mut s.fighters[..2] {
                        f.pos.y = 60.0;
                        f.last_pos = f.pos;
                        f.floor = sim::NONE;
                        f.action = sim::Action::Air;
                    }
                },
                vec![Hold(0, 6, 20, D, 0), Hold(1, 6, 20, D, 0)],
            )
        },
        slow_ko("star", false),
        slow_ko("screen", true),
        Scene {
            name: "away",
            seed: 7,
            stage: 1,
            fighters: &[0, 1],
            rules: Rules { training: false, time: 0, ..Rules::default() },
            prepare: |s| {
                place(s, &[(0.0, 1.0), (30.0, -1.0)]);
                s.phase = sim::Phase::Fight;
                s.fighters[0].stocks = 1;
                for (f, x) in s.fighters.iter_mut().zip([-205.0, 100.0]) {
                    f.pos = vec2(x, 60.0);
                    f.last_pos = f.pos;
                    f.floor = sim::NONE;
                    f.action = sim::Action::Air;
                }
            },
            script: vec![],
            cpus: false,
            overlay: Overlay::default(),
            shots: vec![2, 10, 20, 30, 40, 60, 70, 80, 100, 130, 180, 230],
        },
    ]
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().ok_or("where should the pictures go?")?);
    let only = args.next().unwrap_or_else(|| "all".into());
    let size = args.next().unwrap_or_else(|| "1280x720".into());
    let (w, h) = size.split_once('x').ok_or("the size looks like 1280x720")?;
    let size = [w.parse::<u32>()?, h.parse::<u32>()?];

    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let content = content::load(root)?;
    let pages = AtlasImage::load(&content.atlas, &root.join("assets"))?;
    let instance = wgpu::Instance::default();
    let mut renderer = pollster::block_on(Renderer::new(&instance, None, size, &pages))?;
    std::fs::create_dir_all(&out)?;
    for scene in scenes().iter().filter(|s| only == "all" || only == s.name) {
        play(&content, scene, None, size, &mut renderer, &out)?;
    }
    if only == "sweep" {
        sweep(&content, size, &mut renderer, &out)?;
    }
    Ok(())
}

/// Every move of every fighter with its hitboxes, on the frames where one appears or leaves.
fn sweep(content: &Content, size: [u32; 2], renderer: &mut Renderer, out: &Path) -> Result<(), Box<dyn Error>> {
    for fighters in [&[0, 1], &[1, 0], &[2, 1]] {
        for (i, mv) in content.game.fighters[usize::from(fighters[0])].moves.iter().enumerate() {
            let mut shots: Vec<u32> =
                mv.hitboxes.iter().flat_map(|h| [h.frames.0, h.frames.0 + 2, h.frames.1]).map(u32::from).collect();
            shots.sort_unstable();
            shots.dedup();
            let every = shots.len().div_ceil(6).max(1);
            let scene = Scene {
                shots: shots.into_iter().step_by(every).collect(),
                overlay: Overlay { hitboxes: true, no_hud: true, ..Overlay::default() },
                ..crash("sweep", fighters, |s| place(s, &[(0.0, 1.0), (75.0, -1.0)]))
            };
            play(content, &scene, Some(i as u8), size, renderer, out)?;
        }
    }
    Ok(())
}

/// With `mv`, the first fighter is made to start that move on the first tick.
fn play(
    content: &Content,
    scene: &Scene,
    mv: Option<u8>,
    size: [u32; 2],
    renderer: &mut Renderer,
    out: &Path,
) -> Result<(), Box<dyn Error>> {
    let mut entrants = [None; 4];
    for (slot, &fighter) in entrants.iter_mut().zip(scene.fighters) {
        *slot = Some(Entrant { fighter, ..Entrant::default() });
    }
    let setup = MatchSetup { stage: scene.stage, rules: scene.rules, entrants, seed: scene.seed };
    let mut state = sim::new_match(&content.game, &setup);
    (scene.prepare)(&mut state);
    let mut name = scene.name.to_owned();
    if let Some(mv) = mv {
        let def = &content.game.fighters[usize::from(scene.fighters[0])];
        let chosen = &def.moves[usize::from(mv)];
        name = format!("{name}-{}-{mv:02}-{}", def.name, chosen.name.replace(' ', "_"));
        let f = &mut state.fighters[0];
        (f.action, f.mv, f.attack, f.frame, f.length) = (sim::Action::Move, mv, mv, 0, chosen.total);
        f.action_serial += 1;
        if chosen.kind == sim::data::MoveKind::Aerial {
            f.pos.y = 45.0;
            f.last_pos = f.pos;
            f.floor = sim::NONE;
        }
    }
    let looks = std::array::from_fn(|i| PlayerLook { palette: [0, 0, 2, 2][i], tag: format!("P{}", i + 1) });
    let mut view = View::new(content, &state, &looks);
    let mut list = DrawList::new();
    let mut events = Events::default();
    let mut players: [Cpu; 4] = std::array::from_fn(|i| Cpu::new(9, scene.seed + i as u64));
    let pixels = size.map(|v| v as f32);
    for tick in 1..=scene.shots.iter().copied().max().unwrap_or(0) {
        let mut inputs = [Input::default(); 4];
        for Hold(player, from, to, stick, buttons) in &scene.script {
            if (*from..=*to).contains(&tick) {
                inputs[*player] = Input::new(vec2(stick[0], stick[1]), *buttons);
            }
        }
        if scene.cpus {
            inputs = std::array::from_fn(|i| players[i].think(&content.game, &state, i as u8));
        }
        events.clear();
        sim::step(&content.game, &mut state, &inputs, &mut events);
        view.tick(content, &state, events.as_slice());
        for alpha in [0.5, 1.0] {
            view.frame(content, alpha, 1.0 / 120.0, pixels, &scene.overlay, &mut list);
        }
        if scene.shots.contains(&tick) {
            let picture = pollster::block_on(renderer.capture(&list))?;
            picture.write_png(&out.join(format!("{name}-{tick:03}.png")))?;
        }
    }
    println!("{name}: {} quads in the last frame", list.quads());
    Ok(())
}
