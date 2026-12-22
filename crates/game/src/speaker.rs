//! The audio device. It pulls samples from the mixer on its own thread.

use audio::{Control, Mixer};
use sdl3::AudioSubsystem;
use sdl3::audio::{
    AudioCallback, AudioDevice, AudioDeviceID, AudioFormat, AudioSpec, AudioStream, AudioStreamWithCallback,
};
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

const RATE: u32 = 48_000;
/// Samples mixed at a time, left and right counted apart.
const BLOCK: usize = 512;

struct Source {
    /// Nobody else holds the lock while a device plays, except for a moment when another one takes over.
    mixer: Arc<Mutex<Mixer>>,
    block: [f32; BLOCK],
}

impl AudioCallback<f32> for Source {
    fn callback(&mut self, stream: &mut AudioStream, requested: i32) {
        let mut left = usize::try_from(requested).unwrap_or(0).next_multiple_of(2);
        let mut mixer = self.mixer.lock().unwrap_or_else(PoisonError::into_inner);
        while left > 0 {
            let part = &mut self.block[..left.min(BLOCK)];
            mixer.fill(part);
            if stream.put_data_f32(part).is_err() {
                // The device is going away: SDL reopens another one or stops calling.
                return;
            }
            left -= part.len();
        }
    }
}

/// Plays until dropped.
struct Playing<T: AudioCallback<f32>>(AudioStreamWithCallback<T>);

impl<T: AudioCallback<f32>> Drop for Playing<T> {
    /// `AudioStreamWithCallback` frees the source before it stops the stream. Once paused no callback starts, and taking
    /// the lock, which callbacks hold, waits for the last one.
    fn drop(&mut self) {
        if let Err(e) = self.0.pause() {
            eprintln!("audio: {e}");
        }
        drop(self.0.lock());
    }
}

/// The mixer and the device that plays it.
pub struct Speaker {
    mixer: Arc<Mutex<Mixer>>,
    /// `None` while the computer has no device.
    playing: Option<Playing<Source>>,
    /// The device chosen for want of a default one. SDL follows the default device by itself, but not this one.
    stopgap: Option<AudioDeviceID>,
    /// Before looking for a better device.
    wait: Duration,
}

/// Finding that nothing changed takes microseconds.
const LOOK_EVERY: Duration = Duration::from_secs(1);
/// Asking a device that refuses may take longer.
const ASK_AGAIN: Duration = Duration::from_secs(10);

impl Speaker {
    /// Plays on the default device, or on the first one: SDL does not always learn that a device just plugged in is now
    /// the default.
    fn connect(&mut self, audio: &AudioSubsystem) -> Result<(), sdl3::Error> {
        self.wait = LOOK_EVERY;
        let source = || Source { mixer: self.mixer.clone(), block: [0.0; BLOCK] };
        let error = match play(audio, None, source()) {
            Ok(playing) => {
                (self.playing, self.stopgap) = (Some(playing), None);
                return Ok(());
            }
            Err(e) => e,
        };
        let devices = audio.audio_playback_device_ids().unwrap_or_default();
        if self.stopgap.is_some_and(|device| devices.contains(&device)) {
            return Ok(());
        }
        (self.playing, self.stopgap) = (None, None);
        let Some(device) = devices.first() else { return Err(error) };
        self.wait = ASK_AGAIN;
        let playing = play(audio, Some(device), source())?;
        (self.playing, self.stopgap, self.wait) = (Some(playing), Some(*device), LOOK_EVERY);
        Ok(())
    }

    /// Call once per frame: a device may appear at any time.
    pub fn update(&mut self, audio: &AudioSubsystem, elapsed: Duration) {
        if self.playing.is_some() && self.stopgap.is_none() {
            return;
        }
        self.wait = self.wait.saturating_sub(elapsed);
        if self.wait.is_zero() && self.connect(audio).is_ok() {
            return;
        }
        if self.playing.is_none() {
            self.idle(elapsed);
        }
    }

    /// Without a device, time passes for the mixer too. A device that comes later starts with what should be heard
    /// then, and not with every sound it missed.
    fn idle(&mut self, elapsed: Duration) {
        let mut mixer = self.mixer.lock().unwrap_or_else(PoisonError::into_inner);
        let mut left = (elapsed.as_secs_f32().min(0.1) * RATE as f32) as usize * 2;
        let mut unheard = [0.0; BLOCK];
        while left > 0 {
            let part = &mut unheard[..left.min(BLOCK)];
            mixer.fill(part);
            left -= part.len();
        }
    }
}

impl fmt::Debug for Speaker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Speaker")
    }
}

fn play<T: AudioCallback<f32>>(
    audio: &AudioSubsystem,
    device: Option<&AudioDeviceID>,
    source: T,
) -> Result<Playing<T>, sdl3::Error> {
    let spec = AudioSpec { freq: Some(RATE as i32), channels: Some(2), format: Some(AudioFormat::f32_sys()) };
    let device = AudioDevice::open_playback(audio, device, &spec)?;
    let stream = device.open_playback_stream_with_callback(&spec, source)?;
    stream.resume()?;
    Ok(Playing(stream))
}

/// Opens the default device. Without one the game is silent, so the control always works.
pub fn open(audio: Option<&AudioSubsystem>) -> (Control, Speaker) {
    let (control, mixer) = audio::mixer(RATE);
    let mixer = Arc::new(Mutex::new(mixer));
    let mut speaker = Speaker { mixer, playing: None, stopgap: None, wait: Duration::ZERO };
    if let Some(Err(e)) = audio.map(|audio| speaker.connect(audio)) {
        eprintln!("no sound: {e}");
    }
    (control, speaker)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
    use std::thread::sleep;

    /// Takes its time to go away, and notices when it is asked for sound meanwhile.
    struct Slow {
        calls: Arc<AtomicU32>,
        going: Arc<AtomicBool>,
        late: Arc<AtomicBool>,
    }

    impl AudioCallback<f32> for Slow {
        fn callback(&mut self, _: &mut AudioStream, _: i32) {
            self.calls.fetch_add(1, SeqCst);
            self.late.fetch_or(self.going.load(SeqCst), SeqCst);
        }
    }

    impl Drop for Slow {
        fn drop(&mut self) {
            self.going.store(true, SeqCst);
            sleep(Duration::from_millis(200));
        }
    }

    #[test]
    fn nothing_plays_from_a_source_that_is_going_away() {
        sdl3::hint::set("SDL_AUDIO_DRIVER", "dummy");
        let audio = sdl3::init().unwrap().audio().unwrap();
        let (calls, going, late) = <(Arc<AtomicU32>, Arc<AtomicBool>, Arc<AtomicBool>)>::default();
        let playing = play(&audio, None, Slow { calls: calls.clone(), going, late: late.clone() }).unwrap();
        while calls.load(SeqCst) == 0 {
            sleep(Duration::from_millis(1));
        }
        drop(playing);
        assert!(!late.load(SeqCst), "the audio thread used memory being freed");

        // Here because SDL only starts on one thread: a game that began without a device plays on the first that comes.
        let (_, mut speaker) = open(None);
        assert!(speaker.playing.is_none());
        speaker.update(&audio, Duration::ZERO);
        assert!(speaker.playing.is_some());
    }

    #[test]
    fn a_late_device_does_not_play_what_it_missed() {
        let (mut control, mut speaker) = open(None);
        let loudest = |speaker: &Speaker| {
            let mut heard = [0.0; 4800];
            speaker.mixer.lock().unwrap().fill(&mut heard);
            heard.iter().fold(0.0f32, |most, s| most.max(s.abs()))
        };
        for _ in 0..50 {
            control.play(audio::Sound::MenuConfirm);
        }
        for _ in 0..300 {
            speaker.idle(Duration::from_millis(17));
        }
        assert!(loudest(&speaker) < 1e-3);
        control.play(audio::Sound::MenuConfirm);
        assert!(loudest(&speaker) > 1e-3);
    }
}
