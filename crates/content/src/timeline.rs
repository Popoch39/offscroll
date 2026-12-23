//! Which clip tick a move shows on each frame.

/// Straight lines between (frame, tick) pairs. Frames count from 1 and may be fractional, for the renderer.
#[derive(Clone, Debug, PartialEq)]
pub struct Timeline {
    pairs: Vec<(f32, f32)>,
    /// Ticks per frame of a timeline with a single pair, which never ends.
    rate: f32,
}

impl Timeline {
    /// One tick per frame, forever.
    pub fn natural() -> Timeline {
        Timeline::steady(1.0)
    }

    /// `rate` ticks per frame, forever.
    pub fn steady(rate: f32) -> Timeline {
        Timeline { pairs: vec![(1.0, 0.0)], rate }
    }

    /// Runs through every pair, which must go strictly forward in frames and never back in ticks.
    pub fn through(mut pairs: Vec<(f32, f32)>) -> Result<Timeline, String> {
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        pairs.dedup();
        for w in pairs.windows(2) {
            let ((f0, t0), (f1, t1)) = (w[0], w[1]);
            if f1 <= f0 || t1 < t0 {
                return Err(format!("frame {f0} shows tick {t0}, but frame {f1} shows tick {t1}"));
            }
        }
        if pairs.is_empty() { Err("no frames".to_owned()) } else { Ok(Timeline { pairs, rate: 1.0 }) }
    }

    pub fn tick(&self, frame: f32) -> f32 {
        let pairs = &self.pairs;
        let (first, last) = (pairs[0], pairs[pairs.len() - 1]);
        if pairs.len() == 1 {
            return first.1 + (frame - first.0).max(0.0) * self.rate;
        }
        if frame >= last.0 {
            return last.1;
        }
        let i = pairs.partition_point(|p| p.0 <= frame).max(1);
        let ((f0, t0), (f1, t1)) = (pairs[i - 1], pairs[i]);
        t0 + (t1 - t0) * ((frame - f0) / (f1 - f0)).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_through_every_pair_and_holds_both_ends() {
        let t = Timeline::through(vec![(1.0, 0.0), (11.0, 5.0), (13.0, 9.0)]).unwrap();
        for (frame, tick) in [(0.0, 0.0), (1.0, 0.0), (6.0, 2.5), (11.0, 5.0), (12.0, 7.0), (13.0, 9.0), (99.0, 9.0)] {
            assert_eq!(t.tick(frame), tick, "frame {frame}");
        }
    }

    #[test]
    fn a_natural_timeline_never_ends() {
        assert_eq!(Timeline::natural().tick(500.0), 499.0);
        assert_eq!(Timeline::natural().tick(0.5), 0.0);
        assert_eq!(Timeline::steady(1.5).tick(101.0), 150.0);
    }

    #[test]
    fn refuses_to_play_backward() {
        assert!(Timeline::through(vec![(1.0, 5.0), (4.0, 2.0)]).is_err());
        assert!(Timeline::through(vec![(3.0, 1.0), (3.0, 2.0)]).is_err());
    }
}
