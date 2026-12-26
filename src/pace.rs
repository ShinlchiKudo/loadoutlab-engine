//! The pace of the frame loop: when the next frame may start.

use std::time::{Duration, Instant};

/// Spaces the frames out, so there are never more than the game wants. Without a limit every
/// frame starts right after the one before.
pub(crate) struct Pace {
    /// When the latest frame was planned to start.
    planned: Instant,
}

impl Pace {
    /// The first frame may start now.
    pub(crate) fn new(now: Instant) -> Self {
        Self { planned: now }
    }

    /// Plans the next frame with at most `limit` frames per second. `None` means at once.
    pub(crate) fn next(&mut self, now: Instant, limit: Option<u32>) -> Option<Instant> {
        let Some(limit) = limit.filter(|&limit| limit > 0) else {
            self.planned = now;
            return None;
        };
        let step = Duration::from_secs(1) / limit;
        // It counts from the plan and not from now, so small delays don't add up. A frame that
        // is late starts at once, and nothing ever waits longer than one step.
        self.planned = (self.planned + step).clamp(now, now + step);
        Some(self.planned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MILLISECOND: Duration = Duration::from_millis(1);

    #[test]
    fn small_delays_do_not_add_up() {
        let start = Instant::now();
        let mut pace = Pace::new(start);
        // Every frame starts 1 ms late. After 100 frames that is still the same millisecond.
        let mut now = start;
        for _ in 0..100 {
            now = pace.next(now, Some(100)).unwrap() + MILLISECOND;
        }
        assert_eq!(now - start, Duration::from_secs(1) + MILLISECOND);
    }

    #[test]
    fn a_late_frame_starts_at_once_and_none_waits_longer_than_a_step() {
        let start = Instant::now();
        let mut pace = Pace::new(start);
        let late = start + 500 * MILLISECOND;
        assert_eq!(pace.next(late, Some(50)), Some(late));
        // The system can ask for frames in between, for example while the window is dragged.
        for _ in 0..10 {
            let next = pace.next(late, Some(50)).unwrap();
            assert_eq!(next, late + 20 * MILLISECOND);
        }
    }

    #[test]
    fn without_a_limit_no_frame_waits() {
        let now = Instant::now();
        let mut pace = Pace::new(now);
        assert_eq!(pace.next(now, None), None);
        assert_eq!(pace.next(now, Some(0)), None);
    }
}
