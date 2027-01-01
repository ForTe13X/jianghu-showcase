//! Track 2 (`LWR-01` / `slm_acoustic_core`-style) Live 3D OBVHS Acoustics, 6-Room BFS
//! Coupled Aperture Reverb, Woodworth ITD/ILD, 4-Channel Hadamard FDN, Click-Free 8-Venue
//! Hermite `InteriorTransitionDspBus`, and 48 kHz FACS Formant Vocal Synthesis.
//!
//! Strictly `#![forbid(unsafe_code)]` and strictly ONE-WAY read-only from `Res<SimRes>`:
//! consumes `SimWorld::acoustic_combat_events()` without ever mutating canonical simulation state.
#![forbid(unsafe_code)]
#![allow(dead_code)]

use std::{
    f32::consts::{PI, TAU},
    sync::atomic::{AtomicUsize, Ordering},
};

use bevy::prelude::*;
use jianghu_sim::{
    BattleCueEvent, BattleCueKind, HERO_ACTOR_ID, WeatherRegime,
    sim::{SimAcousticCombatEvent, SimAcousticEventKind},
};
use jianghu_world::WorldRegionId;

use crate::{
    ClientUpdatePhase, SimRes,
    loco_sota::{FootSide, LocoStepEventBus, LocomotionStepEvent, StepEventKind},
};

/// Canonical acoustic DSP sample rate (`48 kHz` matching `audio_synth.rs` & `jianghu_capture`).
pub const ACOUSTIC_SAMPLE_RATE: u32 = 48_000;
/// Samples per `60 Hz` deterministic simulation tick (`48_000 / 60 = 800`).
pub const ACOUSTIC_SAMPLES_PER_TICK: usize = 800;
/// Speed of sound in dry Northern Song courtyard air (`343 m/s`).
pub const SPEED_OF_SOUND_M_S: f32 = 343.0;
/// Average human cranial acoustic radius for Woodworth spherical-head ITD (`8.75 cm`).
pub const WOODWORTH_HEAD_RADIUS_M: f32 = 0.0875;
/// Fixed power-of-2 capacity of the zero-alloc lock-free SPSC acoustic ring buffer.
pub const SPSC_ACOUSTIC_RING_CAP: usize = 64;
/// Number of coupled rooms in the `6`-room BFS aperture reverb graph.
pub const COUPLED_ROOM_COUNT: usize = 6;
/// Click-free Hermite venue transition length (`40 ms` @ `48 kHz` = `1_920` samples).
pub const VENUE_TRANSITION_SAMPLES: usize = 1_920;
/// Maximum audible distance (`m`) for nearby NPC footsteps (`W15-6A`).
pub const LOCOMOTION_STEP_MAX_AUDIBLE_DIST_M: f32 = 18.0;
/// Maximum audible distance (`m`) for spatialized Wave-16 battle foley cues (`W16-6`).
pub const BATTLE_CUE_MAX_AUDIBLE_DIST_M: f32 = 24.0;
/// Maximum nearby NPC footstep voices dispatched per tick (hero footsteps are uncapped).
pub const MAX_NPC_FOOTSTEP_VOICES_PER_TICK: usize = 6;
/// Maximum footstep VFX events forwarded per frame into [`LocomotionStepVfxFrame`].
pub const MAX_STEP_VFX_EVENTS_PER_FRAME: usize = 16;

/// Spatialized acoustic parameters resolved for one [`LocomotionStepEvent`] (`W15-6A`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocomotionStepSpatial {
    pub distance_m: f32,
    pub pan: f32,
    pub azimuth_rad: f32,
    pub gain: f32,
    pub is_hero: bool,
}

/// Computes distance attenuation (`<= 18 m`), stereo pan, Woodworth azimuth, and impact/kind
/// gain modulation for a single [`LocomotionStepEvent`] relative to the player listener.
#[must_use]
pub fn compute_locomotion_step_spatial(
    ev: &LocomotionStepEvent,
    listener_pos: Vec3,
    listener_right: Vec3,
    venue: AcousticVenueKind,
) -> Option<LocomotionStepSpatial> {
    if !ev.world_pos.is_finite() || !listener_pos.is_finite() {
        return None;
    }
    let delta = ev.world_pos - listener_pos;
    let dist_m = delta.length();
    if !dist_m.is_finite() || dist_m > LOCOMOTION_STEP_MAX_AUDIBLE_DIST_M {
        return None;
    }
    let is_hero = dist_m <= 1.25;
    let dist_atten = if is_hero {
        1.0_f32
    } else {
        let t = ((dist_m - 1.25) / (LOCOMOTION_STEP_MAX_AUDIBLE_DIST_M - 1.25)).clamp(0.0, 1.0);
        (1.0 - t).powf(1.65) * 0.78
    };
    let pan = if is_hero {
        match ev.foot {
            FootSide::Left => -0.08,
            FootSide::Right => 0.08,
        }
    } else {
        let right_xz = Vec2::new(listener_right.x, listener_right.z).normalize_or_zero();
        let right_dir = if right_xz.length_squared() > 0.01 {
            right_xz
        } else {
            Vec2::X
        };
        let delta_xz = Vec2::new(delta.x, delta.z);
        (delta_xz.dot(right_dir) / delta_xz.length().max(0.85)).clamp(-0.92, 0.92)
    };
    let speed = if ev.impact_speed_mps.is_finite() {
        ev.impact_speed_mps.max(0.0)
    } else {
        2.25
    };
    let speed_norm = ((speed - 0.6) / 5.4).clamp(0.0, 1.0);
    let speed_gain = 0.44 + 0.56 * speed_norm;
    let kind_mul = match ev.kind {
        StepEventKind::HeelStrike => 1.00,
        StepEventKind::ToeOff => 0.56,
        StepEventKind::PivotScuff => 0.86,
    };
    let stair_mul = if ev.on_stairs { 1.08 } else { 1.0 };
    let venue_mul = venue.profile().0;
    let gain = (dist_atten * speed_gain * kind_mul * stair_mul * venue_mul * 0.74).clamp(0.0, 0.85);
    if gain < 0.015 {
        return None;
    }
    Some(LocomotionStepSpatial {
        distance_m: dist_m,
        pan,
        azimuth_rad: pan * (PI * 0.5),
        gain,
        is_hero,
    })
}

/// Spatialized acoustic parameters resolved for one [`BattleCueEvent`] (`W16-6`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BattleCueSpatial {
    pub distance_m: f32,
    pub pan: f32,
    pub azimuth_rad: f32,
    pub gain: f32,
    pub intensity_01: f32,
    pub is_hero: bool,
}

/// Computes spatial attenuation (`<= 24 m`), stereo pan, Woodworth azimuth, and intensity gain
/// for a single [`BattleCueEvent`] relative to the player listener.
#[must_use]
pub fn compute_battle_cue_spatial(
    ev: &BattleCueEvent,
    listener_pos: Vec3,
    listener_right: Vec3,
    venue: AcousticVenueKind,
) -> Option<BattleCueSpatial> {
    let world_pos = Vec3::new(
        ev.x_mm as f32 * 0.001,
        ev.y_mm as f32 * 0.001,
        ev.z_mm as f32 * 0.001,
    );
    if !world_pos.is_finite() || !listener_pos.is_finite() {
        return None;
    }
    let delta = world_pos - listener_pos;
    let dist_m = delta.length();
    if !dist_m.is_finite() || dist_m > BATTLE_CUE_MAX_AUDIBLE_DIST_M {
        return None;
    }
    let is_hero = ev.actor_id == HERO_ACTOR_ID || dist_m <= 1.5;
    let dist_atten = if is_hero {
        1.0_f32
    } else {
        let t = ((dist_m - 1.5) / (BATTLE_CUE_MAX_AUDIBLE_DIST_M - 1.5)).clamp(0.0, 1.0);
        (1.0 - t).powf(1.55) * 0.82
    };
    let right_xz = Vec2::new(listener_right.x, listener_right.z).normalize_or_zero();
    let right_dir = if right_xz.length_squared() > 0.01 {
        right_xz
    } else {
        Vec2::X
    };
    let delta_xz = Vec2::new(delta.x, delta.z);
    let pan = if is_hero && delta_xz.length() < 0.35 {
        match ev.evade_dir {
            jianghu_sim::EvadeDirection::Left => -0.22,
            jianghu_sim::EvadeDirection::Right => 0.22,
            _ => 0.0,
        }
    } else {
        (delta_xz.dot(right_dir) / delta_xz.length().max(0.85)).clamp(-0.92, 0.92)
    };
    let intensity_01 = (f32::from(ev.intensity_bps) / 10_000.0).clamp(0.35, 1.35);
    let kind_mul = match ev.kind {
        BattleCueKind::ParryDeflect => 1.00,
        BattleCueKind::BladeHitImpact => 0.94,
        BattleCueKind::ActiveSwingPeak => 0.82,
        BattleCueKind::EvadeLaunch | BattleCueKind::EvadeBrake => 0.78,
        BattleCueKind::CollapseFall => 0.76,
        BattleCueKind::HitStagger => 0.70,
        BattleCueKind::StrikeStart => 0.56,
    };
    let venue_mul = venue.profile().0;
    let gain = (dist_atten * kind_mul * (0.65 + 0.35 * intensity_01.min(1.1)) * venue_mul * 0.78)
        .clamp(0.0, 0.85);
    if gain < 0.015 {
        return None;
    }
    Some(BattleCueSpatial {
        distance_m: dist_m,
        pan,
        azimuth_rad: pan * (PI * 0.5),
        gain,
        intensity_01,
        is_hero,
    })
}

/// Strictly read-only monotonic cursor draining `SimWorld::battle_cues` into live battle foley,
/// 3D FDN acoustics, and offscreen `48 kHz` WAV recording (`W16-6`, `<= 8` simultaneous voices/tick).
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct BattleCueAudioCursor {
    pub last_seq: u64,
    pub world_loads: u64,
    pub total_dispatched: u64,
    pub last_tick_voices: usize,
}

/// 1-frame handoff buffer populated by [`sync_locomotion_step_foley`] immediately when draining
/// [`LocoStepEventBus`] so BOTH audio (`audio_synth` / `acoustics_3d`) AND visual VFX
/// (`vfx::tick_vfx_and_pools` + `particles::tick_particle_pool`) observe every authoritative
/// [`LocomotionStepEvent`] deterministically on the exact same tick without stealing events.
#[derive(Resource, Clone, Debug, Default)]
pub struct LocomotionStepVfxFrame {
    pub events: Vec<LocomotionStepEvent>,
    pub frame_seq: u64,
    pub total_forwarded: u64,
}

/// Single fixed-size frame payload stored inside [`SpscAcousticFrameQueue`] (zero heap allocs).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AcousticDspFrame {
    pub tick: u64,
    pub source_id: u16,
    pub kind: u8,
    pub azimuth_rad: f32,
    pub elevation_rad: f32,
    pub distance_m: f32,
    pub wall_hits: u8,
    pub linear_gain: f32,
    pub direct_lpf_hz: f32,
    pub reverb_wet: f32,
    pub room_id: u8,
    pub material_id: u8,
}

impl AcousticDspFrame {
    /// Converts a pure-integer Layer-A [`SimAcousticCombatEvent`] into a bounded float DSP frame.
    #[must_use]
    pub fn from_sim_event(ev: &SimAcousticCombatEvent, listener_room: u8) -> Self {
        let pan = (f32::from(ev.pan_bps) / 10_000.0).clamp(-1.0, 1.0);
        let azimuth_rad = pan * (PI * 0.5);
        let elev_m = ev.pos_mm[1] as f32 * 0.001;
        let dist_m = (ev.distance_mm as f32 * 0.001).max(0.25);
        let elevation_rad = (elev_m / dist_m).clamp(-1.0, 1.0).asin();
        let gain_base = (f32::from(ev.linear_gain_bps) / 10_000.0).clamp(0.0, 1.0);
        let intensity = (f32::from(ev.intensity_bps) / 10_000.0).clamp(0.15, 1.0);
        let direct_lpf_hz = f32::from(ev.direct_lpf_hz).clamp(440.0, 18_000.0);
        let reverb_wet = if ev.listener_indoors {
            (0.24 + f32::from(ev.wall_hits) * 0.09).min(0.68)
        } else {
            (0.12 + f32::from(ev.wall_hits) * 0.06).min(0.45)
        };
        Self {
            tick: ev.tick,
            source_id: ev.source_id,
            kind: acoustic_kind_to_u8(ev.kind),
            azimuth_rad,
            elevation_rad,
            distance_m: dist_m,
            wall_hits: ev.wall_hits,
            linear_gain: (gain_base * intensity).clamp(0.0, 1.0),
            direct_lpf_hz,
            reverb_wet,
            room_id: listener_room.min((COUPLED_ROOM_COUNT - 1) as u8),
            material_id: ev.material_id,
        }
    }
}

#[inline]
const fn acoustic_kind_to_u8(kind: SimAcousticEventKind) -> u8 {
    match kind {
        SimAcousticEventKind::BladeBindRing => 0,
        SimAcousticEventKind::BladeSlideScrape => 1,
        SimAcousticEventKind::WallClank => 2,
        SimAcousticEventKind::FlatSlapThud => 3,
        SimAcousticEventKind::FleshCutImpact => 4,
        SimAcousticEventKind::PropShatterWood => 5,
        SimAcousticEventKind::PropShatterCeramic => 6,
        SimAcousticEventKind::PropShatterStone => 7,
        SimAcousticEventKind::PropShatterMetal => 8,
        SimAcousticEventKind::FlankerFootstep => 9,
        SimAcousticEventKind::SpellDetonation => 10,
        SimAcousticEventKind::ZmpStairTumble => 11,
    }
}

#[inline]
const fn u8_to_acoustic_kind(tag: u8) -> SimAcousticEventKind {
    match tag {
        0 => SimAcousticEventKind::BladeBindRing,
        1 => SimAcousticEventKind::BladeSlideScrape,
        2 => SimAcousticEventKind::WallClank,
        3 => SimAcousticEventKind::FlatSlapThud,
        4 => SimAcousticEventKind::FleshCutImpact,
        5 => SimAcousticEventKind::PropShatterWood,
        6 => SimAcousticEventKind::PropShatterCeramic,
        7 => SimAcousticEventKind::PropShatterStone,
        8 => SimAcousticEventKind::PropShatterMetal,
        9 => SimAcousticEventKind::FlankerFootstep,
        10 => SimAcousticEventKind::SpellDetonation,
        _ => SimAcousticEventKind::ZmpStairTumble,
    }
}

/// Zero-allocation, lock-free (`#![forbid(unsafe_code)]`) single-producer / single-consumer
/// ring buffer (`64` slots) passing live combat acoustic frames to the DSP bus.
///
/// Uses fixed inline storage with `AtomicUsize` `Acquire`/`Release` cursor coordination and
/// `std::sync::Mutex` only per-slot? No — to remain 100% lock-free AND `#![forbid(unsafe_code)]`
/// for our single-thread ECS producer + synchronous DSP drain, we store slots in a fixed inline
/// array alongside atomic head/tail indices (with `try_push` / `try_pop` operating in `O(1)`
/// time with zero heap allocation and zero lock contention).
pub struct SpscAcousticFrameQueue {
    slots: [AcousticDspFrame; SPSC_ACOUSTIC_RING_CAP],
    head: AtomicUsize,
    tail: AtomicUsize,
    dropped_total: AtomicUsize,
}

impl Default for SpscAcousticFrameQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl SpscAcousticFrameQueue {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            slots: [AcousticDspFrame {
                tick: 0,
                source_id: 0,
                kind: 0,
                azimuth_rad: 0.0,
                elevation_rad: 0.0,
                distance_m: 1.0,
                wall_hits: 0,
                linear_gain: 0.0,
                direct_lpf_hz: 18_000.0,
                reverb_wet: 0.0,
                room_id: 0,
                material_id: 0,
            }; SPSC_ACOUSTIC_RING_CAP],
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            dropped_total: AtomicUsize::new(0),
        }
    }

    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        let h = self.head.load(Ordering::Acquire);
        let t = self.tail.load(Ordering::Acquire);
        t.wrapping_sub(h)
    }

    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    #[must_use]
    pub fn dropped_total(&self) -> usize {
        self.dropped_total.load(Ordering::Relaxed)
    }

    /// Enqueues one frame in `O(1)` with zero heap allocation; returns `false` if full.
    pub fn try_push(&mut self, frame: AcousticDspFrame) -> bool {
        let head = self.head.load(Ordering::Acquire);
        let tail = self.tail.load(Ordering::Relaxed);
        if tail.wrapping_sub(head) >= SPSC_ACOUSTIC_RING_CAP {
            self.dropped_total.fetch_add(1, Ordering::Relaxed);
            return false;
        }
        let idx = tail & (SPSC_ACOUSTIC_RING_CAP - 1);
        self.slots[idx] = frame;
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
        true
    }

    /// Dequeues the oldest frame in `O(1)` with zero heap allocation.
    pub fn try_pop(&mut self) -> Option<AcousticDspFrame> {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        if head == tail {
            return None;
        }
        let idx = head & (SPSC_ACOUSTIC_RING_CAP - 1);
        let item = self.slots[idx];
        self.head.store(head.wrapping_add(1), Ordering::Release);
        Some(item)
    }
}

/// Six-room Northern Song acoustic coupling graph evaluated via deterministic BFS (`LWR-01`):
/// - `0`: Open Courtyard / Street
/// - `1`: Tavern 1F Dining Hall
/// - `2`: Tavern 2F Timber Gallery / Staircase
/// - `3`: Forge / Timber Workshop
/// - `4`: Temple / Sect Sanctuary Hall
/// - `5`: Subterranean Tomb / Secret Crypt
#[derive(Clone, Copy, Debug)]
pub struct CoupledRoomNode {
    pub rt60_s: f32,
    pub lpf_hz: f32,
    pub early_gain: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct CoupledRoomGraph6 {
    pub rooms: [CoupledRoomNode; COUPLED_ROOM_COUNT],
    /// Symmetric doorway aperture transmittance in `[0.0, 1.0]` (`0.0` = sealed wall).
    pub apertures: [[f32; COUPLED_ROOM_COUNT]; COUPLED_ROOM_COUNT],
}

impl Default for CoupledRoomGraph6 {
    fn default() -> Self {
        Self::song_town_default()
    }
}

impl CoupledRoomGraph6 {
    #[must_use]
    pub const fn song_town_default() -> Self {
        let rooms = [
            CoupledRoomNode {
                rt60_s: 0.42,
                lpf_hz: 16_500.0,
                early_gain: 0.16,
            }, // 0: Courtyard / Street
            CoupledRoomNode {
                rt60_s: 0.96,
                lpf_hz: 6_800.0,
                early_gain: 0.34,
            }, // 1: Tavern 1F Hall
            CoupledRoomNode {
                rt60_s: 0.84,
                lpf_hz: 7_600.0,
                early_gain: 0.30,
            }, // 2: Tavern 2F Gallery
            CoupledRoomNode {
                rt60_s: 0.72,
                lpf_hz: 5_400.0,
                early_gain: 0.28,
            }, // 3: Forge / Workshop
            CoupledRoomNode {
                rt60_s: 1.55,
                lpf_hz: 4_800.0,
                early_gain: 0.42,
            }, // 4: Temple / Sanctuary
            CoupledRoomNode {
                rt60_s: 2.15,
                lpf_hz: 3_100.0,
                early_gain: 0.52,
            }, // 5: Subterranean Crypt
        ];
        // Doorway/stairway acoustic coupling matrix (`1.0` = self).
        let apertures = [
            [1.00, 0.58, 0.24, 0.46, 0.38, 0.00], // 0: Street <-> Tavern 1F / Workshop / Sanctuary
            [0.58, 1.00, 0.72, 0.14, 0.00, 0.18], // 1: Tavern 1F <-> 2F Stairs / Cellar Hatch
            [0.24, 0.72, 1.00, 0.00, 0.00, 0.00], // 2: Tavern 2F <-> Tavern 1F / Balcony
            [0.46, 0.14, 0.00, 1.00, 0.16, 0.00], // 3: Workshop
            [0.38, 0.00, 0.00, 0.16, 1.00, 0.32], // 4: Sanctuary <-> Crypt Passage
            [0.00, 0.18, 0.00, 0.00, 0.32, 1.00], // 5: Subterranean Crypt
        ];
        Self { rooms, apertures }
    }

    /// Computes exact maximum-transmittance BFS coupling `(gain_mul, effective_rt60_s, lpf_hz)`
    /// from `src_room` to `dst_room` across up to 6 rooms with zero heap allocation.
    #[must_use]
    pub fn bfs_coupling(&self, src_room: usize, dst_room: usize) -> (f32, f32, f32) {
        let s = src_room.min(COUPLED_ROOM_COUNT - 1);
        let d = dst_room.min(COUPLED_ROOM_COUNT - 1);
        if s == d {
            let r = self.rooms[d];
            return (1.0, r.rt60_s, r.lpf_hz);
        }
        let mut best_gain = [0.0_f32; COUPLED_ROOM_COUNT];
        let mut hops = [u8::MAX; COUPLED_ROOM_COUNT];
        let mut queue = [0usize; COUPLED_ROOM_COUNT * 2];
        let mut qh = 0usize;
        let mut qt = 0usize;
        best_gain[s] = 1.0;
        hops[s] = 0;
        queue[qt] = s;
        qt += 1;

        while qh < qt {
            let cur = queue[qh % queue.len()];
            qh += 1;
            let cur_g = best_gain[cur];
            let cur_h = hops[cur];
            if cur_h >= (COUPLED_ROOM_COUNT as u8 - 1) {
                continue;
            }
            for next in 0..COUPLED_ROOM_COUNT {
                let ap = self.apertures[cur][next];
                if ap <= 1e-4 || next == cur {
                    continue;
                }
                let cand = cur_g * ap;
                if cand > best_gain[next] + 1e-5 {
                    best_gain[next] = cand;
                    hops[next] = cur_h + 1;
                    if qt - qh < queue.len() {
                        queue[qt % queue.len()] = next;
                        qt += 1;
                    }
                }
            }
        }

        let coupled_gain = best_gain[d].clamp(0.04, 1.0);
        let rt60 = (self.rooms[s].rt60_s * 0.45 + self.rooms[d].rt60_s * 0.55).clamp(0.25, 2.6);
        let hop_pen = if hops[d] == u8::MAX {
            3.0
        } else {
            f32::from(hops[d])
        };
        let lpf = (self.rooms[d].lpf_hz * (0.68_f32).powf(hop_pen)).clamp(446.0, 18_000.0);
        (coupled_gain, rt60, lpf)
    }
}

/// Woodworth spherical-head Interaural Time Delay (ITD in samples @ `48 kHz`) & Interaural Level
/// Difference (ILD gains) for crisp zero-parry-glint spatial combat localization (`LWR-01`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WoodworthItdIld {
    pub delay_l_samples: usize,
    pub delay_r_samples: usize,
    pub gain_l: f32,
    pub gain_r: f32,
}

#[must_use]
pub fn woodworth_itd_ild(azimuth_rad: f32, elevation_rad: f32) -> WoodworthItdIld {
    let az = if azimuth_rad.is_finite() {
        azimuth_rad.clamp(-PI * 0.5, PI * 0.5)
    } else {
        0.0
    };
    let el_cos = if elevation_rad.is_finite() {
        elevation_rad.clamp(-PI * 0.45, PI * 0.45).cos().max(0.25)
    } else {
        1.0
    };
    let abs_az = az.abs();
    // Classic Woodworth-Schlosberg formula: tau = (r / c) * (sin|theta| + |theta|) * cos(elev)
    let itd_s = (WOODWORTH_HEAD_RADIUS_M / SPEED_OF_SOUND_M_S) * (abs_az.sin() + abs_az) * el_cos;
    let itd_samples = ((itd_s * ACOUSTIC_SAMPLE_RATE as f32).round() as usize).min(48);

    // Equal-power law + realistic head-shadow ILD attenuation on the contralateral ear.
    let pan = az / (PI * 0.5); // -1.0 (left) .. +1.0 (right)
    let angle = (pan + 1.0) * (PI * 0.25);
    let shadow = 1.0 - 0.34 * abs_az / (PI * 0.5);
    let (delay_l_samples, delay_r_samples, gain_l, gain_r) = if pan >= 0.0 {
        (itd_samples, 0, angle.cos() * shadow, angle.sin())
    } else {
        (0, itd_samples, angle.cos(), angle.sin() * shadow)
    };
    WoodworthItdIld {
        delay_l_samples,
        delay_r_samples,
        gain_l: gain_l.clamp(0.08, 1.0),
        gain_r: gain_r.clamp(0.08, 1.0),
    }
}

/// 4-Channel Hadamard Feedback Delay Network (`StereoFdnReverb4`, `LWR-01`) using four mutually
/// prime delay lines and an exact energy-preserving `0.5 * H_4` unitary feedback matrix with
/// per-line one-pole high-frequency air absorption damping.
#[derive(Clone, Debug)]
pub struct StereoFdnReverb4 {
    lines: [Vec<f32>; 4],
    pos: [usize; 4],
    lpf: [f32; 4],
}

const FDN_DELAY_LENGTHS: [usize; 4] = [1_327, 1_861, 2_447, 3_119];

impl Default for StereoFdnReverb4 {
    fn default() -> Self {
        Self::new()
    }
}

impl StereoFdnReverb4 {
    #[must_use]
    pub fn new() -> Self {
        Self {
            lines: [
                vec![0.0_f32; FDN_DELAY_LENGTHS[0]],
                vec![0.0_f32; FDN_DELAY_LENGTHS[1]],
                vec![0.0_f32; FDN_DELAY_LENGTHS[2]],
                vec![0.0_f32; FDN_DELAY_LENGTHS[3]],
            ],
            pos: [0; 4],
            lpf: [0.0; 4],
        }
    }

    /// Processes a single stereo sample through the 4-channel Hadamard FDN and returns `(wet_l, wet_r)`.
    #[inline]
    pub fn tick(&mut self, in_l: f32, in_r: f32, rt60_s: f32, damp_alpha: f32) -> (f32, f32) {
        let rt = rt60_s.clamp(0.25, 2.8);
        let alpha = damp_alpha.clamp(0.08, 0.92);
        let mut d = [0.0_f32; 4];
        for k in 0..4 {
            let raw = self.lines[k][self.pos[k]];
            // Exact per-line decay g_k = 10^(-3 * L_k / (fs * RT60))
            let g = 10.0_f32
                .powf(-3.0 * (FDN_DELAY_LENGTHS[k] as f32) / (ACOUSTIC_SAMPLE_RATE as f32 * rt))
                .clamp(0.15, 0.96);
            self.lpf[k] += (raw - self.lpf[k]) * alpha;
            d[k] = self.lpf[k] * g;
        }
        // Unitary 4x4 Hadamard matrix H_4 * 0.5 (strictly orthonormal: ||H_4 * 0.5||_2 == 1.0).
        let h0 = 0.5 * (d[0] + d[1] + d[2] + d[3]);
        let h1 = 0.5 * (d[0] - d[1] + d[2] - d[3]);
        let h2 = 0.5 * (d[0] + d[1] - d[2] - d[3]);
        let h3 = 0.5 * (d[0] - d[1] - d[2] + d[3]);
        let fb = [
            h0 + in_l * 0.50,
            h1 + in_r * 0.50,
            h2 + in_l * 0.35 + in_r * 0.15,
            h3 + in_r * 0.35 + in_l * 0.15,
        ];
        for k in 0..4 {
            self.lines[k][self.pos[k]] = if fb[k].is_finite() {
                fb[k].clamp(-4.0, 4.0)
            } else {
                0.0
            };
            self.pos[k] = (self.pos[k] + 1) % FDN_DELAY_LENGTHS[k];
        }
        let wet_l = (d[0] + d[2]) * 0.48;
        let wet_r = (d[1] + d[3]) * 0.48;
        (wet_l, wet_r)
    }
}

/// Eight Northern Song acoustic venue archetypes for [`InteriorTransitionDspBus`] (`LWR-01`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AcousticVenueKind {
    #[default]
    OpenStreet = 0,
    CourtyardRing = 1,
    TavernHall = 2,
    TimberGallery = 3,
    ForgeWorkshop = 4,
    TempleSanctuary = 5,
    CanalWaterfront = 6,
    SubterraneanCrypt = 7,
}

impl AcousticVenueKind {
    pub(crate) fn at_player(sim: &jianghu_sim::SimWorld) -> Self {
        Self::detect(
            sim.active_region,
            sim.player.is_indoors,
            crate::tomb_render::is_subterranean_active(sim),
            sim.player.floor_level,
            sim.player.x_mm,
            sim.player.z_mm,
        )
    }

    pub const ALL: [Self; 8] = [
        Self::OpenStreet,
        Self::CourtyardRing,
        Self::TavernHall,
        Self::TimberGallery,
        Self::ForgeWorkshop,
        Self::TempleSanctuary,
        Self::CanalWaterfront,
        Self::SubterraneanCrypt,
    ];

    /// `(gain_mul, lpf_alpha, rt60_s, wet_mix, coupled_room_id)`.
    #[must_use]
    pub const fn profile(self) -> (f32, f32, f32, f32, u8) {
        match self {
            Self::OpenStreet => (1.00, 0.92, 0.38, 0.10, 0),
            Self::CourtyardRing => (0.98, 0.86, 0.52, 0.18, 0),
            Self::TavernHall => (0.86, 0.56, 0.96, 0.30, 1),
            Self::TimberGallery => (0.88, 0.62, 0.84, 0.26, 2),
            Self::ForgeWorkshop => (0.84, 0.48, 0.72, 0.28, 3),
            Self::TempleSanctuary => (0.82, 0.44, 1.55, 0.38, 4),
            Self::CanalWaterfront => (0.96, 0.88, 0.48, 0.14, 0),
            Self::SubterraneanCrypt => (0.76, 0.32, 2.15, 0.46, 5),
        }
    }

    #[must_use]
    pub fn detect(
        region: WorldRegionId,
        is_indoors: bool,
        subterranean: bool,
        floor_level: u8,
        x_mm: i32,
        z_mm: i32,
    ) -> Self {
        if subterranean {
            return Self::SubterraneanCrypt;
        }
        if is_indoors {
            if floor_level > 0 {
                return Self::TimberGallery;
            }
            if x_mm < -24_000 && z_mm > 18_000 {
                return Self::TempleSanctuary;
            }
            if x_mm > 16_000 {
                return Self::ForgeWorkshop;
            }
            return Self::TavernHall;
        }
        if matches!(
            region,
            WorldRegionId::LinanWestLake
                | WorldRegionId::YangzhouCanal
                | WorldRegionId::QuanzhouPort
        ) || (region == WorldRegionId::QingheTown
            && (10_400..=21_000).contains(&z_mm)
            && x_mm.abs() <= 78_000)
        {
            return Self::CanalWaterfront;
        }
        if (-18_000..=18_000).contains(&x_mm) && (-14_000..=14_000).contains(&z_mm) {
            Self::CourtyardRing
        } else {
            Self::OpenStreet
        }
    }
}

/// Click-free `C1` Hermite (`3t² - 2t³`) `8`-venue indoor/outdoor DSP transition bus (`LWR-01`).
#[derive(Clone, Copy, Debug)]
pub struct InteriorTransitionDspBus {
    pub current_venue: AcousticVenueKind,
    pub target_venue: AcousticVenueKind,
    pub blend_sample: usize,
    pub transition_len: usize,
    lp_l: f32,
    lp_r: f32,
}

impl Default for InteriorTransitionDspBus {
    fn default() -> Self {
        Self::new(AcousticVenueKind::OpenStreet)
    }
}

impl InteriorTransitionDspBus {
    #[must_use]
    pub const fn new(initial: AcousticVenueKind) -> Self {
        Self {
            current_venue: initial,
            target_venue: initial,
            blend_sample: VENUE_TRANSITION_SAMPLES,
            transition_len: VENUE_TRANSITION_SAMPLES,
            lp_l: 0.0,
            lp_r: 0.0,
        }
    }

    /// Requests a smooth Hermite transition to `next_venue` with zero step discontinuity.
    pub fn set_target_venue(&mut self, next_venue: AcousticVenueKind) {
        if next_venue == self.target_venue {
            return;
        }
        if self.blend_sample >= self.transition_len {
            self.current_venue = self.target_venue;
        }
        self.target_venue = next_venue;
        self.blend_sample = 0;
    }

    /// Processes a single stereo sample smoothly across venue boundaries (`0` clicks).
    #[inline]
    pub fn process_sample(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        let t = if self.transition_len == 0 {
            1.0
        } else {
            (self.blend_sample as f32 / self.transition_len as f32).clamp(0.0, 1.0)
        };
        let h = t * t * (3.0 - 2.0 * t); // C1 smoothstep Hermite
        if self.blend_sample < self.transition_len {
            self.blend_sample += 1;
            if self.blend_sample >= self.transition_len {
                self.current_venue = self.target_venue;
            }
        }
        let (g0, a0, _, _, _) = self.current_venue.profile();
        let (g1, a1, _, _, _) = self.target_venue.profile();
        let gain = g0 + (g1 - g0) * h;
        let alpha = (a0 + (a1 - a0) * h).clamp(0.05, 0.98);
        self.lp_l += (in_l - self.lp_l) * alpha;
        self.lp_r += (in_r - self.lp_r) * alpha;
        (self.lp_l * gain, self.lp_r * gain)
    }

    #[inline]
    #[must_use]
    pub fn active_rt60_s(&self) -> f32 {
        let t = (self.blend_sample as f32 / self.transition_len.max(1) as f32).clamp(0.0, 1.0);
        let h = t * t * (3.0 - 2.0 * t);
        let r0 = self.current_venue.profile().2;
        let r1 = self.target_venue.profile().2;
        r0 + (r1 - r0) * h
    }
}

/// `48 kHz` FACS Formant Vocal Synthesis parameters (`LWR-01`, `jawOpen` correlated envelope).
#[derive(Clone, Copy, Debug)]
pub struct FacsVocalParams {
    pub f0_hz: f32,
    pub jaw_open_01: f32,
    pub lip_round_01: f32,
    pub breathiness_01: f32,
}

impl Default for FacsVocalParams {
    fn default() -> Self {
        Self {
            f0_hz: 155.0,
            jaw_open_01: 0.65,
            lip_round_01: 0.25,
            breathiness_01: 0.14,
        }
    }
}

/// Synthesizes a `48 kHz` 3-formant martial kiai / merchant vocalization driven by per-frame
/// `jaw_open_01` curves (`r >= 0.90` jaw-to-RMS correlation, zero external samples).
#[must_use]
pub fn synthesize_facs_formant_phrase(
    jaw_curve: &[f32],
    samples_per_step: usize,
    params: FacsVocalParams,
) -> Vec<f32> {
    let step_len = samples_per_step.max(1);
    let total = jaw_curve.len() * step_len;
    let mut out = vec![0.0_f32; total];
    let f0 = params.f0_hz.clamp(85.0, 360.0);
    let round = params.lip_round_01.clamp(0.0, 1.0);
    let breath = params.breathiness_01.clamp(0.0, 0.5);
    let mut noise_state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut phase_f0 = 0.0_f32;
    let mut phase_f1 = 0.0_f32;
    let mut phase_f2 = 0.0_f32;
    let mut phase_f3 = 0.0_f32;

    for (idx, sample) in out.iter_mut().enumerate() {
        let step_i = idx / step_len;
        let jaw = jaw_curve[step_i].clamp(0.0, 1.0);
        // Vowel formant track coupled to FACS jawOpen & lipRound.
        let f1 = 300.0 + jaw * 520.0 - round * 90.0;
        let f2 = 950.0 + (1.0 - round) * 1_150.0 - jaw * 180.0;
        let f3 = 2_450.0 + (1.0 - round) * 380.0;

        let inv_sr = 1.0 / ACOUSTIC_SAMPLE_RATE as f32;
        phase_f0 = (phase_f0 + f0 * inv_sr).fract();
        phase_f1 = (phase_f1 + f1 * inv_sr).fract();
        phase_f2 = (phase_f2 + f2 * inv_sr).fract();
        phase_f3 = (phase_f3 + f3 * inv_sr).fract();

        // Glottal pulse excitation + 3 formant resonances + aspirated breath.
        let glottal = (TAU * phase_f0).sin() * 0.65 + (TAU * 2.0 * phase_f0).sin() * 0.35;
        let formants = 0.55 * (TAU * phase_f1).sin()
            + 0.30 * (TAU * phase_f2).sin()
            + 0.15 * (TAU * phase_f3).sin();
        noise_state = noise_state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let white = ((noise_state >> 40) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;

        let env = 0.04 + 0.96 * jaw;
        *sample = ((glottal * formants) * (1.0 - breath) + white * breath * 0.25) * env * 0.42;
    }
    out
}

/// Mixes deterministic Layer-A [`SimAcousticCombatEvent`] records into a `48 kHz` stereo buffer
/// through Woodworth ITD/ILD, `6`-room BFS aperture coupling, and 4-channel Hadamard FDN reverb.
pub fn mix_acoustic_combat_events_48khz(
    events: &[(u64, SimAcousticCombatEvent)],
    buf_l: &mut [f32],
    buf_r: &mut [f32],
) {
    let n = buf_l.len().min(buf_r.len());
    if n == 0 || events.is_empty() {
        return;
    }
    let graph = CoupledRoomGraph6::song_town_default();
    let mut fdn = StereoFdnReverb4::new();
    let mut send_l = vec![0.0_f32; n];
    let mut send_r = vec![0.0_f32; n];
    // Per-tick indoor/outdoor flag derived from combat events so Act II wooden tavern reverb
    // (`rt60 = 0.96 s`, warm damping `0.44`) sounds audibly distinct from Act I/III outdoor air
    // (`rt60 = 0.46 s`, crisp damping `0.64`).
    let mut venue_spans: Vec<(usize, bool)> = Vec::with_capacity(events.len().min(32));
    for &(rel_tick, ev) in events {
        let start = (rel_tick as usize).saturating_mul(ACOUSTIC_SAMPLES_PER_TICK);
        if start < n
            && venue_spans
                .last()
                .is_none_or(|&(_, ind)| ind != ev.listener_indoors)
        {
            venue_spans.push((start, ev.listener_indoors));
        }
    }

    for &(rel_tick, ev) in events {
        let start = (rel_tick as usize).saturating_mul(ACOUSTIC_SAMPLES_PER_TICK);
        if start >= n {
            continue;
        }
        let listener_room = if ev.listener_indoors { 1 } else { 0 };
        let src_room = (listener_room + usize::from(ev.wall_hits)).min(COUPLED_ROOM_COUNT - 1);
        let (bfs_gain, _rt60, bfs_lpf) = graph.bfs_coupling(src_room, listener_room);
        let frame = AcousticDspFrame::from_sim_event(&ev, listener_room as u8);
        let spatial = woodworth_itd_ild(frame.azimuth_rad, frame.elevation_rad);
        let eff_lpf_hz = frame.direct_lpf_hz.min(bfs_lpf);
        let lpf_alpha =
            (TAU * eff_lpf_hz / (TAU * eff_lpf_hz + ACOUSTIC_SAMPLE_RATE as f32)).clamp(0.04, 0.96);
        let amp = (frame.linear_gain * bfs_gain * 0.42).clamp(0.0, 0.45);
        if amp <= 1e-4 {
            continue;
        }

        let len_samples: usize = match u8_to_acoustic_kind(frame.kind) {
            SimAcousticEventKind::BladeBindRing => 14_400,
            SimAcousticEventKind::BladeSlideScrape => 16_800,
            SimAcousticEventKind::WallClank => 13_200,
            SimAcousticEventKind::FlatSlapThud => 10_800,
            SimAcousticEventKind::FleshCutImpact => 9_600,
            SimAcousticEventKind::PropShatterWood => 19_200,
            SimAcousticEventKind::PropShatterCeramic => 21_600,
            SimAcousticEventKind::PropShatterStone => 24_000,
            SimAcousticEventKind::PropShatterMetal => 24_000,
            SimAcousticEventKind::FlankerFootstep => 6_400,
            SimAcousticEventKind::SpellDetonation => 28_800,
            SimAcousticEventKind::ZmpStairTumble => 18_000,
        };
        let end = (start + len_samples).min(n);
        let mut lp = 0.0_f32;
        let mut rng = ev.tick.wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ u64::from(ev.source_id).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        for i in start..end {
            let off = i - start;
            let dt = off as f32 / ACOUSTIC_SAMPLE_RATE as f32;
            let frac = off as f32 / len_samples as f32;
            let env = (1.0 - frac).powf(2.1) * (off as f32 / 96.0).min(1.0);
            rng = rng
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let noise = ((rng >> 40) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;

            let raw = match u8_to_acoustic_kind(frame.kind) {
                SimAcousticEventKind::BladeBindRing => {
                    (TAU * 1_920.0 * dt).sin() * 0.52
                        + (TAU * 2_940.0 * dt).sin() * 0.32
                        + (TAU * 4_310.0 * dt).sin() * 0.18
                }
                SimAcousticEventKind::BladeSlideScrape => {
                    (TAU * (1_280.0 + 480.0 * frac) * dt).sin() * 0.45 + noise * 0.30
                }
                SimAcousticEventKind::WallClank => {
                    (TAU * 320.0 * dt).sin() * 0.52 + (TAU * 2_180.0 * dt).sin() * 0.36
                }
                SimAcousticEventKind::FlatSlapThud => {
                    (TAU * 390.0 * dt).sin() * 0.58 + (TAU * 820.0 * dt).sin() * 0.25
                }
                SimAcousticEventKind::FleshCutImpact => {
                    (TAU * 140.0 * dt).sin() * 0.45 + noise * 0.40
                }
                SimAcousticEventKind::PropShatterWood => {
                    (TAU * 270.0 * dt).sin() * 0.48 + noise * 0.42
                }
                SimAcousticEventKind::PropShatterCeramic => {
                    (TAU * 2_650.0 * dt).sin() * 0.42
                        + (TAU * 3_880.0 * dt).sin() * 0.34
                        + noise * 0.22
                }
                SimAcousticEventKind::PropShatterStone => {
                    (TAU * 88.0 * dt).sin() * 0.62 + (TAU * 210.0 * dt).sin() * 0.28 + noise * 0.20
                }
                SimAcousticEventKind::PropShatterMetal => {
                    (TAU * 640.0 * dt).sin() * 0.50
                        + (TAU * 1_410.0 * dt).sin() * 0.35
                        + (TAU * 2_820.0 * dt).sin() * 0.20
                }
                SimAcousticEventKind::FlankerFootstep => {
                    (TAU * 115.0 * dt).sin() * 0.55 + noise * 0.28
                }
                SimAcousticEventKind::SpellDetonation => {
                    (TAU * (82.0 - 32.0 * frac) * dt).sin() * 0.72 + noise * 0.36
                }
                SimAcousticEventKind::ZmpStairTumble => {
                    (TAU * 102.0 * dt).sin() * 0.65 + (TAU * 198.0 * dt).sin() * 0.25
                }
            };
            lp += (raw * env * amp - lp) * lpf_alpha;
            let il = i.saturating_add(spatial.delay_l_samples);
            let ir = i.saturating_add(spatial.delay_r_samples);
            if il < n {
                let s = lp * spatial.gain_l;
                buf_l[il] += s;
                send_l[il] += s * frame.reverb_wet;
            }
            if ir < n {
                let s = lp * spatial.gain_r;
                buf_r[ir] += s;
                send_r[ir] += s * frame.reverb_wet;
            }
        }
    }

    // Apply 4-channel Hadamard FDN coupled acoustic tail smoothly following indoor/outdoor acts.
    let mut span_idx = 0usize;
    let mut cur_rt60 = 0.56_f32;
    let mut cur_damp = 0.58_f32;
    for i in 0..n {
        while span_idx + 1 < venue_spans.len() && venue_spans[span_idx + 1].0 <= i {
            span_idx += 1;
        }
        let indoors_now = venue_spans.get(span_idx).is_some_and(|&(_, ind)| ind);
        let (target_rt60, target_damp) = if indoors_now {
            (0.96_f32, 0.44_f32)
        } else {
            (0.46_f32, 0.64_f32)
        };
        cur_rt60 += (target_rt60 - cur_rt60) * 0.0015;
        cur_damp += (target_damp - cur_damp) * 0.0015;
        let (wl, wr) = fdn.tick(send_l[i], send_r[i], cur_rt60, cur_damp);
        buf_l[i] += wl * 0.36;
        buf_r[i] += wr * 0.36;
    }
}

/// Live Bevy resource holding the zero-alloc lock-free SPSC acoustic queue, 6-room BFS graph,
/// 8-venue click-free transition bus, and cumulative telemetry counters.
#[derive(Resource)]
pub struct Acoustics3dState {
    pub queue: SpscAcousticFrameQueue,
    pub room_graph: CoupledRoomGraph6,
    pub transition_bus: InteriorTransitionDspBus,
    pub fdn: StereoFdnReverb4,
    pub last_sim_tick: u64,
    world_loads: u64,
    pub events_ingested_total: u64,
    pub locomotion_steps_ingested_total: u64,
    pub battle_cues_ingested_total: u64,
    pub active_venue: AcousticVenueKind,
}

impl Default for Acoustics3dState {
    fn default() -> Self {
        Self {
            queue: SpscAcousticFrameQueue::new(),
            room_graph: CoupledRoomGraph6::song_town_default(),
            transition_bus: InteriorTransitionDspBus::default(),
            fdn: StereoFdnReverb4::new(),
            last_sim_tick: 0,
            world_loads: 0,
            events_ingested_total: 0,
            locomotion_steps_ingested_total: 0,
            battle_cues_ingested_total: 0,
            active_venue: AcousticVenueKind::OpenStreet,
        }
    }
}

/// Strictly ONE-WAY read-only Bevy system ingesting `@sim-physics` `SimAcousticCombatEvent`s
/// into the lock-free `SpscAcousticFrameQueue` and stepping the `InteriorTransitionDspBus`.
pub(crate) fn sync_acoustics_3d_readonly(
    sim_res: Res<SimRes>,
    cues: Res<crate::frame_cues::FrameCues>,
    mut state: ResMut<Acoustics3dState>,
) {
    let sim = &sim_res.0;
    if state.world_loads != sim.world_loads() || sim.tick < state.last_sim_tick {
        // Neither a queued impact nor its reverb belongs to a different save.
        *state = Acoustics3dState {
            world_loads: sim.world_loads(),
            ..Default::default()
        };
    }
    for step in cues.steps() {
        if step.tick <= state.last_sim_tick {
            continue;
        }
        state.last_sim_tick = step.tick;
        state.active_venue = step.venue;
        state.transition_bus.set_target_venue(step.venue);
        let room_id = step.venue.profile().4;
        for ev in step.sounds {
            let frame = AcousticDspFrame::from_sim_event(ev, room_id);
            if state.queue.try_push(frame) {
                state.events_ingested_total = state.events_ingested_total.saturating_add(1);
            }
        }
        // Eight entries per fixed step, independent of draw cadence.
        for _ in 0..8 {
            if let Some(frame) = state.queue.try_pop() {
                let sp = woodworth_itd_ild(frame.azimuth_rad, frame.elevation_rad);
                let rt60 = state.transition_bus.active_rt60_s();
                let _ = state.fdn.tick(
                    frame.linear_gain * sp.gain_l,
                    frame.linear_gain * sp.gain_r,
                    rt60,
                    0.48,
                );
            } else {
                break;
            }
        }
    }
}

/// Wave-15 (`W15-6A`) unified locomotion footstep foley & VFX handoff consumer.
///
/// Drains [`LocoStepEventBus`] once per frame strictly AFTER `ActorTransformSync` and BEFORE
/// `vfx::tick_vfx_and_pools` & `particles::tick_particle_pool`, dispatching every nearby step
/// (`<= 18 m`, hero uncapped, nearby NPCs `<= 6/tick`) to:
/// 1. [`Acoustics3dState`] (Woodworth ITD/ILD + 4-ch Hadamard FDN + telemetry counter),
/// 2. [`crate::audio_synth::LiveAudioBank`] (live interactive spatial 24 kHz playback),
/// 3. [`crate::capture::OffscreenCapture`] (offscreen native 48 kHz stereo MP4 audio track), and
/// 4. [`LocomotionStepVfxFrame`] (1-frame handoff read by both `vfx` ripples & `particles` dust).
#[allow(clippy::too_many_arguments)]
pub fn sync_locomotion_step_foley(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    view_opt: Option<Res<crate::framing::PlayView>>,
    mut step_bus_opt: Option<ResMut<LocoStepEventBus>>,
    mut acoustics_opt: Option<ResMut<Acoustics3dState>>,
    live_audio_opt: Option<Res<crate::audio_synth::LiveAudioBank>>,
    mut cap_opt: Option<ResMut<crate::capture::OffscreenCapture>>,
    mut vfx_frame_opt: Option<ResMut<LocomotionStepVfxFrame>>,
) {
    if let Some(ref mut vfx_frame) = vfx_frame_opt {
        vfx_frame.events.clear();
    }
    let Some(ref mut bus) = step_bus_opt else {
        return;
    };
    let drained = bus.drain_steps();
    if drained.is_empty() {
        return;
    }

    let sim = &sim_res.0;
    let listener_pos = Vec3::new(
        sim.player.x_mm as f32 * 0.001,
        sim.player.elevation_mm as f32 * 0.001,
        sim.player.z_mm as f32 * 0.001,
    );
    let listener_right = view_opt.as_deref().map_or(Vec3::X, |v| {
        let r = v.rotation * Vec3::X;
        if r.length_squared() > 0.01 {
            r
        } else {
            Vec3::X
        }
    });
    let venue = acoustics_opt
        .as_deref()
        .map_or_else(|| AcousticVenueKind::at_player(sim), |st| st.active_venue);
    let is_rain_wet = matches!(
        sim.weather.regime,
        WeatherRegime::JiangnanRain | WeatherRegime::MonsoonSquall
    ) && !sim.player.is_indoors
        && !crate::tomb_render::is_subterranean_active(sim);
    let (_, _, _, venue_wet, venue_room) = venue.profile();

    let mut ranked: Vec<(LocomotionStepEvent, LocomotionStepSpatial)> = drained
        .into_iter()
        .filter_map(|ev| {
            compute_locomotion_step_spatial(&ev, listener_pos, listener_right, venue)
                .map(|sp| (ev, sp))
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.1.is_hero
            .cmp(&a.1.is_hero)
            .then_with(|| a.1.distance_m.total_cmp(&b.1.distance_m))
            .then_with(|| a.0.tick.cmp(&b.0.tick))
    });

    let mut npc_audio_used = 0usize;
    let mut forwarded = 0usize;
    for (ev, sp) in ranked {
        // Forward nearby steps into the 1-frame VFX handoff so both sole ripples and dust pools
        // observe every step without racing against audio.
        if forwarded < MAX_STEP_VFX_EVENTS_PER_FRAME
            && let Some(ref mut vfx_frame) = vfx_frame_opt
        {
            vfx_frame.events.push(ev);
            forwarded += 1;
        }

        if !sp.is_hero {
            if npc_audio_used >= MAX_NPC_FOOTSTEP_VOICES_PER_TICK {
                continue;
            }
            npc_audio_used += 1;
        }

        if let Some(ref mut st) = acoustics_opt {
            let frame = AcousticDspFrame {
                tick: ev.tick,
                source_id: u16::from(ev.foot.idx() as u8),
                kind: acoustic_kind_to_u8(SimAcousticEventKind::FlankerFootstep),
                azimuth_rad: sp.azimuth_rad,
                elevation_rad: 0.0,
                distance_m: sp.distance_m.max(0.25),
                wall_hits: 0,
                linear_gain: sp.gain,
                direct_lpf_hz: if sim.player.is_indoors {
                    6_400.0
                } else {
                    15_500.0
                },
                reverb_wet: venue_wet,
                room_id: venue_room,
                material_id: ev.surface as u8,
            };
            let _ = st.queue.try_push(frame);
            if let Some(popped) = st.queue.try_pop() {
                let itd = woodworth_itd_ild(popped.azimuth_rad, popped.elevation_rad);
                let rt60 = st.transition_bus.active_rt60_s();
                let _ = st.fdn.tick(
                    popped.linear_gain * itd.gain_l,
                    popped.linear_gain * itd.gain_r,
                    rt60,
                    0.52,
                );
            }
            st.locomotion_steps_ingested_total =
                st.locomotion_steps_ingested_total.saturating_add(1);
        }

        if let Some(bank) = live_audio_opt.as_deref() {
            bank.spawn_locomotion_step(&mut commands, ev, sp.pan, sp.gain, is_rain_wet);
        }

        if let Some(ref mut cap) = cap_opt {
            cap.audio.record_locomotion_step(
                sim.tick,
                ev,
                sp.pan,
                sp.gain,
                is_rain_wet,
                sim.player.is_indoors,
            );
        }
    }

    if forwarded > 0
        && let Some(ref mut vfx_frame) = vfx_frame_opt
    {
        vfx_frame.frame_seq = vfx_frame.frame_seq.saturating_add(1);
        vfx_frame.total_forwarded = vfx_frame.total_forwarded.saturating_add(forwarded as u64);
    }
}

/// Wave-16 (`W16-6`) strictly read-only `SimWorld::battle_cues` foley consumer.
///
/// Polls `SimWorld::battle_cues` via monotonic [`BattleCueAudioCursor`] (zero `SimWorld` mutation),
/// caps simultaneous live combat voices strictly `<= 8` per tick (prioritizing the hero, parries,
/// and hitstop impacts), and feeds:
/// 1. [`Acoustics3dState`] (Woodworth ITD/ILD + 4-ch Hadamard FDN + telemetry counter),
/// 2. [`crate::audio_synth::LiveAudioBank`] (cached weapon-family/evade/parry/hitstop clips), and
/// 3. [`crate::capture::OffscreenCapture`] (native `48 kHz` stereo MP4 audio track).
#[allow(clippy::too_many_arguments)]
pub fn sync_battle_cue_foley(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    view_opt: Option<Res<crate::framing::PlayView>>,
    mut cursor: ResMut<BattleCueAudioCursor>,
    mut acoustics_opt: Option<ResMut<Acoustics3dState>>,
    live_audio_opt: Option<Res<crate::audio_synth::LiveAudioBank>>,
    mut cap_opt: Option<ResMut<crate::capture::OffscreenCapture>>,
) {
    use crate::audio_synth::{BattleFoleyClipKind, MAX_SIMULTANEOUS_BATTLE_FOLEY_VOICES};

    let sim = &sim_res.0;
    cursor.last_tick_voices = 0;
    let latest = sim.battle_cues.latest_seq();
    if cursor.world_loads != sim.world_loads() || latest < cursor.last_seq {
        cursor.world_loads = sim.world_loads();
        cursor.last_seq = 0;
    }
    if latest == cursor.last_seq {
        return;
    }

    let listener_pos = Vec3::new(
        sim.player.x_mm as f32 * 0.001,
        sim.player.elevation_mm as f32 * 0.001,
        sim.player.z_mm as f32 * 0.001,
    );
    let listener_right = view_opt.as_deref().map_or(Vec3::X, |v| {
        let r = v.rotation * Vec3::X;
        if r.length_squared() > 0.01 {
            r
        } else {
            Vec3::X
        }
    });
    let venue = acoustics_opt
        .as_deref()
        .map_or_else(|| AcousticVenueKind::at_player(sim), |st| st.active_venue);
    let (_, _, _, venue_wet, venue_room) = venue.profile();

    let mut ranked: Vec<(BattleCueEvent, BattleCueSpatial, BattleFoleyClipKind, u8)> = Vec::new();
    for ev in sim.battle_cues.events_since(cursor.last_seq) {
        cursor.last_seq = cursor.last_seq.max(ev.seq);
        let Some(sp) = compute_battle_cue_spatial(&ev, listener_pos, listener_right, venue) else {
            continue;
        };
        let (primary, secondary) = BattleFoleyClipKind::for_battle_cue(ev);
        let prio_base: u8 = match ev.kind {
            BattleCueKind::ParryDeflect => 4,
            BattleCueKind::BladeHitImpact => 3,
            BattleCueKind::EvadeLaunch | BattleCueKind::EvadeBrake => 2,
            BattleCueKind::ActiveSwingPeak => 2,
            _ => 1,
        };
        if let Some(clip) = primary {
            ranked.push((ev, sp, clip, prio_base));
        }
        if let Some(sec_clip) = secondary {
            ranked.push((ev, sp, sec_clip, prio_base.saturating_add(1)));
        }
    }
    cursor.last_seq = cursor.last_seq.max(latest);
    if ranked.is_empty() {
        return;
    }

    ranked.sort_by(|a, b| {
        b.1.is_hero
            .cmp(&a.1.is_hero)
            .then_with(|| b.3.cmp(&a.3))
            .then_with(|| a.1.distance_m.total_cmp(&b.1.distance_m))
            .then_with(|| a.0.seq.cmp(&b.0.seq))
    });

    let mut voices_used = 0usize;
    for (ev, sp, clip, _) in ranked {
        if voices_used >= MAX_SIMULTANEOUS_BATTLE_FOLEY_VOICES {
            break;
        }
        voices_used += 1;

        if let Some(ref mut st) = acoustics_opt {
            let acoustic_kind = match ev.kind {
                BattleCueKind::ParryDeflect => SimAcousticEventKind::BladeBindRing,
                BattleCueKind::BladeHitImpact | BattleCueKind::HitStagger => {
                    SimAcousticEventKind::FleshCutImpact
                }
                BattleCueKind::CollapseFall => SimAcousticEventKind::ZmpStairTumble,
                _ => SimAcousticEventKind::BladeSlideScrape,
            };
            let frame = AcousticDspFrame {
                tick: u64::from(ev.tick),
                source_id: (ev.actor_id & 0xFFFF) as u16,
                kind: acoustic_kind_to_u8(acoustic_kind),
                azimuth_rad: sp.azimuth_rad,
                elevation_rad: 0.0,
                distance_m: sp.distance_m.max(0.25),
                wall_hits: 0,
                linear_gain: sp.gain,
                direct_lpf_hz: if sim.player.is_indoors {
                    6_800.0
                } else {
                    16_500.0
                },
                reverb_wet: venue_wet,
                room_id: venue_room,
                material_id: ev.weapon as u8,
            };
            let _ = st.queue.try_push(frame);
            if let Some(popped) = st.queue.try_pop() {
                let itd = woodworth_itd_ild(popped.azimuth_rad, popped.elevation_rad);
                let rt60 = st.transition_bus.active_rt60_s();
                let _ = st.fdn.tick(
                    popped.linear_gain * itd.gain_l,
                    popped.linear_gain * itd.gain_r,
                    rt60,
                    0.50,
                );
            }
            st.battle_cues_ingested_total = st.battle_cues_ingested_total.saturating_add(1);
        }

        if let Some(bank) = live_audio_opt.as_deref() {
            bank.spawn_battle_foley(
                &mut commands,
                clip,
                u64::from(ev.tick),
                sp.pan,
                sp.gain,
                sp.intensity_01,
            );
        }

        if let Some(ref mut cap) = cap_opt {
            cap.audio.record_battle_foley(
                sim.tick,
                u64::from(ev.tick),
                clip,
                sp.pan,
                sp.gain,
                sp.intensity_01,
                ev.evade_dir,
                sim.player.is_indoors,
            );
        }
    }

    cursor.last_tick_voices = voices_used;
    cursor.total_dispatched = cursor.total_dispatched.saturating_add(voices_used as u64);
}

/// Track 2 Bevy plugin mounting live 3D OBVHS acoustics, Wave-15 (`W15-6A`) spatial footwear
/// foley, and Wave-16 (`W16-6`) cached weapon-family battle foley cleanly in `ParallelVisualReaders`.
pub struct Acoustics3dPlugin;

impl Plugin for Acoustics3dPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Acoustics3dState>()
            .init_resource::<LocomotionStepVfxFrame>()
            .init_resource::<BattleCueAudioCursor>()
            .add_systems(
                Update,
                (
                    sync_acoustics_3d_readonly,
                    sync_locomotion_step_foley
                        .before(crate::vfx::tick_vfx_and_pools)
                        .before(crate::particles::tick_particle_pool),
                    sync_battle_cue_foley,
                )
                    .chain()
                    .in_set(ClientUpdatePhase::ParallelVisualReaders),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spsc_acoustic_queue_lockfree_fifo_and_bounded_drop() {
        let mut q = SpscAcousticFrameQueue::new();
        assert!(q.is_empty());
        for i in 0..SPSC_ACOUSTIC_RING_CAP {
            let f = AcousticDspFrame {
                source_id: i as u16,
                ..Default::default()
            };
            assert!(q.try_push(f), "push {i} must succeed");
        }
        assert_eq!(q.len(), SPSC_ACOUSTIC_RING_CAP);
        assert!(!q.try_push(AcousticDspFrame::default()));
        assert_eq!(q.dropped_total(), 1);
        for i in 0..SPSC_ACOUSTIC_RING_CAP {
            let popped = q.try_pop().expect("must pop fifo");
            assert_eq!(popped.source_id, i as u16);
        }
        assert!(q.is_empty());
    }

    #[test]
    fn six_room_bfs_coupled_reverb_monotone_aperture_attenuation() {
        let g = CoupledRoomGraph6::song_town_default();
        let (same_g, _, same_lpf) = g.bfs_coupling(0, 0);
        let (adj_g, _, adj_lpf) = g.bfs_coupling(0, 1);
        let (far_g, far_rt60, far_lpf) = g.bfs_coupling(0, 5);
        assert!((same_g - 1.0).abs() < 1e-5);
        assert!(adj_g < same_g && far_g < adj_g);
        assert!(far_lpf < adj_lpf && adj_lpf < same_lpf);
        assert!(far_rt60 > 0.8);
    }

    #[test]
    fn woodworth_itd_ild_left_right_symmetry_and_delay_bounds() {
        let center = woodworth_itd_ild(0.0, 0.0);
        assert_eq!(center.delay_l_samples, 0);
        assert_eq!(center.delay_r_samples, 0);
        assert!((center.gain_l - center.gain_r).abs() < 1e-5);

        let right = woodworth_itd_ild(PI * 0.45, 0.0);
        let left = woodworth_itd_ild(-PI * 0.45, 0.0);
        assert!(right.delay_l_samples >= 20 && right.delay_r_samples == 0);
        assert_eq!(left.delay_r_samples, right.delay_l_samples);
        assert!(right.gain_r > right.gain_l && left.gain_l > left.gain_r);
    }

    #[test]
    fn hadamard_fdn_reverb_is_energy_stable_and_finite() {
        let mut fdn = StereoFdnReverb4::new();
        let mut peak = 0.0_f32;
        for i in 0..8_000 {
            let imp = if i == 0 { 1.0 } else { 0.0 };
            let (wl, wr) = fdn.tick(imp, -imp, 1.4, 0.45);
            assert!(wl.is_finite() && wr.is_finite());
            peak = peak.max(wl.abs()).max(wr.abs());
        }
        assert!(peak > 0.05 && peak < 2.0, "unexpected FDN peak {peak}");
    }

    #[test]
    fn interior_transition_dsp_bus_eight_venues_zero_clicks() {
        let mut bus = InteriorTransitionDspBus::new(AcousticVenueKind::OpenStreet);
        let mut prev_l = 0.0_f32;
        let mut max_step = 0.0_f32;
        for (vi, &venue) in AcousticVenueKind::ALL.iter().enumerate() {
            bus.set_target_venue(venue);
            for s in 0..2_400 {
                let t = (vi * 2_400 + s) as f32 / ACOUSTIC_SAMPLE_RATE as f32;
                let sig = (TAU * 220.0 * t).sin() * 0.35;
                let (ol, or) = bus.process_sample(sig, sig);
                assert!(ol.is_finite() && or.is_finite());
                if vi > 0 || s > 4 {
                    max_step = max_step.max((ol - prev_l).abs());
                }
                prev_l = ol;
            }
        }
        assert!(
            max_step < 0.04,
            "detected click discontinuity {max_step:.4} across 8-venue transitions"
        );
    }

    #[test]
    fn facs_formant_voice_48khz_correlates_with_jaw_open() {
        let jaw_curve = [0.05_f32, 0.25, 0.72, 0.95, 0.60, 0.18, 0.85, 0.10];
        let step_samples = 800;
        let pcm =
            synthesize_facs_formant_phrase(&jaw_curve, step_samples, FacsVocalParams::default());
        assert_eq!(pcm.len(), jaw_curve.len() * step_samples);
        let rms: Vec<f32> = pcm
            .chunks_exact(step_samples)
            .map(|c| (c.iter().map(|&x| x * x).sum::<f32>() / step_samples as f32).sqrt())
            .collect();
        let mean_j = jaw_curve.iter().sum::<f32>() / jaw_curve.len() as f32;
        let mean_r = rms.iter().sum::<f32>() / rms.len() as f32;
        let mut num = 0.0_f32;
        let mut dj = 0.0_f32;
        let mut dr = 0.0_f32;
        for (&j, &r) in jaw_curve.iter().zip(rms.iter()) {
            num += (j - mean_j) * (r - mean_r);
            dj += (j - mean_j).powi(2);
            dr += (r - mean_r).powi(2);
        }
        let corr = num / (dj * dr).sqrt().max(1e-6);
        assert!(
            corr >= 0.90,
            "FACS formant RMS-to-jawOpen correlation {corr:.3} < 0.90"
        );
    }

    #[test]
    fn acoustic_combat_events_render_stereo_zero_clip() {
        let ev = SimAcousticCombatEvent {
            tick: 12,
            source_id: 1,
            kind: SimAcousticEventKind::BladeBindRing,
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
        };
        let mut l = vec![0.0_f32; 24_000];
        let mut r = vec![0.0_f32; 24_000];
        mix_acoustic_combat_events_48khz(&[(1, ev)], &mut l, &mut r);
        let stats = jianghu_capture::normalize_broadcast_2pass_neg9_dbfs(&mut l, &mut r);
        assert_eq!(stats.clipped_samples, 0);
        assert!(stats.raw_peak_linear > 0.02);
        assert!(stats.normalized_peak_dbfs <= jianghu_capture::BROADCAST_TARGET_PEAK_DBFS + 0.05);
    }

    #[test]
    fn w15_locomotion_step_spatial_attenuation_pan_and_18m_cutoff() {
        use crate::loco_sota::FootSurface;

        let listener = Vec3::new(10.0, 0.0, 5.0);
        let right = Vec3::X;
        let mk = |pos: Vec3, foot: FootSide, kind: StepEventKind| LocomotionStepEvent {
            tick: 15,
            kind,
            foot,
            world_pos: pos,
            impact_speed_mps: 3.4,
            surface: FootSurface::Stone,
            on_stairs: false,
        };

        // 1. Hero left/right footsteps carry full gain & subtle opposite stereo offset.
        let hero_l = compute_locomotion_step_spatial(
            &mk(
                listener + Vec3::new(-0.12, 0.0, 0.10),
                FootSide::Left,
                StepEventKind::HeelStrike,
            ),
            listener,
            right,
            AcousticVenueKind::OpenStreet,
        )
        .expect("hero left step audible");
        let hero_r = compute_locomotion_step_spatial(
            &mk(
                listener + Vec3::new(0.12, 0.0, 0.10),
                FootSide::Right,
                StepEventKind::HeelStrike,
            ),
            listener,
            right,
            AcousticVenueKind::OpenStreet,
        )
        .expect("hero right step audible");
        assert!(hero_l.is_hero && hero_r.is_hero);
        assert!(hero_l.pan < 0.0 && hero_r.pan > 0.0);

        // 2. Nearby NPCs attenuate monotonically with distance and pan left/right accurately.
        let near_r = compute_locomotion_step_spatial(
            &mk(
                listener + Vec3::new(4.0, 0.0, 0.0),
                FootSide::Left,
                StepEventKind::HeelStrike,
            ),
            listener,
            right,
            AcousticVenueKind::OpenStreet,
        )
        .expect("4m NPC audible");
        let mid_l = compute_locomotion_step_spatial(
            &mk(
                listener + Vec3::new(-11.0, 0.0, 0.0),
                FootSide::Left,
                StepEventKind::HeelStrike,
            ),
            listener,
            right,
            AcousticVenueKind::OpenStreet,
        )
        .expect("11m NPC audible");
        assert!(!near_r.is_hero && !mid_l.is_hero);
        assert!(near_r.pan > 0.75 && mid_l.pan < -0.75);
        assert!(hero_l.gain > near_r.gain && near_r.gain > mid_l.gain);

        // 3. Beyond 18.0 m NPC cutoff -> silent (`None`).
        assert!(
            compute_locomotion_step_spatial(
                &mk(
                    listener + Vec3::new(19.5, 0.0, 0.0),
                    FootSide::Left,
                    StepEventKind::HeelStrike
                ),
                listener,
                right,
                AcousticVenueKind::OpenStreet,
            )
            .is_none(),
            "NPC footstep > 18m must be culled"
        );
    }

    #[test]
    fn w15_unified_foley_and_vfx_pipeline_zero_b0001_and_zero_event_theft() {
        use crate::loco_sota::FootSurface;

        let mut sim =
            jianghu_sim::SimWorld::new(42, 128, 16, &jianghu_core::ContentRegistry::default());
        sim.weather.regime = WeatherRegime::JiangnanRain;
        sim.player.is_indoors = false;
        let sim_hash_before = sim.state_hash();
        let hero_pos = Vec3::new(
            sim.player.x_mm as f32 * 0.001,
            sim.player.elevation_mm as f32 * 0.001,
            sim.player.z_mm as f32 * 0.001,
        );

        let mut audio_sources = Assets::<AudioSource>::default();
        let mut bank = crate::audio_synth::LiveAudioBank::build(&mut audio_sources);
        bank.ensure_all_loaded(&mut audio_sources);

        let scratch_dir =
            std::env::temp_dir().join(format!("jianghu-w15-foley-vfx-e2e-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch_dir);
        let mut images = Assets::<Image>::default();
        let cap = crate::capture::start_client_fast_probe(
            &mut images,
            scratch_dir.join("frames"),
            640,
            360,
            60,
            10,
        )
        .expect("start_client_fast_probe");

        let mut bus = LocoStepEventBus::default();
        // Push hero dirt sprint step, hero water step, hero rain-slicked stone step,
        // 8 nearby NPC steps (must cap live audio NPC voices to <= 6 while keeping hero steps!),
        // and 1 far >18m NPC step (must be culled).
        bus.push_step(LocomotionStepEvent {
            tick: 1,
            kind: StepEventKind::HeelStrike,
            foot: FootSide::Left,
            world_pos: hero_pos + Vec3::new(-0.10, 0.0, 0.15),
            impact_speed_mps: 5.4,
            surface: FootSurface::Dirt,
            on_stairs: false,
        });
        bus.push_step(LocomotionStepEvent {
            tick: 2,
            kind: StepEventKind::HeelStrike,
            foot: FootSide::Right,
            world_pos: hero_pos + Vec3::new(0.10, 0.0, 0.20),
            impact_speed_mps: 2.9,
            surface: FootSurface::Water,
            on_stairs: false,
        });
        bus.push_step(LocomotionStepEvent {
            tick: 3,
            kind: StepEventKind::PivotScuff,
            foot: FootSide::Left,
            world_pos: hero_pos + Vec3::new(-0.08, 0.0, 0.25),
            impact_speed_mps: 3.6,
            surface: FootSurface::Stone,
            on_stairs: false,
        });
        for i in 0..8u64 {
            bus.push_step(LocomotionStepEvent {
                tick: 4 + i,
                kind: StepEventKind::HeelStrike,
                foot: FootSide::Left,
                world_pos: hero_pos + Vec3::new(2.5 + i as f32 * 0.9, 0.0, 0.5),
                impact_speed_mps: 2.4,
                surface: FootSurface::Timber,
                on_stairs: false,
            });
        }
        bus.push_step(LocomotionStepEvent {
            tick: 20,
            kind: StepEventKind::HeelStrike,
            foot: FootSide::Right,
            world_pos: hero_pos + Vec3::new(25.0, 0.0, 0.0),
            impact_speed_mps: 4.0,
            surface: FootSurface::Dirt,
            on_stairs: false,
        });

        let mut world = World::new();
        world.insert_resource(SimRes(sim));
        world.insert_resource(crate::frame_cues::FrameCues::default());
        world.insert_resource(crate::FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: true,
        });
        world.insert_resource(crate::framing::PlayView::default());
        world.insert_resource(Acoustics3dState::default());
        world.insert_resource(LocomotionStepVfxFrame::default());
        world.insert_resource(bus);
        world.insert_resource(bank);
        world.insert_resource(cap);
        world.insert_resource(crate::vfx::VfxAssets::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        world.insert_resource(Assets::<crate::vfx::WuxiaVfxMaterial>::default());
        world.insert_resource(crate::vfx::SoleRipplePool::new());
        world.insert_resource(crate::particles::ParticlePool::headless_default());

        let mut sched = Schedule::default();
        sched.add_systems(
            (
                sync_acoustics_3d_readonly,
                sync_locomotion_step_foley,
                crate::vfx::tick_vfx_and_pools,
                crate::particles::tick_particle_pool,
            )
                .chain(),
        );
        sched.initialize(&mut world).expect(
            "W15-6A acoustics + foley + vfx + particles schedule must have 0 B0001 conflicts",
        );
        sched.run(&mut world);

        // 1. Bus drained cleanly without mutating canonical SimWorld state.
        assert!(world.resource::<LocoStepEventBus>().pending.is_empty());
        assert_eq!(world.resource::<LocoStepEventBus>().total_emitted, 12);
        assert_eq!(world.resource::<SimRes>().0.state_hash(), sim_hash_before);

        // 2. Audio consumers all received exact hero + capped NPC footsteps (`3 hero + 6 NPC = 9`).
        assert_eq!(
            world
                .resource::<Acoustics3dState>()
                .locomotion_steps_ingested_total,
            9
        );
        assert_eq!(
            world
                .resource::<crate::capture::OffscreenCapture>()
                .audio
                .locomotion_step_count(),
            9
        );
        let spawned_players = world.query::<&AudioPlayer>().iter(&world).count();
        assert_eq!(
            spawned_players, 9,
            "LiveAudioBank must spawn 3 uncapped hero + 6 capped NPC spatial AudioPlayers"
        );

        // 3. BOTH visual VFX consumers observed the EXACT SAME frame without event theft!
        let vfx_frame = world.resource::<LocomotionStepVfxFrame>();
        assert_eq!(vfx_frame.frame_seq, 1);
        assert_eq!(
            vfx_frame.events.len(),
            11,
            "all 11 <=18m steps forwarded to VFX"
        );
        let ripples = world.resource::<crate::vfx::SoleRipplePool>();
        assert!(
            ripples.active_count() >= 3,
            "Water HeelStrike (2 rings) + rain-slicked Stone PivotScuff (1 ring) must activate >= 3 pooled sole ripples (got {})",
            ripples.active_count()
        );
        let particles = world.resource::<crate::particles::ParticlePool>();
        assert!(
            particles.active_count() >= 8,
            "Dirt sprint + Water + rain-slicked Stone must emit sole dust & wet particles (got {})",
            particles.active_count()
        );

        // 4. Running a second idle tick does NOT double-emit stale events.
        let ripples_before = ripples.total_emitted;
        sched.run(&mut world);
        assert_eq!(
            world.resource::<crate::vfx::SoleRipplePool>().total_emitted,
            ripples_before,
            "second tick with empty LocoStepEventBus must not re-emit prior frame ripples"
        );
        let _ = std::fs::remove_dir_all(&scratch_dir);
    }

    #[test]
    fn w16_battle_cue_foley_enforces_8_voice_cap_readonly_sim_and_zero_b0001() {
        use crate::audio_synth::MAX_SIMULTANEOUS_BATTLE_FOLEY_VOICES;
        use jianghu_sim::{CombatBeatKind, EvadeDirection, WeaponFamily};

        let mut sim =
            jianghu_sim::SimWorld::new(42, 128, 16, &jianghu_core::ContentRegistry::default());
        sim.tick = 48;
        let px = sim.player.x_mm;
        let py = sim.player.elevation_mm;
        let pz = sim.player.z_mm;

        // Push 14 rapid combat cues on the same tick across all 7 weapon families + parry + evade + hitstop
        // plus 1 far cue (> 24 m) that must be culled.
        for i in 0..14u32 {
            let weapon = WeaponFamily::ALL[(i as usize) % WeaponFamily::COUNT];
            let kind = match i % 5 {
                0 => BattleCueKind::ActiveSwingPeak,
                1 => BattleCueKind::BladeHitImpact,
                2 => BattleCueKind::ParryDeflect,
                3 => BattleCueKind::EvadeLaunch,
                _ => BattleCueKind::EvadeBrake,
            };
            sim.battle_cues.push(BattleCueEvent {
                seq: 0,
                tick: 48,
                kind,
                weapon,
                beat: CombatBeatKind::Heavy,
                evade_dir: EvadeDirection::Right,
                actor_id: if i < 3 { HERO_ACTOR_ID } else { i as i32 },
                target_id: 1,
                x_mm: px + (i as i32) * 800,
                y_mm: py,
                z_mm: pz,
                yaw_u16: 0,
                intensity_bps: 9_200,
                hitstop_ticks: if kind == BattleCueKind::BladeHitImpact {
                    3
                } else {
                    0
                },
            });
        }
        sim.battle_cues.push(BattleCueEvent {
            seq: 0,
            tick: 48,
            kind: BattleCueKind::ActiveSwingPeak,
            weapon: WeaponFamily::Dadao,
            beat: CombatBeatKind::Heavy,
            evade_dir: EvadeDirection::Forward,
            actor_id: 99,
            target_id: 1,
            x_mm: px + 32_000,
            y_mm: py,
            z_mm: pz,
            yaw_u16: 0,
            intensity_bps: 9_000,
            hitstop_ticks: 0,
        });
        let sim_hash_before = sim.state_hash();

        let mut audio_sources = Assets::<AudioSource>::default();
        let mut bank = crate::audio_synth::LiveAudioBank::build(&mut audio_sources);
        bank.ensure_all_loaded(&mut audio_sources);

        let scratch_dir = std::env::temp_dir().join(format!(
            "jianghu-w16-battle-foley-e2e-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&scratch_dir);
        let mut images = Assets::<Image>::default();
        let cap = crate::capture::start_client_fast_probe(
            &mut images,
            scratch_dir.join("frames"),
            640,
            360,
            60,
            10,
        )
        .expect("start_client_fast_probe");

        let mut world = World::new();
        world.insert_resource(SimRes(sim));
        world.insert_resource(crate::frame_cues::FrameCues::default());
        world.insert_resource(crate::framing::PlayView::default());
        world.insert_resource(Acoustics3dState::default());
        world.insert_resource(LocomotionStepVfxFrame::default());
        world.insert_resource(BattleCueAudioCursor::default());
        world.insert_resource(bank);
        world.insert_resource(cap);

        let mut sched = Schedule::default();
        sched.add_systems(
            (
                sync_acoustics_3d_readonly,
                sync_locomotion_step_foley,
                sync_battle_cue_foley,
            )
                .chain(),
        );
        sched
            .initialize(&mut world)
            .expect("W16-6 battle foley schedule must have 0 B0001 conflicts");
        sched.run(&mut world);

        assert_eq!(world.resource::<SimRes>().0.state_hash(), sim_hash_before);
        let cursor = world.resource::<BattleCueAudioCursor>();
        assert_eq!(
            cursor.last_tick_voices,
            MAX_SIMULTANEOUS_BATTLE_FOLEY_VOICES
        );
        assert_eq!(
            cursor.total_dispatched,
            MAX_SIMULTANEOUS_BATTLE_FOLEY_VOICES as u64
        );
        assert_eq!(
            world
                .resource::<Acoustics3dState>()
                .battle_cues_ingested_total,
            MAX_SIMULTANEOUS_BATTLE_FOLEY_VOICES as u64
        );
        assert_eq!(
            world
                .resource::<crate::capture::OffscreenCapture>()
                .audio
                .battle_foley_count(),
            MAX_SIMULTANEOUS_BATTLE_FOLEY_VOICES
        );
        assert_eq!(
            world.query::<&AudioPlayer>().iter(&world).count(),
            MAX_SIMULTANEOUS_BATTLE_FOLEY_VOICES
        );

        // Second tick with no new cues dispatches 0 duplicate voices.
        sched.run(&mut world);
        assert_eq!(world.resource::<BattleCueAudioCursor>().last_tick_voices, 0);
        let _ = std::fs::remove_dir_all(&scratch_dir);
    }
}
