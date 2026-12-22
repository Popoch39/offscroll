//! Writes every sound, both tracks and a scripted fight as WAV files, to listen to or to measure.
//!
//! cargo run --release -p audio --example sounds -- <folder> [minutes of music]

use std::fs;
use std::io;
use std::path::Path;

use audio::{Control, Mixer, Sound, Track, mixer};
use sim::data::{Attributes, Bounds, Effect, FighterDef, StageDef};
use sim::events::Knockout;
use sim::{Event, GameData, MatchState, vec2};

const RATE: u32 = 48_000;
/// An audio device asks for small blocks.
const BLOCK: usize = 480;

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let folder = args.next().ok_or_else(|| io::Error::other("usage: sounds <folder> [minutes of music]"))?;
    let minutes: f32 = args.next().and_then(|m| m.parse().ok()).unwrap_or(3.0);
    let folder = Path::new(&folder);
    fs::create_dir_all(folder)?;

    let started = std::time::Instant::now();
    let (mut control, mut mixer) = mixer(RATE);
    println!("synthesis: {} ms", started.elapsed().as_millis());

    for &sound in Sound::ALL {
        let mut out = Vec::new();
        for _ in 0..sound.takes() {
            control.play(sound);
            // Until it has been silent for a fifth of a second. Some sounds begin with a silence.
            let (mut quiet, mut begun) = (0, false);
            while quiet < 20 {
                let block = block(&mut mixer);
                let silent = block.iter().all(|x| x.abs() < 3e-5);
                begun |= !silent;
                quiet = if silent && begun { quiet + 1 } else { 0 };
                out.extend(block);
            }
        }
        save(&folder.join(format!("{}.wav", sound.name())), &out)?;
    }

    save(&folder.join("fight.wav"), &fight(&mut control, &mut mixer))?;
    for (track, name) in [(Track::Menu, "music_menu"), (Track::Battle, "music_battle")] {
        control.music(None);
        for _ in 0..500 {
            block(&mut mixer);
        }
        control.music(Some(track));
        let blocks = (minutes * 60.0 * RATE as f32) as usize / BLOCK;
        let out: Vec<f32> = (0..blocks).flat_map(|_| block(&mut mixer)).collect();
        save(&folder.join(format!("{name}.wav")), &out)?;
    }
    Ok(())
}

fn block(mixer: &mut Mixer) -> [f32; BLOCK * 2] {
    let mut out = [0.0; BLOCK * 2];
    mixer.fill(&mut out);
    out
}

/// Forty seconds of a plausible match: exchanges that grow, a parry, a shield break and two KOs, over music.
fn fight(control: &mut Control, mixer: &mut Mixer) -> Vec<f32> {
    let fighter = |weight| FighterDef { attributes: Attributes { weight, ..Default::default() }, ..Default::default() };
    let camera = Bounds { left: -170.0, right: 170.0, top: 130.0, bottom: -80.0 };
    let data = GameData {
        fighters: vec![fighter(82.0), fighter(127.0)],
        stages: vec![StageDef { camera, ..Default::default() }],
    };
    let mut state = MatchState::default();
    state.fighters[1].def = 1;

    let hit = |attacker: u8, x: f32, damage: f32, effect, lethal| Event::Hit {
        attacker,
        victim: 1 - attacker,
        at: vec2(x, 10.0),
        damage,
        knockback: damage * 7.0,
        angle: 45.0,
        effect,
        hitlag: 8,
        lethal,
        signed: damage == 14.0,
    };
    let jump = |fighter, x, in_air| Event::Jumped { fighter, at: vec2(x, 0.0), in_air };
    let land = |fighter, x, hard| Event::Landed { fighter, at: vec2(x, 0.0), hard };
    let mut script = vec![
        (1, Event::Countdown(3)),
        (60, Event::Countdown(2)),
        (120, Event::Countdown(1)),
        (180, Event::Countdown(0)),
        (1000, Event::Parried { attacker: 1, victim: 0, at: vec2(20.0, 8.0) }),
        (1012, hit(0, 25.0, 15.0, Effect::Slash, false)),
        (1160, Event::ShieldBroken { fighter: 0, at: vec2(-40.0, 0.0) }),
        (1240, Event::ChargeStarted { fighter: 1 }),
        (1300, hit(1, -40.0, 24.0, Effect::Toll, true)),
        (1345, Event::Knockout { fighter: 0, by: 1, at: vec2(-240.0, 60.0), kind: Knockout::Side }),
        (1450, Event::Respawned { fighter: 0, at: vec2(0.0, 60.0) }),
        (1900, hit(0, 60.0, 14.0, Effect::Slash, false)),
        (2060, hit(0, 70.0, 19.0, Effect::Electric, true)),
        (2110, Event::Knockout { fighter: 1, by: 0, at: vec2(90.0, 190.0), kind: Knockout::Star }),
        (2150, Event::MatchEnded { winner: 0 }),
    ];
    // A steady exchange underneath.
    for i in 0..26 {
        let tick = 200 + i * 62;
        let who = (i % 2) as u8;
        let x = -60.0 + (i * 37 % 120) as f32;
        let damage = 2.0 + (i * 7 % 16) as f32;
        let effect = [Effect::Slash, Effect::Toll, Effect::Slash, Effect::Normal][(i % 4) as usize];
        script.extend([
            (tick, Event::Dashed { fighter: who, at: vec2(x, 0.0) }),
            (tick + 9, jump(who, x, i % 3 == 0)),
            (
                tick + 24,
                if i % 5 == 0 {
                    Event::Shielded { attacker: who, victim: 1 - who, at: vec2(x, 8.0), damage }
                } else {
                    hit(who, x, damage, effect, false)
                },
            ),
            (tick + 40, land(who, x, i % 4 == 0)),
        ]);
    }

    control.music(Some(Track::Battle));
    let mut out = Vec::new();
    for tick in 1..2460 {
        state.tick = tick;
        let now: Vec<Event> = script.iter().filter(|(at, _)| *at == tick).map(|(_, e)| *e).collect();
        control.events(&data, &state, &now);
        let mut buffer = vec![0.0; RATE as usize / 60 * 2];
        mixer.fill(&mut buffer);
        out.extend(buffer);
    }
    out
}

fn save(path: &Path, stereo: &[f32]) -> io::Result<()> {
    let bytes = stereo.len() as u32 * 4;
    let mut wav = Vec::with_capacity(44 + bytes as usize);
    wav.extend(b"RIFF");
    wav.extend((36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    // Format 3: 32-bit floats, two channels.
    wav.extend(3u16.to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 8).to_le_bytes());
    wav.extend(8u16.to_le_bytes());
    wav.extend(32u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    wav.extend(stereo.iter().flat_map(|x| x.to_le_bytes()));
    fs::write(path, wav)
}
