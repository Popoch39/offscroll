//! What the main thread and the audio thread share: a ring of sounds to start, and the latest settings.
//! Settings are plain atomics and not messages, so a full ring can never lose one.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};

use crate::sound::Sound;
use crate::{Track, Volumes};

const SLOTS: usize = 256;

/// A sound to start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Play {
    pub sound: Sound,
    pub take: u8,
    pub gain: f32,
    /// -1 left, 1 right.
    pub pan: f32,
    pub rate: f32,
    /// Seconds to wait. Negative for a sound found late, which starts that far into its recording.
    pub delay: f32,
    /// How much the music steps back, from 0 to 1.
    pub duck: f32,
    /// A sound of the same group ends the previous one. 0 for no group.
    pub choke: u8,
}

impl Play {
    fn pack(self) -> [u64; 3] {
        let pair = |a: f32, b: f32| u64::from(a.to_bits()) << 32 | u64::from(b.to_bits());
        [
            u64::from(self.duck.to_bits()) << 32
                | u64::from(self.choke) << 16
                | u64::from(self.take) << 8
                | self.sound as u64,
            pair(self.gain, self.pan),
            pair(self.rate, self.delay),
        ]
    }

    fn unpack(words: [u64; 3]) -> Option<Play> {
        let pair = |w: u64| (f32::from_bits((w >> 32) as u32), f32::from_bits(w as u32));
        let (gain, pan) = pair(words[1]);
        let (rate, delay) = pair(words[2]);
        Some(Play {
            sound: *Sound::ALL.get((words[0] & 0xff) as usize)?,
            take: (words[0] >> 8) as u8,
            gain,
            pan,
            rate,
            delay,
            duck: pair(words[0]).0,
            choke: (words[0] >> 16) as u8,
        })
    }
}

#[derive(Debug)]
struct Shared {
    slots: Box<[[AtomicU64; 3]]>,
    /// Counts sounds read. Written by the receiver only.
    head: AtomicUsize,
    /// Counts sounds written. Written by the sender only.
    tail: AtomicUsize,
    volumes: [AtomicU32; 4],
    track: AtomicU32,
    /// Grows each time the effects must stop.
    silences: AtomicU32,
}

#[derive(Debug)]
pub(crate) struct Sender(Arc<Shared>);

#[derive(Debug)]
pub(crate) struct Receiver(Arc<Shared>);

pub(crate) fn link() -> (Sender, Receiver) {
    let shared = Arc::new(Shared {
        slots: (0..SLOTS).map(|_| Default::default()).collect(),
        head: AtomicUsize::new(0),
        tail: AtomicUsize::new(0),
        volumes: [const { AtomicU32::new(1.0f32.to_bits()) }; 4],
        track: AtomicU32::new(0),
        silences: AtomicU32::new(0),
    });
    (Sender(shared.clone()), Receiver(shared))
}

impl Sender {
    /// Returns false when the ring is full, which only happens when the audio device has stopped.
    pub fn play(&mut self, play: Play) -> bool {
        let s = &self.0;
        let tail = s.tail.load(Ordering::Relaxed);
        if tail.wrapping_sub(s.head.load(Ordering::Acquire)) == SLOTS {
            return false;
        }
        for (slot, word) in s.slots[tail % SLOTS].iter().zip(play.pack()) {
            slot.store(word, Ordering::Relaxed);
        }
        s.tail.store(tail.wrapping_add(1), Ordering::Release);
        true
    }

    pub fn volumes(&mut self, v: Volumes) {
        for (slot, value) in self.0.volumes.iter().zip([v.master, v.effects, v.music, v.interface]) {
            // Written so that NaN becomes silence.
            let value = if value > 0.0 { value.min(1.0) } else { 0.0 };
            slot.store(value.to_bits(), Ordering::Relaxed);
        }
    }

    pub fn track(&mut self, track: Option<Track>) {
        let code = match track {
            None => 0,
            Some(Track::Menu) => 1,
            Some(Track::Battle) => 2,
        };
        self.0.track.store(code, Ordering::Relaxed);
    }

    pub fn silence(&mut self) {
        self.0.silences.fetch_add(1, Ordering::Release);
    }
}

impl Receiver {
    pub fn next(&mut self) -> Option<Play> {
        let s = &self.0;
        loop {
            let head = s.head.load(Ordering::Relaxed);
            if head == s.tail.load(Ordering::Acquire) {
                return None;
            }
            let words = std::array::from_fn(|i| s.slots[head % SLOTS][i].load(Ordering::Relaxed));
            s.head.store(head.wrapping_add(1), Ordering::Release);
            if let Some(play) = Play::unpack(words) {
                return Some(play);
            }
        }
    }

    pub fn volumes(&self) -> Volumes {
        let [master, effects, music, interface] =
            std::array::from_fn(|i| f32::from_bits(self.0.volumes[i].load(Ordering::Relaxed)));
        Volumes { master, effects, music, interface }
    }

    pub fn track(&self) -> Option<Track> {
        match self.0.track.load(Ordering::Relaxed) {
            1 => Some(Track::Menu),
            2 => Some(Track::Battle),
            _ => None,
        }
    }

    pub fn silences(&self) -> u32 {
        self.0.silences.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(i: usize) -> Play {
        Play {
            sound: Sound::ALL[i % Sound::ALL.len()],
            take: (i % 7) as u8,
            gain: i as f32,
            pan: -0.5,
            rate: 1.0 + i as f32,
            delay: 0.25,
            duck: 0.5,
            choke: (i % 5) as u8,
        }
    }

    #[test]
    fn keeps_order_and_content_across_threads() {
        const COUNT: usize = 100_000;
        let (mut tx, mut rx) = link();
        let writer = std::thread::spawn(move || {
            for i in 0..COUNT {
                while !tx.play(play(i)) {
                    std::thread::yield_now();
                }
            }
        });
        for i in 0..COUNT {
            let got = loop {
                match rx.next() {
                    Some(p) => break p,
                    None => std::thread::yield_now(),
                }
            };
            assert_eq!(got, play(i));
        }
        writer.join().expect("the writer finished");
        assert_eq!(rx.next(), None);
    }

    #[test]
    fn a_full_ring_refuses_sounds_but_keeps_settings() {
        let (mut tx, mut rx) = link();
        for i in 0..SLOTS {
            assert!(tx.play(play(i)));
        }
        assert!(!tx.play(play(0)));
        tx.track(Some(Track::Battle));
        tx.volumes(Volumes { master: f32::NAN, effects: 2.0, music: -1.0, interface: 0.5 });
        assert_eq!(rx.track(), Some(Track::Battle));
        assert_eq!(rx.volumes(), Volumes { master: 0.0, effects: 1.0, music: 0.0, interface: 0.5 });
        assert_eq!(rx.next(), Some(play(0)));
        assert!(tx.play(play(0)));
    }
}
