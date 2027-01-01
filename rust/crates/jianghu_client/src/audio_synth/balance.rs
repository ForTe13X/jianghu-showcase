//! Level of simultaneous copies of a cue. Recorded levels stay untouched.
//! A pitched, noisy impact adds power. Phase-locked hitstop pulses add
//! amplitude. Both should follow the loudest contact at the cut.

use super::{BattleFoleyClipKind, SimAudioEvent, audio_kind_key};
use std::collections::HashMap;

#[derive(Default, Clone, Copy)]
struct Level {
    peak: f32,
    sum: f32,
    power: f32,
}

impl Level {
    fn add(&mut self, gain: f32) {
        if gain.is_finite() && gain > 0.0 {
            self.peak = self.peak.max(gain);
            self.sum += gain;
            self.power += gain * gain;
        }
    }

    fn scale(self, coherent: bool) -> f32 {
        let total = if coherent {
            self.sum
        } else {
            self.power.sqrt()
        };
        if total > self.peak {
            self.peak / total
        } else {
            1.0
        }
    }
}

type Key = (u64, u8);

pub(super) fn effect(tick: u64, e: &SimAudioEvent) -> (Key, f32, bool) {
    ((tick, audio_kind_key(e.kind)), e.gain, false)
}

pub(crate) fn combat(tick: u64, kind: BattleFoleyClipKind, gain: f32) -> (Key, f32, bool) {
    (
        (tick, kind as u8),
        gain,
        kind == BattleFoleyClipKind::HitstopVacuumPunch,
    )
}

pub(crate) fn step(
    tick: u64,
    event: &super::LocomotionStepEvent,
    wet: bool,
    gain: f32,
) -> (Key, f32, bool) {
    let variant = super::locomotion_step_clip_index(event.surface, event.kind, wet);
    ((tick, variant as u8), gain, false)
}

// Short live batches only hold a handful of voices. Scan those few items in place.
// A capture can run to 100,000 unsorted cues. Index long takes once and
// always iterate in the original order to preserve panning and variation.
pub(crate) fn blend<T>(
    rows: &[T],
    describe: impl Fn(&T) -> (Key, f32, bool),
) -> impl Iterator<Item = (&T, f32)> {
    let mut groups = HashMap::<Key, Level>::new();
    if rows.len() > 8 {
        for row in rows {
            let (key, gain, _) = describe(row);
            groups.entry(key).or_default().add(gain);
        }
    }
    rows.iter().map(move |row| {
        let (key, _, coherent) = describe(row);
        let level = groups.get(&key).copied().unwrap_or_else(|| {
            let mut level = Level::default();
            for other in rows {
                let (other_key, gain, _) = describe(other);
                if key == other_key {
                    level.add(gain);
                }
            }
            level
        });
        (row, level.scale(coherent))
    })
}

#[cfg(test)]
mod tests {
    use super::{BattleFoleyClipKind::*, blend, combat};

    #[test]
    fn a_sweep_keeps_the_loudest_contact_on_both_mix_paths() {
        let mut cues = vec![
            (4, HitImpactCut, 0.60),
            (4, HitstopVacuumPunch, 0.65),
            (4, HitImpactCut, 0.80),
            (5, HitImpactCut, 0.40),
            (4, HitstopVacuumPunch, 0.35),
            (4, JianWhoosh, 0.50),
        ];
        let mix = |cues: &[_]| {
            blend(cues, |&(t, k, g)| combat(t, k, g))
                .map(|(&(_, _, gain), scale)| gain * scale)
                .collect::<Vec<_>>()
        };
        let live = mix(&cues);
        // The dry cuts sum in power. A second jolt at the same instant
        // cannot multiply the bass pulse.
        assert!((live[0].hypot(live[2]) - 0.80).abs() < 1e-6);
        assert!((live[1] + live[4] - 0.65).abs() < 1e-6);
        assert_eq!(live[3], 0.4);
        assert_eq!(live[5], 0.5);
        cues.extend([(4, HitImpactCut, 0.0); 3]);
        assert_eq!(mix(&cues)[..live.len()], live);
        assert!(mix(&cues)[live.len()..].iter().all(|&s| s == 0.0));
    }
}
