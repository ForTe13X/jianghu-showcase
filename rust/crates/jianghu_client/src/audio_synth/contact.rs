//! Direct path of a physics contact. The capture mixer filters the dry
//! cut at its measured cutoff. Interactive play selects a prepared clear
//! or occluded cut on the same clock, then Bevy places the emitter.

use super::{
    AudioSource, Commands, LIVE_SAMPLE_RATE, LiveAudioBank, SAMPLE_RATE, decimate_2x_stereo,
    encode_wav_bytes_at_rate, fast_noise, foley, pan_to_spatial_emitter,
    stereo_playback_settings_with_speed,
};
use bevy::prelude::{AudioPlayer, GlobalTransform, Transform};
use jianghu_sim::sim::{SimAcousticCombatEvent as Event, SimAcousticEventKind as Kind};

const KINDS: [Kind; 12] = {
    use Kind::*;
    [
        BladeBindRing,
        BladeSlideScrape,
        WallClank,
        FlatSlapThud,
        FleshCutImpact,
        PropShatterWood,
        PropShatterCeramic,
        PropShatterStone,
        PropShatterMetal,
        FlankerFootstep,
        SpellDetonation,
        ZmpStairTumble,
    ]
};
// Only the high-repeat sounds need two more takes. Keep one clear and
// one screened recording of each, prepared once by the live bank.
const VARIED: [Kind; 5] = [
    Kind::BladeBindRing,
    Kind::BladeSlideScrape,
    Kind::FleshCutImpact,
    Kind::PropShatterWood,
    Kind::FlankerFootstep,
];
const TAKES: usize = 3;
const DRY: usize = KINDS.len() + VARIED.len() * (TAKES - 1);
pub(super) const COUNT: usize = 2 * DRY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Attack(usize);

impl Attack {
    fn source(self) -> (Kind, usize) {
        if self.0 < KINDS.len() {
            return (KINDS[self.0], 0);
        }
        let alt = self.0 - KINDS.len();
        (VARIED[alt / (TAKES - 1)], 1 + alt % (TAKES - 1))
    }
}

fn samples(attack: Attack, hz: f32, rate: f32) -> impl Iterator<Item = f32> {
    let (kind, take) = attack.source();
    let (voice, n) = foley::contact(kind, take);
    let voice = voice.pitched(rate);
    let pole = std::f32::consts::TAU * hz;
    let alpha = (pole / (pole + SAMPLE_RATE as f32)).clamp(0.04, 0.96);
    let mut last = 0.;
    (0..n).map(move |i| {
        last += (voice.at(i) * foley::release(i, n) - last) * alpha;
        last
    })
}

pub(super) fn bake(slot: usize) -> Vec<u8> {
    let attack = Attack(slot % DRY);
    let hz = if slot < DRY { 18_000. } else { 1_800. };
    let mono: Vec<_> = samples(attack, hz, 1.).map(|s| s * 0.78).collect();
    let (l, r) = decimate_2x_stereo(&mono, &mono);
    encode_wav_bytes_at_rate(&l, &r, LIVE_SAMPLE_RATE)
}

#[derive(Clone, Copy)]
pub(crate) struct Direct {
    attack: Attack,
    pub gain: f32,
    pan: f32,
    cutoff: f32,
    pitch: f32,
}

impl Direct {
    pub(crate) fn new(ev: &Event, attack: Attack, gain: f32, cutoff: f32) -> Self {
        let mut rng = ev.tick.wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ u64::from(ev.source_id).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        Self {
            attack,
            gain,
            cutoff,
            pan: f32::from(ev.pan_bps) / 10_000.,
            pitch: 1. + 0.053 * fast_noise(&mut rng),
        }
    }

    pub(crate) fn render(self) -> impl Iterator<Item = f32> {
        samples(self.attack, self.cutoff, self.pitch).map(move |v| v * self.gain)
    }

    pub(crate) fn play(self, bank: &LiveAudioBank, commands: &mut Commands) {
        let slot = self.attack.0 + if self.cutoff < 4400. { DRY } else { 0 };
        let clip = bank.contact_clips[slot].clone();
        let pos = pan_to_spatial_emitter(self.pan);
        commands.spawn((
            AudioPlayer::<AudioSource>::new(clip),
            stereo_playback_settings_with_speed(self.gain, 0.45, self.pitch),
            Transform::from_translation(pos),
            GlobalTransform::from_translation(pos),
        ));
    }
}

// The physics router allocates a fresh source id even when the same two
// edges remain bound. Strike once on entry. Rearm on separation, a change
// of contact point, or after the short attack of a sustained scrape.
#[derive(Default)]
pub(crate) struct Strikes {
    active: Vec<(u64, Event)>,
    tick: u64,
    next: [usize; VARIED.len()],
}
impl Strikes {
    // Advance independently per sound, after grouping continuous
    // contacts. Voices from other materials cannot perturb the sequence.
    pub(crate) fn start(&mut self, ev: &Event) -> Option<Attack> {
        if ev.tick < self.tick {
            self.active.clear();
            self.next.fill(0);
        }
        if !self.begins(ev) {
            return None;
        }
        let mut slot = ev.kind as usize;
        if let Some(i) = VARIED.iter().position(|&kind| kind == ev.kind) {
            let take = self.next[i];
            self.next[i] = (take + 1) % TAKES;
            if take != 0 {
                slot = KINDS.len() + i * (TAKES - 1) + take - 1;
            }
        }
        Some(Attack(slot))
    }

    fn begins(&mut self, ev: &Event) -> bool {
        if self.tick != ev.tick {
            self.active
                .retain(|(_, last)| last.tick.checked_add(1) == Some(ev.tick));
            self.tick = ev.tick;
        }
        if !matches!(ev.kind, Kind::BladeBindRing | Kind::BladeSlideScrape) {
            return true;
        }
        // Pair each moving contact once, even when two duels share a step.
        let mut best = 320 * 320 + 1;
        let mut nearest = None;
        for (onset, last) in &mut self.active {
            if last.tick == ev.tick || last.kind != ev.kind || last.material_id != ev.material_id {
                continue;
            }
            let mut d = 0;
            for (a, b) in last.pos_mm.iter().zip(ev.pos_mm) {
                d += a.abs_diff(b).min(321).pow(2);
            }
            if d < best {
                best = d;
                nearest = Some((onset, last));
            }
        }
        if let Some((onset, last)) = nearest {
            *last = *ev;
            if ev.tick.saturating_sub(*onset) < 9 {
                return false;
            }
            *onset = ev.tick;
        } else if self.active.len() < 64 {
            // At most 32 contacts per physics tick, across two adjacent ticks.
            self.active.push((ev.tick, *ev));
        }
        true
    }
}

#[cfg(test)]
pub(crate) fn bind(tick: u64) -> Event {
    Event {
        tick,
        source_id: 1,
        kind: Kind::BladeBindRing,
        pos_mm: [1_800, 1_200, 500],
        distance_mm: 2_400,
        wall_hits: 1,
        distance_atten_cb: 30,
        wall_occlusion_cb: 60,
        total_atten_cb: 90,
        linear_gain_bps: 7_500,
        direct_lpf_hz: 6_400,
        pan_bps: 5_500,
        material_id: 4,
        listener_indoors: true,
        intensity_bps: 9_000,
    }
}

#[cfg(test)]
impl super::ShowcaseAudioRecorder {
    pub(crate) fn recorded_contacts(&self) -> &[(u64, Event)] {
        &self.cues.combat_acoustic_events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_crossing_edges_rearm_independently_and_after_a_gap() {
        let mut s = Strikes::default();
        let other = |tick| Event {
            pos_mm: [-4400, 900, 440],
            ..bind(tick)
        };
        for t in 10..=19 {
            assert_eq!(s.begins(&bind(t)), t == 10 || t == 19);
            assert_eq!(s.begins(&other(t)), t == 10 || t == 19);
        }
        assert!(s.begins(&bind(21)));
        assert!(s.begins(&Event {
            pos_mm: [2121, 1200, 500],
            ..bind(22)
        }));
        assert!(s.begins(&Event {
            material_id: 7,
            pos_mm: [2121, 1200, 500],
            ..bind(23)
        }));
    }

    #[test]
    fn sustained_scrapes_and_simultaneous_impacts_turn_their_own_takes() {
        let mut sequence = Strikes::default();
        let event = |tick, kind| Event { kind, ..bind(tick) };
        let slide = Kind::BladeSlideScrape;
        assert_eq!(
            sequence.start(&event(8, slide)).unwrap().source(),
            (slide, 0)
        );
        assert!(sequence.start(&event(9, slide)).is_none());
        assert_eq!(
            sequence.start(&bind(9)).unwrap().source(),
            (Kind::BladeBindRing, 0)
        );
        assert_eq!(
            sequence.start(&event(9, slide)).unwrap().source(),
            (slide, 1)
        );
        assert_eq!(
            sequence.start(&event(11, slide)).unwrap().source(),
            (slide, 2)
        );
        assert_eq!(
            sequence.start(&event(15, slide)).unwrap().source(),
            (slide, 0)
        );
        assert_eq!(
            sequence.start(&event(4, slide)).unwrap().source(),
            (slide, 0)
        );
        for kind in VARIED {
            let mut series = Strikes::default();
            for j in 0..TAKES * 2 {
                let e = event(2 * j as u64, kind);
                let hit = series.start(&e).unwrap();
                assert_eq!(hit.source(), (kind, j % TAKES));
                assert!(hit.0 < DRY);
            }
        }
    }

    #[test]
    fn all_contact_takes_start_on_the_cue_and_have_room_for_the_pitch_shift() {
        for kind in VARIED {
            let mut levels = [0.; TAKES];
            for (take, level) in levels.iter_mut().enumerate() {
                for speed in [0.947, 1., 1.053] {
                    let (voice, n) = foley::contact(kind, take);
                    let sound = voice.pitched(speed);
                    let wave = (0..n)
                        .map(|i| sound.at(i) * foley::release(i, n))
                        .collect::<Vec<_>>();
                    assert_eq!(wave[0], 0.);
                    assert_eq!(wave[n - 1], 0.);
                    assert!(
                        wave[..960].iter().any(|s| s.abs() > 0.03),
                        "{kind:?} {take}"
                    );
                    assert!(
                        wave.iter().all(|s| s.abs() < 0.93),
                        "{kind:?} {take} {speed}"
                    );
                    *level += wave.iter().map(|x| x * x).sum::<f32>();
                }
            }
            let quiet = levels.into_iter().fold(f32::INFINITY, f32::min);
            let loud = levels.into_iter().fold(0., f32::max);
            assert!(quiet > 0. && loud < 2. * quiet, "{kind:?} {levels:?}");
        }
    }

    #[test]
    fn baked_contact_order_and_occlusion_match_the_physics_tags() {
        let energy = |v: &[u8]| {
            let pcm: Vec<_> = v[44..]
                .chunks_exact(4)
                .map(|f| f64::from(i16::from_le_bytes([f[0], f[1]])))
                .collect();
            pcm.windows(2).map(|z| (z[0] - z[1]).powi(2)).sum::<f64>()
        };
        for (slot, k) in KINDS.iter().enumerate() {
            assert_eq!(*k as usize, slot);
        }
        for slot in 0..DRY {
            let k = Attack(slot).source();
            let clear = bake(slot);
            let screened = bake(slot + DRY);
            assert_eq!(
                u32::from_le_bytes(clear[24..28].try_into().unwrap()),
                LIVE_SAMPLE_RATE
            );
            assert_eq!(clear.len(), screened.len());
            let dry = energy(&clear);
            let damp = energy(&screened);
            assert!(damp > 0. && damp < dry, "{k:?} {dry} {damp}");
        }
    }
}
