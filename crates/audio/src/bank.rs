//! Every recording, made once at load time on all cores.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::instruments::{self, Instrument};
use crate::sound::Sound;
use crate::synth::Clip;
use crate::effects;

#[derive(Debug)]
pub(crate) struct Bank {
    clips: Vec<Clip>,
    /// First clip of each sound.
    sounds: Vec<usize>,
    /// First clip of each instrument.
    instruments: [usize; Instrument::ALL.len()],
}

#[derive(Clone, Copy)]
enum Job {
    Effect(Sound, usize),
    Music(Instrument, usize),
}

impl Bank {
    pub fn new(rate: f32) -> Bank {
        let mut jobs = Vec::new();
        let sounds = Sound::ALL
            .iter()
            .map(|&s| {
                let first = jobs.len();
                jobs.extend((0..s.takes()).map(|take| Job::Effect(s, take)));
                first
            })
            .collect();
        let instruments = Instrument::ALL.map(|i| {
            let first = jobs.len();
            jobs.extend((0..i.clips()).map(|index| Job::Music(i, index)));
            first
        });
        Bank { clips: record(&jobs, rate), sounds, instruments }
    }

    #[cfg(test)]
    pub fn clips(&self) -> &[Clip] {
        &self.clips
    }

    pub fn clip(&self, index: usize) -> &Clip {
        &self.clips[index]
    }

    pub fn sound(&self, sound: Sound, take: usize) -> usize {
        self.sounds[sound as usize] + take % sound.takes()
    }

    /// Clip and playback rate for a note. `take` picks a variation of an unpitched drum.
    pub fn note(&self, instrument: Instrument, midi: f32, take: usize) -> (usize, f32) {
        let first = self.instruments[instrument as usize];
        let keys = instrument.keys();
        let nearest = (0..keys.len()).min_by(|&a, &b| (keys[a] - midi).abs().total_cmp(&(keys[b] - midi).abs()));
        match nearest {
            Some(i) => (first + i, 2f32.powf((midi - keys[i]) / 12.0)),
            None => (first + take % instrument.takes(), 1.0),
        }
    }
}

fn record(jobs: &[Job], rate: f32) -> Vec<Clip> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let clip = match jobs.get(i) {
                Some(&Job::Effect(sound, take)) => effects::render(sound, take, rate),
                Some(&Job::Music(instrument, index)) => instruments::render(instrument, index, rate),
                None => return done,
            };
            done.push((i, clip));
        }
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut clips: Vec<(usize, Clip)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            .collect()
    });
    clips.sort_unstable_by_key(|(i, _)| *i);
    clips.into_iter().map(|(_, clip)| clip).collect()
}
