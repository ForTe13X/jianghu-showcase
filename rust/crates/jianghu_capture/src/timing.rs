//! The camera may wait several Updates for one timeline frame. Charge a
//! hold to that frame once, even if it is outside a probe's render window.
use std::time::Instant;

#[derive(Clone, Copy)]
pub(super) enum Hold {
    RingFull,
    PendingReadback,
    ViewChange,
    NoStep,
}

/// Zero-based timeline indices grouped by the first observed reason.
#[derive(Default, serde::Serialize)]
pub(super) struct Holds {
    ring_full: Vec<u32>,
    pending_readback: Vec<u32>,
    view_change: Vec<u32>,
    no_step: Vec<u32>,
}

pub(super) struct SubmissionClock {
    last_render: Option<(u32, Instant)>,
    pending: Option<Hold>,
    pub(super) intervals_us: Vec<u32>,
    pub(super) holds: Holds,
}

impl SubmissionClock {
    pub(super) fn new() -> Self {
        Self {
            last_render: None,
            pending: None,
            intervals_us: Vec::with_capacity(2_048),
            holds: Holds::default(),
        }
    }

    pub(super) fn pause(&mut self, reason: Hold) {
        self.pending.get_or_insert(reason);
    }

    pub(super) fn submit(&mut self, frame: u32, render: Option<Instant>) {
        // A recording can warm up before frame zero and drain after the
        // last submission. Neither wait interrupts the recorded timeline.
        let hold = self.pending.take().filter(|_| frame > 0);
        if let Some(reason) = hold {
            let frames = match reason {
                Hold::RingFull => &mut self.holds.ring_full,
                Hold::PendingReadback => &mut self.holds.pending_readback,
                Hold::ViewChange => &mut self.holds.view_change,
                Hold::NoStep => &mut self.holds.no_step,
            };
            frames.push(frame);
        }
        // Use actual GPU submissions. A dynamic export can override a
        // planned skip, and readback callbacks may arrive out of order.
        let Some(now) = render else { return };
        if let Some((previous, start)) = self.last_render.replace((frame, now))
            && previous + 1 == frame
            && hold.is_none()
        {
            let us = now.duration_since(start).as_micros().clamp(1, 5_000_000) as u32;
            self.intervals_us.push(us);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_long_movie_can_pause_without_losing_a_frame_or_counting_a_hitch() {
        let mut clock = SubmissionClock::new();
        let mut at = Instant::now();
        clock.pause(Hold::PendingReadback);
        for frame in 0..1_800 {
            if frame == 1_263 {
                for _ in 0..20 {
                    clock.pause(Hold::RingFull);
                    clock.pause(Hold::NoStep);
                }
                at += Duration::from_secs(1);
            }
            clock.submit(frame, Some(at));
            at += Duration::from_millis(16);
        }
        clock.pause(Hold::PendingReadback);
        assert_eq!(clock.intervals_us, vec![16_000; 1_798]);
        assert_eq!(clock.holds.ring_full, [1_263]);
        assert!(clock.holds.pending_readback.is_empty());
        assert!(clock.holds.no_step.is_empty());
    }

    #[test]
    fn a_hold_inside_a_skipped_range_is_visible_and_never_charged_twice() {
        let mut clock = SubmissionClock::new();
        let at = Instant::now();
        for frame in 0..=8 {
            match frame {
                3 => clock.pause(Hold::NoStep),
                5 => clock.pause(Hold::ViewChange),
                6 => clock.pause(Hold::PendingReadback),
                _ => {}
            }
            let time = match frame {
                0 | 3 => None,
                8 => Some(at + Duration::from_secs(10)),
                _ => Some(at),
            };
            clock.submit(frame, time);
        }
        assert_eq!(clock.intervals_us, [1, 1, 5_000_000]);
        assert_eq!(clock.holds.view_change, [5]);
        assert_eq!(clock.holds.pending_readback, [6]);
        assert_eq!(clock.holds.no_step, [3]);
        assert!(clock.holds.ring_full.is_empty());
    }
}
