//! The audio thread's end: voices, buses, reverb and limiter. Nothing here allocates, locks or waits.

use crate::bank::Bank;
use crate::bus::{Duck, Glide, Hall, Limiter};
use crate::link::{Play, Receiver};
use crate::score::{Band, Note};
use crate::sound::Bus;
use crate::synth::Clip;
use crate::{Track, Volumes};

/// Frames mixed at once.
const BLOCK: usize = 128;
/// Effects heard at the same time. Music has its own voices, so a busy fight never eats a melody.
const EFFECT_VOICES: usize = 64;
const MUSIC_VOICES: usize = 56;
/// Room for voices that are fading out after losing their place.
const SPARE: usize = 24;
/// Time to fade a voice that loses its place. Short enough to go unnoticed, long enough not to click.
const STEAL: f32 = 0.004;
const SWITCH: f32 = 0.7;
/// Balance of the buses with all sliders at the top.
const EFFECTS_LEVEL: f32 = 0.73;
const MUSIC_LEVEL: f32 = 0.51;
const INTERFACE_LEVEL: f32 = 0.68;

#[derive(Clone, Copy, Debug, Default)]
struct Voice {
    clip: usize,
    /// 32.32 fixed point, so a long note never drifts.
    position: u64,
    step: u64,
    left: f32,
    right: f32,
    send: f32,
    /// Frames before the first sample.
    delay: u32,
    /// What is missing to its full level. A recording started partway rises from silence, or it would click.
    dip: f32,
    dip_step: f32,
    /// Frames before the fade begins.
    hold: u32,
    fade: f32,
    fade_step: f32,
    priority: u8,
    choke: u8,
    serial: u64,
    active: bool,
}

/// One bus before its volume: left, right, and what goes to the hall.
#[derive(Clone, Copy, Debug)]
struct Stem([[f32; BLOCK]; 3]);

#[derive(Debug)]
struct Pool {
    voices: Box<[Voice]>,
    limit: usize,
    serial: u64,
    steal_step: f32,
}

impl Pool {
    fn new(limit: usize, rate: f32) -> Pool {
        Pool {
            voices: vec![Voice::default(); limit + SPARE].into(),
            limit,
            serial: 0,
            steal_step: 1.0 / (STEAL * rate),
        }
    }

    fn start(&mut self, mut voice: Voice) {
        let holding = |v: &Voice| v.active && v.hold > 0;
        if self.voices.iter().filter(|v| holding(v)).count() >= self.limit {
            let weakest = self.voices.iter_mut().filter(|v| holding(v)).min_by_key(|v| (v.priority, v.serial));
            match weakest {
                Some(v) if v.priority <= voice.priority => v.release(self.steal_step),
                _ => return,
            }
        }
        // With every spare slot still fading, more than eighty voices hide the end of the faintest one.
        let slot = self.voices.iter_mut().filter(|v| !holding(v)).min_by(|a, b| {
            let left = |v: &Voice| if v.active { v.fade } else { -1.0 };
            left(a).total_cmp(&left(b))
        });
        if let Some(slot) = slot {
            self.serial += 1;
            voice.serial = self.serial;
            *slot = voice;
        }
    }

    fn release(&mut self, step: f32) {
        for v in self.voices.iter_mut().filter(|v| v.active) {
            v.release(step);
        }
    }

    fn choke(&mut self, group: u8, step: f32) {
        for v in self.voices.iter_mut().filter(|v| v.active && v.choke == group) {
            v.release(step);
        }
    }

    fn stop(&mut self) {
        for v in &mut self.voices {
            v.active = false;
        }
    }

    fn render(&mut self, bank: &Bank, stem: &mut Stem, frames: usize) {
        for lane in &mut stem.0 {
            lane[..frames].fill(0.0);
        }
        for v in self.voices.iter_mut().filter(|v| v.active) {
            v.render(bank.clip(v.clip), stem, frames);
        }
    }
}

impl Voice {
    /// Starts fading out now, never slower than it already does.
    fn release(&mut self, step: f32) {
        if self.delay > 0 {
            self.active = false;
        }
        self.fade_step = if self.hold == 0 { self.fade_step.max(step) } else { step };
        self.hold = 0;
    }

    /// Reads from the current position, and returns how many samples were left to read.
    fn read(&self, wave: &[f32], out: &mut [f32]) -> usize {
        let mut position = self.position;
        for (made, out) in out.iter_mut().enumerate() {
            let at = (position >> 32) as usize;
            let Some(&[a, b, c, d]) = wave.get(at..at + 4).and_then(|w| w.first_chunk::<4>()) else {
                return made;
            };
            // Cubic Hermite between b and c: keeps the treble that a straight line would lose.
            let x = (position as u32) as f32 * (1.0 / 4_294_967_296.0);
            let slope = (c - a) * 0.5;
            let curve = a - 2.5 * b + 2.0 * c - 0.5 * d;
            let twist = 0.5 * (d - a) + 1.5 * (b - c);
            *out = ((twist * x + curve) * x + slope) * x + b;
            position += self.step;
        }
        out.len()
    }

    fn render(&mut self, clip: &Clip, stem: &mut Stem, frames: usize) {
        let skip = (self.delay as usize).min(frames);
        self.delay -= skip as u32;
        let (mut middle, mut side) = ([0.0f32; BLOCK], [0.0f32; BLOCK]);
        let made = self.read(&clip.wave, &mut middle[skip..frames]);
        let middle = &mut middle[skip..skip + made];
        let side = &mut side[skip..skip + made];
        let wide = !clip.side.is_empty();
        if wide {
            self.read(&clip.side, side);
        }
        self.position += self.step * made as u64;
        if skip + made < frames {
            self.active = false;
        }

        if self.dip > 0.0 {
            for (x, y) in middle.iter_mut().zip(side.iter_mut()) {
                self.dip = (self.dip - self.dip_step).max(0.0);
                *x *= 1.0 - self.dip;
                *y *= 1.0 - self.dip;
            }
        }
        if self.hold as usize >= made {
            self.hold -= made as u32;
        } else {
            let from = self.hold as usize;
            self.hold = 0;
            for (x, y) in middle[from..].iter_mut().zip(&mut side[from..]) {
                self.fade = (self.fade - self.fade_step).max(0.0);
                *x *= self.fade;
                *y *= self.fade;
            }
            if self.fade == 0.0 {
                self.active = false;
            }
        }

        for (lane, gain) in stem.0.iter_mut().zip([self.left, self.right, self.send]) {
            for (out, x) in lane[skip..].iter_mut().zip(middle.iter()) {
                *out += x * gain;
            }
        }
        if wide {
            // Only the ears get the side. The hall is fed from the middle and makes its own width.
            for (lane, gain) in stem.0.iter_mut().zip([self.left, -self.right]) {
                for (out, x) in lane[skip..].iter_mut().zip(side.iter()) {
                    *out += x * gain;
                }
            }
        }
    }
}

/// What the music is doing. A change of track fades the old one out first.
#[derive(Debug)]
struct Player {
    track: Option<Track>,
    band: Option<Band>,
    /// Frames before the next sixteenth.
    wait: f64,
    fade: f32,
    fade_step: f32,
}

/// The audio thread's end.
#[derive(Debug)]
pub struct Mixer {
    receiver: Receiver,
    bank: Bank,
    rate: f32,
    effects: Pool,
    interface: Pool,
    music: Pool,
    player: Player,
    stems: [Stem; 3],
    volumes: [Glide; 4],
    duck: Duck,
    silences: u32,
    hall: Hall,
    limiter: Limiter,
}

impl Mixer {
    pub(crate) fn new(receiver: Receiver, sample_rate: u32) -> Mixer {
        // Below this the filters have no room to work; no real device goes there.
        let rate = sample_rate.max(8_000) as f32;
        Mixer {
            receiver,
            bank: Bank::new(rate),
            rate,
            effects: Pool::new(EFFECT_VOICES, rate),
            interface: Pool::new(8, rate),
            music: Pool::new(MUSIC_VOICES, rate),
            player: Player { track: None, band: None, wait: 0.0, fade: 1.0, fade_step: 0.0 },
            stems: [Stem([[0.0; BLOCK]; 3]); 3],
            volumes: [Glide::new(1.0, 0.02, rate); 4],
            duck: Duck::new(rate),
            silences: 0,
            hall: Hall::new(rate),
            limiter: Limiter::new(rate),
        }
    }

    /// Overwrites `stereo` with interleaved left and right samples.
    pub fn fill(&mut self, stereo: &mut [f32]) {
        self.receive();
        let (frames, rest) = stereo.as_chunks_mut::<2>();
        rest.fill(0.0);
        let mut at = 0;
        while at < frames.len() {
            let count = self.conduct((frames.len() - at).min(BLOCK));
            self.mix(&mut frames[at..at + count]);
            at += count;
        }
    }

    fn receive(&mut self) {
        let silences = self.receiver.silences();
        if silences != self.silences {
            self.silences = silences;
            self.effects.release(1.0 / (0.15 * self.rate));
        }
        let Volumes { master, effects, music, interface } = self.receiver.volumes();
        for (glide, slider) in self.volumes.iter_mut().zip([master, effects, music, interface]) {
            // Loudness grows about like the square of the slider.
            glide.target = slider * slider;
        }
        while let Some(play) = self.receiver.next() {
            self.start(play);
        }
    }

    fn start(&mut self, play: Play) {
        self.duck.push(play.duck);
        if play.choke != 0 {
            self.effects.choke(play.choke, 1.0 / (0.05 * self.rate));
        }
        if play.gain <= 0.0 {
            return;
        }
        let (left, right) = pan(play.pan);
        let wait = play.delay * self.rate;
        let step = fixed(play.rate);
        let voice = Voice {
            clip: self.bank.sound(play.sound, usize::from(play.take)),
            position: ((-wait).max(0.0) as u64).saturating_mul(step),
            step,
            left: left * play.gain,
            right: right * play.gain,
            send: play.sound.send() * play.gain,
            delay: wait as u32,
            dip: if wait < 0.0 { 1.0 } else { 0.0 },
            dip_step: self.effects.steal_step,
            hold: u32::MAX,
            fade: 1.0,
            priority: play.sound.priority(),
            choke: play.choke,
            active: true,
            ..Voice::default()
        };
        match play.sound.bus() {
            Bus::Effects => self.effects.start(voice),
            Bus::Interface => self.interface.start(voice),
        }
    }

    /// Advances the music and returns how many frames can be mixed before it has something new to play.
    fn conduct(&mut self, frames: usize) -> usize {
        let wanted = self.receiver.track();
        let p = &mut self.player;
        if wanted != p.track {
            if p.fade > 0.0 && p.band.is_some() {
                p.fade_step = 1.0 / (SWITCH * self.rate);
            } else {
                self.music.stop();
                p.track = wanted;
                p.band = wanted.map(Band::new);
                p.wait = 0.0;
                p.fade = 1.0;
                p.fade_step = 0.0;
            }
        }
        let Some(band) = &mut p.band else { return frames };
        if p.wait < 1.0 {
            let (bank, music, rate) = (&self.bank, &mut self.music, self.rate);
            band.step(&mut |note| music.start(voice_of(note, bank, rate)));
            p.wait += f64::from(band.step_length) * f64::from(rate);
        }
        let count = frames.min(p.wait as usize);
        p.wait -= count as f64;
        count
    }

    fn mix(&mut self, out: &mut [[f32; 2]]) {
        let frames = out.len();
        let [effects, interface, music] = &mut self.stems;
        self.effects.render(&self.bank, effects, frames);
        self.interface.render(&self.bank, interface, frames);
        self.music.render(&self.bank, music, frames);
        let [master, effects_volume, music_volume, interface_volume] = &mut self.volumes;
        for (i, out) in out.iter_mut().enumerate() {
            let master = master.next();
            self.player.fade = (self.player.fade - self.player.fade_step).max(0.0);
            let gains = [
                effects_volume.next() * master * EFFECTS_LEVEL,
                interface_volume.next() * master * INTERFACE_LEVEL,
                music_volume.next() * master * MUSIC_LEVEL * self.duck.next() * self.player.fade,
            ];
            let mut sum = [0.0; 3];
            for (stem, gain) in [&*effects, &*interface, &*music].into_iter().zip(gains) {
                for (total, lane) in sum.iter_mut().zip(&stem.0) {
                    *total += lane[i] * gain;
                }
            }
            let [wet_left, wet_right] = self.hall.next(sum[2]);
            *out = self.limiter.next([sum[0] + wet_left, sum[1] + wet_right]);
        }
    }
}

fn voice_of(note: Note, bank: &Bank, rate: f32) -> Voice {
    let seat = note.instrument.seat();
    let (clip, speed) = bank.note(note.instrument, note.midi, note.take);
    let (left, right) = pan(note.pan);
    Voice {
        clip,
        step: fixed(speed),
        left: left * note.gain,
        right: right * note.gain,
        send: seat.send * note.gain,
        delay: (note.delay * rate) as u32,
        // An infinite length saturates.
        hold: (note.length * rate) as u32,
        fade: 1.0,
        fade_step: 1.0 / (seat.release * rate),
        priority: seat.priority,
        active: true,
        ..Voice::default()
    }
}

/// Equal power, so a sound keeps its loudness as it crosses the stage.
fn pan(at: f32) -> (f32, f32) {
    let angle = (at.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    (angle.cos(), angle.sin())
}

fn fixed(rate: f32) -> u64 {
    (f64::from(rate.clamp(0.25, 4.0)) * 4_294_967_296.0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::CEILING;
    use crate::sound::Sound;
    use crate::synth::PADDING;
    use crate::{Control, mixer};

    const RATE: u32 = 24_000;

    fn seconds(mixer: &mut Mixer, seconds: f32, block: usize) -> Vec<f32> {
        let mut out = vec![0.0; (seconds * RATE as f32) as usize * 2];
        for part in out.chunks_mut(block * 2) {
            mixer.fill(part);
        }
        out
    }

    fn power(wave: &[f32]) -> f32 {
        (wave.iter().map(|x| x * x).sum::<f32>() / wave.len() as f32).sqrt()
    }

    fn crowd(control: &mut Control) {
        for _ in 0..2 {
            for &sound in Sound::ALL {
                control.play(sound);
            }
        }
    }

    #[test]
    fn both_ends_can_change_thread() {
        fn sendable<T: Send + 'static>(_: &T) {}
        let (control, mixer) = mixer(RATE);
        sendable(&control);
        sendable(&mixer);
    }

    #[test]
    fn every_sound_is_clean() {
        let (_, mixer) = mixer(RATE);
        for &sound in Sound::ALL {
            for take in 0..sound.takes() {
                let wave = &mixer.bank.clip(mixer.bank.sound(sound, take)).wave;
                let name = format!("{sound:?} {take}");
                let top = wave.iter().fold(0f32, |m, x| m.max(x.abs()));
                assert!(wave.iter().all(|x| x.is_finite() && !x.is_subnormal()), "{name}");
                assert!((0.02..=0.98).contains(&top), "{name}: peak {top}");
                assert_eq!(wave[0], 0.0, "{name}");
                assert!(wave[wave.len() - PADDING..].iter().all(|x| *x == 0.0), "{name}");
                assert!(wave[wave.len() - PADDING - 1].abs() < 1e-3, "{name}");
                let offset = wave.iter().sum::<f32>() / wave.len() as f32;
                assert!(offset.abs() < 0.002, "{name}: offset {offset}");
            }
        }
    }

    #[test]
    fn every_recording_starts_and_ends_without_a_click() {
        let (_, mixer) = mixer(RATE);
        for (i, clip) in mixer.bank.clips().iter().enumerate() {
            assert!(clip.side.is_empty() || clip.side.len() == clip.wave.len(), "{i}");
            for wave in [&clip.wave, &clip.side].into_iter().filter(|w| !w.is_empty()) {
                assert!(wave.iter().all(|x| x.is_finite() && !x.is_subnormal() && x.abs() <= 0.98), "{i}");
                assert_eq!(wave[0], 0.0, "{i}");
                assert!(wave[wave.len() - PADDING - 1..].iter().all(|x| x.abs() < 1e-3), "{i}");
            }
        }
    }

    #[test]
    fn the_size_of_the_blocks_changes_nothing() {
        let play = |block| {
            let (mut control, mut mixer) = mixer(RATE);
            control.music(Some(Track::Battle));
            crowd(&mut control);
            seconds(&mut mixer, 4.0, block)
        };
        let reference = play(1024);
        for block in [1, 77, 128] {
            assert!(play(block) == reference, "blocks of {block}");
        }
    }

    #[test]
    fn nothing_passes_the_ceiling_and_everything_ends() {
        let (mut control, mut mixer) = mixer(RATE);
        control.music(Some(Track::Battle));
        let mut loudest = 0f32;
        for _ in 0..20 {
            crowd(&mut control);
            loudest = seconds(&mut mixer, 0.2, 256).iter().fold(loudest, |m, x| m.max(x.abs()));
        }
        assert!(loudest > 0.6 && loudest <= CEILING, "{loudest}");
        control.music(None);
        seconds(&mut mixer, 12.0, 256);
        assert!(power(&seconds(&mut mixer, 1.0, 256)) < 1e-6);
    }

    #[test]
    fn a_voice_that_loses_its_place_fades() {
        let rate = 48_000.0;
        let step = 0.02f32;
        let wave: Vec<f32> = (0..48_000).map(|i| (i as f32 * step).sin()).chain([0.0; PADDING]).collect();
        let clip = Clip { wave: wave.into(), side: Box::default() };
        let mut voice =
            Voice { step: fixed(1.0), left: 1.0, hold: u32::MAX, fade: 1.0, active: true, ..Default::default() };
        let mut out = Vec::new();
        for block in 0..40 {
            if block == 10 {
                voice.release(1.0 / (STEAL * rate));
            }
            let mut stem = Stem([[0.0; BLOCK]; 3]);
            if voice.active {
                voice.render(&clip, &mut stem, BLOCK);
            }
            out.extend(stem.0[0]);
        }
        let jump = out.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(jump < step + 1.5 / (STEAL * rate), "{jump}");
        assert!(!voice.active);
    }

    #[test]
    fn a_sound_found_late_starts_partway_without_a_click() {
        let (_, mut mixer) = mixer(RATE);
        let mut render = |delay: f32| {
            mixer.effects.stop();
            mixer.start(Play {
                sound: Sound::WhooshHeavy,
                take: 0,
                gain: 1.0,
                pan: 0.0,
                rate: 1.25,
                delay,
                duck: 0.0,
                choke: 0,
            });
            let mut out = Vec::new();
            for _ in 0..40 {
                let mut stem = Stem([[0.0; BLOCK]; 3]);
                mixer.effects.render(&mixer.bank, &mut stem, BLOCK);
                out.extend(stem.0[0]);
            }
            out
        };
        let (whole, late) = (render(0.0), render(-0.05));
        let (skipped, rise) = ((0.05 * RATE as f32) as usize, (STEAL * RATE as f32) as usize + 1);
        let top = whole.iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!(late[0].abs() < 0.02 * top, "{}", late[0]);
        assert!(power(&late) > 0.0);
        assert!(late[rise..whole.len() - skipped] == whole[skipped + rise..], "out of step");
    }

    #[test]
    fn a_crowd_never_silences_an_important_sound() {
        let (mut control, mut mixer) = mixer(RATE);
        control.play(Sound::Parry);
        for _ in 0..150 {
            control.play(Sound::ShotToll);
        }
        seconds(&mut mixer, 0.05, 128);
        let parry = |v: &&Voice| v.active && v.hold > 0 && v.priority == Sound::Parry.priority();
        assert_eq!(mixer.effects.voices.iter().filter(parry).count(), 1);
        assert_eq!(mixer.effects.voices.iter().filter(|v| v.active && v.hold > 0).count(), EFFECT_VOICES);
    }

    #[test]
    fn volumes_and_silence_apply_to_their_bus() {
        let (mut control, mut mixer) = mixer(RATE);
        control.volumes(Volumes { effects: 0.0, ..Default::default() });
        seconds(&mut mixer, 0.5, 256);
        control.play(Sound::Knell);
        // The hall keeps a floor near -360 dB on purpose.
        assert!(power(&seconds(&mut mixer, 0.5, 256)) < 1e-12);
        control.volumes(Volumes::default());
        control.play(Sound::MenuStart);
        assert!(power(&seconds(&mut mixer, 0.5, 256)) > 0.02);

        control.play(Sound::GameEnd);
        seconds(&mut mixer, 1.0, 256);
        control.silence();
        seconds(&mut mixer, 0.3, 256);
        assert!(mixer.effects.voices.iter().all(|v| !v.active));
    }

    #[test]
    fn the_music_changes_and_stops() {
        let (mut control, mut mixer) = mixer(RATE);
        control.music(Some(Track::Menu));
        assert!(power(&seconds(&mut mixer, 2.0, 256)) > 0.01);
        control.music(Some(Track::Battle));
        seconds(&mut mixer, 1.0, 256);
        assert_eq!(mixer.player.track, Some(Track::Battle));
        assert!(power(&seconds(&mut mixer, 2.0, 256)) > 0.01);
        control.music(None);
        seconds(&mut mixer, 6.0, 256);
        assert!(power(&seconds(&mut mixer, 1.0, 256)) < 1e-5);
    }

    #[test]
    fn common_sample_rates_work() {
        for rate in [44_100, 96_000] {
            let (mut control, mut mixer) = mixer(rate);
            control.music(Some(Track::Menu));
            control.play(Sound::Finish);
            let mut out = vec![0.0; rate as usize];
            mixer.fill(&mut out);
            assert!(power(&out) > 0.02 && out.iter().all(|x| x.abs() <= CEILING), "{rate}");
        }
    }
}
