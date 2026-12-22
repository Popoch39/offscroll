//! What a benchmark measures and prints.

use crate::clock::{Samples, Summary};
use std::fs;
use std::time::Duration;

/// Milliseconds per frame at 144 fps.
const BUDGET: f32 = 1000.0 / 144.0;
/// Milliseconds per tick.
const TICK_BUDGET: f32 = 0.5;
/// Share of the processor that other programs may use before the figures say more about them than about the game.
const TOLERATED: f32 = 0.1;

/// Time spent in each part of a simulation tick.
#[derive(Debug)]
pub struct Ticks {
    pub ai: Samples,
    pub simulation: Samples,
    /// Reactions of the picture and of the sound to the tick.
    pub view: Samples,
}

impl Ticks {
    pub fn new(count: usize) -> Ticks {
        Ticks { ai: Samples::new(count), simulation: Samples::new(count), view: Samples::new(count) }
    }
}

#[derive(Debug)]
pub struct Report {
    /// Start to start.
    pub frame: Samples,
    /// Everything the game thread does in a frame, without waiting for the display or the GPU.
    pub cpu: Samples,
    /// Moving the camera and the effects, and building the draw list.
    pub draw: Samples,
    /// Handing the list to the driver.
    pub submit: Samples,
    pub gpu: Samples,
    before: Option<Usage>,
}

impl Report {
    pub fn new(seconds: u32) -> Report {
        // Enough for 2000 fps.
        let samples = || Samples::new(seconds as usize * 2000);
        Report {
            frame: samples(),
            cpu: samples(),
            draw: samples(),
            submit: samples(),
            gpu: samples(),
            before: Usage::now(),
        }
    }

    pub fn push_gpu(&mut self, time: Option<Duration>) {
        if let Some(time) = time {
            self.gpu.push(time);
        }
    }

    /// Prints the table. An error when the run proves nothing, or misses the budget.
    pub fn conclude(&self, title: &str, ticks: Option<&Ticks>) -> Result<(), String> {
        println!("{title}");
        println!("               average   1% low  0.1% low    worst  (ms)");
        let line = |name: &str, s: Summary| {
            println!(
                "{name:<12} {:>9.3} {:>8.3} {:>9.3} {:>8.3}  {} samples",
                s.average, s.low_1, s.low_01, s.worst, s.count
            );
        };
        let frame = self.frame.summary();
        line("frame", frame);
        line("  cpu", self.cpu.summary());
        let mut simulation = Summary::default();
        if let Some(ticks) = ticks {
            simulation = ticks.simulation.summary();
            line("    ai", ticks.ai.summary());
            line("    sim", simulation);
            line("    view", ticks.view.summary());
        }
        line("    draw list", self.draw.summary());
        line("    submit", self.submit.summary());
        line("  gpu", self.gpu.summary());
        println!("ai, sim and view are per tick, the others per frame");

        let others = self.before.zip(Usage::now()).map(|(before, after)| after.others_since(&before));
        let load = fs::read_to_string("/proc/loadavg").unwrap_or_default();
        let load = load.split(' ').take(3).collect::<Vec<_>>().join(" ");
        match others {
            Some(others) => {
                println!("other programs used {:.0}% of the processor, load average {load}", others * 100.0)
            }
            None => println!("the use of the processor by other programs is unknown on this system"),
        }
        if others.is_some_and(|o| o > TOLERATED) {
            return Err("NOT VALID: the machine was busy. Close other programs and run it again.".to_string());
        }
        if frame.low_1 > BUDGET || simulation.low_1 > TICK_BUDGET {
            return Err(format!("OVER BUDGET: {BUDGET:.2} ms per frame and {TICK_BUDGET} ms per tick, in 1% lows"));
        }
        println!("VALID, within budget: 1% low at {:.0} fps", 1000.0 / frame.low_1.max(0.001));
        Ok(())
    }
}

/// Processor time since the system started, in clock ticks over all cores.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Usage {
    total: u64,
    idle: u64,
    own: u64,
}

impl Usage {
    fn now() -> Option<Usage> {
        Usage::parse(&fs::read_to_string("/proc/stat").ok()?, &fs::read_to_string("/proc/self/stat").ok()?)
    }

    fn parse(system: &str, own: &str) -> Option<Usage> {
        let fields = system.lines().next()?.strip_prefix("cpu ")?.split_whitespace();
        // User, nice, system, idle, iowait, irq, softirq, steal. What follows is already counted in user.
        let times: Vec<u64> = fields.take(8).map_while(|v| v.parse().ok()).collect();
        // The program name may contain spaces, so count from its closing parenthesis.
        let own: Vec<&str> = own.rsplit_once(')')?.1.split_whitespace().collect();
        let time = |i: usize| own.get(i)?.parse::<u64>().ok();
        Some(Usage { total: times.iter().sum(), idle: times.get(3)? + times.get(4)?, own: time(11)? + time(12)? })
    }

    /// Share of the processor used by other programs, from 0 to 1.
    fn others_since(&self, before: &Usage) -> f32 {
        let total = self.total.saturating_sub(before.total).max(1);
        let quiet = self.idle.saturating_sub(before.idle) + self.own.saturating_sub(before.own);
        total.saturating_sub(quiet) as f32 / total as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_programs_are_what_is_neither_idle_nor_ours() {
        let own = |user: u32| format!("42 (a (b) c) R 1 1 1 0 -1 0 0 0 0 0 {user} 10 0 0 20 0 1 0 5");
        let before = Usage::parse("cpu  100 0 100 700 100 0 0 0 0 0\ncpu0 1", &own(50)).unwrap();
        assert_eq!(before, Usage { total: 1000, idle: 800, own: 60 });
        let after = Usage::parse("cpu  600 0 100 1200 100 0 0 0 0 0\ncpu0 1", &own(250)).unwrap();
        assert!((after.others_since(&before) - 0.3).abs() < 1e-6);
        assert_eq!(Usage::parse("", ""), None);
    }
}
