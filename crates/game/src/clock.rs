//! Turns real time into simulation ticks, paces frames, and summarises frame times.
//!
//! Nothing here reads a clock except `FrameLimiter::wait`, so the timing rules are tested without a window.

use std::time::{Duration, Instant};

const TICKS_PER_SECOND: u64 = sim::TICKS_PER_SECOND as u64;

/// Normal speed. In thousandths, so an online match can slow down by less than anyone notices.
pub const FULL_SPEED: u32 = 1000;

/// One tick, in units of nanoseconds x ticks per second x speed. Integers, so no drift over a long match.
const ONE_TICK: u64 = 1_000_000_000 * FULL_SPEED as u64;

/// Ticks a frame may catch up. Below 10 fps the match slows down instead of spiralling.
pub const MAX_CATCH_UP: u32 = 6;

#[derive(Clone, Copy, Debug, Default)]
pub struct TickClock {
    pending: u64,
}

impl TickClock {
    /// Adds real time and returns how many ticks are due. Time beyond the catch-up limit is dropped.
    pub fn advance(&mut self, elapsed: Duration, speed: u32) -> u32 {
        let elapsed = u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX);
        let gained = elapsed.saturating_mul(TICKS_PER_SECOND).saturating_mul(u64::from(speed));
        self.pending = self.pending.saturating_add(gained);
        let due = self.pending / ONE_TICK;
        self.pending %= ONE_TICK;
        due.min(u64::from(MAX_CATCH_UP)) as u32
    }

    /// Position between the last two ticks, for interpolation.
    pub fn alpha(&self) -> f32 {
        self.pending as f32 / ONE_TICK as f32
    }

    /// Forgets time that passed while the match was not running.
    pub fn restart(&mut self) {
        self.pending = 0;
    }
}

/// Spaces frames evenly. Sleeps for most of the wait, then spins, because a sleep alone overshoots.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameLimiter {
    next: Option<Instant>,
}

const SPIN: Duration = Duration::from_micros(1200);

impl FrameLimiter {
    /// When the coming frame may start. A late frame starts at once and does not cause a burst afterwards.
    fn schedule(&mut self, now: Instant, period: Duration) -> Instant {
        let start = match self.next {
            Some(next) if next > now => next.min(now + period),
            Some(next) if now - next < period => next,
            _ => now,
        };
        self.next = Some(start + period);
        start
    }

    pub fn wait(&mut self, frames_per_second: u32) {
        if frames_per_second == 0 {
            self.next = None;
            return;
        }
        let start = self.schedule(Instant::now(), Duration::from_secs(1) / frames_per_second);
        if let Some(sleep) = start.checked_duration_since(Instant::now()).and_then(|left| left.checked_sub(SPIN)) {
            std::thread::sleep(sleep);
        }
        while Instant::now() < start {
            std::hint::spin_loop();
        }
    }
}

/// Durations recorded during a benchmark, in microseconds.
#[derive(Clone, Debug)]
pub struct Samples {
    micros: Vec<f32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub average: f32,
    /// Average of the slowest 1% of samples.
    pub low_1: f32,
    /// Average of the slowest 0.1% of samples.
    pub low_01: f32,
    pub worst: f32,
}

impl Samples {
    /// Room for `capacity` samples: recording never allocates, extra samples are dropped.
    pub fn new(capacity: usize) -> Samples {
        Samples { micros: Vec::with_capacity(capacity) }
    }

    pub fn push(&mut self, duration: Duration) {
        self.push_micros(duration.as_secs_f32() * 1e6);
    }

    pub fn push_micros(&mut self, micros: f32) {
        if self.micros.len() < self.micros.capacity() {
            self.micros.push(micros);
        }
    }

    /// Results in milliseconds.
    pub fn summary(&self) -> Summary {
        if self.micros.is_empty() {
            return Summary::default();
        }
        let mut sorted = self.micros.clone();
        sorted.sort_by(|a, b| b.total_cmp(a));
        let mean = |samples: &[f32]| samples.iter().map(|v| f64::from(*v)).sum::<f64>() / samples.len() as f64 / 1000.0;
        let slowest = |per_mille: usize| mean(&sorted[..(sorted.len() * per_mille).div_ceil(1000)]) as f32;
        Summary {
            count: sorted.len(),
            average: mean(&sorted) as f32,
            low_1: slowest(10),
            low_01: slowest(1),
            worst: sorted[0] / 1000.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REFRESH_144: Duration = Duration::from_nanos(6_944_444);

    #[test]
    fn sixty_ticks_per_second_at_any_frame_rate() {
        for fps in [30, 59, 60, 75, 120, 144, 165, 240, 1000] {
            let mut clock = TickClock::default();
            let frame = Duration::from_secs(1) / fps;
            let ticks: u32 = (0..fps * 10).map(|_| clock.advance(frame, FULL_SPEED)).sum();
            assert!((599..=600).contains(&ticks), "{ticks} ticks in 10 s at {fps} fps");
        }
    }

    #[test]
    fn no_drift_over_an_hour() {
        let mut clock = TickClock::default();
        let frame = Duration::from_micros(6_250);
        let ticks: u64 = (0..160 * 3600).map(|_| u64::from(clock.advance(frame, FULL_SPEED))).sum();
        assert_eq!(ticks, 60 * 3600);
    }

    #[test]
    fn a_stall_is_dropped_instead_of_replayed() {
        let mut clock = TickClock::default();
        assert_eq!(clock.advance(Duration::from_secs(20), FULL_SPEED), MAX_CATCH_UP);
        assert!(clock.advance(REFRESH_144, FULL_SPEED) <= 1);
        assert_eq!(TickClock::default().advance(Duration::MAX, FULL_SPEED), MAX_CATCH_UP);
    }

    #[test]
    fn slow_motion_scales_ticks_and_keeps_interpolating() {
        let mut clock = TickClock::default();
        let mut last = 0.0;
        for _ in 0..4 {
            assert_eq!(clock.advance(REFRESH_144, FULL_SPEED / 4), 0);
            assert!(clock.alpha() > last);
            last = clock.alpha();
        }
        let mut clock = TickClock::default();
        let ticks: u32 = (0..1440).map(|_| clock.advance(REFRESH_144, FULL_SPEED / 4)).sum();
        assert!((149..=150).contains(&ticks), "{ticks}");
    }

    #[test]
    fn alpha_stays_inside_one_tick() {
        let mut clock = TickClock::default();
        for i in 0..5000u64 {
            clock.advance(Duration::from_nanos(i * 7919 % 40_000_000), FULL_SPEED);
            assert!((0.0..1.0).contains(&clock.alpha()));
        }
    }

    #[test]
    fn limiter_spaces_frames_evenly_and_never_bursts() {
        let mut limiter = FrameLimiter::default();
        let begin = Instant::now();
        let period = Duration::from_millis(5);
        assert_eq!(limiter.schedule(begin, period), begin);
        // Work took 1 ms: the next frame waits for its slot.
        assert_eq!(limiter.schedule(begin + Duration::from_millis(1), period), begin + period);
        // Work ran 2 ms over: the grid is kept.
        assert_eq!(limiter.schedule(begin + Duration::from_millis(12), period), begin + period * 2);
        // A long stall: start now, and the grid restarts from here.
        let late = begin + Duration::from_millis(500);
        assert_eq!(limiter.schedule(late, period), late);
        assert_eq!(limiter.schedule(late, period), late + period);
    }

    #[test]
    fn lows_average_the_slowest_frames() {
        let mut samples = Samples::new(1000);
        for i in 0..1000 {
            samples.push_micros(if i < 10 { 9000.0 } else { 4000.0 });
        }
        samples.push_micros(1e9);
        let s = samples.summary();
        assert_eq!((s.count, s.low_1, s.low_01, s.worst), (1000, 9.0, 9.0, 9.0));
        assert!((s.average - 4.05).abs() < 1e-3);
        assert_eq!(Samples::new(0).summary(), Summary::default());
    }
}
