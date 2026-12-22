//! The two pieces of music, and the band that plays them.
//!
//! Nothing is recorded as a loop. The band reads the form one sixteenth at a time, picks phrases, grooves and
//! ornaments as it goes, and starts again without a seam.
//!
//! Notation, one character per sixteenth and sixteen per bar:
//! - melodies: letters from `a` climb the five-note scale, `.` lets the last note ring, `-` holds a blown note;
//! - drums: `1` to `9` is the strength of a stroke;
//! - bass: `r` root, `f` fifth, `o` octave.

use sim::rng::Rng;

use crate::Track;
use crate::instruments::{Instrument, SWEEP_LENGTH};

type Phrase = [&'static str; 8];
type Groove = &'static [(Instrument, &'static str)];

/// Chord letter, bass note, accompaniment figures.
type Chord = (u8, f32, &'static [&'static str]);

#[derive(Debug)]
struct Style {
    tempo: f32,
    /// Makes both tracks equally loud to the ear.
    level: f32,
    /// Delay of every second sixteenth, as a part of its length.
    swing: f32,
    /// Semitones above D.
    scale: [f32; 5],
    chords: &'static [Chord],
    bass: &'static [&'static str],
    form: &'static [&'static Section],
}

#[derive(Debug)]
struct Section {
    bars: usize,
    /// One letter per bar.
    chords: &'static str,
    theme: &'static [Phrase],
    /// Doubles the theme an octave lower.
    doubled: bool,
    lead: &'static [Phrase],
    figures: f32,
    bass: f32,
    reeds: f32,
    bell: f32,
    grooves: &'static [Groove],
    /// Bars before another groove is picked.
    hold: usize,
    /// Played on the last bar.
    fills: &'static [Groove],
}

const EMPTY: Section = Section {
    bars: 8,
    chords: "D",
    theme: &[],
    doubled: false,
    lead: &[],
    figures: 0.0,
    bass: 0.0,
    reeds: 0.0,
    bell: 0.0,
    grooves: &[],
    hold: 4,
    fills: &[],
};

use Instrument::{Block, Chu, Kane, Odaiko, Rim, Shaker, Shime};

// ---------------------------------------------------------------- battle

const BATTLE_THEMES: &[Phrase] = &[
    [
        "f..h..g.f..d..e.",
        "f.....d.e.d.c...",
        "e..f..e.h..f..e.",
        "g..d..g.h.g.d...",
        "f..h..g.f..d..e.",
        "f..i....h.g.f...",
        "j..i..h.f..h..i.",
        "g.......d.e.g...",
    ],
    [
        "f..h..i.h..f..g.",
        "f.....d.f.g.h...",
        "j..h..f.j..i..h.",
        "i..g..d.g.i.g...",
        "f..h..i.k..i..h.",
        "i.....h.g.f.d...",
        "e..f..h.j..i..h.",
        "g..g..g.i.......",
    ],
    [
        "f.......h...g...",
        "f.....d.........",
        "e.......h...f...",
        "g.......d...e...",
        "f.......i...h...",
        "g..h..g.f.......",
        "j.......i...h...",
        "g.......i.......",
    ],
];

const BATTLE_LEADS: &[Phrase] = &[
    [
        "f-------h---g-f-",
        "g-----------d---",
        "f-----g-h-----g-",
        "f---------------",
        "j-------i---h---",
        "i-----h-g-------",
        "g-----f-g-h-g-d-",
        "i-------------..",
    ],
    [
        "h---g---f-----d-",
        "g-------i-------",
        "h-----g-f---d---",
        "f-----------g-h-",
        "j-----i-h---f---",
        "g---h---i-----j-",
        "i-------g-------",
        "g-----------....",
    ],
    [
        "f---h---j-------",
        "i-----g-d-------",
        "f---g---h---i---",
        "h-------f-------",
        "f---h---j---i-h-",
        "i-------g---h-g-",
        "d-------g-------",
        "i-----g-d-----..",
    ],
];

const BATTLE_ANSWERS: &[Phrase] = &[
    [
        "................",
        "........i---h-g-",
        "f-----------....",
        "........i---g---",
        "................",
        "........k-----i-",
        "h-------f---h---",
        "g-----------....",
    ],
    [
        "................",
        "............h-i-",
        "j-------h-------",
        "i-----------....",
        "................",
        "........h-g-f-d-",
        "f---------------",
        "g-----------....",
    ],
];

const BATTLE_QUIET: &[Phrase] = &[
    [
        "a...d...f.......",
        "....g...h.......",
        "e...f...h.......",
        "....d...g.......",
        "a...d...f...i...",
        "....h...g.......",
        "e...f...j.......",
        "g.......d.......",
    ],
    [
        "f.......d.......",
        "a.....d.f.......",
        "e.......f...h...",
        "g...........d...",
        "f...g...h.......",
        "i.......f.......",
        "h...f...e.......",
        "d.......g.......",
    ],
];

const BATTLE_LOW: &[Phrase] = &[[
    "................",
    "............c-b-",
    "c---------------",
    "b-------d-------",
    "................",
    "............f-g-",
    "h---------------",
    "g---------------",
]];

const BATTLE_GROOVES: &[Groove] = &[
    &[
        (Odaiko, "9.....6...8....."),
        (Chu, "....5..4....5.4."),
        (Shime, "6.3.5.3.6.3.5.34"),
        (Rim, "....7.......7..."),
        (Shaker, "3.2.4.2.3.2.4.2."),
    ],
    &[
        (Odaiko, "9..6......8..6.."),
        (Chu, "......5.5.....56"),
        (Shime, "6.345.3.6.345.3."),
        (Rim, "....7.......7..5"),
        (Shaker, "3.2.4.2.3.2.4.2."),
    ],
    &[
        (Odaiko, "9...7.6.8...7.6."),
        (Chu, "..4...4...4...45"),
        (Shime, "7.447.447.447.44"),
        (Rim, "....8.......8..."),
    ],
    &[
        (Odaiko, "9.....7..7......"),
        (Chu, "...5....5..5.5.."),
        (Shime, "6.3.6.3.6.3.6.33"),
        (Rim, "....7..4....7..."),
        (Shaker, "2.4.2.4.2.4.2.4."),
    ],
];

const BATTLE_FILLS: &[Groove] = &[
    &[
        (Odaiko, "9.......9......."),
        (Chu, "5.5.6.6.77778888"),
        (Shime, "6.3.5.3........."),
        (Rim, "............8.8."),
    ],
    &[(Odaiko, "9..8..8.9..8..9."), (Chu, "..5..5..6.66.777"), (Rim, "....8......8..8.")],
    &[(Odaiko, "9..............."), (Shime, "3344455566677889"), (Chu, "............6.78")],
];

/// Drums alone, one figure per bar.
const BATTLE_BREAK: &[Groove] = &[
    &[(Odaiko, "9..9..9.9...9..."), (Shime, "3.3.3.3.3.3.3.3.")],
    &[(Chu, "8.88..8.88..8.88"), (Odaiko, "9..............."), (Shime, "3.3.3.3.3.3.3.3.")],
    &[(Odaiko, "9.....9.9......."), (Rim, "..88....8.8.8888"), (Shime, "3.3.3.3.3.3.3.3.")],
    &[(Odaiko, "9..9....9..9...."), (Chu, "....7777....8888")],
    &[(Rim, "8..8..8...8.8..."), (Odaiko, "9.......9......."), (Shime, "5.445.445.445.44")],
];

const BATTLE_CALM: &[Groove] = &[
    &[(Odaiko, "7.........4....."), (Shaker, "2...3...2...3...")],
    &[(Odaiko, "7.............4."), (Kane, "........3......."), (Shaker, "2...3...2...3...")],
];

const BATTLE_RISE: &[Groove] =
    &[&[(Odaiko, "9...7...8...7..."), (Shime, "4.3.4.3.5.4.5.45"), (Shaker, "2.3.2.3.3.4.3.4.")]];

const BATTLE_INTRO: Section = Section {
    bars: 4,
    chords: "DDDA",
    figures: 0.8,
    bass: 0.8,
    reeds: 0.5,
    bell: 0.8,
    grooves: BATTLE_RISE,
    fills: BATTLE_FILLS,
    ..EMPTY
};
const BATTLE_A: Section = Section {
    chords: "DDBCDDBA",
    theme: BATTLE_THEMES,
    figures: 0.45,
    bass: 1.0,
    reeds: 0.4,
    grooves: BATTLE_GROOVES,
    fills: BATTLE_FILLS,
    ..EMPTY
};
const BATTLE_A_ANSWERED: Section = Section { doubled: true, lead: BATTLE_ANSWERS, ..BATTLE_A };
const BATTLE_B: Section = Section {
    chords: "BCDDBCAA",
    lead: BATTLE_LEADS,
    figures: 0.75,
    bass: 1.0,
    reeds: 0.8,
    grooves: BATTLE_GROOVES,
    fills: BATTLE_FILLS,
    ..EMPTY
};
const BATTLE_DRUMS: Section =
    Section { reeds: 0.35, bell: 0.6, grooves: BATTLE_BREAK, hold: 1, fills: BATTLE_FILLS, ..EMPTY };
const BATTLE_C: Section = Section {
    chords: "DDBCDDBA",
    theme: BATTLE_QUIET,
    lead: BATTLE_LOW,
    bass: 0.5,
    reeds: 1.0,
    bell: 0.9,
    grooves: BATTLE_CALM,
    fills: BATTLE_RISE,
    ..EMPTY
};
const BATTLE_BUILD: Section = Section {
    bars: 4,
    chords: "GBCA",
    figures: 0.9,
    bass: 0.9,
    reeds: 0.7,
    grooves: BATTLE_RISE,
    fills: BATTLE_FILLS,
    ..EMPTY
};

const BATTLE: Style = Style {
    tempo: 126.0,
    level: 1.0,
    swing: 0.05,
    scale: [0.0, 2.0, 3.0, 7.0, 8.0],
    chords: &[
        (b'D', 38.0, &["a.d.a.e.a.d.c.d.", "a..a..d.a..a.d.e", "a.d.f.d.a.d.e.d."]),
        (b'B', 34.0, &["e.f.e.h.e.f.h.f.", "e..e..f.e..e.f.h"]),
        (b'C', 36.0, &["b.d.b.g.b.d.g.d.", "b..b..d.b..b.d.g"]),
        (b'A', 33.0, &["d.g.d.h.d.g.e.g.", "d..d..g.d..d.e.g"]),
        (b'G', 43.0, &["e.f.e.i.e.f.i.f.", "e..e..f.e..e.f.i"]),
    ],
    bass: &["r..r..r.o..r..r.", "r.....r.r...r.o.", "r.r.r.o.r.r.f.r."],
    form: &[
        &BATTLE_INTRO,
        &BATTLE_A,
        &BATTLE_A_ANSWERED,
        &BATTLE_B,
        &BATTLE_DRUMS,
        &BATTLE_A,
        &BATTLE_C,
        &BATTLE_BUILD,
        &BATTLE_B,
        &BATTLE_A_ANSWERED,
        &BATTLE_C,
        &BATTLE_DRUMS,
        &BATTLE_B,
        &BATTLE_BUILD,
    ],
};

// ---------------------------------------------------------------- menu

const MENU_THEMES: &[Phrase] = &[
    [
        "d.......f...g...",
        "f.....e.d.......",
        "c.......d...e...",
        "d...........b...",
        "d.......f...g...",
        "h.....g.f.....e.",
        "c...d...e.......",
        "d...............",
    ],
    [
        "f.......d...f...",
        "e.....f.g.......",
        "h.......g...e...",
        "g...........d...",
        "f.......g...h...",
        "i.....h.g.....f.",
        "e...f...h.......",
        "g...............",
    ],
    [
        "d...f...i.......",
        "g.....f.e.......",
        "h.....g.e...c...",
        "d.......g.......",
        "i.......h...g...",
        "f.....g.e.......",
        "c...e...h...g...",
        "d...............",
    ],
];

const MENU_LEADS: &[Phrase] = &[
    [
        "e-------d---e---",
        "g-----------f-e-",
        "f---------------",
        "d-----------....",
        "h-------g---e---",
        "g-----f-e-------",
        "d---e---f-------",
        "f-----------....",
    ],
    [
        "c-------e-------",
        "d-----e-g-------",
        "i-------h---g---",
        "f-------------..",
        "e-----g-h-------",
        "g-------e---d---",
        "f---------------",
        "................",
    ],
];

const MENU_GROOVES: &[Groove] = &[
    &[(Odaiko, "6.............3."), (Block, "....4.....3....."), (Shaker, "2...3...2...3...")],
    &[(Odaiko, "6.........4....."), (Block, "......4.....4.3."), (Shaker, "2.1.3.1.2.1.3.1.")],
    &[(Odaiko, "6..............."), (Rim, "....3.......3..."), (Chu, "..........3...3.")],
];

const MENU_SPARSE: &[Groove] = &[&[(Odaiko, "5...............")], &[(Odaiko, "5.........3....."), (Block, "............2...")]];

const MENU_FILLS: &[Groove] = &[
    &[(Odaiko, "6.....4........."), (Chu, "........3.4.4.5."), (Shaker, "2...3...2...3...")],
    &[(Odaiko, "6..............."), (Kane, "........3......."), (Block, "..........3.4.3.")],
];

const MENU_INTRO: Section =
    Section { bars: 4, chords: "DGDG", figures: 0.6, reeds: 0.9, bell: 0.9, grooves: MENU_SPARSE, ..EMPTY };
const MENU_A: Section = Section {
    chords: "DBGADBGD",
    theme: MENU_THEMES,
    figures: 0.35,
    bass: 0.7,
    reeds: 0.6,
    bell: 0.45,
    grooves: MENU_GROOVES,
    fills: MENU_FILLS,
    ..EMPTY
};
const MENU_B: Section = Section {
    chords: "GADBGADD",
    lead: MENU_LEADS,
    figures: 0.6,
    bass: 0.8,
    reeds: 0.8,
    grooves: MENU_GROOVES,
    fills: MENU_FILLS,
    ..EMPTY
};
const MENU_C: Section = Section {
    chords: "BGDABGAA",
    theme: MENU_THEMES,
    reeds: 1.0,
    bell: 0.8,
    grooves: MENU_SPARSE,
    fills: MENU_FILLS,
    ..EMPTY
};

const MENU: Style = Style {
    tempo: 92.0,
    level: 1.5,
    swing: 0.12,
    scale: [0.0, 2.0, 5.0, 7.0, 9.0],
    chords: &[
        (b'D', 38.0, &["a...d...f...d...", "a.d.f...g...f...", "a.......d...f..."]),
        (b'B', 35.0, &["e...f...i...f...", "e.f.i...f......."]),
        (b'G', 43.0, &["c...e...f...h...", "c.e.f...e......."]),
        (b'A', 33.0, &["d...g...d...i...", "d.g.i...g......."]),
    ],
    bass: &["r.......f.......", "r.....r.o......."],
    form: &[&MENU_INTRO, &MENU_A, &MENU_B, &MENU_A, &MENU_C, &MENU_B, &MENU_INTRO, &MENU_C, &MENU_A, &MENU_B],
};

// ---------------------------------------------------------------- the band

/// One note for the mixer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Note {
    pub instrument: Instrument,
    pub midi: f32,
    pub take: usize,
    pub gain: f32,
    pub pan: f32,
    /// Seconds.
    pub delay: f32,
    /// Seconds before the note is let go. Infinite to let it ring.
    pub length: f32,
}

#[derive(Debug)]
pub(crate) struct Band {
    style: &'static Style,
    /// Seconds in a sixteenth.
    pub step_length: f32,
    section: usize,
    bar: usize,
    step: usize,
    rng: Rng,
    theme: usize,
    lead: usize,
    figure: usize,
    bass: usize,
    groove: usize,
    fill: usize,
}

const D4: f32 = 62.0;
const RING: f32 = f32::INFINITY;

impl Band {
    pub fn new(track: Track) -> Band {
        let style = match track {
            Track::Menu => &MENU,
            Track::Battle => &BATTLE,
        };
        Band {
            style,
            step_length: 60.0 / style.tempo / 4.0,
            section: 0,
            bar: 0,
            step: 0,
            rng: Rng::new(track as u64 + 11),
            theme: 0,
            lead: 0,
            figure: 0,
            bass: 0,
            groove: 0,
            fill: 0,
        }
    }

    /// Plays one sixteenth and moves to the next.
    pub fn step(&mut self, play: &mut impl FnMut(Note)) {
        let style = self.style;
        let section = style.form[self.section];
        if self.step == 0 {
            self.choose(section);
        }
        let &(_, root, figures) = self.chord(section);
        // Off-beats lean back a little.
        let late = if self.step % 2 == 1 { style.swing * self.step_length } else { 0.0 };

        if self.step == 0 {
            self.downbeat(section, root, play);
        }
        if let Some(phrase) = section.theme.get(self.theme) {
            self.theme(section, phrase, late, play);
        }
        if let Some(phrase) = section.lead.get(self.lead) {
            self.lead(phrase, play);
        }
        if section.figures > 0.0
            && let Some(degree) = letter(figures[self.figure % figures.len()], self.step)
        {
            let accent = if self.step == 0 { 1.0 } else { 0.8 };
            let gain = section.figures * accent * 0.75;
            let midi = self.pitch(degree) - 12.0;
            self.play(play, Instrument::Zither, midi, gain, late, RING);
        }
        if section.bass > 0.0 {
            let line = style.bass[self.bass].as_bytes();
            let interval = match line[self.step] {
                b'r' => Some(0.0),
                b'f' => Some(7.0),
                b'o' => Some(12.0),
                _ => None,
            };
            if let Some(interval) = interval {
                let accent = if self.step == 0 { 1.0 } else { 0.8 };
                // One string: each note lasts until the next one.
                let steps = 1 + line[self.step + 1..].iter().take_while(|c| **c == b'.').count();
                let length = self.step_length * steps as f32 - 0.03;
                self.play(play, Instrument::Bass, root + interval, section.bass * accent, late, length);
            }
        }
        self.drums(section, late, play);
        self.advance(section);
    }

    /// Picks what to play when a bar begins.
    fn choose(&mut self, section: &Section) {
        if self.bar == 0 {
            self.theme = self.other(self.theme, section.theme.len());
            self.lead = self.other(self.lead, section.lead.len());
            self.fill = self.other(self.fill, section.fills.len());
        }
        if self.bar.is_multiple_of(section.hold) {
            self.groove = self.other(self.groove, section.grooves.len());
        }
        if self.bar.is_multiple_of(4) {
            self.bass = self.other(self.bass, self.style.bass.len());
        }
        self.figure = self.rng.below(6) as usize;
    }

    /// Any choice but the last one.
    fn other(&mut self, last: usize, count: usize) -> usize {
        match count {
            0 | 1 => 0,
            _ if last >= count => self.rng.below(count as u32) as usize,
            _ => (last + 1 + self.rng.below(count as u32 - 1) as usize) % count,
        }
    }

    fn chord(&self, section: &Section) -> &'static Chord {
        let letters = section.chords.as_bytes();
        let wanted = letters[self.bar % letters.len()];
        self.style.chords.iter().find(|c| c.0 == wanted).unwrap_or(&self.style.chords[0])
    }

    fn pitch(&self, degree: usize) -> f32 {
        D4 + self.style.scale[degree % 5] + 12.0 * (degree / 5) as f32
    }

    /// Long notes and accents that mark the form.
    fn downbeat(&mut self, section: &Section, root: f32, play: &mut impl FnMut(Note)) {
        let bar_length = self.step_length * 16.0;
        if section.reeds > 0.0 {
            // Root, fifth and octave in the middle register: open enough for every phrase above.
            let base = if root < 41.0 { root + 12.0 } else { root };
            for (interval, gain) in [(0.0, 0.8), (7.0, 0.7), (12.0, 0.6)] {
                let gain = section.reeds * gain;
                self.play(play, Instrument::Reeds, base + interval, gain, 0.0, bar_length);
            }
        }
        if section.bell > 0.0 && self.bar.is_multiple_of(4) {
            self.play(play, Instrument::Bell, 50.0, section.bell, 0.0, RING);
        }
        if self.bar == 0 && section.bass >= 0.9 {
            self.play(play, Instrument::Kane, D4, 0.8, 0.0, RING);
        }
        if self.bar + 1 == section.bars && !section.fills.is_empty() {
            let delay = bar_length - SWEEP_LENGTH;
            self.play(play, Instrument::Sweep, D4, 0.8, delay, RING);
        }
    }

    fn theme(&mut self, section: &Section, phrase: &Phrase, late: f32, play: &mut impl FnMut(Note)) {
        let Some(degree) = letter(phrase[self.bar % 8], self.step) else { return };
        let accent = if self.step.is_multiple_of(8) { 1.0 } else { 0.84 };
        let mut delay = late;
        // A quick upper neighbour before the note, as a player's left hand would add.
        if self.step.is_multiple_of(4) && self.rng.chance(14) {
            self.play(play, Instrument::Zither, self.pitch(degree + 1), 0.45, delay, 0.05);
            delay += 0.055;
        }
        self.play(play, Instrument::Zither, self.pitch(degree), accent, delay, RING);
        if section.doubled {
            self.play(play, Instrument::Zither, self.pitch(degree) - 12.0, accent * 0.6, delay + 0.008, RING);
        }
    }

    fn lead(&mut self, phrase: &Phrase, play: &mut impl FnMut(Note)) {
        let Some(degree) = letter(phrase[self.bar % 8], self.step) else { return };
        let position = self.bar % 8 * 16 + self.step;
        let held = (position + 1..128).take_while(|p| phrase[p / 16].as_bytes()[p % 16] == b'-').count();
        // Let go slightly early, to breathe.
        let length = self.step_length * (held as f32 + 0.86);
        let gain = if held >= 6 { 1.0 } else { 0.88 };
        self.play(play, Instrument::Flute, self.pitch(degree), gain, 0.0, length);
    }

    fn drums(&mut self, section: &Section, late: f32, play: &mut impl FnMut(Note)) {
        let last = self.bar + 1 == section.bars;
        let fill = if last { section.fills.get(self.fill) } else { None };
        let Some(groove) = fill.or(section.grooves.get(self.groove)) else { return };
        for (instrument, strokes) in *groove {
            let strength = strokes.as_bytes()[self.step];
            if strength.is_ascii_digit() {
                let gain = (f32::from(strength - b'0') / 9.0).powf(1.4);
                self.play(play, *instrument, D4, gain, late, RING);
            }
        }
    }

    /// Adds the small differences of a human hand.
    fn play(&mut self, play: &mut impl FnMut(Note), instrument: Instrument, midi: f32, gain: f32, delay: f32, length: f32) {
        let loose = self.rng.below(1000) as f32 / 1000.0;
        let touch = self.rng.below(1000) as f32 / 1000.0;
        let seat = instrument.seat();
        play(Note {
            instrument,
            midi,
            take: self.rng.below(12) as usize,
            gain: gain * (0.9 + 0.1 * touch) * seat.gain * self.style.level,
            pan: seat.pan,
            delay: delay + loose * 0.006,
            length,
        });
    }

    fn advance(&mut self, section: &Section) {
        self.step += 1;
        if self.step == 16 {
            self.step = 0;
            self.bar += 1;
        }
        if self.bar == section.bars {
            self.bar = 0;
            self.section += 1;
        }
        if self.section == self.style.form.len() {
            // The introduction is only for the first time.
            self.section = 1;
        }
    }
}

fn letter(bar: &str, step: usize) -> Option<usize> {
    let c = bar.as_bytes()[step];
    c.is_ascii_lowercase().then(|| usize::from(c - b'a'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn styles() -> [&'static Style; 2] {
        [&MENU, &BATTLE]
    }

    #[test]
    fn every_line_of_the_score_is_well_formed() {
        for style in styles() {
            let bars = |phrases: &[Phrase], allowed: &str| {
                for bar in phrases.iter().flatten() {
                    assert_eq!(bar.len(), 16, "{bar}");
                    assert!(bar.chars().all(|c| allowed.contains(c)), "{bar}");
                }
            };
            for section in style.form {
                bars(section.theme, "abcdefghijk.");
                bars(section.lead, "abcdefghijk.-");
                for c in section.chords.bytes() {
                    assert!(style.chords.iter().any(|chord| chord.0 == c), "{}", section.chords);
                }
                for (_, strokes) in section.grooves.iter().chain(section.fills).copied().flatten() {
                    assert_eq!(strokes.len(), 16, "{strokes}");
                    assert!(strokes.chars().all(|c| "123456789.".contains(c)), "{strokes}");
                }
            }
            for figure in style.chords.iter().flat_map(|c| c.2).chain(style.bass) {
                assert_eq!(figure.len(), 16, "{figure}");
            }
        }
    }

    #[test]
    fn ten_minutes_never_repeat_a_section_exactly() {
        for track in [Track::Menu, Track::Battle] {
            let mut band = Band::new(track);
            let steps = (600.0 / band.step_length) as usize;
            let mut seen = std::collections::HashSet::new();
            let mut section = Vec::new();
            for _ in 0..steps {
                let place = band.section;
                band.step(&mut |n| section.push((n.instrument as usize, n.midi as i32, (n.gain * 1000.0) as i32)));
                if band.section != place {
                    assert!(seen.insert(std::mem::take(&mut section)), "{track:?} repeats itself");
                }
            }
            assert!(seen.len() > 20);
        }
    }
}
