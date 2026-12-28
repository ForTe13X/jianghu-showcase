//! Deterministic pure-Rust 48 kHz stereo wuxia combat SFX & ambient soundscape synthesizer.
//!
//! Collects `SimAudioEvent` entries emitted directly by `SimWorld::step` during offscreen showcase
//! recording (exact `800` stereo samples per 60 Hz sim tick) and renders a normalized 16-bit PCM
//! WAV file that FFmpeg muxes into the final H.264 showcase MP4 as AAC stereo audio.

use bevy::{
    audio::{AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings, SpatialScale, Volume},
    prelude::*,
};
use jianghu_sim::{SimAudioEvent, SimAudioKind, SimWorld, SongSeason, WeatherRegime};
use jianghu_world::{PropMaterial, WorldRegionId};
use std::{
    collections::HashMap,
    f32::consts::TAU,
    fs::File,
    io::{BufWriter, Write},
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
};

/// Bounded local XZ footprint (meters) of Qinghe Town's `幽篁古刹` / sanctuary courtyard.
/// Scoped strictly to `WorldRegionId::QingheTown` so distant western/southern Song regions
/// (`WudangPeak`, `ChengduBrocade`, `HengshanYuelu`, `BaidiThreeGorges`, `ZigongSaltWell`, etc.)
/// never accidentally inherit Qinghe's `SectCourtyard` theme.
pub const QINGHE_SECT_COURTYARD_X_MIN_M: f32 = -95.0;
pub const QINGHE_SECT_COURTYARD_X_MAX_M: f32 = -24.0;
pub const QINGHE_SECT_COURTYARD_Z_MIN_M: f32 = 18.0;
pub const QINGHE_SECT_COURTYARD_Z_MAX_M: f32 = 95.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ZoneTheme {
    /// Bright D-major *gong* pentatonic guzheng + bamboo flute harmonics over riverside breeze.
    MarketDay = 0,
    /// Grave A-minor *yu* temple bronze bell drone + deep guqin plucks.
    SectCourtyard = 1,
    /// Wistful F#-minor *yu* night-lake pipa arpeggio + gentle twilight swell (TLBB night-lake homage).
    GardenDusk = 2,
    /// Driving D-pentatonic war-drum *zhangu* ostinato + energetic battle pipa plucks.
    CombatFrenzy = 3,
}

impl ZoneTheme {
    /// Returns `true` iff `(x_m, z_m)` lies inside Qinghe Town's bounded courtyard zone.
    #[inline]
    pub fn in_qinghe_sect_courtyard(x_m: f32, z_m: f32) -> bool {
        (QINGHE_SECT_COURTYARD_X_MIN_M..QINGHE_SECT_COURTYARD_X_MAX_M).contains(&x_m)
            && z_m > QINGHE_SECT_COURTYARD_Z_MIN_M
            && z_m <= QINGHE_SECT_COURTYARD_Z_MAX_M
    }

    /// Region-aware theme selector:
    /// 1. `active_combat` ALWAYS takes priority across 100% of the solar cycle (`tod_phase 0.0..=1.0`).
    /// 2. Dusk / night (`tod_phase >= 0.34`) plays `GardenDusk`.
    /// 3. `SectCourtyard` is scoped strictly to `WorldRegionId::QingheTown`'s bounded courtyard box.
    /// 4. Otherwise plays `MarketDay`.
    #[allow(dead_code)]
    #[must_use]
    pub fn pick_for_region(
        region: WorldRegionId,
        x_m: f32,
        z_m: f32,
        tod_phase: f32,
        active_combat: bool,
    ) -> Self {
        if active_combat {
            Self::CombatFrenzy
        } else if tod_phase >= 0.34 {
            Self::GardenDusk
        } else if region == WorldRegionId::QingheTown && Self::in_qinghe_sect_courtyard(x_m, z_m) {
            Self::SectCourtyard
        } else {
            Self::MarketDay
        }
    }

    /// Coordinate-based theme selector (preserves caller signature while enforcing combat priority
    /// across all solar phases and bounding `SectCourtyard` strictly to Qinghe Town's local box).
    #[must_use]
    pub fn pick(x_m: f32, z_m: f32, tod_phase: f32, active_combat: bool) -> Self {
        if active_combat {
            Self::CombatFrenzy
        } else if tod_phase >= 0.34 {
            Self::GardenDusk
        } else if Self::in_qinghe_sect_courtyard(x_m, z_m) {
            Self::SectCourtyard
        } else {
            Self::MarketDay
        }
    }
}

/// Spatial scale calibrated to Bevy's default `SpatialListener` (`±2.0 m` ear offset -> `±0.5 m`
/// scaled ear offset) for smooth unity-centered stereo panning without excessive distance dropoff.
pub const LIVE_SPATIAL_SCALE: SpatialScale = SpatialScale::new(0.25);

/// Maps a normalized stereo pan (`-1.0` left .. `0.0` center .. `+1.0` right) to a world-space
/// emitter position relative to Bevy's default `SpatialListener` at the origin.
#[inline]
#[must_use]
pub fn pan_to_spatial_emitter(pan: f32) -> Vec3 {
    let p = if pan.is_finite() {
        pan.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let z = -(1.0 - p * p).max(0.0).sqrt() * 3.464_101_6;
    Vec3::new(p * 6.0, 0.0, z)
}

/// Evaluates the exact left/right ear attenuation gains produced by Bevy/Rodio spatial playback
/// for [`pan_to_spatial_emitter`] under [`LIVE_SPATIAL_SCALE`] and default `SpatialListener`.
#[allow(dead_code)]
#[must_use]
pub fn estimate_spatial_ear_gains(pan: f32) -> (f32, f32) {
    let scale = LIVE_SPATIAL_SCALE.0;
    let em = pan_to_spatial_emitter(pan) * scale;
    let left_ear = Vec3::new(-2.0, 0.0, 0.0) * scale;
    let right_ear = Vec3::new(2.0, 0.0, 0.0) * scale;
    let l_d2 = left_ear.distance_squared(em);
    let r_d2 = right_ear.distance_squared(em);
    let max_diff = left_ear.distance(right_ear);
    let l_d = l_d2.sqrt();
    let r_d = r_d2.sqrt();
    let l_diff = (((l_d - r_d) / max_diff + 1.0) / 4.0 + 0.5).min(1.0);
    let r_diff = (((r_d - l_d) / max_diff + 1.0) / 4.0 + 0.5).min(1.0);
    let l_dist = (1.0 / l_d2).min(1.0);
    let r_dist = (1.0 / r_d2).min(1.0);
    (l_diff * l_dist, r_diff * r_dist)
}

/// Builds spatialized stereo one-shot `PlaybackSettings` clamped safely within `[0.08, max_gain]`.
#[inline]
#[must_use]
pub fn stereo_playback_settings(gain: f32, max_gain: f32) -> PlaybackSettings {
    let safe_gain = if gain.is_finite() { gain } else { 0.5 };
    PlaybackSettings::DESPAWN
        .with_volume(Volume::Linear(safe_gain.clamp(0.08, max_gain)))
        .with_spatial(true)
        .with_spatial_scale(LIVE_SPATIAL_SCALE)
}

/// Builds spatialized stereo one-shot `PlaybackSettings` with deterministic playback speed/pitch.
#[inline]
#[must_use]
pub fn stereo_playback_settings_with_speed(
    gain: f32,
    max_gain: f32,
    speed: f32,
) -> PlaybackSettings {
    let safe_speed = if speed.is_finite() {
        speed.clamp(0.5, 2.0)
    } else {
        1.0
    };
    let mut settings = stereo_playback_settings(gain, max_gain);
    settings.speed = safe_speed;
    settings
}

/// Minimum deterministic SFX pitch/speed multiplier (`-9%`, inside `[0.90, 1.12]`).
pub const SFX_PITCH_MIN_SPEED: f32 = 0.91;
/// Maximum deterministic SFX pitch/speed multiplier (`+9%`, inside `[0.90, 1.12]`).
pub const SFX_PITCH_MAX_SPEED: f32 = 1.09;

/// Baseline authored linear BGM gain before master volume and ducking attenuation.
pub const LIVE_BGM_BASE_GAIN: f32 = 0.85;
/// Baseline linear gain for the outdoor M78 multi-biome nature ambient bed.
pub const LIVE_BIOME_BASE_GAIN: f32 = 0.36;
/// Indoor acoustics attenuation multiplier on outdoor ambient beds (`~ -4.2 dB`).
pub const INDOOR_AMBIENCE_GAIN_MUL: f32 = 0.62;
/// Subterranean tomb / M106 secret crypt attenuation multiplier on surface ambient beds (`~ -6.4 dB`).
pub const SUBTERRANEAN_AMBIENCE_GAIN_MUL: f32 = 0.48;
/// Target linear gain for stereo wooden-hull water-lap ambience while aboard a painted skiff.
pub const BOAT_WATER_LAP_BASE_GAIN: f32 = 0.32;
/// Gentle shoreline water-lap gain when standing outdoors on the West Lake pier/causeway.
pub const WEST_LAKE_SHORE_LAP_GAIN: f32 = 0.14;

/// Returns the deterministic outdoor-ambience attenuation multiplier for indoor cutaway rooms
/// (`0.62`) and subterranean tombs/M106 crypts (`0.48`), or `1.0` in open air (`T5`).
#[inline]
#[must_use]
pub const fn indoor_acoustics_gain_mul(is_indoors: bool, in_subterranean: bool) -> f32 {
    if in_subterranean {
        SUBTERRANEAN_AMBIENCE_GAIN_MUL
    } else if is_indoors {
        INDOOR_AMBIENCE_GAIN_MUL
    } else {
        1.0
    }
}

/// Returns the target stereo boat-hull water-lap ambience gain (`T5`):
/// full `BOAT_WATER_LAP_BASE_GAIN` (`0.32`) while riding a painted lantern skiff,
/// gentle `WEST_LAKE_SHORE_LAP_GAIN` (`0.14`) on the open-air West Lake pier/lakefront,
/// and `0.0` inland or underground.
#[inline]
#[must_use]
pub fn boat_water_lap_gain(sim: &SimWorld) -> f32 {
    if crate::tomb_render::is_subterranean_active(sim) {
        return 0.0;
    }
    if sim.festivals.boat_ride.boarded_boat_idx.is_some() {
        return BOAT_WATER_LAP_BASE_GAIN;
    }
    if !sim.player.is_indoors
        && jianghu_world::linan::SITE.contains(sim.player.x_mm, sim.player.z_mm)
    {
        return WEST_LAKE_SHORE_LAP_GAIN;
    }
    0.0
}
/// Target BGM ducking attenuation during active story/dialogue overlay (`-4.5 dB` ≈ `0.596x`).
pub const BGM_DUCK_DIALOGUE_DB: f32 = -4.5;
/// Target BGM ducking attenuation during perilous boss telegraph cues (`-5.0 dB` ≈ `0.562x`).
pub const BGM_DUCK_PERILOUS_DB: f32 = -5.0;
/// Fast exponential attack rate (Hz) for BGM ducking.
pub const BGM_DUCK_ATTACK_RATE_HZ: f32 = 14.0;
/// Smooth musical exponential release rate (Hz) for BGM recovery when triggers clear.
pub const BGM_DUCK_RELEASE_RATE_HZ: f32 = 5.5;
/// Brief hold tail (seconds) after a transient `PerilousWarningGong` cue fires.
pub const BGM_PERILOUS_HOLD_SECS: f32 = 0.85;

#[inline]
const fn splitmix64_mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[must_use]
fn deterministic_pitch_speed_for_tag(tag: u64, tick: u64, seq: u64) -> f32 {
    // Four stratified anti-clumping bands alternating below/above 1.0 so consecutive identical
    // combat/footstep/UI triggers never sound machine-gunned (`std_speed >= 0.03`, `±9%` spread).
    const BANDS: [(f32, f32); 4] = [
        (-0.090, -0.048),
        (0.048, 0.090),
        (-0.046, -0.014),
        (0.014, 0.046),
    ];
    let kind_offset = (splitmix64_mix(tag.wrapping_mul(0x517c_c1b7_2722_0a95)) & 3) as usize;
    let band_idx = ((seq as usize).wrapping_add(kind_offset)) & 3;
    let (lo, hi) = BANDS[band_idx];
    let h = splitmix64_mix(
        seq.wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ tick.wrapping_mul(0xd6e8_feb8_6659_fd93)
            ^ tag.wrapping_mul(0xa076_1d64_78bd_642f),
    );
    let frac = ((h >> 40) as f32) / ((1u32 << 24) as f32);
    let offset = lo + (hi - lo) * frac;
    (1.0 + offset).clamp(SFX_PITCH_MIN_SPEED, SFX_PITCH_MAX_SPEED)
}

/// Computes a deterministic per-event SFX playback speed/pitch multiplier inside
/// `[SFX_PITCH_MIN_SPEED, SFX_PITCH_MAX_SPEED]` (`±9%` spread) to eliminate robotic
/// machine-gunning on repeated identical hits/footsteps/UI clicks while staying 100% deterministic.
#[must_use]
pub fn deterministic_sfx_pitch_speed(kind: SimAudioKind, tick: u64, seq: u64) -> f32 {
    deterministic_pitch_speed_for_tag(u64::from(audio_kind_key(kind)), tick, seq)
}

/// Converts a decibel attenuation/gain value (`0.0 dB -> 1.0`, `-4.5 dB -> ~0.5957`) to linear gain.
#[inline]
#[must_use]
pub fn db_to_linear_gain(db: f32) -> f32 {
    if db.is_finite() {
        10.0_f32.powf(db / 20.0)
    } else {
        1.0
    }
}

/// Converts a linear gain multiplier (`1.0 -> 0.0 dB`, `0.5957 -> ~-4.5 dB`) to decibels.
#[allow(dead_code)]
#[inline]
#[must_use]
pub fn linear_gain_to_db(gain: f32) -> f32 {
    let safe = if gain.is_finite() {
        gain.max(1e-6)
    } else {
        1.0
    };
    20.0 * safe.log10()
}

/// Read-only detector returning `true` whenever a perilous boss/squad attack telegraph or
/// `PerilousWarningGong` cue is active in `SimWorld`.
#[must_use]
pub fn is_perilous_cue_active(sim: &SimWorld) -> bool {
    sim.wuxia_gauntlet
        .active_boss()
        .is_some_and(|b| b.active_perilous.is_perilous())
        || sim
            .squads_lairs
            .guards
            .iter()
            .any(|g| g.hp > 0 && g.windup_perilous.is_perilous())
        || sim
            .boss_telegraphs
            .iter()
            .any(|t| t.enraged || t.age_ticks < t.windup_ticks)
        || sim
            .audio_queue
            .iter()
            .any(|ev| ev.kind == SimAudioKind::PerilousWarningGong)
}

/// Smooth exponential BGM ducking envelope (`ADV-07` live acoustic mix craft).
///
/// Smoothly attenuates BGM by `>= 3.0 dB` (`-4.5 dB` for active dialogue/story overlays,
/// `-5.0 dB` for perilous boss telegraph cues) with exact frame-rate-independent exponential
/// attack/release ramps (`1 - exp(-rate * dt)`), recovering cleanly to `1.0` (`0.0 dB`) once clear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BgmDuckingState {
    pub current_gain: f32,
    pub target_gain: f32,
    pub perilous_hold_secs: f32,
    pub dialogue_active: bool,
    pub perilous_active: bool,
}

impl Default for BgmDuckingState {
    fn default() -> Self {
        Self {
            current_gain: 1.0,
            target_gain: 1.0,
            perilous_hold_secs: 0.0,
            dialogue_active: false,
            perilous_active: false,
        }
    }
}

impl BgmDuckingState {
    /// Extends the perilous-cue hold window when a transient `PerilousWarningGong` fires.
    #[allow(dead_code)]
    #[inline]
    pub fn notify_perilous_cue(&mut self) {
        self.perilous_hold_secs = self.perilous_hold_secs.max(BGM_PERILOUS_HOLD_SECS);
    }

    /// Advances the exponential ducking envelope by `dt_secs` and returns the updated linear
    /// BGM ducking multiplier in `(0.0, 1.0]`.
    pub fn step(&mut self, dt_secs: f32, dialogue_open: bool, perilous_active: bool) -> f32 {
        let dt = if dt_secs.is_finite() {
            dt_secs.clamp(0.0, 0.25)
        } else {
            0.0
        };
        if perilous_active {
            self.perilous_hold_secs = self.perilous_hold_secs.max(BGM_PERILOUS_HOLD_SECS);
        }
        let perilous_now = perilous_active || self.perilous_hold_secs > 0.0;
        if !perilous_active {
            self.perilous_hold_secs = (self.perilous_hold_secs - dt).max(0.0);
        }
        self.dialogue_active = dialogue_open;
        self.perilous_active = perilous_now;

        let target_db = if perilous_now && dialogue_open {
            BGM_DUCK_PERILOUS_DB.min(BGM_DUCK_DIALOGUE_DB)
        } else if perilous_now {
            BGM_DUCK_PERILOUS_DB
        } else if dialogue_open {
            BGM_DUCK_DIALOGUE_DB
        } else {
            0.0
        };
        self.target_gain = db_to_linear_gain(target_db).clamp(0.1, 1.0);

        let rate = if self.target_gain < self.current_gain {
            BGM_DUCK_ATTACK_RATE_HZ
        } else {
            BGM_DUCK_RELEASE_RATE_HZ
        };
        let alpha = 1.0 - (-rate * dt).exp();
        self.current_gain += (self.target_gain - self.current_gain) * alpha;
        if (self.target_gain - self.current_gain).abs() < 1e-4 {
            self.current_gain = self.target_gain;
        }
        self.current_gain = self.current_gain.clamp(0.1, 1.0);
        self.current_gain
    }

    /// Current BGM attenuation in decibels (`0.0 dB` at full gain, `<= -3.0 dB` when ducked).
    #[allow(dead_code)]
    #[inline]
    #[must_use]
    pub fn current_duck_db(&self) -> f32 {
        linear_gain_to_db(self.current_gain)
    }

    /// Applies the current ducking envelope to an authored `base_gain`.
    #[allow(dead_code)]
    #[inline]
    #[must_use]
    pub fn effective_bgm_gain(&self, base_gain: f32) -> f32 {
        let safe_base = if base_gain.is_finite() {
            base_gain.clamp(0.0, 1.0)
        } else {
            LIVE_BGM_BASE_GAIN
        };
        safe_base * self.current_gain
    }
}

/// M78 Reactive Wildlife Spatial Audio Cue kinds (`鹤唳九皋` & `锦鲤跃波`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum M78AmbientCueKind {
    /// Resonant red-crowned crane thermal alarm call (`鹤唳九皋`).
    CraneCall,
    /// Crisp pond koi darting water-plop splash (`锦鲤跃波`).
    KoiSplash,
}

/// M78 Spatial wildlife audio cue emitted by reactive cranes & pond koi.
#[derive(Clone, Copy, Debug)]
pub struct M78WildlifeCue {
    pub kind: M78AmbientCueKind,
    pub pan: f32,
    pub gain: f32,
}

/// M78 Multi-Biome & Four-Season ambient acoustic profile coupled to `(WorldRegionId, SongSeason)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct M78BiomeSoundscape {
    pub season: SongSeason,
    pub is_water: bool,
    pub is_alpine: bool,
    pub is_desert: bool,
}

impl M78BiomeSoundscape {
    #[must_use]
    pub const fn for_region(region: WorldRegionId, season: SongSeason) -> Self {
        let is_water = matches!(
            region,
            WorldRegionId::QingheTown
                | WorldRegionId::YangzhouCanal
                | WorldRegionId::LinanWestLake
                | WorldRegionId::ChengduBrocade
                | WorldRegionId::GuangzhouFanfang
                | WorldRegionId::LuoyangLongmen
                | WorldRegionId::QuanzhouPort
                | WorldRegionId::SuzhouPeachTerrace
                | WorldRegionId::BaidiThreeGorges
                | WorldRegionId::JingdezhenKiln
                | WorldRegionId::WuchangYellowCrane
                | WorldRegionId::BianheCanalLock
                | WorldRegionId::CangzhouSaltGranary
        );
        let is_alpine = matches!(
            region,
            WorldRegionId::TaishanAscent
                | WorldRegionId::YanyunPass
                | WorldRegionId::WudangPeak
                | WorldRegionId::HuashanPrecipice
                | WorldRegionId::EmeiCloudSummit
                | WorldRegionId::HengshanYuelu
                | WorldRegionId::JianmenPass
                | WorldRegionId::LushanWhiteDeer
        );
        let is_desert = matches!(region, WorldRegionId::DunhuangMogao);
        Self {
            season,
            is_water,
            is_alpine,
            is_desert,
        }
    }
}

/// Live interactive WAV sample rate (24 kHz stereo, 2:1 anti-aliased from 48 kHz studio synth
/// to halve live audio RAM while keeping offline MP4 exports at full 48 kHz).
pub const LIVE_SAMPLE_RATE: u32 = 24_000;
/// Seamless 16-step (`16 × 0.40s = 6.4s`) live BGM & M78 biome ambient loop duration.
pub const LIVE_BGM_LOOP_SECS: f32 = 6.4;

/// Marker component for the active live M78 multi-biome & four-season ambient soundscape player.
#[derive(Component)]
pub struct M78BiomeAmbiencePlayer;

/// Marker component for the active live West Lake / painted-skiff boat-hull water-lap ambience player (`T5`).
#[derive(Component)]
pub struct BoatWaterLapAmbiencePlayer;

/// Marker & gain state component for the active live BGM player managed by [`sync_live_audio_readonly`].
#[allow(dead_code)]
#[derive(Component, Clone, Copy, Debug)]
pub struct LiveBgmPlayer {
    pub base_gain: f32,
    pub current_duck_gain: f32,
}

impl Default for LiveBgmPlayer {
    fn default() -> Self {
        Self {
            base_gain: LIVE_BGM_BASE_GAIN,
            current_duck_gain: 1.0,
        }
    }
}

#[allow(dead_code)]
impl LiveBgmPlayer {
    #[inline]
    #[must_use]
    pub fn effective_gain(&self) -> f32 {
        self.base_gain.clamp(0.0, 1.0) * self.current_duck_gain.clamp(0.0, 1.0)
    }
}

/// Read-only cursor over `SimWorld::audio_queue` that dispatches newly emitted `SimAudioEvent`
/// entries without mutating or draining `SimWorld` (preserving `AGENTS.md` #1 reducer discipline).
#[allow(dead_code)]
#[derive(Resource, Clone, Debug, Default)]
pub struct LiveAudioCursor {
    cursor_idx: usize,
    last_seen_tick: u64,
    total_dispatched: u64,
}

#[allow(dead_code)]
impl LiveAudioCursor {
    #[inline]
    pub const fn cursor_idx(&self) -> usize {
        self.cursor_idx
    }

    #[inline]
    pub const fn last_seen_tick(&self) -> u64 {
        self.last_seen_tick
    }

    #[inline]
    pub const fn total_dispatched(&self) -> u64 {
        self.total_dispatched
    }

    /// Reads newly appended events from `queue` without mutating `SimWorld`.
    /// Safely recovers if the world resets (`sim_tick < last_seen_tick`) or an external consumer
    /// trims/clears the queue (`queue.len() < cursor_idx`).
    pub fn collect_new(
        &mut self,
        sim_tick: u64,
        queue: &[SimAudioEvent],
        max_batch: usize,
    ) -> Vec<SimAudioEvent> {
        if sim_tick < self.last_seen_tick {
            self.cursor_idx = 0;
            self.last_seen_tick = 0;
        }
        let external_reset = self.cursor_idx > queue.len();
        let start_idx = if external_reset { 0 } else { self.cursor_idx };
        let mut out = Vec::new();
        for &ev in &queue[start_idx..] {
            if external_reset && ev.tick < self.last_seen_tick {
                continue;
            }
            if out.len() < max_batch {
                out.push(ev);
            }
            self.last_seen_tick = self.last_seen_tick.max(ev.tick);
        }
        self.cursor_idx = queue.len();
        self.last_seen_tick = self.last_seen_tick.max(sim_tick);
        self.total_dispatched = self.total_dispatched.saturating_add(out.len() as u64);
        out
    }
}

/// Client-side queue of spatial wildlife cues (`CraneCall` / `KoiSplash`) consumed by live audio.
#[allow(dead_code)]
#[derive(Resource, Clone, Debug, Default)]
pub struct LiveWildlifeCueQueue {
    pub pending: Vec<M78WildlifeCue>,
}

#[allow(dead_code)]
impl LiveWildlifeCueQueue {
    pub fn push(&mut self, cue: M78WildlifeCue) {
        self.pending.push(cue);
    }
}

type DeferredAudioPacket = (Handle<AudioSource>, Vec<u8>);
type DeferredAudioReceiver = Mutex<mpsc::Receiver<DeferredAudioPacket>>;

#[derive(Resource)]
pub struct LiveAudioBank {
    pub theme_loops: [Handle<AudioSource>; 4],
    pub active_theme: ZoneTheme,
    pub active_soundscape: Option<M78BiomeSoundscape>,
    pub bgm_ducking: BgmDuckingState,
    clips: HashMap<u8, Handle<AudioSource>>,
    sku_clips: [Handle<AudioSource>; jianghu_core::sku_fx::SkuSfxClass::COUNT],
    biome_loops: HashMap<M78BiomeSoundscape, Handle<AudioSource>>,
    boat_water_lap_clip: Handle<AudioSource>,
    active_indoor_mul: f32,
    active_boat_lap_gain: f32,
    crane_call_clip: Handle<AudioSource>,
    koi_splash_clip: Handle<AudioSource>,
    deferred_rx: Option<DeferredAudioReceiver>,
    pending_deferred: usize,
    sfx_trigger_seq: AtomicU64,
    sku_trigger_seq: AtomicU64,
    wildlife_trigger_seq: AtomicU64,
    pending_perilous_cue: AtomicBool,
}

fn audio_kind_key(kind: SimAudioKind) -> u8 {
    match kind {
        SimAudioKind::PageFlip => 0,
        SimAudioKind::ChargeStage(st) => {
            if st >= 2 {
                2
            } else {
                1
            }
        }
        SimAudioKind::Dash => 3,
        SimAudioKind::BladeArc => 4,
        SimAudioKind::Whirlwind => 5,
        SimAudioKind::KnifeFan => 6,
        SimAudioKind::FireMeteor => 7,
        SimAudioKind::FrostFan => 8,
        SimAudioKind::ThunderStrike => 9,
        SimAudioKind::MeridianDash => 10,
        SimAudioKind::SnareNet => 11,
        SimAudioKind::QiEmpower => 12,
        SimAudioKind::HitImpact => 13,
        SimAudioKind::Deflect => 14,
        SimAudioKind::DoorSmash => 15,
        SimAudioKind::PropBreak(PropMaterial::Ceramic) => 16,
        SimAudioKind::PropBreak(PropMaterial::Bamboo) => 17,
        SimAudioKind::PropBreak(_) => 18,
        SimAudioKind::UltimateRelease => 19,
        SimAudioKind::ElementalReaction => 20,
        SimAudioKind::DelayCancel => 21,
        SimAudioKind::ForgeChime => 22,
        SimAudioKind::KegExplosion => 23,
        SimAudioKind::RitualBell => 24,
        SimAudioKind::StairStep => 25,
        SimAudioKind::HerbGather => 26,
        SimAudioKind::CookSizzle => 27,
        SimAudioKind::CoinClink => 28,
        SimAudioKind::InnRestChime => 29,
        SimAudioKind::GateSwitch => 30,
        SimAudioKind::ClueInspect => 31,
        SimAudioKind::QinggongLeap => 32,
        SimAudioKind::WindowSmash => 33,
        SimAudioKind::DragonRoar => 34,
        SimAudioKind::FeilongOrbit => 35,
        SimAudioKind::LiumaiShot => 36,
        SimAudioKind::BazookaBeam => 37,
        SimAudioKind::ShaoshangPulse => 38,
        SimAudioKind::StarChartChime => 39,
        SimAudioKind::GoldenBellChime => 40,
        SimAudioKind::FrostLotusChime => 41,
        SimAudioKind::BlossomSwirl => 42,
        SimAudioKind::SocialChime => 43,
        SimAudioKind::CoinSteal => 44,
        SimAudioKind::GuqinChord => 45,
        SimAudioKind::SubstanceSplash => 46,
        SimAudioKind::OilIgnite => 47,
        SimAudioKind::IceFreeze => 48,
        SimAudioKind::WaterShock => 49,
        SimAudioKind::JadeShatter => 50,
        SimAudioKind::HorseGallop => 51,
        SimAudioKind::HorseNeigh => 52,
        SimAudioKind::TigerRoar => 53,
        SimAudioKind::PerilousWarningGong => 54,
        SimAudioKind::SeeThroughBoom => 55,
        SimAudioKind::ShadowCloneSnap => 56,
        SimAudioKind::DeathblowFinish => 57,
        SimAudioKind::PorcelainSlide => 58,
        SimAudioKind::PastryBite => 59,
    }
}

pub(crate) fn decimate_2x_stereo(buf_l: &[f32], buf_r: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let pairs = buf_l.len().min(buf_r.len()) / 2;
    let mut out_l = Vec::with_capacity(pairs);
    let mut out_r = Vec::with_capacity(pairs);
    for i in 0..pairs {
        let j = i * 2;
        out_l.push((buf_l[j] + buf_l[j + 1]) * 0.5);
        out_r.push((buf_r[j] + buf_r[j + 1]) * 0.5);
    }
    (out_l, out_r)
}

fn synthesize_live_theme_wav(theme: ZoneTheme) -> Vec<u8> {
    let frames = (LIVE_BGM_LOOP_SECS * SAMPLE_RATE as f32) as usize;
    let fade = (SAMPLE_RATE / 4) as usize;
    let mut l = vec![0.0f32; frames];
    let mut r = vec![0.0f32; frames];
    let timeline = [(0usize, theme)];
    fill_dynamic_song_bgm(&mut l, &mut r, &timeline);
    for i in 0..fade.min(frames / 2) {
        let g = i as f32 / fade as f32;
        l[i] *= g;
        r[i] *= g;
        l[frames - 1 - i] *= g;
        r[frames - 1 - i] *= g;
    }
    let (dl, dr) = decimate_2x_stereo(&l, &r);
    encode_wav_bytes_at_rate(&dl, &dr, LIVE_SAMPLE_RATE)
}

fn synthesize_live_biome_wav(scape: M78BiomeSoundscape) -> Vec<u8> {
    let frames = (LIVE_BGM_LOOP_SECS * SAMPLE_RATE as f32) as usize;
    let fade = (SAMPLE_RATE / 4) as usize;
    let mut l = vec![0.0f32; frames];
    let mut r = vec![0.0f32; frames];
    let timeline = [(0usize, scape)];
    mix_m78_biome_season_bed(&mut l, &mut r, &timeline);
    for i in 0..fade.min(frames / 2) {
        let g = i as f32 / fade as f32;
        l[i] *= g;
        r[i] *= g;
        l[frames - 1 - i] *= g;
        r[frames - 1 - i] *= g;
    }
    let (dl, dr) = decimate_2x_stereo(&l, &r);
    encode_wav_bytes_at_rate(&dl, &dr, LIVE_SAMPLE_RATE)
}

/// Mixes gentle stereo wooden-hull water-lap ripples & occasional soft timber creak (`T5`)
/// across `[start..start+len)` at `SAMPLE_RATE` (`48 kHz`).
fn mix_boat_water_lap_bed(l: &mut [f32], r: &mut [f32], start: usize, len: usize, gain: f32) {
    let end = (start + len).min(l.len()).min(r.len());
    if start >= end || gain <= 0.0005 {
        return;
    }
    let mut seed = 0xB0A7_7A91_4C23_9F5Du64 ^ (start as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut lp_l = 0.0f32;
    let mut lp_r = 0.0f32;
    for i in start..end {
        let t = i as f32 / SAMPLE_RATE as f32;
        let n1 = fast_noise(&mut seed);
        let n2 = fast_noise(&mut seed);
        // Band-limited lake ripple noise modulated by slow bow/stern lap swells (0.55 Hz & 0.83 Hz)
        lp_l += (n1 - lp_l) * 0.055;
        lp_r += (n2 - lp_r) * 0.052;
        let swell_l = 0.58 + 0.42 * (t * 0.55 * TAU).sin().powi(2);
        let swell_r = 0.58 + 0.42 * (t * 0.83 * TAU + 1.1).sin().powi(2);
        // Subtle hull water-slap resonant bubble pulse around ~165 Hz every ~1.6 s
        let lap_cycle = (t * 0.625).fract();
        let slap_env = if lap_cycle < 0.22 {
            (lap_cycle / 0.05).min(1.0) * (-(lap_cycle - 0.05).max(0.0) * 14.0).exp()
        } else {
            0.0
        };
        let slap =
            ((t * 158.0 * TAU).sin() * 0.6 + (t * 238.0 * TAU).sin() * 0.4) * slap_env * 0.14;
        // Soft weathered pine hull creak resonance every ~3.2 s
        let creak_cycle = (t * 0.3125 + 0.4).fract();
        let creak = if creak_cycle < 0.14 {
            let env = (creak_cycle / 0.14 * std::f32::consts::PI).sin();
            (t * (112.0 + creak_cycle * 46.0) * TAU).sin() * env * 0.045
        } else {
            0.0
        };
        l[i] += (lp_l * 0.26 * swell_l + slap * 0.85 + creak * 0.7) * gain;
        r[i] += (lp_r * 0.26 * swell_r + slap * 1.05 - creak * 0.5) * gain;
    }
}

/// Mixes click-free stereo Jiangnan rain patter, delicate raindrop plinks on wet stone/water,
/// and calm Qinghe Grand Canal arch murmur across `[start..start+len)` at `48 kHz` (`40 ms` Hermite
/// fade edges so Act II -> Act III transitions produce `0` clicks).
fn mix_jiangnan_rain_and_canal_bed(
    l: &mut [f32],
    r: &mut [f32],
    start: usize,
    len: usize,
    rain_gain: f32,
    canal_gain: f32,
) {
    let end = (start + len).min(l.len()).min(r.len());
    if start >= end || (rain_gain <= 0.0005 && canal_gain <= 0.0005) {
        return;
    }
    let seg_len = end - start;
    let fade = 1_920usize.min(seg_len / 2); // 40 ms smoothstep fade-in/out
    let mut seed_l = 0x5A1A_3177_9E37_79B9u64 ^ (start as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let mut seed_r = 0x94D0_49BB_1331_11EBu64 ^ (start as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut rain_lp_l = 0.0_f32;
    let mut rain_lp_r = 0.0_f32;
    let mut rain_hp_l = 0.0_f32;
    let mut rain_hp_r = 0.0_f32;
    let mut canal_lp_l = 0.0_f32;
    let mut canal_lp_r = 0.0_f32;

    for i in start..end {
        let off = i - start;
        let mut env = 1.0_f32;
        if fade > 0 && off < fade {
            let u = off as f32 / fade as f32;
            env = u * u * (3.0 - 2.0 * u);
        } else if fade > 0 && seg_len - 1 - off < fade {
            let u = (seg_len - 1 - off) as f32 / fade as f32;
            env = u * u * (3.0 - 2.0 * u);
        }

        let t = i as f32 / SAMPLE_RATE as f32;
        let nl = fast_noise(&mut seed_l);
        let nr = fast_noise(&mut seed_r);

        let mut add_l = 0.0_f32;
        let mut add_r = 0.0_f32;

        if rain_gain > 0.0005 {
            // Soft band-passed Jiangnan drizzle sheet (~700 Hz .. 4.5 kHz) with stereo breeze swell.
            rain_lp_l += (nl - rain_lp_l) * 0.24;
            rain_lp_r += (nr - rain_lp_r) * 0.24;
            rain_hp_l += (rain_lp_l - rain_hp_l) * 0.032;
            rain_hp_r += (rain_lp_r - rain_hp_r) * 0.032;
            let bp_l = rain_lp_l - rain_hp_l;
            let bp_r = rain_lp_r - rain_hp_r;
            let swell = 0.84 + 0.16 * (t * 0.37 * TAU).sin();
            // Occasional soft raindrop plink on wet bridge flagstones / canal surface (~3.1 Hz).
            let drop_cyc = (t * 3.1).fract();
            let plink = if drop_cyc < 0.045 {
                let d_env = (drop_cyc / 0.008).min(1.0) * (-(drop_cyc * 58.0)).exp();
                (t * (1_180.0 + (t * 0.7).sin() * 240.0) * TAU).sin() * d_env * 0.14
            } else {
                0.0
            };
            add_l += (bp_l * 0.44 * swell + plink * 0.85) * rain_gain;
            add_r += (bp_r * 0.44 * (1.02 - 0.08 * swell) + plink * 0.65) * rain_gain;
        }

        if canal_gain > 0.0005 {
            // Low gentle canal arch water flow beneath `清河虹桥`.
            canal_lp_l += (nl - canal_lp_l) * 0.042;
            canal_lp_r += (nr - canal_lp_r) * 0.040;
            let flow_l = 0.65 + 0.35 * (t * 0.48 * TAU).sin();
            let flow_r = 0.65 + 0.35 * (t * 0.61 * TAU + 1.2).sin();
            add_l += canal_lp_l * 0.48 * flow_l * canal_gain;
            add_r += canal_lp_r * 0.48 * flow_r * canal_gain;
        }

        l[i] += add_l * env;
        r[i] += add_r * env;
    }
}

/// Synthesizes a seamless `6.4 s @ 24 kHz` stereo wooden-hull water-lap ambient loop WAV (`T5`).
#[must_use]
pub fn synthesize_boat_water_lap_wav() -> Vec<u8> {
    let frames = (LIVE_BGM_LOOP_SECS * SAMPLE_RATE as f32) as usize;
    let fade = (SAMPLE_RATE / 4) as usize;
    let mut l = vec![0.0f32; frames];
    let mut r = vec![0.0f32; frames];
    mix_boat_water_lap_bed(&mut l, &mut r, 0, frames, 1.0);
    for i in 0..fade.min(frames / 2) {
        let g = i as f32 / fade as f32;
        l[i] *= g;
        r[i] *= g;
        l[frames - 1 - i] *= g;
        r[frames - 1 - i] *= g;
    }
    let (dl, dr) = decimate_2x_stereo(&l, &r);
    encode_wav_bytes_at_rate(&dl, &dr, LIVE_SAMPLE_RATE)
}

fn synthesize_live_sfx_wav(kind: SimAudioKind, dur_s: f32, seed: &mut u64) -> Vec<u8> {
    let n = ((dur_s * SAMPLE_RATE as f32) as usize).max(64);
    let mut l = vec![0.0f32; n];
    let mut r = vec![0.0f32; n];
    mix_sfx_event(&mut l, &mut r, 0, kind, 0.78, 0.78, seed);
    let (dl, dr) = decimate_2x_stereo(&l, &r);
    encode_wav_bytes_at_rate(&dl, &dr, LIVE_SAMPLE_RATE)
}

fn synthesize_live_wildlife_wav(kind: M78AmbientCueKind, dur_s: f32) -> Vec<u8> {
    let len = ((dur_s * SAMPLE_RATE as f32) as usize).max(64);
    let mut l = vec![0.0f32; len];
    let mut r = vec![0.0f32; len];
    let mut seed = 0x78c4_9a2e_5512_3107u64;
    mix_m78_wildlife_cue(
        &mut l,
        &mut r,
        0,
        M78WildlifeCue {
            kind,
            pan: 0.0,
            gain: 0.85,
        },
        &mut seed,
    );
    let (dl, dr) = decimate_2x_stereo(&l, &r);
    encode_wav_bytes_at_rate(&dl, &dr, LIVE_SAMPLE_RATE)
}

const LIVE_SFX_VARIANTS: &[(SimAudioKind, f32)] = &[
    (SimAudioKind::PageFlip, 0.14),
    (SimAudioKind::ChargeStage(1), 0.48),
    (SimAudioKind::ChargeStage(2), 0.56),
    (SimAudioKind::Dash, 0.22),
    (SimAudioKind::BladeArc, 0.32),
    (SimAudioKind::Whirlwind, 0.52),
    (SimAudioKind::KnifeFan, 0.28),
    (SimAudioKind::FireMeteor, 0.62),
    (SimAudioKind::FrostFan, 0.48),
    (SimAudioKind::ThunderStrike, 0.76),
    (SimAudioKind::MeridianDash, 0.46),
    (SimAudioKind::SnareNet, 0.28),
    (SimAudioKind::QiEmpower, 0.98),
    (SimAudioKind::HitImpact, 0.14),
    (SimAudioKind::Deflect, 0.50),
    (SimAudioKind::DoorSmash, 0.36),
    (SimAudioKind::PropBreak(PropMaterial::Ceramic), 0.22),
    (SimAudioKind::PropBreak(PropMaterial::Bamboo), 0.16),
    (SimAudioKind::PropBreak(PropMaterial::TimberCrate), 0.24),
    (SimAudioKind::UltimateRelease, 1.35),
    (SimAudioKind::ElementalReaction, 0.44),
    (SimAudioKind::DelayCancel, 0.22),
    (SimAudioKind::ForgeChime, 0.48),
    (SimAudioKind::KegExplosion, 0.86),
    (SimAudioKind::RitualBell, 1.15),
    (SimAudioKind::StairStep, 0.14),
    (SimAudioKind::HerbGather, 0.28),
    (SimAudioKind::CookSizzle, 0.56),
    (SimAudioKind::CoinClink, 0.34),
    (SimAudioKind::InnRestChime, 1.10),
    (SimAudioKind::GateSwitch, 0.62),
    (SimAudioKind::ClueInspect, 0.72),
    (SimAudioKind::QinggongLeap, 0.42),
    (SimAudioKind::WindowSmash, 0.58),
    (SimAudioKind::DragonRoar, 1.48),
    (SimAudioKind::FeilongOrbit, 1.05),
    (SimAudioKind::LiumaiShot, 0.24),
    (SimAudioKind::BazookaBeam, 1.32),
    (SimAudioKind::ShaoshangPulse, 0.64),
    (SimAudioKind::StarChartChime, 1.42),
    (SimAudioKind::GoldenBellChime, 1.48),
    (SimAudioKind::FrostLotusChime, 1.12),
    (SimAudioKind::BlossomSwirl, 0.86),
    (SimAudioKind::SocialChime, 0.42),
    (SimAudioKind::CoinSteal, 0.36),
    (SimAudioKind::GuqinChord, 1.24),
    (SimAudioKind::SubstanceSplash, 0.44),
    (SimAudioKind::OilIgnite, 0.78),
    (SimAudioKind::IceFreeze, 0.72),
    (SimAudioKind::WaterShock, 0.68),
    (SimAudioKind::JadeShatter, 0.62),
    (SimAudioKind::HorseGallop, 0.24),
    (SimAudioKind::HorseNeigh, 0.84),
    (SimAudioKind::TigerRoar, 0.96),
    (SimAudioKind::PerilousWarningGong, 0.78),
    (SimAudioKind::SeeThroughBoom, 0.62),
    (SimAudioKind::ShadowCloneSnap, 0.48),
    (SimAudioKind::DeathblowFinish, 1.15),
    (SimAudioKind::PorcelainSlide, 0.91),
    (SimAudioKind::PastryBite, 0.34),
];

impl LiveAudioBank {
    /// Builds the live interactive audio bank without blocking startup on ~64 full-rate WAVs:
    /// - Immediately synthesizes ONLY the lightweight initial `MarketDay` BGM loop (`6.4s @ 24 kHz`)
    ///   so Frame-0 audio begins immediately.
    /// - Reserves `Handle<AudioSource>` slots for the remaining 3 BGM themes, default M78 biome
    ///   ambient bed, 2 wildlife cues, and 60 combat/world SFX, offloading their synthesis to a
    ///   background worker thread drained smoothly via [`Self::poll_deferred_assets`].
    pub fn build(sources: &mut Assets<AudioSource>) -> Self {
        let market_loop = sources.add(AudioSource {
            bytes: synthesize_live_theme_wav(ZoneTheme::MarketDay).into(),
        });
        let sect_loop = sources.reserve_handle();
        let dusk_loop = sources.reserve_handle();
        let combat_loop = sources.reserve_handle();
        let theme_loops = [
            market_loop,
            sect_loop.clone(),
            dusk_loop.clone(),
            combat_loop.clone(),
        ];

        let mut clips = HashMap::with_capacity(LIVE_SFX_VARIANTS.len());
        let mut sfx_jobs: Vec<(Handle<AudioSource>, SimAudioKind, f32)> =
            Vec::with_capacity(LIVE_SFX_VARIANTS.len());
        for &(kind, dur) in LIVE_SFX_VARIANTS {
            let h = sources.reserve_handle();
            clips.insert(audio_kind_key(kind), h.clone());
            sfx_jobs.push((h, kind, dur));
        }
        let sku_clips: [Handle<AudioSource>; jianghu_core::sku_fx::SkuSfxClass::COUNT] =
            std::array::from_fn(|_| sources.reserve_handle());
        let sku_jobs: Vec<(Handle<AudioSource>, jianghu_core::sku_fx::SkuSfxClass)> =
            jianghu_core::sku_fx::SkuSfxClass::ALL
                .iter()
                .map(|&sfx| (sku_clips[sfx as usize].clone(), sfx))
                .collect();

        let crane_call_clip = sources.reserve_handle();
        let koi_splash_clip = sources.reserve_handle();
        let boat_water_lap_clip = sources.reserve_handle();

        let default_scape =
            M78BiomeSoundscape::for_region(WorldRegionId::QingheTown, SongSeason::Spring);
        let default_biome_clip = sources.reserve_handle();
        let mut biome_loops = HashMap::with_capacity(8);
        biome_loops.insert(default_scape, default_biome_clip.clone());

        let deferred_themes = [
            (combat_loop, ZoneTheme::CombatFrenzy),
            (dusk_loop, ZoneTheme::GardenDusk),
            (sect_loop, ZoneTheme::SectCourtyard),
        ];
        let wildlife_jobs = [
            (
                crane_call_clip.clone(),
                M78AmbientCueKind::CraneCall,
                0.95f32,
            ),
            (
                koi_splash_clip.clone(),
                M78AmbientCueKind::KoiSplash,
                0.42f32,
            ),
        ];
        let pending_deferred =
            deferred_themes.len() + 2 + wildlife_jobs.len() + sfx_jobs.len() + sku_jobs.len();

        let boat_lap_job = boat_water_lap_clip.clone();
        let (tx, rx) = mpsc::channel::<(Handle<AudioSource>, Vec<u8>)>();
        let worker = std::thread::Builder::new()
            .name("jianghu-audio-synth".to_owned())
            .spawn(move || {
                // Priority 1: Combat, Dusk & Courtyard BGM themes + initial M78 biome & boat-lap beds
                for (handle, theme) in deferred_themes {
                    if tx.send((handle, synthesize_live_theme_wav(theme))).is_err() {
                        return;
                    }
                }
                if tx
                    .send((default_biome_clip, synthesize_live_biome_wav(default_scape)))
                    .is_err()
                {
                    return;
                }
                if tx
                    .send((boat_lap_job, synthesize_boat_water_lap_wav()))
                    .is_err()
                {
                    return;
                }
                // Priority 2: Reactive M78 wildlife cues (`鹤唳九皋` & `锦鲤跃波`)
                for (handle, kind, dur) in wildlife_jobs {
                    if tx
                        .send((handle, synthesize_live_wildlife_wav(kind, dur)))
                        .is_err()
                    {
                        return;
                    }
                }
                // Priority 3: All 60 combat / world SFX clips
                let mut seed = 0x517c_c1b7_2722_0a95u64;
                for (handle, kind, dur) in sfx_jobs {
                    if tx
                        .send((handle, synthesize_live_sfx_wav(kind, dur, &mut seed)))
                        .is_err()
                    {
                        return;
                    }
                }
                // Priority 4: All 16 Northern Song per-SKU procedural foley clips (`M118`)
                for (handle, sfx) in sku_jobs {
                    if tx
                        .send((
                            handle,
                            crate::sku_anim_sfx::synthesize_live_sku_sfx_wav(sfx, &mut seed),
                        ))
                        .is_err()
                    {
                        return;
                    }
                }
            });

        let deferred_rx = match worker {
            Ok(_) => Some(Mutex::new(rx)),
            Err(_) => {
                // Synchronous fallback only if OS thread creation fails.
                let bank = Self {
                    theme_loops,
                    active_theme: ZoneTheme::MarketDay,
                    active_soundscape: None,
                    bgm_ducking: BgmDuckingState::default(),
                    clips,
                    sku_clips,
                    biome_loops,
                    boat_water_lap_clip,
                    active_indoor_mul: 1.0,
                    active_boat_lap_gain: 0.0,
                    crane_call_clip,
                    koi_splash_clip,
                    deferred_rx: None,
                    pending_deferred: 0,
                    sfx_trigger_seq: AtomicU64::new(0),
                    sku_trigger_seq: AtomicU64::new(0),
                    wildlife_trigger_seq: AtomicU64::new(0),
                    pending_perilous_cue: AtomicBool::new(false),
                };
                for theme in [
                    ZoneTheme::CombatFrenzy,
                    ZoneTheme::GardenDusk,
                    ZoneTheme::SectCourtyard,
                ] {
                    let _ = sources.insert(
                        bank.theme_loops[theme as usize].id(),
                        AudioSource {
                            bytes: synthesize_live_theme_wav(theme).into(),
                        },
                    );
                }
                if let Some(bh) = bank.biome_loops.get(&default_scape) {
                    let _ = sources.insert(
                        bh.id(),
                        AudioSource {
                            bytes: synthesize_live_biome_wav(default_scape).into(),
                        },
                    );
                }
                let _ = sources.insert(
                    bank.crane_call_clip.id(),
                    AudioSource {
                        bytes: synthesize_live_wildlife_wav(M78AmbientCueKind::CraneCall, 0.95)
                            .into(),
                    },
                );
                let _ = sources.insert(
                    bank.koi_splash_clip.id(),
                    AudioSource {
                        bytes: synthesize_live_wildlife_wav(M78AmbientCueKind::KoiSplash, 0.42)
                            .into(),
                    },
                );
                let _ = sources.insert(
                    bank.boat_water_lap_clip.id(),
                    AudioSource {
                        bytes: synthesize_boat_water_lap_wav().into(),
                    },
                );
                let mut seed = 0x517c_c1b7_2722_0a95u64;
                for &(kind, dur) in LIVE_SFX_VARIANTS {
                    if let Some(h) = bank.clips.get(&audio_kind_key(kind)) {
                        let _ = sources.insert(
                            h.id(),
                            AudioSource {
                                bytes: synthesize_live_sfx_wav(kind, dur, &mut seed).into(),
                            },
                        );
                    }
                }
                for &sfx in &jianghu_core::sku_fx::SkuSfxClass::ALL {
                    let h = &bank.sku_clips[sfx as usize];
                    let _ = sources.insert(
                        h.id(),
                        AudioSource {
                            bytes: crate::sku_anim_sfx::synthesize_live_sku_sfx_wav(sfx, &mut seed)
                                .into(),
                        },
                    );
                }
                return bank;
            }
        };

        Self {
            theme_loops,
            active_theme: ZoneTheme::MarketDay,
            active_soundscape: None,
            bgm_ducking: BgmDuckingState::default(),
            clips,
            sku_clips,
            biome_loops,
            boat_water_lap_clip,
            active_indoor_mul: 1.0,
            active_boat_lap_gain: 0.0,
            crane_call_clip,
            koi_splash_clip,
            deferred_rx,
            pending_deferred,
            sfx_trigger_seq: AtomicU64::new(0),
            sku_trigger_seq: AtomicU64::new(0),
            wildlife_trigger_seq: AtomicU64::new(0),
            pending_perilous_cue: AtomicBool::new(false),
        }
    }

    #[allow(dead_code)]
    #[inline]
    pub const fn pending_deferred_count(&self) -> usize {
        self.pending_deferred
    }

    #[allow(dead_code)]
    #[inline]
    pub const fn is_fully_warmed(&self) -> bool {
        self.pending_deferred == 0
    }

    /// Non-blocking poll inserting up to `max_per_frame` background-synthesized WAVs into Bevy's
    /// `Assets<AudioSource>` so startup audio streaming never stalls a live frame.
    pub fn poll_deferred_assets(
        &mut self,
        sources: &mut Assets<AudioSource>,
        max_per_frame: usize,
    ) -> usize {
        let Some(ref rx_mutex) = self.deferred_rx else {
            return 0;
        };
        let mut loaded = 0usize;
        let mut disconnected = false;
        if let Ok(rx) = rx_mutex.lock() {
            while loaded < max_per_frame {
                match rx.try_recv() {
                    Ok((handle, wav_bytes)) => {
                        let _ = sources.insert(
                            handle.id(),
                            AudioSource {
                                bytes: wav_bytes.into(),
                            },
                        );
                        self.pending_deferred = self.pending_deferred.saturating_sub(1);
                        loaded += 1;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if disconnected || self.pending_deferred == 0 {
            self.deferred_rx = None;
            self.pending_deferred = 0;
        }
        loaded
    }

    /// Blocks until every background-synthesized clip has been inserted into `sources` (primarily
    /// for deterministic tests or explicit warmup verification).
    #[allow(dead_code)]
    pub fn ensure_all_loaded(&mut self, sources: &mut Assets<AudioSource>) -> usize {
        let Some(rx_mutex) = self.deferred_rx.take() else {
            return 0;
        };
        let mut loaded = 0usize;
        if let Ok(rx) = rx_mutex.into_inner() {
            for (handle, wav_bytes) in rx {
                let _ = sources.insert(
                    handle.id(),
                    AudioSource {
                        bytes: wav_bytes.into(),
                    },
                );
                loaded += 1;
            }
        }
        self.pending_deferred = 0;
        loaded
    }

    /// Returns the cached `Handle<AudioSource>` for an [`M78BiomeSoundscape`], lazily synthesizing
    /// and caching its lightweight `6.4s @ 24 kHz` stereo ambient loop on first visit to a biome/season.
    pub fn ensure_biome_loop_handle(
        &mut self,
        scape: M78BiomeSoundscape,
        sources: &mut Assets<AudioSource>,
    ) -> Handle<AudioSource> {
        if let Some(existing) = self.biome_loops.get(&scape) {
            return existing.clone();
        }
        let handle = sources.add(AudioSource {
            bytes: synthesize_live_biome_wav(scape).into(),
        });
        self.biome_loops.insert(scape, handle.clone());
        handle
    }

    /// Advances this bank's deterministic SFX trigger counter and returns the next anti-machine-gun
    /// playback speed/pitch multiplier in `[SFX_PITCH_MIN_SPEED, SFX_PITCH_MAX_SPEED]`.
    #[inline]
    #[must_use]
    pub fn next_sfx_pitch_speed(&self, kind: SimAudioKind, tick: u64) -> f32 {
        let seq = self.sfx_trigger_seq.fetch_add(1, Ordering::Relaxed);
        deterministic_sfx_pitch_speed(kind, tick, seq)
    }

    /// Consumes whether a `PerilousWarningGong` was recently spawned through [`Self::spawn_event`].
    #[inline]
    pub fn take_pending_perilous_cue(&self) -> bool {
        self.pending_perilous_cue.swap(false, Ordering::Relaxed)
    }

    /// Spawns a live combat/world SFX one-shot with calibrated stereo spatial panning from `ev.pan`
    /// and deterministic anti-machine-gun pitch/speed variation (`±9%`).
    pub fn spawn_event(&self, commands: &mut Commands, ev: SimAudioEvent) {
        if ev.kind == SimAudioKind::PerilousWarningGong {
            self.pending_perilous_cue.store(true, Ordering::Relaxed);
        }
        if let Some(clip) = self.clips.get(&audio_kind_key(ev.kind)) {
            let pos = pan_to_spatial_emitter(ev.pan);
            let speed = self.next_sfx_pitch_speed(ev.kind, ev.tick);
            commands.spawn((
                AudioPlayer::new(clip.clone()),
                stereo_playback_settings_with_speed(ev.gain, 1.0, speed),
                Transform::from_translation(pos),
                GlobalTransform::from_translation(pos),
            ));
        }
    }

    /// Spawns a live M78 reactive wildlife spatial cue (`CraneCall` / `KoiSplash`) honoring `cue.pan`
    /// with deterministic anti-machine-gun pitch variation.
    pub fn spawn_wildlife_cue(&self, commands: &mut Commands, cue: M78WildlifeCue) {
        let clip = match cue.kind {
            M78AmbientCueKind::CraneCall => self.crane_call_clip.clone(),
            M78AmbientCueKind::KoiSplash => self.koi_splash_clip.clone(),
        };
        let pos = pan_to_spatial_emitter(cue.pan);
        let seq = self.wildlife_trigger_seq.fetch_add(1, Ordering::Relaxed);
        let speed = deterministic_pitch_speed_for_tag(0x100 + cue.kind as u64, 0, seq);
        commands.spawn((
            AudioPlayer::new(clip),
            stereo_playback_settings_with_speed(cue.gain, 0.95, speed),
            Transform::from_translation(pos),
            GlobalTransform::from_translation(pos),
        ));
    }

    /// Returns the deterministic anti-machine-gun pitch/speed multiplier (`±9%`) for a `SkuSfxClass`.
    #[inline]
    #[must_use]
    pub fn next_sku_sfx_pitch_speed(
        &self,
        sfx: jianghu_core::sku_fx::SkuSfxClass,
        tick: u64,
    ) -> f32 {
        let seq = self.sku_trigger_seq.fetch_add(1, Ordering::Relaxed);
        deterministic_pitch_speed_for_tag(0x200 + sfx as u64, tick, seq)
    }

    /// Spawns a spatialized live Northern Song per-SKU foley one-shot (`M118`).
    pub fn spawn_sku_fx_event(
        &self,
        commands: &mut Commands,
        sfx: jianghu_core::sku_fx::SkuSfxClass,
        tick: u64,
        pan: f32,
        gain: f32,
    ) {
        let clip = self.sku_clips[sfx as usize].clone();
        let pos = pan_to_spatial_emitter(pan);
        let speed = self.next_sku_sfx_pitch_speed(sfx, tick);
        commands.spawn((
            AudioPlayer::new(clip),
            stereo_playback_settings_with_speed(gain, 0.92, speed),
            Transform::from_translation(pos),
            GlobalTransform::from_translation(pos),
        ));
    }

    /// Strictly read-only dispatch of newly emitted `SimWorld::sku_fx_ring` foley cues (`<= 6` NPC
    /// voices/tick, Protagonist uncapped, calibrated stereo pan + distance/floor attenuation).
    pub fn dispatch_live_sku_fx(
        &self,
        commands: &mut Commands,
        sim: &SimWorld,
        cursor: &mut crate::sku_anim_sfx::LiveSkuAudioCursor,
    ) -> usize {
        let cues = cursor.collect_new_capped(sim);
        let count = cues.len();
        for (sfx, tick, pan, gain) in cues {
            self.spawn_sku_fx_event(commands, sfx, tick, pan, gain);
        }
        count
    }
}

/// Polls deferred startup WAVs and synchronizes the live looping [`M78BiomeSoundscape`] ambient
/// bed from read-only `&SimWorld` region, season & indoor/subterranean acoustics state (`T5`).
pub fn sync_live_audio_bank_and_biome(
    commands: &mut Commands,
    sim: &SimWorld,
    bank: &mut LiveAudioBank,
    sources: &mut Assets<AudioSource>,
    biome_q: &Query<Entity, With<M78BiomeAmbiencePlayer>>,
) {
    bank.poll_deferred_assets(sources, 8);
    let desired_scape =
        M78BiomeSoundscape::for_region(sim.active_region, SongSeason::from_day(sim.day_count));
    let desired_indoor_mul = indoor_acoustics_gain_mul(
        sim.player.is_indoors,
        crate::tomb_render::is_subterranean_active(sim),
    );
    if bank.active_soundscape != Some(desired_scape)
        || (bank.active_indoor_mul - desired_indoor_mul).abs() > 0.02
    {
        bank.active_soundscape = Some(desired_scape);
        bank.active_indoor_mul = desired_indoor_mul;
        for ent in biome_q {
            commands.entity(ent).try_despawn();
        }
        let handle = bank.ensure_biome_loop_handle(desired_scape, sources);
        commands.spawn((
            M78BiomeAmbiencePlayer,
            AudioPlayer::new(handle),
            PlaybackSettings::LOOP
                .with_volume(Volume::Linear(LIVE_BIOME_BASE_GAIN * desired_indoor_mul)),
        ));
    }
}

/// Synchronizes the live West Lake / painted-skiff wooden-hull water-lap ambient bed (`T5`).
pub fn sync_live_boat_water_lap(
    commands: &mut Commands,
    sim: &SimWorld,
    bank: &mut LiveAudioBank,
    boat_lap_q: &Query<Entity, With<BoatWaterLapAmbiencePlayer>>,
) {
    let desired_gain = boat_water_lap_gain(sim);
    let changed = (bank.active_boat_lap_gain - desired_gain).abs() > 0.02
        || (desired_gain > 0.001 && boat_lap_q.is_empty());
    if !changed {
        return;
    }
    bank.active_boat_lap_gain = desired_gain;
    for ent in boat_lap_q {
        commands.entity(ent).try_despawn();
    }
    if desired_gain > 0.001 {
        commands.spawn((
            BoatWaterLapAmbiencePlayer,
            AudioPlayer::new(bank.boat_water_lap_clip.clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(desired_gain)),
        ));
    }
}

/// Full read-only live audio playback system wiring region-scoped [`ZoneTheme::pick_for_region`],
/// [`M78BiomeSoundscape`] ambient beds, [`LiveAudioCursor`] read-only SFX dispatch (no `SimWorld`
/// mutable drain), queued [`M78WildlifeCue`] playback, deterministic SFX pitch jitter, calibrated
/// stereo spatial panning, and smooth BGM ducking during active dialogue or perilous cues.
#[allow(dead_code, clippy::too_many_arguments)]
pub fn sync_live_audio_readonly(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    tod: Res<crate::world_render::TimeOfDay>,
    story_overlay: Option<Res<crate::guoman_story_ui::StoryOverlayState>>,
    options_state: Option<Res<crate::options_menu::UserOptionsState>>,
    time: Option<Res<Time>>,
    mut bank: ResMut<LiveAudioBank>,
    mut cursor: ResMut<LiveAudioCursor>,
    mut sku_cursor: Option<ResMut<crate::sku_anim_sfx::LiveSkuAudioCursor>>,
    mut wildlife_queue: Option<ResMut<LiveWildlifeCueQueue>>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut bgm_q: Query<(
        Entity,
        &mut LiveBgmPlayer,
        &mut PlaybackSettings,
        Option<&mut AudioSink>,
    )>,
    biome_q: Query<Entity, With<M78BiomeAmbiencePlayer>>,
    boat_lap_q: Query<Entity, With<BoatWaterLapAmbiencePlayer>>,
) {
    let sim = &sim_res.0;
    sync_live_audio_bank_and_biome(&mut commands, sim, &mut bank, &mut sources, &biome_q);
    sync_live_boat_water_lap(&mut commands, sim, &mut bank, &boat_lap_q);

    let events = cursor.collect_new(sim.tick, &sim.audio_queue, 8);
    let perilous_event = events
        .iter()
        .any(|ev| ev.kind == SimAudioKind::PerilousWarningGong);
    let dialogue_open = story_overlay.as_deref().is_some_and(|s| s.open);
    let perilous_active =
        is_perilous_cue_active(sim) || perilous_event || bank.take_pending_perilous_cue();
    let raw_dt = time.as_deref().map_or(1.0 / 60.0, Time::delta_secs);
    let dt = if raw_dt > 0.0 { raw_dt } else { 1.0 / 60.0 };
    let duck_gain = bank.bgm_ducking.step(dt, dialogue_open, perilous_active);
    let master_gain = options_state.as_deref().map_or(
        1.0,
        crate::options_menu::UserOptionsState::effective_audio_gain,
    );
    let ducked_bgm_gain = bank.bgm_ducking.effective_bgm_gain(LIVE_BGM_BASE_GAIN);

    let desired_theme = ZoneTheme::pick_for_region(
        sim.active_region,
        sim.player.x_mm as f32 * 0.001,
        sim.player.z_mm as f32 * 0.001,
        tod.phase,
        sim.player.combo_timer > 0,
    );
    if bank.active_theme != desired_theme || bgm_q.is_empty() {
        bank.active_theme = desired_theme;
        for (ent, _, _, _) in &bgm_q {
            commands.entity(ent).try_despawn();
        }
        commands.spawn((
            LiveBgmPlayer {
                base_gain: LIVE_BGM_BASE_GAIN,
                current_duck_gain: duck_gain,
            },
            AudioPlayer::new(bank.theme_loops[desired_theme as usize].clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(ducked_bgm_gain)),
        ));
    } else {
        for (_, mut player, mut settings, sink) in &mut bgm_q {
            player.current_duck_gain = duck_gain;
            let eff_gain = player.effective_gain();
            settings.volume = Volume::Linear(eff_gain);
            if let Some(mut sink) = sink {
                sink.set_volume(Volume::Linear(eff_gain * master_gain));
            }
        }
    }

    for ev in events {
        bank.spawn_event(&mut commands, ev);
    }

    if let Some(ref mut sc) = sku_cursor {
        bank.dispatch_live_sku_fx(&mut commands, sim, sc);
    }

    if let Some(ref mut wq) = wildlife_queue {
        for cue in wq.pending.drain(..) {
            bank.spawn_wildlife_cue(&mut commands, cue);
        }
    }
}

pub const SAMPLE_RATE: u32 = 48_000;
const SAMPLES_PER_SIM_TICK: usize = (SAMPLE_RATE / 60) as usize; // 800 exact samples/tick

pub struct ShowcaseAudioRecorder {
    events: Vec<(u64, SimAudioEvent)>,
    sku_events: Vec<(u64, jianghu_core::sku_fx::SkuSfxClass, f32, f32)>,
    last_sku_seq: u64,
    combat_acoustic_events: Vec<(u64, jianghu_sim::sim::SimAcousticCombatEvent)>,
    themes: Vec<(u64, ZoneTheme)>,
    soundscapes: Vec<(u64, M78BiomeSoundscape)>,
    wildlife_cues: Vec<(u64, M78WildlifeCue)>,
    acoustics: Vec<(u64, bool, bool, f32)>,
    /// Records stereo Jiangnan rain patter + Qinghe Rainbow Bridge canal-water ambience spans
    /// `(rel_tick, rain_gain, canal_gain)` strictly read-only for 3-Act offscreen WAV export.
    rain_canal: Vec<(u64, f32, f32)>,
    pub festival_bed_gain: f32,
    base_tick: Option<u64>,
    max_rel_tick: u64,
}

impl ShowcaseAudioRecorder {
    pub fn new() -> Self {
        Self {
            events: Vec::with_capacity(512),
            sku_events: Vec::with_capacity(256),
            last_sku_seq: 0,
            combat_acoustic_events: Vec::with_capacity(256),
            themes: Vec::with_capacity(64),
            soundscapes: Vec::with_capacity(64),
            wildlife_cues: Vec::with_capacity(128),
            acoustics: Vec::with_capacity(64),
            rain_canal: Vec::with_capacity(32),
            festival_bed_gain: 0.0,
            base_tick: None,
            max_rel_tick: 0,
        }
    }

    /// Records newly emitted per-SKU interaction foley from `SimWorld::sku_fx_ring` strictly
    /// read-only for the 48 kHz stereo offscreen MP4 mix (Protagonist uncapped, `<= 6` NPC/tick).
    pub fn record_sku_fx(&mut self, current_tick: u64, sim: &SimWorld) {
        let base = *self.base_tick.get_or_insert(current_tick.saturating_sub(2));
        let rel_now = current_tick.saturating_sub(base);
        self.max_rel_tick = self.max_rel_tick.max(rel_now);
        let latest = sim.sku_fx_ring.latest_seq();
        if latest < self.last_sku_seq {
            self.last_sku_seq = 0;
        }
        let mut npc_batch: Vec<(u64, jianghu_core::sku_fx::SkuSfxClass, f32, f32)> = Vec::new();
        for ev in sim.sku_fx_ring.events_since(self.last_sku_seq) {
            self.last_sku_seq = self.last_sku_seq.max(ev.seq);
            let Some((pan, gain)) = crate::sku_anim_sfx::compute_sku_sfx_spatial(
                ev,
                sim.active_region,
                sim.player.x_mm,
                sim.player.z_mm,
                sim.player.floor_level,
            ) else {
                continue;
            };
            let rel = u64::from(ev.tick).saturating_sub(base);
            if ev.actor_kind.is_protagonist() {
                self.sku_events.push((rel, ev.profile.sfx, pan, gain));
            } else {
                npc_batch.push((rel, ev.profile.sfx, pan, gain));
            }
        }
        self.last_sku_seq = self.last_sku_seq.max(latest);
        npc_batch.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.3.total_cmp(&a.3)));
        let mut cur_rel = u64::MAX;
        let mut per_tick = 0usize;
        for entry in npc_batch {
            if entry.0 != cur_rel {
                cur_rel = entry.0;
                per_tick = 0;
            }
            if per_tick < crate::sku_anim_sfx::MAX_NPC_SKU_SFX_PER_TICK {
                self.sku_events.push(entry);
                per_tick += 1;
            }
        }
    }

    /// Records Track 2 (`LWR-01`) Layer-A 3D OBVHS combat acoustic events strictly read-only
    /// for Woodworth ITD/ILD + 6-room BFS + 4-ch Hadamard FDN mixing during offscreen WAV export.
    pub fn record_combat_acoustics(&mut self, current_tick: u64, sim: &SimWorld) {
        let evs = sim.acoustic_combat_events();
        if evs.is_empty() {
            return;
        }
        let base = *self.base_tick.get_or_insert(current_tick.saturating_sub(2));
        let rel_now = current_tick.saturating_sub(base);
        self.max_rel_tick = self.max_rel_tick.max(rel_now);
        for &ev in evs {
            let rel = ev.tick.saturating_sub(base);
            self.combat_acoustic_events.push((rel, ev));
        }
    }

    /// Records indoor/subterranean acoustic occlusion and West Lake boat-hull water-lap state (`T5`).
    pub fn record_acoustics(&mut self, current_tick: u64, sim: &SimWorld) {
        let base = *self.base_tick.get_or_insert(current_tick.saturating_sub(2));
        let rel = current_tick.saturating_sub(base);
        self.max_rel_tick = self.max_rel_tick.max(rel);
        let indoors = sim.player.is_indoors;
        let sub = crate::tomb_render::is_subterranean_active(sim);
        let boat_gain = boat_water_lap_gain(sim);
        let same = self
            .acoustics
            .last()
            .is_some_and(|&(_, i, s, g)| i == indoors && s == sub && (g - boat_gain).abs() < 0.02);
        if !same {
            self.acoustics.push((rel, indoors, sub, boat_gain));
        }
        let rain_gain = if sub {
            0.0
        } else {
            match sim.weather.regime {
                WeatherRegime::JiangnanRain => {
                    if indoors {
                        0.06
                    } else {
                        0.22
                    }
                }
                WeatherRegime::MonsoonSquall => {
                    if indoors {
                        0.09
                    } else {
                        0.28
                    }
                }
                _ => 0.0,
            }
        };
        let canal_gain = if !indoors
            && !sub
            && sim.active_region == WorldRegionId::QingheTown
            && (10_400..=21_000).contains(&sim.player.z_mm)
            && sim.player.x_mm.abs() <= 78_000
        {
            0.14
        } else {
            0.0
        };
        let same_rc = self.rain_canal.last().is_some_and(|&(_, rg, cg)| {
            (rg - rain_gain).abs() < 0.01 && (cg - canal_gain).abs() < 0.01
        });
        if !same_rc {
            self.rain_canal.push((rel, rain_gain, canal_gain));
        }
    }

    pub fn record_theme(&mut self, current_tick: u64, theme: ZoneTheme) {
        let base = *self.base_tick.get_or_insert(current_tick.saturating_sub(2));
        let rel = current_tick.saturating_sub(base);
        if self.themes.last().map(|&(_, t)| t) != Some(theme) {
            self.themes.push((rel, theme));
        }
    }

    pub fn record_soundscape(&mut self, current_tick: u64, scape: M78BiomeSoundscape) {
        let base = *self.base_tick.get_or_insert(current_tick.saturating_sub(2));
        let rel = current_tick.saturating_sub(base);
        if self.soundscapes.last().map(|&(_, s)| s) != Some(scape) {
            self.soundscapes.push((rel, scape));
        }
    }

    pub fn record_wildlife_cues(
        &mut self,
        current_tick: u64,
        cues: impl IntoIterator<Item = M78WildlifeCue>,
    ) {
        let base = *self.base_tick.get_or_insert(current_tick.saturating_sub(2));
        let rel = current_tick.saturating_sub(base);
        self.max_rel_tick = self.max_rel_tick.max(rel);
        for cue in cues {
            self.wildlife_cues.push((rel, cue));
        }
    }

    pub fn record(&mut self, current_tick: u64, drained: impl IntoIterator<Item = SimAudioEvent>) {
        let base = *self.base_tick.get_or_insert(current_tick.saturating_sub(2));
        let rel_now = current_tick.saturating_sub(base);
        self.max_rel_tick = self.max_rel_tick.max(rel_now);
        for ev in drained {
            let rel = ev.tick.saturating_sub(base);
            self.events.push((rel, ev));
        }
    }

    pub fn write_wav(&self, path: &Path, total_duration_secs: f32) -> Result<usize, String> {
        let total_frames = ((total_duration_secs * SAMPLE_RATE as f32).round() as usize)
            .max((self.max_rel_tick as usize + 12) * SAMPLES_PER_SIM_TICK);
        let mut buf_l = vec![0.0f32; total_frames];
        let mut buf_r = vec![0.0f32; total_frames];

        // 1. Dynamic 4-theme Northern Song modal BGM leitmotif bed (TLBB zone-identity music design)
        let mut timeline: Vec<(usize, ZoneTheme)> = self
            .themes
            .iter()
            .map(|&(rt, th)| (rt as usize * SAMPLES_PER_SIM_TICK, th))
            .collect();
        if timeline.is_empty() {
            timeline.push((0, ZoneTheme::MarketDay));
        }
        fill_dynamic_song_bgm(&mut buf_l, &mut buf_r, &timeline);

        // 1b. M78 Multi-Biome & Four-Season Spatial Nature Bed (water-lap, Spring birdsong,
        //     Summer Jiangnan cicada chorus, Autumn maple gusts, Winter alpine gale!)
        let mut scape_timeline: Vec<(usize, M78BiomeSoundscape)> = self
            .soundscapes
            .iter()
            .map(|&(rt, sc)| (rt as usize * SAMPLES_PER_SIM_TICK, sc))
            .collect();
        if scape_timeline.is_empty() {
            scape_timeline.push((
                0,
                M78BiomeSoundscape::for_region(WorldRegionId::QingheTown, SongSeason::Spring),
            ));
        }
        mix_m78_biome_season_bed(&mut buf_l, &mut buf_r, &scape_timeline);

        // 1c. M82 Living Song Festival Night Spectacles Bed (`西湖放河灯` bamboo flute & ceremonial drum)
        if self.festival_bed_gain > 0.001 {
            mix_m82_festival_drum_flute_bed(&mut buf_l, &mut buf_r, self.festival_bed_gain);
        }

        // 1d. T5 Indoor/Subterranean Acoustics Occlusion + Boat-Hull Water-Lap Ambience
        if !self.acoustics.is_empty() {
            let mut lp_l = 0.0f32;
            let mut lp_r = 0.0f32;
            for (idx, &(rel_tick, indoors, sub, boat_gain)) in self.acoustics.iter().enumerate() {
                let seg_start = (rel_tick as usize * SAMPLES_PER_SIM_TICK).min(total_frames);
                let seg_end =
                    self.acoustics
                        .get(idx + 1)
                        .map_or(total_frames, |&(next_rt, _, _, _)| {
                            (next_rt as usize * SAMPLES_PER_SIM_TICK).min(total_frames)
                        });
                if seg_start >= seg_end {
                    continue;
                }
                let gain_mul = indoor_acoustics_gain_mul(indoors, sub);
                if gain_mul < 0.999 {
                    // Warm 1-pole indoor wall/vault absorption (~2.5 kHz) + calm gain attenuation
                    let alpha = if sub { 0.24 } else { 0.34 };
                    for i in seg_start..seg_end {
                        lp_l += (buf_l[i] - lp_l) * alpha;
                        lp_r += (buf_r[i] - lp_r) * alpha;
                        buf_l[i] = lp_l * gain_mul;
                        buf_r[i] = lp_r * gain_mul;
                    }
                }
                if boat_gain > 0.001 {
                    mix_boat_water_lap_bed(
                        &mut buf_l,
                        &mut buf_r,
                        seg_start,
                        seg_end - seg_start,
                        boat_gain,
                    );
                }
            }
        }

        // 1e. 3-Act Jiangnan Rain & Qinghe Rainbow Bridge Canal-Water Spatial Ambience Bed
        if !self.rain_canal.is_empty() {
            for (idx, &(rel_tick, rain_gain, canal_gain)) in self.rain_canal.iter().enumerate() {
                if rain_gain <= 0.001 && canal_gain <= 0.001 {
                    continue;
                }
                let seg_start = (rel_tick as usize * SAMPLES_PER_SIM_TICK).min(total_frames);
                let seg_end = self
                    .rain_canal
                    .get(idx + 1)
                    .map_or(total_frames, |&(next_rt, _, _)| {
                        (next_rt as usize * SAMPLES_PER_SIM_TICK).min(total_frames)
                    });
                if seg_start < seg_end {
                    mix_jiangnan_rain_and_canal_bed(
                        &mut buf_l,
                        &mut buf_r,
                        seg_start,
                        seg_end - seg_start,
                        rain_gain,
                        canal_gain,
                    );
                }
            }
        }

        // 2. Mix every deterministic spatial combat/destruction SFX cue
        let mut sfx_seed = 0x517c_c1b7_2722_0a95u64;
        for &(rel_tick, ev) in &self.events {
            let start = rel_tick as usize * SAMPLES_PER_SIM_TICK;
            if start >= total_frames {
                continue;
            }
            let (gl, gr) = pan_gains(ev.pan, ev.gain);
            mix_sfx_event(
                &mut buf_l,
                &mut buf_r,
                start,
                ev.kind,
                gl,
                gr,
                &mut sfx_seed,
            );
        }

        // 2b. M78 Reactive Wildlife Spatial Cues (`鹤唳九皋` crane calls & `锦鲤跃波` koi splashes)
        for &(rel_tick, cue) in &self.wildlife_cues {
            let start = rel_tick as usize * SAMPLES_PER_SIM_TICK;
            if start >= total_frames {
                continue;
            }
            mix_m78_wildlife_cue(&mut buf_l, &mut buf_r, start, cue, &mut sfx_seed);
        }

        // 2c. M118 Wave-10 16-Class Northern Song Per-SKU Foley Cues (48 kHz stereo spatial mix)
        for &(rel_tick, sfx, pan, gain) in &self.sku_events {
            let start = rel_tick as usize * SAMPLES_PER_SIM_TICK;
            if start >= total_frames {
                continue;
            }
            let (gl, gr) = pan_gains(pan, gain);
            crate::sku_anim_sfx::mix_sku_sfx_event(
                &mut buf_l,
                &mut buf_r,
                start,
                sfx,
                gl,
                gr,
                &mut sfx_seed,
            );
        }

        // 2d. Track 2 (`LWR-01`) 3D OBVHS Woodworth ITD/ILD + 6-Room BFS + 4-ch Hadamard FDN combat bus
        if !self.combat_acoustic_events.is_empty() {
            crate::acoustics_3d::mix_acoustic_combat_events_48khz(
                &self.combat_acoustic_events,
                &mut buf_l,
                &mut buf_r,
            );
        }

        // 3. M18/M62 Studio Stereo Velvet-Noise Reverb + Analog tanh Limiter + LWR-09 2-Pass -9.0 dBFS 0-Clip Gate
        apply_stereo_shimmer(&mut buf_l, &mut buf_r);
        let _broadcast_stats =
            jianghu_capture::normalize_broadcast_2pass_neg9_dbfs(&mut buf_l, &mut buf_r);
        let wav = encode_wav_bytes(&buf_l, &buf_r);
        let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut w = BufWriter::new(file);
        w.write_all(&wav).map_err(|e| e.to_string())?;
        w.flush().map_err(|e| e.to_string())?;
        Ok(self.events.len()
            + self.wildlife_cues.len()
            + self.sku_events.len()
            + self.combat_acoustic_events.len())
    }
}

/// M62 Studio Stereo Velvet-Noise Concert-Hall Reverb + Analog `tanh` Mastering Limiter
/// (adapted from `survival-lab-audit` Report 49 §4: multi-tap damped hall tail with 3.8 kHz air
/// roll-off, cross-channel stereo diffusion, and zero-NaN soft saturation before `-14 LUFS` mux).
fn apply_stereo_shimmer(l: &mut [f32], r: &mut [f32]) {
    let n = l.len().min(r.len());
    if n < 256 {
        return;
    }
    // 12 sparse prime-spaced stereo velvet-noise early & late hall reflections (29 ms .. 712 ms)
    const TAPS_MS: [(f32, f32, f32); 12] = [
        (29.3, 0.150, 1.0),
        (43.7, 0.132, -1.0),
        (67.1, 0.114, 1.0),
        (97.9, 0.098, -1.0),
        (137.4, 0.084, 1.0),
        (183.2, 0.072, -1.0),
        (241.8, 0.060, 1.0),
        (311.5, 0.049, -1.0),
        (397.3, 0.039, 1.0),
        (491.7, 0.030, -1.0),
        (593.1, 0.022, 1.0),
        (711.9, 0.015, -1.0),
    ];
    let taps_l: [(usize, f32); 12] = std::array::from_fn(|k| {
        (
            (TAPS_MS[k].0 * 0.001 * SAMPLE_RATE as f32) as usize,
            TAPS_MS[k].1 * TAPS_MS[k].2,
        )
    });
    let taps_r: [(usize, f32); 12] = std::array::from_fn(|k| {
        (
            ((TAPS_MS[k].0 + 4.3 + (k as f32) * 1.1) * 0.001 * SAMPLE_RATE as f32) as usize,
            TAPS_MS[k].1 * -TAPS_MS[k].2,
        )
    });

    let mut wet_l = vec![0.0f32; n];
    let mut wet_r = vec![0.0f32; n];
    for (tap_i, gain) in taps_l {
        if tap_i < n {
            for i in tap_i..n {
                wet_l[i] += l[i - tap_i] * gain + r[i - tap_i] * gain * 0.35;
            }
        }
    }
    for (tap_i, gain) in taps_r {
        if tap_i < n {
            for i in tap_i..n {
                wet_r[i] += r[i - tap_i] * gain + l[i - tap_i] * gain * 0.35;
            }
        }
    }

    // ~3.8 kHz single-pole air-absorption low-pass on wet hall tail + warm analog tanh master
    let alpha = 0.38f32;
    let mut lp_l = 0.0f32;
    let mut lp_r = 0.0f32;
    for i in 0..n {
        let wl = if wet_l[i].is_finite() { wet_l[i] } else { 0.0 };
        let wr = if wet_r[i].is_finite() { wet_r[i] } else { 0.0 };
        lp_l += (wl - lp_l) * alpha;
        lp_r += (wr - lp_r) * alpha;
        let out_l = (l[i] + lp_l * 0.34).clamp(-6.0, 6.0);
        let out_r = (r[i] + lp_r * 0.34).clamp(-6.0, 6.0);
        l[i] = (out_l * 1.06).tanh() * 0.94;
        r[i] = (out_r * 1.06).tanh() * 0.94;
    }
}

fn theme_at_sample(timeline: &[(usize, ZoneTheme)], sample: usize) -> ZoneTheme {
    let mut active = timeline[0].1;
    for &(start, th) in timeline {
        if start <= sample {
            active = th;
        } else {
            break;
        }
    }
    active
}

fn mix_flute_note(
    l: &mut [f32],
    r: &mut [f32],
    start: usize,
    hz: f32,
    dur_s: f32,
    amp: f32,
    pan: f32,
) {
    let (gl, gr) = pan_gains(pan, amp);
    let len = (dur_s * SAMPLE_RATE as f32) as usize;
    for k in 0..len {
        let idx = start + k;
        if idx >= l.len() {
            break;
        }
        let t = k as f32 / SAMPLE_RATE as f32;
        let u = k as f32 / len.max(1) as f32;
        let vib = 1.0 + (t * 5.2 * TAU).sin() * 0.0045 * u;
        let env = (u / 0.16).min(1.0) * ((1.0 - u) / 0.24).min(1.0);
        let s = ((t * hz * vib * TAU).sin() + 0.18 * (t * hz * 2.0 * vib * TAU).sin()) * env;
        l[idx] += s * gl;
        r[idx] += s * gr;
    }
}

fn fill_dynamic_song_bgm(buf_l: &mut [f32], buf_r: &mut [f32], timeline: &[(usize, ZoneTheme)]) {
    let total_frames = buf_l.len();
    let total_duration_secs = total_frames as f32 / SAMPLE_RATE as f32;
    let mut lp_l = 0.0f32;
    let mut lp_r = 0.0f32;
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    for i in 0..total_frames {
        let n1 = fast_noise(&mut seed);
        let n2 = fast_noise(&mut seed);
        let t = i as f32 / SAMPLE_RATE as f32;
        let th = theme_at_sample(timeline, i);
        let swell_base = match th {
            ZoneTheme::GardenDusk => 0.026,
            ZoneTheme::SectCourtyard => 0.018,
            _ => 0.021,
        };
        let swell = swell_base + 0.008 * (t * 0.42 * TAU).sin();
        lp_l += (n1 - lp_l) * 0.040;
        lp_r += (n2 - lp_r) * 0.036;
        buf_l[i] += lp_l * swell;
        buf_r[i] += lp_r * swell;
        if th == ZoneTheme::GardenDusk {
            let chirp_gate = ((t * 2.4).fract() < 0.28) as u8 as f32;
            let chirp = (t * 4_180.0 * TAU).sin() * ((t * 38.0 * TAU).sin() * 0.5 + 0.5);
            let c_amp = chirp * chirp_gate * 0.0045;
            buf_l[i] += c_amp * 0.6;
            buf_r[i] += c_amp;
        }
    }

    const MARKET_HZ: [f32; 8] = [293.66, 329.63, 369.99, 440.0, 587.33, 493.88, 440.0, 369.99];
    const SECT_HZ: [f32; 8] = [220.0, 261.63, 293.66, 329.63, 392.0, 329.63, 261.63, 196.0];
    const DUSK_HZ: [f32; 8] = [
        369.99, 440.0, 493.88, 554.37, 659.25, 554.37, 493.88, 329.63,
    ];
    const COMBAT_HZ: [f32; 8] = [293.66, 293.66, 440.0, 392.0, 329.63, 293.66, 261.63, 329.63];

    let step_s = 0.40f32; // crisp 150-unit subdivision accommodating calm & driving motifs
    let mut step_idx = 0usize;
    let mut nt = 0.12f32;
    while nt < total_duration_secs - 0.25 {
        let start = (nt * SAMPLE_RATE as f32) as usize;
        let theme = theme_at_sample(timeline, start);
        let pan = if (step_idx / 2).is_multiple_of(2) {
            -0.28
        } else {
            0.28
        };
        match theme {
            ZoneTheme::MarketDay => {
                if step_idx.is_multiple_of(3) {
                    let hz = MARKET_HZ[(step_idx / 3) % MARKET_HZ.len()];
                    mix_pluck(buf_l, buf_r, start, hz, 1.45, 0.072, pan);
                    if step_idx.is_multiple_of(6) {
                        mix_pluck(buf_l, buf_r, start, hz * 0.5, 2.0, 0.056, -pan * 0.5);
                        mix_flute_note(buf_l, buf_r, start + 2_400, hz * 2.0, 1.35, 0.026, -pan);
                    }
                }
            }
            ZoneTheme::SectCourtyard => {
                if step_idx.is_multiple_of(4) {
                    let hz = SECT_HZ[(step_idx / 4) % SECT_HZ.len()];
                    mix_pluck(buf_l, buf_r, start, hz * 0.5, 2.3, 0.075, pan * 0.6);
                }
                if step_idx.is_multiple_of(12) {
                    mix_bell(buf_l, buf_r, start, 110.0, 3.2, 0.095, 0.72, 0.72);
                    mix_sweep(buf_l, buf_r, start, 96.0, 44.0, 0.42, 0.12, 0.7, 0.7);
                }
            }
            ZoneTheme::GardenDusk => {
                if step_idx.is_multiple_of(2) {
                    let hz = DUSK_HZ[(step_idx / 2) % DUSK_HZ.len()];
                    mix_pluck(buf_l, buf_r, start, hz, 1.65, 0.062, pan * 1.15);
                }
                if step_idx.is_multiple_of(8) {
                    let root = DUSK_HZ[(step_idx / 8) % DUSK_HZ.len()] * 0.25;
                    mix_pluck(buf_l, buf_r, start, root, 2.8, 0.064, 0.0);
                    mix_flute_note(buf_l, buf_r, start, root * 4.0, 1.9, 0.028, -pan);
                }
            }
            ZoneTheme::CombatFrenzy => {
                let hz = COMBAT_HZ[step_idx % COMBAT_HZ.len()];
                if step_idx.is_multiple_of(2) {
                    // Driving *zhangu* Northern Song war drum thump
                    mix_sweep(buf_l, buf_r, start, 128.0, 48.0, 0.24, 0.145, 0.76, 0.76);
                }
                mix_pluck(buf_l, buf_r, start, hz, 0.48, 0.056, pan * 0.85);
                if step_idx.is_multiple_of(4) {
                    mix_pluck(buf_l, buf_r, start, hz * 0.5, 0.85, 0.068, 0.0);
                    let (bgl, bgr) = pan_gains(-pan, 1.0);
                    mix_bell(buf_l, buf_r, start, hz * 2.0, 0.32, 0.028, bgl, bgr);
                }
            }
        }
        nt += step_s;
        step_idx += 1;
    }
}

fn encode_wav_bytes(buf_l: &[f32], buf_r: &[f32]) -> Vec<u8> {
    encode_wav_bytes_at_rate(buf_l, buf_r, SAMPLE_RATE)
}

pub(crate) fn encode_wav_bytes_at_rate(buf_l: &[f32], buf_r: &[f32], sample_rate: u32) -> Vec<u8> {
    let total_frames = buf_l.len().min(buf_r.len());
    let data_bytes = (total_frames * 4) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for i in 0..total_frames {
        let sl = ((buf_l[i] * 0.92).tanh() * 31_000.0) as i16;
        let sr = ((buf_r[i] * 0.92).tanh() * 31_000.0) as i16;
        out.extend_from_slice(&sl.to_le_bytes());
        out.extend_from_slice(&sr.to_le_bytes());
    }
    out
}

// Small contact sounds for the rendered counter and the live audio bank.
// The sliding foot ring excites a low wood resonance and higher modes
// of the saucer. Pastry flakes break in an uneven, fast-decaying train.
// Closed-form excitations use no randomness or per-sample allocations.
fn counter_foley(left: &mut [f32], right: &mut [f32], start: usize, slide: bool, l: f32, r: f32) {
    use std::f32::consts::TAU;
    let sr = SAMPLE_RATE as f32;
    let duration = if slide { 0.91 } else { 0.34 };
    let stop = start
        .saturating_add((duration * sr) as usize)
        .min(left.len())
        .min(right.len());
    for i in start..stop {
        let t = (i - start) as f32 / sr;
        let pulse = |offset: f32, base: f32, decay: f32| {
            let a = t - offset;
            if a < 0. || a * decay > 9. {
                return 0.;
            }
            let phase = TAU * a * base;
            let energy = (1. - (-1800. * a).exp()) * (-decay * a).exp();
            energy * (phase.sin() + 0.47 * (phase * 1.76).sin() + 0.31 * (phase * 2.93).sin())
        };
        let q = if slide {
            let speed = (t * (60. / 50.)).clamp(0., 1.);
            let envelope = 4. * speed * (1. - speed);
            let path = speed * speed * (3. - 2. * speed);
            let fine = TAU * (121. * t + 32. * path);
            let resonant = (fine + (fine * 2.33).sin() * 1.6 + (fine * 4.19).sin() * 0.41).sin();
            let rub = (fine * 3.77 + (fine * 7.11).sin() * 2.2 + (fine * 5.93).cos() * 1.2).sin();
            0.069 * envelope * (resonant * 0.78 + rub * 0.55)
                + 0.156 * pulse(0., 1273., 37.)
                + 0.10 * pulse(0.009, 352., 27.)
                + 0.073 * pulse(0.674, 1425., 54.)
                + 0.122 * pulse(0.804, 1102., 58.)
        } else {
            0.152 * pulse(0., 1086., 119.)
                + 0.23 * pulse(0.006, 2828., 184.)
                + 0.154 * pulse(0.013, 711., 62.)
                + 0.188 * pulse(0.029, 3861., 243.)
                + 0.11 * pulse(0.042, 1984., 108.)
                + 0.122 * pulse(0.067, 1622., 83.)
                + 0.089 * pulse(0.083, 851., 79.)
                + 0.071 * pulse(0.104, 2352., 163.)
                + 0.052 * pulse(0.154, 1215., 86.)
                + 0.044 * pulse(0.179, 2112., 128.)
        };
        left[i] += l * q;
        right[i] += r * q;
    }
}

fn mix_sfx_event(
    buf_l: &mut [f32],
    buf_r: &mut [f32],
    start: usize,
    kind: SimAudioKind,
    gl: f32,
    gr: f32,
    sfx_seed: &mut u64,
) {
    match kind {
        SimAudioKind::PorcelainSlide | SimAudioKind::PastryBite => {
            counter_foley(
                buf_l,
                buf_r,
                start,
                kind == SimAudioKind::PorcelainSlide,
                gl,
                gr,
            );
        }
        SimAudioKind::PageFlip => {
            mix_noise_burst(buf_l, buf_r, start, 0.075, 0.28, 0.22, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 620.0, 1_120.0, 0.065, 0.14, gl, gr);
        }
        SimAudioKind::ChargeStage(st) => {
            let f0 = if st >= 2 { 880.0 } else { 587.33 };
            mix_bell(buf_l, buf_r, start, f0, 0.42, 0.22, gl, gr);
            if st >= 2 {
                mix_bell(buf_l, buf_r, start, f0 * 1.5, 0.48, 0.16, gl, gr);
            }
        }
        SimAudioKind::Dash => {
            mix_noise_burst(buf_l, buf_r, start, 0.16, 0.34, 0.16, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 480.0, 170.0, 0.15, 0.16, gl, gr);
        }
        SimAudioKind::BladeArc => {
            mix_noise_burst(buf_l, buf_r, start, 0.24, 0.52, 0.34, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 1_320.0, 260.0, 0.20, 0.28, gl, gr);
            mix_bell(buf_l, buf_r, start, 1_760.0, 0.22, 0.14, gl, gr);
        }
        SimAudioKind::Whirlwind => {
            mix_noise_burst(buf_l, buf_r, start, 0.42, 0.56, 0.26, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 340.0, 760.0, 0.20, 0.26, gl, gr);
            mix_sweep(
                buf_l,
                buf_r,
                start + 6_400,
                760.0,
                210.0,
                0.24,
                0.26,
                gl,
                gr,
            );
        }
        SimAudioKind::KnifeFan => {
            for k in 0..4 {
                let off = start + k * 1_650;
                mix_sweep(
                    buf_l,
                    buf_r,
                    off,
                    2_400.0 + k as f32 * 180.0,
                    920.0,
                    0.08,
                    0.18,
                    gl,
                    gr,
                );
            }
        }
        SimAudioKind::FireMeteor => {
            mix_sweep(buf_l, buf_r, start, 145.0, 36.0, 0.48, 0.62, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.54, 0.68, 0.11, gl, gr, sfx_seed);
        }
        SimAudioKind::FrostFan => {
            mix_noise_burst(buf_l, buf_r, start, 0.34, 0.36, 0.55, gl, gr, sfx_seed);
            for (k, &hz) in [1_480.0f32, 1_975.0, 2_637.0, 3_136.0].iter().enumerate() {
                mix_bell(buf_l, buf_r, start + k * 1_500, hz, 0.36, 0.14, gl, gr);
            }
        }
        SimAudioKind::ThunderStrike => {
            mix_noise_burst(buf_l, buf_r, start, 0.68, 0.78, 0.22, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 190.0, 28.0, 0.58, 0.72, gl, gr);
            mix_sweep(buf_l, buf_r, start, 3_200.0, 420.0, 0.11, 0.32, gl, gr);
        }
        SimAudioKind::MeridianDash => {
            mix_sweep(buf_l, buf_r, start, 1_640.0, 320.0, 0.22, 0.34, gl, gr);
            mix_bell(buf_l, buf_r, start + 2_200, 1_174.6, 0.38, 0.24, gl, gr);
        }
        SimAudioKind::SnareNet => {
            mix_noise_burst(buf_l, buf_r, start, 0.20, 0.40, 0.28, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 520.0, 240.0, 0.18, 0.20, gl, gr);
        }
        SimAudioKind::QiEmpower => {
            mix_bell(buf_l, buf_r, start, 220.0, 0.92, 0.34, gl, gr);
            mix_bell(buf_l, buf_r, start, 440.0, 0.78, 0.22, gl, gr);
            mix_bell(buf_l, buf_r, start, 659.25, 0.68, 0.16, gl, gr);
        }
        SimAudioKind::HitImpact => {
            mix_sweep(buf_l, buf_r, start, 210.0, 62.0, 0.085, 0.32, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.06, 0.26, 0.36, gl, gr, sfx_seed);
        }
        SimAudioKind::Deflect => {
            mix_bell(buf_l, buf_r, start, 2_093.0, 0.45, 0.34, gl, gr);
            mix_bell(buf_l, buf_r, start, 2_793.8, 0.38, 0.24, gl, gr);
        }
        SimAudioKind::DoorSmash => {
            mix_sweep(buf_l, buf_r, start, 160.0, 44.0, 0.26, 0.56, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.28, 0.58, 0.20, gl, gr, sfx_seed);
        }
        SimAudioKind::PropBreak(mat) => match mat {
            PropMaterial::Ceramic => {
                mix_noise_burst(buf_l, buf_r, start, 0.14, 0.32, 0.62, gl, gr, sfx_seed);
                mix_bell(buf_l, buf_r, start, 1_820.0, 0.12, 0.15, gl, gr);
                mix_bell(buf_l, buf_r, start + 900, 2_460.0, 0.10, 0.12, gl, gr);
            }
            PropMaterial::Bamboo => {
                mix_sweep(buf_l, buf_r, start, 680.0, 310.0, 0.09, 0.28, gl, gr);
                mix_noise_burst(buf_l, buf_r, start, 0.07, 0.22, 0.42, gl, gr, sfx_seed);
            }
            _ => {
                mix_noise_burst(buf_l, buf_r, start, 0.16, 0.30, 0.26, gl, gr, sfx_seed);
                mix_sweep(buf_l, buf_r, start, 260.0, 78.0, 0.12, 0.24, gl, gr);
            }
        },
        SimAudioKind::UltimateRelease => {
            // M79: Deep ceremonial bronze gong + rising Longquan jade flying-sword harmonic choir
            mix_bell(buf_l, buf_r, start, 110.0, 1.32, 0.56, gl, gr);
            mix_bell(buf_l, buf_r, start + 1_100, 220.0, 1.05, 0.34, gl, gr);
            mix_bell(buf_l, buf_r, start + 2_200, 330.0, 0.88, 0.26, gl, gr);
            // Singing steel flying-sword cascade (`万剑归宗` shimmer overtones)
            for (k, &hz) in [1_480.0f32, 1_975.0, 2_637.0, 3_136.0].iter().enumerate() {
                mix_bell(
                    buf_l,
                    buf_r,
                    start + 2_600 + k * 1_450,
                    hz,
                    0.42,
                    0.14,
                    gl,
                    gr,
                );
            }
            mix_sweep(buf_l, buf_r, start, 180.0, 920.0, 0.42, 0.26, gl, gr);
            mix_sweep(buf_l, buf_r, start + 6_000, 480.0, 68.0, 0.65, 0.36, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.48, 0.22, 0.14, gl, gr, sfx_seed);
        }
        SimAudioKind::ElementalReaction => {
            // Crisp crystalline-thermal snap marking 冰+火 融爆 or 冰+玄 感电
            mix_bell(buf_l, buf_r, start, 740.0, 0.36, 0.36, gl, gr);
            mix_bell(buf_l, buf_r, start + 900, 1_110.0, 0.30, 0.24, gl, gr);
            mix_sweep(buf_l, buf_r, start, 520.0, 140.0, 0.26, 0.30, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.18, 0.20, 0.28, gl, gr, sfx_seed);
        }
        SimAudioKind::DelayCancel => {
            // Snappy metallic sheath gleam acknowledging MFF `dc` recovery cancel
            mix_bell(buf_l, buf_r, start, 1_320.0, 0.18, 0.28, gl, gr);
            mix_sweep(buf_l, buf_r, start, 980.0, 1_760.0, 0.10, 0.18, gl, gr);
        }
        SimAudioKind::ForgeChime => {
            // Warm Northern Song blacksmith anvil chime
            mix_bell(buf_l, buf_r, start, 880.0, 0.44, 0.36, gl, gr);
            mix_bell(buf_l, buf_r, start + 600, 1_318.5, 0.36, 0.22, gl, gr);
        }
        SimAudioKind::KegExplosion => {
            // Heavy Song gunpowder-cask blast: sub-bass shockwave + crackling wood/shrapnel burst
            mix_sweep(buf_l, buf_r, start, 152.0, 32.0, 0.62, 0.68, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.72, 0.56, 0.14, gl, gr, sfx_seed);
            mix_noise_burst(
                buf_l,
                buf_r,
                start + 1_800,
                0.34,
                0.32,
                0.42,
                gl,
                gr,
                sfx_seed,
            );
        }
        SimAudioKind::RitualBell => {
            // Deep solemn cast-bronze Song temple bell harmonic chord for `玄宫火阵` & dawn tolls
            mix_bell(buf_l, buf_r, start, 220.0, 1.05, 0.42, gl, gr);
            mix_bell(buf_l, buf_r, start + 320, 440.0, 0.82, 0.24, gl, gr);
            mix_bell(buf_l, buf_r, start + 680, 659.25, 0.64, 0.14, gl, gr);
        }
        SimAudioKind::StairStep => {
            // Warm hollow lacquered timber staircase footstep thud + creak
            mix_sweep(buf_l, buf_r, start, 195.0, 82.0, 0.085, 0.34, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.06, 0.18, 0.16, gl, gr, sfx_seed);
        }
        SimAudioKind::HerbGather => {
            // Crisp botanical leaf snip + soft breeze rustle + bright jade chime
            mix_noise_burst(buf_l, buf_r, start, 0.16, 0.24, 0.36, gl, gr, sfx_seed);
            mix_bell(buf_l, buf_r, start + 1_100, 1_174.6, 0.22, 0.22, gl, gr);
        }
        SimAudioKind::CookSizzle => {
            // Wok searing oil crackle + warm bubbling broth shimmer + cheerful pentatonic fifth
            mix_noise_burst(buf_l, buf_r, start, 0.44, 0.30, 0.48, gl, gr, sfx_seed);
            mix_bell(buf_l, buf_r, start + 4_200, 587.3, 0.34, 0.24, gl, gr);
            mix_bell(buf_l, buf_r, start + 6_400, 880.0, 0.32, 0.20, gl, gr);
        }
        SimAudioKind::CoinClink => {
            // Authentic Northern Song cast-bronze copper cash coins (`铜钱`) clinking on string
            mix_bell(buf_l, buf_r, start, 2_489.0, 0.16, 0.24, gl, gr);
            mix_bell(buf_l, buf_r, start + 1_400, 2_960.0, 0.18, 0.22, gl, gr);
            mix_bell(buf_l, buf_r, start + 2_900, 2_217.0, 0.15, 0.18, gl, gr);
        }
        SimAudioKind::InnRestChime => {
            // Serene Northern Song *guqin* dawn harmonic arpeggio (D4 -> A4 -> D5 -> E5)
            mix_bell(buf_l, buf_r, start, 293.66, 0.96, 0.30, gl, gr);
            mix_bell(buf_l, buf_r, start + 4_800, 440.0, 0.88, 0.26, gl, gr);
            mix_bell(buf_l, buf_r, start + 9_600, 587.33, 0.82, 0.24, gl, gr);
            mix_bell(buf_l, buf_r, start + 14_400, 659.25, 0.72, 0.18, gl, gr);
        }
        SimAudioKind::GateSwitch => {
            // Heavy stone-and-iron labyrinth counterweight ratchet + deep bronze lock bolt
            mix_noise_burst(buf_l, buf_r, start, 0.42, 0.48, 0.14, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 165.0, 68.0, 0.38, 0.44, gl, gr);
            mix_bell(buf_l, buf_r, start + 3_200, 310.0, 0.36, 0.30, gl, gr);
            mix_bell(buf_l, buf_r, start + 7_800, 465.0, 0.42, 0.24, gl, gr);
        }
        SimAudioKind::ClueInspect => {
            // Parchment scroll unfurl + clear jade insight harmonic (G5 -> B5 -> D6)
            mix_noise_burst(buf_l, buf_r, start, 0.12, 0.26, 0.42, gl, gr, sfx_seed);
            mix_bell(buf_l, buf_r, start + 1_200, 783.99, 0.46, 0.26, gl, gr);
            mix_bell(buf_l, buf_r, start + 4_600, 987.77, 0.44, 0.24, gl, gr);
            mix_bell(buf_l, buf_r, start + 8_200, 1_174.66, 0.56, 0.22, gl, gr);
        }
        SimAudioKind::QinggongLeap => {
            // Crisp bamboo-wind silk sleeve lift + ascending pentatonic jade cloud-step ping
            mix_noise_burst(buf_l, buf_r, start, 0.26, 0.34, 0.36, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 310.0, 940.0, 0.24, 0.28, gl, gr);
            mix_bell(buf_l, buf_r, start + 1_400, 1_318.5, 0.32, 0.18, gl, gr);
        }
        SimAudioKind::WindowSmash => {
            // High-rise carved timber lattice shatter + oiled-paper tear + landing thud
            mix_noise_burst(buf_l, buf_r, start, 0.28, 0.56, 0.48, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 180.0, 56.0, 0.22, 0.48, gl, gr);
            mix_sweep(buf_l, buf_r, start + 700, 580.0, 170.0, 0.18, 0.36, gl, gr);
            mix_sweep(
                buf_l,
                buf_r,
                start + 2_100,
                860.0,
                250.0,
                0.20,
                0.30,
                gl,
                gr,
            );
            mix_noise_burst(
                buf_l,
                buf_r,
                start + 3_400,
                0.24,
                0.38,
                0.62,
                gl,
                gr,
                sfx_seed,
            );
        }
        SimAudioKind::DragonRoar => {
            // Iconic `丐帮 · 天下无狗` tectonic earth split + resonant coiling dragon roar + jade-gold gong
            mix_sweep(buf_l, buf_r, start, 118.0, 32.0, 0.96, 0.68, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 1.18, 0.52, 0.16, gl, gr, sfx_seed);
            mix_sweep(
                buf_l,
                buf_r,
                start + 1_800,
                295.0,
                132.0,
                0.88,
                0.44,
                gl,
                gr,
            );
            mix_sweep(
                buf_l,
                buf_r,
                start + 3_200,
                440.0,
                185.0,
                0.78,
                0.32,
                gl,
                gr,
            );
            mix_sweep(buf_l, buf_r, start + 6_400, 215.0, 88.0, 0.92, 0.38, gl, gr);
            mix_bell(buf_l, buf_r, start + 900, 587.33, 1.15, 0.28, gl, gr);
            mix_bell(buf_l, buf_r, start + 5_200, 880.0, 1.05, 0.22, gl, gr);
        }
        SimAudioKind::FeilongOrbit => {
            // Twin swirling golden-crimson dragon wind-whoosh + ascending harmonic roar + temple chime
            mix_noise_burst(buf_l, buf_r, start, 0.72, 0.34, 0.14, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 155.0, 420.0, 0.44, 0.36, gl, gr);
            mix_sweep(
                buf_l,
                buf_r,
                start + 3_200,
                340.0,
                140.0,
                0.52,
                0.30,
                gl,
                gr,
            );
            mix_bell(buf_l, buf_r, start + 1_200, 659.25, 0.85, 0.24, gl, gr);
        }
        SimAudioKind::LiumaiShot => {
            // Crisp high-velocity jade finger-qi laser pew + harmonic shimmer
            mix_sweep(buf_l, buf_r, start, 1_960.0, 620.0, 0.16, 0.34, gl, gr);
            mix_bell(buf_l, buf_r, start, 1_318.5, 0.18, 0.20, gl, gr);
        }
        SimAudioKind::BazookaBeam => {
            // Colossal Qi railgun charge whistle + sub-bass cannon boom + roaring thermal trail!
            mix_sweep(buf_l, buf_r, start, 280.0, 1_120.0, 0.14, 0.32, gl, gr);
            mix_sweep(buf_l, buf_r, start + 2_200, 142.0, 38.0, 0.76, 0.62, gl, gr);
            mix_noise_burst(
                buf_l,
                buf_r,
                start + 2_000,
                0.96,
                0.56,
                0.24,
                gl,
                gr,
                sfx_seed,
            );
            mix_sweep(
                buf_l,
                buf_r,
                start + 2_600,
                520.0,
                110.0,
                0.68,
                0.34,
                gl,
                gr,
            );
        }
        SimAudioKind::ShaoshangPulse => {
            // Sleek low-profile meridian ice-bell ripple + clean downward sweep
            mix_bell(buf_l, buf_r, start, 880.0, 0.56, 0.28, gl, gr);
            mix_bell(buf_l, buf_r, start + 1_800, 659.25, 0.52, 0.24, gl, gr);
            mix_sweep(buf_l, buf_r, start, 420.0, 180.0, 0.34, 0.22, gl, gr);
        }
        SimAudioKind::StarChartChime => {
            // Celestial Big Dipper pentatonic star-bell chord + astral wind + falling blade shimmer
            for (k, &hz) in [523.25f32, 659.25, 783.99, 1_046.5, 1_318.5]
                .iter()
                .enumerate()
            {
                mix_bell(buf_l, buf_r, start + k * 2_100, hz, 1.05, 0.22, gl, gr);
            }
            mix_noise_burst(
                buf_l,
                buf_r,
                start + 1_600,
                0.88,
                0.22,
                0.18,
                gl,
                gr,
                sfx_seed,
            );
            mix_sweep(
                buf_l,
                buf_r,
                start + 6_200,
                1_480.0,
                380.0,
                0.42,
                0.26,
                gl,
                gr,
            );
        }
        SimAudioKind::GoldenBellChime => {
            // M79 Monumental Shaolin cast-bronze temple bell toll (authentic 1:2:2.756:4.07 bronze partials)
            // + resonant Buddha-palm bass shockwave thud!
            let f0 = 146.83f32;
            mix_bell(buf_l, buf_r, start, f0, 1.44, 0.52, gl, gr);
            mix_bell(buf_l, buf_r, start + 180, f0 * 2.0, 1.22, 0.34, gl, gr);
            mix_bell(buf_l, buf_r, start + 420, f0 * 2.756, 0.96, 0.24, gl, gr);
            mix_bell(buf_l, buf_r, start + 760, f0 * 4.07, 0.68, 0.15, gl, gr);
            mix_sweep(buf_l, buf_r, start, 180.0, 48.0, 0.44, 0.46, gl, gr);
        }
        SimAudioKind::FrostLotusChime => {
            // M79 Crystalline Emei 24-petal ice-lotus pentatonic glass-harp shimmer + glacial crackle
            for (k, &hz) in [880.0f32, 1_174.66, 1_318.5, 1_760.0, 2_349.3, 2_637.0]
                .iter()
                .enumerate()
            {
                mix_bell(buf_l, buf_r, start + k * 1_450, hz, 0.88, 0.19, gl, gr);
            }
            mix_sweep(buf_l, buf_r, start, 2_400.0, 1_280.0, 0.34, 0.14, gl, gr);
            mix_noise_burst(
                buf_l,
                buf_r,
                start + 950,
                0.62,
                0.15,
                0.18,
                gl,
                gr,
                sfx_seed,
            );
        }
        SimAudioKind::BlossomSwirl => {
            // Silken wind-whirl + pentatonic flute/petal flutter
            mix_noise_burst(buf_l, buf_r, start, 0.72, 0.24, 0.22, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 620.0, 980.0, 0.34, 0.20, gl, gr);
            mix_bell(buf_l, buf_r, start + 3_200, 783.99, 0.55, 0.18, gl, gr);
        }
        SimAudioKind::SocialChime => {
            // Warm Northern Song jade-bell social greeting / humor / tea chime
            mix_bell(buf_l, buf_r, start, 587.33, 0.32, 0.20, gl, gr);
            mix_bell(buf_l, buf_r, start + 2_200, 783.99, 0.34, 0.20, gl, gr);
        }
        SimAudioKind::CoinSteal => {
            // Crisp metallic copper-coin clink & pouch rustle
            mix_bell(buf_l, buf_r, start, 2_240.0, 0.14, 0.26, gl, gr);
            mix_bell(buf_l, buf_r, start + 1_800, 2_680.0, 0.16, 0.24, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.14, 0.12, 0.18, gl, gr, sfx_seed);
        }
        SimAudioKind::GuqinChord => {
            // Plucked 7-string Northern Song *Guqin* pentatonic chord (`宫商角徵羽`)
            for (k, &hz) in [261.63f32, 329.63, 392.0, 523.25, 659.25]
                .iter()
                .enumerate()
            {
                mix_bell(buf_l, buf_r, start + k * 2_400, hz, 0.96, 0.24, gl, gr);
            }
        }
        SimAudioKind::SubstanceSplash => {
            mix_noise_burst(buf_l, buf_r, start, 0.36, 0.34, 0.32, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 520.0, 180.0, 0.28, 0.16, gl, gr);
        }
        SimAudioKind::OilIgnite => {
            mix_sweep(buf_l, buf_r, start, 160.0, 54.0, 0.62, 0.48, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.68, 0.42, 0.46, gl, gr, sfx_seed);
        }
        SimAudioKind::IceFreeze => {
            mix_bell(buf_l, buf_r, start, 1_560.0, 0.56, 0.28, gl, gr);
            mix_bell(buf_l, buf_r, start + 1_600, 2_340.0, 0.48, 0.22, gl, gr);
            mix_sweep(buf_l, buf_r, start, 2_800.0, 920.0, 0.42, 0.18, gl, gr);
        }
        SimAudioKind::WaterShock => {
            mix_noise_burst(buf_l, buf_r, start, 0.44, 0.38, 0.82, gl, gr, sfx_seed);
            mix_sweep(buf_l, buf_r, start, 980.0, 180.0, 0.52, 0.34, gl, gr);
            mix_bell(buf_l, buf_r, start + 900, 1_920.0, 0.34, 0.22, gl, gr);
        }
        SimAudioKind::JadeShatter => {
            for (k, &hz) in [1_320.0f32, 1_760.0, 2_640.0, 3_520.0].iter().enumerate() {
                mix_bell(buf_l, buf_r, start + k * 700, hz, 0.48, 0.24, gl, gr);
            }
        }
        SimAudioKind::HorseGallop => {
            // Crisp double hoof-clip cadence on stone/earth
            mix_sweep(buf_l, buf_r, start, 210.0, 68.0, 0.08, 0.30, gl, gr);
            mix_sweep(buf_l, buf_r, start + 3_200, 240.0, 74.0, 0.08, 0.26, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.09, 0.12, 0.25, gl, gr, sfx_seed);
        }
        SimAudioKind::HorseNeigh => {
            mix_sweep(buf_l, buf_r, start, 460.0, 980.0, 0.28, 0.26, gl, gr);
            mix_sweep(
                buf_l,
                buf_r,
                start + 10_500,
                920.0,
                340.0,
                0.48,
                0.28,
                gl,
                gr,
            );
        }
        SimAudioKind::TigerRoar => {
            mix_sweep(buf_l, buf_r, start, 220.0, 62.0, 0.86, 0.52, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.76, 0.36, 0.22, gl, gr, sfx_seed);
        }
        SimAudioKind::PerilousWarningGong => {
            // M80 Sekiro ominous `危` warning gong + sharp metallic biwa-pluck sting!
            mix_bell(buf_l, buf_r, start, 207.65, 0.72, 0.44, gl, gr);
            mix_bell(buf_l, buf_r, start + 350, 311.13, 0.58, 0.32, gl, gr);
            mix_sweep(buf_l, buf_r, start, 1_960.0, 620.0, 0.22, 0.26, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.12, 0.18, 0.20, gl, gr, sfx_seed);
        }
        SimAudioKind::SeeThroughBoom => {
            // M80 Black Myth: Wukong resonant `识破` crimson-gold counter boom + crisp steel ring!
            mix_bell(buf_l, buf_r, start, 2_637.0, 0.32, 0.26, gl, gr);
            mix_bell(buf_l, buf_r, start + 180, 3_951.0, 0.26, 0.20, gl, gr);
            mix_sweep(buf_l, buf_r, start, 260.0, 54.0, 0.44, 0.52, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.22, 0.24, 0.16, gl, gr, sfx_seed);
        }
        SimAudioKind::ShadowCloneSnap => {
            // M80 Black Myth: Wukong `聚形散气` golden mist-snap + wind whoosh!
            mix_sweep(buf_l, buf_r, start, 1_480.0, 2_960.0, 0.16, 0.24, gl, gr);
            mix_bell(buf_l, buf_r, start + 420, 1_760.0, 0.36, 0.18, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.32, 0.22, 0.24, gl, gr, sfx_seed);
        }
        SimAudioKind::DeathblowFinish => {
            // M80 Sekiro/Wuxia `破防绝杀` visceral execution blade shear + solemn ceremonial gong!
            mix_sweep(buf_l, buf_r, start, 3_400.0, 420.0, 0.24, 0.36, gl, gr);
            mix_bell(buf_l, buf_r, start + 900, 130.81, 1.08, 0.56, gl, gr);
            mix_bell(buf_l, buf_r, start + 1_300, 261.63, 0.88, 0.34, gl, gr);
            mix_sweep(buf_l, buf_r, start + 600, 220.0, 46.0, 0.52, 0.48, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.34, 0.28, 0.18, gl, gr, sfx_seed);
        }
    }
}

#[inline]
pub(crate) fn fast_noise(state: &mut u64) -> f32 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z >> 40) as f32 / 8_388_608.0) - 1.0
}

#[inline]
fn pan_gains(pan: f32, gain: f32) -> (f32, f32) {
    let p = (pan.clamp(-1.0, 1.0) + 1.0) * 0.5;
    (gain * (1.0 - p).sqrt(), gain * p.sqrt())
}

#[allow(clippy::too_many_arguments)]
fn mix_sweep(
    l: &mut [f32],
    r: &mut [f32],
    start: usize,
    f0: f32,
    f1: f32,
    dur_s: f32,
    amp: f32,
    gl: f32,
    gr: f32,
) {
    let len = (dur_s * SAMPLE_RATE as f32) as usize;
    let mut phase = 0.0f32;
    for k in 0..len {
        let idx = start + k;
        if idx >= l.len() {
            break;
        }
        let u = k as f32 / len.max(1) as f32;
        let hz = f0 + (f1 - f0) * u.powf(0.65);
        phase += TAU * hz / SAMPLE_RATE as f32;
        let env = (k as f32 / 140.0).min(1.0) * (1.0 - u).powf(2.1);
        let s = phase.sin() * env * amp;
        l[idx] += s * gl;
        r[idx] += s * gr;
    }
}

#[allow(clippy::too_many_arguments)]
fn mix_bell(
    l: &mut [f32],
    r: &mut [f32],
    start: usize,
    hz: f32,
    dur_s: f32,
    amp: f32,
    gl: f32,
    gr: f32,
) {
    let len = (dur_s * SAMPLE_RATE as f32) as usize;
    for k in 0..len {
        let idx = start + k;
        if idx >= l.len() {
            break;
        }
        let t = k as f32 / SAMPLE_RATE as f32;
        let u = k as f32 / len.max(1) as f32;
        let env = (k as f32 / 90.0).min(1.0) * (-u * 5.2).exp();
        let s = ((t * hz * TAU).sin() + 0.42 * (t * hz * 2.756 * TAU).sin()) * env * amp;
        l[idx] += s * gl;
        r[idx] += s * gr;
    }
}

fn mix_pluck(l: &mut [f32], r: &mut [f32], start: usize, hz: f32, dur_s: f32, amp: f32, pan: f32) {
    let (gl, gr) = pan_gains(pan, amp);
    let len = (dur_s * SAMPLE_RATE as f32) as usize;
    for k in 0..len {
        let idx = start + k;
        if idx >= l.len() {
            break;
        }
        let t = k as f32 / SAMPLE_RATE as f32;
        let u = k as f32 / len.max(1) as f32;
        let env = (k as f32 / 120.0).min(1.0) * (-u * 4.4).exp();
        let s = ((t * hz * TAU).sin()
            + 0.36 * (t * hz * 2.0 * TAU).sin() * (-u * 3.0).exp()
            + 0.16 * (t * hz * 3.0 * TAU).sin() * (-u * 6.0).exp())
            * env;
        l[idx] += s * gl;
        r[idx] += s * gr;
    }
}

#[allow(clippy::too_many_arguments)]
fn mix_noise_burst(
    l: &mut [f32],
    r: &mut [f32],
    start: usize,
    dur_s: f32,
    amp: f32,
    cutoff: f32,
    gl: f32,
    gr: f32,
    seed: &mut u64,
) {
    let len = (dur_s * SAMPLE_RATE as f32) as usize;
    let mut lp = 0.0f32;
    for k in 0..len {
        let idx = start + k;
        if idx >= l.len() {
            break;
        }
        let u = k as f32 / len.max(1) as f32;
        let n = fast_noise(seed);
        lp += (n - lp) * cutoff;
        let env = (k as f32 / 110.0).min(1.0) * (1.0 - u).powf(1.85);
        let s = lp * env * amp;
        l[idx] += s * gl;
        r[idx] += s * gr;
    }
}

/// M78 Multi-Biome & Four-Season Nature Soundscape Synthesizer (`万籁和鸣`):
/// gently layers stereo water-lap brook murmur, Spring birdsong, Summer Jiangnan cicada shimmer,
/// Autumn maple wind gusts, Winter alpine pass wind, and Silk Road desert breeze beneath BGM.
pub fn mix_m78_biome_season_bed(
    l: &mut [f32],
    r: &mut [f32],
    timeline: &[(usize, M78BiomeSoundscape)],
) {
    let n = l.len().min(r.len());
    if n == 0 || timeline.is_empty() {
        return;
    }
    let mut seed_l = 0x78a1_55c3_99d2_104bu64;
    let mut seed_r = 0x31f8_e402_c771_88a9u64;
    let mut lp_wl = 0.0f32;
    let mut lp_wr = 0.0f32;
    let mut lp_bl = 0.0f32;
    let mut lp_br = 0.0f32;
    let mut tl_idx = 0usize;

    for i in 0..n {
        while tl_idx + 1 < timeline.len() && timeline[tl_idx + 1].0 <= i {
            tl_idx += 1;
        }
        let scape = timeline[tl_idx].1;
        let t = i as f32 / SAMPLE_RATE as f32;
        let nl = fast_noise(&mut seed_l);
        let nr = fast_noise(&mut seed_r);

        let mut add_l = 0.0f32;
        let mut add_r = 0.0f32;
        if scape.is_water {
            lp_bl += (nl - lp_bl) * 0.045;
            lp_br += (nr - lp_br) * 0.045;
            let wave_l = 0.55 + 0.45 * (t * 0.42 * TAU).sin();
            let wave_r = 0.55 + 0.45 * (t * 0.42 * TAU + 1.35).sin();
            add_l += lp_bl * 0.052 * wave_l;
            add_r += lp_br * 0.052 * wave_r;
        }

        let (wind_cut, wind_amp) = if scape.is_alpine || scape.season == SongSeason::Winter {
            (0.068, 0.064)
        } else if scape.is_desert {
            (0.082, 0.052)
        } else if scape.season == SongSeason::Autumn {
            (0.095, 0.046)
        } else {
            (0.055, 0.028)
        };
        lp_wl += (nl - lp_wl) * wind_cut;
        lp_wr += (nr - lp_wr) * wind_cut;
        let gust = 0.55 + 0.45 * (t * 0.27 * TAU).sin() * (t * 0.11 * TAU + 0.7).cos();
        add_l += lp_wl * wind_amp * gust;
        add_r += lp_wr * wind_amp * (1.1 - 0.25 * gust);

        match scape.season {
            SongSeason::Spring => {
                let cyc = t % 2.45;
                if (0.20..0.42).contains(&cyc) {
                    let u = (cyc - 0.20) / 0.22;
                    let env = (u * std::f32::consts::PI).sin().powf(1.4);
                    let f = 2_480.0 + 620.0 * (u * 3.0 * std::f32::consts::PI).sin();
                    let chirp = (t * f * TAU).sin() * env * 0.024;
                    add_l += chirp * 0.72;
                    add_r += chirp * 0.42;
                }
            }
            SongSeason::Summer => {
                let pulse = 0.50 + 0.50 * (t * 14.5 * TAU).sin();
                let swell = 0.35 + 0.65 * (t * 0.33 * TAU).sin().abs();
                let cicada = ((t * 3_820.0 * TAU).sin() * 0.6 + (t * 4_390.0 * TAU).sin() * 0.4)
                    * pulse
                    * swell
                    * 0.018;
                let pan_s = 0.5 + 0.35 * (t * 0.19 * TAU).sin();
                add_l += cicada * (1.0 - pan_s);
                add_r += cicada * pan_s;
            }
            SongSeason::Winter => {
                let whistle_env = (t * 0.18 * TAU).sin().max(0.0).powf(2.0);
                let whistle =
                    (t * (380.0 + 45.0 * (t * 0.31 * TAU).sin()) * TAU).sin() * whistle_env * 0.016;
                add_l += whistle * 0.65;
                add_r += whistle * 0.85;
            }
            SongSeason::Autumn => {}
        }

        l[i] += add_l;
        r[i] += add_r;
    }
}

/// M78 Reactive Wildlife Spatial SFX Synthesizer (`鹤唳九皋` crane call & `锦鲤跃波` koi splash).
pub fn mix_m78_wildlife_cue(
    l: &mut [f32],
    r: &mut [f32],
    start: usize,
    cue: M78WildlifeCue,
    seed: &mut u64,
) {
    let (gl, gr) = pan_gains(cue.pan, cue.gain);
    match cue.kind {
        M78AmbientCueKind::CraneCall => {
            let dur_s = 0.78f32;
            let len = (dur_s * SAMPLE_RATE as f32) as usize;
            let mut phase = 0.0f32;
            for k in 0..len {
                let idx = start + k;
                if idx >= l.len() {
                    break;
                }
                let u = k as f32 / len.max(1) as f32;
                let t = k as f32 / SAMPLE_RATE as f32;
                let contour = if u < 0.28 {
                    920.0 + (u / 0.28) * 410.0
                } else {
                    1_330.0 - ((u - 0.28) / 0.72) * 460.0
                };
                let freq = contour + 28.0 * (t * 26.0 * TAU).sin();
                phase += freq * TAU / SAMPLE_RATE as f32;
                let env = (u / 0.08).min(1.0) * (1.0 - u).powf(1.35);
                let s =
                    (phase.sin() * 0.62 + (phase * 2.0).sin() * 0.28 + (phase * 3.0).sin() * 0.12)
                        * env
                        * 0.24;
                l[idx] += s * gl;
                r[idx] += s * gr;
            }
        }
        M78AmbientCueKind::KoiSplash => {
            mix_sweep(l, r, start, 260.0, 820.0, 0.085, 0.20, gl, gr);
            mix_noise_burst(l, r, start + 600, 0.19, 0.16, 0.34, gl, gr, seed);
        }
    }
}

/// M82 Northern Song Festival Ceremonial Bed (`大宋灯节 · 鼓笛和鸣`):
/// Synthesizes warm *tanggu* (`堂鼓`) ceremonial lantern-boat drum beats, pentatonic Jiangnan
/// *dizi* bamboo flute phrases (`宫商角徵羽`), and rhythmic *paiban* wooden clapper accents
/// framing the `茶百戏` tea-contest crowds.
pub fn mix_m82_festival_drum_flute_bed(l: &mut [f32], r: &mut [f32], gain: f32) {
    let n = l.len().min(r.len());
    if n < 256 || gain <= 0.0 {
        return;
    }
    let g = gain.clamp(0.0, 1.0);
    // D-major Jiangnan pentatonic (`D5, E5, F#5, A5, B5, A5, F#5, E5`)
    const DIZI_HZ: [f32; 8] = [
        587.33, 659.25, 739.99, 880.00, 987.77, 880.00, 739.99, 659.25,
    ];
    let total_secs = n as f32 / SAMPLE_RATE as f32;
    let beat_s = 0.625f32; // warm 96 BPM ceremonial lantern-parade cadence
    let mut step = 0usize;
    let mut t_s = 0.18f32;
    while t_s < total_secs - 0.35 {
        let start = (t_s * SAMPLE_RATE as f32) as usize;
        // Ceremonial *tanggu* low-pitched skin drum on beats 0 & 2
        if step.is_multiple_of(2) {
            let accent = if step.is_multiple_of(4) { 1.0 } else { 0.72 };
            mix_sweep(
                l,
                r,
                start,
                118.0,
                52.0,
                0.28,
                0.15 * accent * g,
                0.76,
                0.76,
            );
        }
        // Crisp *paiban* bamboo clapper on off-beat for `茶百戏` crowd rhythm
        if step % 4 == 3 {
            let pan = if (step / 4).is_multiple_of(2) {
                -0.32
            } else {
                0.32
            };
            let (gl, gr) = pan_gains(pan, 0.08 * g);
            mix_bell(l, r, start, 1_480.0, 0.065, 0.45, gl, gr);
        }
        // Soaring Song *dizi* bamboo flute motif every 2 beats
        if step.is_multiple_of(2) {
            let hz = DIZI_HZ[(step / 2) % DIZI_HZ.len()];
            let pan = if (step / 2).is_multiple_of(2) {
                -0.38
            } else {
                0.38
            };
            mix_flute_note(l, r, start, hz, 1.05, 0.052 * g, pan);
        }
        t_s += beat_s;
        step += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qinghe_contact_foley_is_bounded_panned_and_repeatable() {
        let n = SAMPLE_RATE as usize;
        let take = |kind| {
            let mut left = vec![0.; n];
            let mut right = vec![0.; n + 3];
            let mut seed = 75;
            mix_sfx_event(&mut left, &mut right, 9, kind, 1., 0.5, &mut seed);
            assert_eq!(seed, 75);
            assert!(left[..9].iter().all(|v| *v == 0.));
            assert!(left[n - 12..].iter().all(|v| *v == 0.));
            assert!(left.iter().all(|v| v.is_finite() && v.abs() < 0.8));
            assert!(left.iter().any(|v| v.abs() > 0.1));
            assert!(left.iter().zip(&right).all(|(l, r)| *r == *l * 0.5));
            assert_eq!(&right[n..], &[0.; 3]);
            let mut short = [0.; 16];
            let mut other = [0.; 10];
            mix_sfx_event(&mut short, &mut other, 9, kind, 1., 0.5, &mut seed);
            mix_sfx_event(&mut short, &mut other, usize::MAX, kind, 1., 0.5, &mut seed);
            assert_eq!(&short[10..], &[0.; 6]);
            left
        };
        let slide = take(SimAudioKind::PorcelainSlide);
        let bite = take(SimAudioKind::PastryBite);
        assert_eq!(slide, take(SimAudioKind::PorcelainSlide));
        assert_ne!(slide, bite);
    }

    #[test]
    fn m78_four_season_biome_soundscape_has_finite_nonzero_energy_and_zero_clipping() {
        let regions = [
            (WorldRegionId::QingheTown, SongSeason::Spring),
            (WorldRegionId::GuangzhouFanfang, SongSeason::Summer),
            (WorldRegionId::LuoyangLongmen, SongSeason::Autumn),
            (WorldRegionId::TaishanAscent, SongSeason::Winter),
            (WorldRegionId::DunhuangMogao, SongSeason::Autumn),
        ];
        for (reg, season) in regions {
            let n = SAMPLE_RATE as usize;
            let mut l = vec![0.0f32; n];
            let mut r = vec![0.0f32; n];
            let scape = M78BiomeSoundscape::for_region(reg, season);
            mix_m78_biome_season_bed(&mut l, &mut r, &[(0, scape)]);
            let rms = (l.iter().map(|&x| x * x).sum::<f32>() / n as f32).sqrt();
            let peak = l
                .iter()
                .chain(r.iter())
                .fold(0.0f32, |acc, &x| acc.max(x.abs()));
            assert!(
                rms.is_finite() && rms > 1e-4,
                "silent bed for {reg:?}/{season:?}"
            );
            assert!(
                peak <= 0.65,
                "ambient bed too hot ({peak}) for {reg:?}/{season:?}"
            );
        }
    }

    #[test]
    fn m78_crane_call_and_koi_splash_synthesize_clean_bounded_waveforms() {
        let n = SAMPLE_RATE as usize;
        let mut l = vec![0.0f32; n];
        let mut r = vec![0.0f32; n];
        let mut seed = 0x1234_5678_9abc_def0u64;
        mix_m78_wildlife_cue(
            &mut l,
            &mut r,
            1_000,
            M78WildlifeCue {
                kind: M78AmbientCueKind::CraneCall,
                pan: -0.35,
                gain: 0.85,
            },
            &mut seed,
        );
        mix_m78_wildlife_cue(
            &mut l,
            &mut r,
            16_000,
            M78WildlifeCue {
                kind: M78AmbientCueKind::KoiSplash,
                pan: 0.45,
                gain: 0.78,
            },
            &mut seed,
        );
        let peak = l
            .iter()
            .chain(r.iter())
            .fold(0.0f32, |acc, &x| acc.max(x.abs()));
        let energy: f32 = l.iter().map(|&x| x * x).sum();
        assert!(peak.is_finite() && peak > 0.04 && peak <= 0.95);
        assert!(energy > 1.0);
    }

    #[test]
    fn m82_festival_drum_flute_bed_synthesizes_clean_bounded_pentatonic_ambience() {
        let n = (SAMPLE_RATE as usize) * 3;
        let mut l = vec![0.0f32; n];
        let mut r = vec![0.0f32; n];
        mix_m82_festival_drum_flute_bed(&mut l, &mut r, 0.55);
        let rms = (l.iter().map(|&x| x * x).sum::<f32>() / n as f32).sqrt();
        let peak = l
            .iter()
            .chain(r.iter())
            .fold(0.0f32, |acc, &x| acc.max(x.abs()));
        assert!(
            rms.is_finite() && rms > 0.002,
            "festival bed too quiet: {rms}"
        );
        assert!(
            peak.is_finite() && peak <= 0.45,
            "festival bed too hot: {peak}"
        );
    }

    #[test]
    fn zone_theme_prioritizes_combat_across_100_pct_of_solar_cycle_and_all_31_regions() {
        let phases = [0.0, 0.12, 0.33, 0.34, 0.45, 0.66, 0.85, 0.99];
        for phase in phases {
            // Legacy 4-arg pick: active_combat wins across dawn, noon, afternoon, dusk, night, and courtyard
            assert_eq!(
                ZoneTheme::pick(0.0, 0.0, phase, true),
                ZoneTheme::CombatFrenzy,
                "combat BGM must win at tod_phase={phase}"
            );
            assert_eq!(
                ZoneTheme::pick(-30.0, 25.0, phase, true),
                ZoneTheme::CombatFrenzy,
                "combat BGM must override SectCourtyard at tod_phase={phase}"
            );
            // Non-combat dusk/night transitions cleanly at tod_phase >= 0.34
            let non_combat = ZoneTheme::pick(0.0, 0.0, phase, false);
            if phase >= 0.34 {
                assert_eq!(non_combat, ZoneTheme::GardenDusk);
            } else {
                assert_eq!(non_combat, ZoneTheme::MarketDay);
            }
        }

        // Region-aware pick across every single Song region & solar phase
        for region in WorldRegionId::ALL {
            for phase in [0.0, 0.34, 0.72, 0.95] {
                assert_eq!(
                    ZoneTheme::pick_for_region(region, -30.0, 25.0, phase, true),
                    ZoneTheme::CombatFrenzy,
                    "combat BGM must win in {region:?} at tod_phase={phase}"
                );
            }
        }
    }

    #[test]
    fn zone_theme_scopes_sect_courtyard_strictly_to_qinghe_town() {
        // Inside Qinghe's bounded courtyard during daytime -> SectCourtyard
        assert_eq!(
            ZoneTheme::pick_for_region(WorldRegionId::QingheTown, -30.0, 25.0, 0.15, false),
            ZoneTheme::SectCourtyard
        );
        assert_eq!(
            ZoneTheme::pick(-30.0, 25.0, 0.15, false),
            ZoneTheme::SectCourtyard
        );

        // Outside Qinghe's courtyard box (distant western/southern regions) -> NEVER SectCourtyard
        for (label, x, z) in [
            ("WudangPeak", -108.0, 56.0),
            ("SuzhouPeachTerrace", -30.0, 160.0),
            ("ChengduBrocade", -3_200.0, 1_650.0),
            ("HengshanYuelu", -400.0, 3_500.0),
            ("BaidiThreeGorges", -1_850.0, 2_650.0),
            ("WuchangYellowCrane", -400.0, 1_750.0),
            ("ZigongSaltWell", -3_400.0, 3_600.0),
        ] {
            assert_eq!(
                ZoneTheme::pick(x, z, 0.15, false),
                ZoneTheme::MarketDay,
                "SectCourtyard must not bleed into {label} at ({x}, {z})"
            );
        }

        // Region-scoped check: ALL 30 non-Qinghe regions stay MarketDay even at (-30, 25)
        for region in WorldRegionId::ALL {
            if region == WorldRegionId::QingheTown {
                continue;
            }
            assert_eq!(
                ZoneTheme::pick_for_region(region, -30.0, 25.0, 0.15, false),
                ZoneTheme::MarketDay,
                "SectCourtyard must be scoped strictly to QingheTown, not {region:?}"
            );
        }
    }

    #[test]
    fn stereo_panning_geometry_is_symmetric_monotonic_and_clamped() {
        let (lc, rc) = estimate_spatial_ear_gains(0.0);
        assert!((lc - rc).abs() < 1e-5, "center pan must balance L/R evenly");

        let (ll, rl) = estimate_spatial_ear_gains(-1.0);
        let (lr, rr) = estimate_spatial_ear_gains(1.0);
        assert!(
            ll > rl * 1.5,
            "hard-left pan must favor left ear ({ll} vs {rl})"
        );
        assert!(
            rr > lr * 1.5,
            "hard-right pan must favor right ear ({rr} vs {lr})"
        );
        assert!(
            (ll - rr).abs() < 1e-5 && (rl - lr).abs() < 1e-5,
            "panning must be symmetric"
        );

        // Monotonic left/right ratio across [-1.0, 1.0]
        let pans = [-1.0f32, -0.5, 0.0, 0.5, 1.0];
        let ratios: Vec<f32> = pans
            .iter()
            .map(|&p| {
                let (l, r) = estimate_spatial_ear_gains(p);
                l / r
            })
            .collect();
        assert!(
            ratios.windows(2).all(|w| w[0] > w[1]),
            "L/R ear ratio must decrease monotonically left->right: {ratios:?}"
        );

        // Non-finite inputs clamp cleanly to center without NaN
        let nan_pos = pan_to_spatial_emitter(f32::NAN);
        let inf_pos = pan_to_spatial_emitter(f32::INFINITY);
        assert!(nan_pos.is_finite() && nan_pos.x == 0.0);
        assert!(inf_pos.is_finite() && inf_pos.x == 0.0);
    }

    #[test]
    fn deferred_audio_bank_lightens_startup_and_warms_all_live_assets_cleanly() {
        let mut sources = Assets::<AudioSource>::default();
        let mut bank = LiveAudioBank::build(&mut sources);

        // Startup immediately populates MarketDay loop while deferring the remaining ~66 WAVs!
        let market_src = sources
            .get(&bank.theme_loops[ZoneTheme::MarketDay as usize])
            .expect("MarketDay loop must be ready synchronously on Frame 0");
        assert!(market_src.bytes.starts_with(b"RIFF"));
        assert_eq!(
            u32::from_le_bytes(market_src.bytes[24..28].try_into().unwrap()),
            LIVE_SAMPLE_RATE
        );
        assert!(
            bank.pending_deferred_count() >= 60,
            "non-initial themes and SFX should be deferred off the synchronous boot path"
        );

        // Drain background worker completely and confirm every theme, wildlife cue & SFX exists.
        let loaded = bank.ensure_all_loaded(&mut sources);
        assert!(loaded >= 60);
        assert!(bank.is_fully_warmed());
        for handle in &bank.theme_loops {
            let src = sources.get(handle).expect("all 4 theme loops must load");
            assert!(src.bytes.starts_with(b"RIFF"));
        }
        assert!(sources.get(&bank.crane_call_clip).is_some());
        assert!(sources.get(&bank.koi_splash_clip).is_some());
        assert_eq!(bank.clips.len(), LIVE_SFX_VARIANTS.len());
        for handle in bank.clips.values() {
            assert!(sources.get(handle).is_some());
        }
    }

    #[test]
    fn live_audio_cursor_and_readonly_system_wire_m78_biome_wildlife_and_stereo_pan_without_draining_sim()
     {
        use jianghu_core::ContentRegistry;

        let mut world = World::new();
        let mut sim = SimWorld::new(42, 512, 24, &ContentRegistry::default());
        sim.audio_queue.push(SimAudioEvent {
            tick: 1,
            kind: SimAudioKind::BladeArc,
            pan: -0.8,
            gain: 0.72,
        });
        sim.audio_queue.push(SimAudioEvent {
            tick: 1,
            kind: SimAudioKind::Deflect,
            pan: 0.75,
            gain: 0.90,
        });
        sim.tick = 1;
        let initial_queue_len = sim.audio_queue.len();

        let mut sources = Assets::<AudioSource>::default();
        let mut bank = LiveAudioBank::build(&mut sources);
        bank.ensure_all_loaded(&mut sources);

        let mut wildlife_q = LiveWildlifeCueQueue::default();
        wildlife_q.push(M78WildlifeCue {
            kind: M78AmbientCueKind::CraneCall,
            pan: -0.6,
            gain: 0.8,
        });

        world.insert_resource(crate::SimRes(sim));
        world.insert_resource(crate::world_render::TimeOfDay {
            phase: 0.70,
            ..default()
        });
        world.insert_resource(sources);
        world.insert_resource(bank);
        world.insert_resource(LiveAudioCursor::default());
        world.insert_resource(wildlife_q);

        // Frame 1: Dusk non-combat in QingheTown -> GardenDusk BGM + Qinghe Spring M78 biome + 2 SFX + 1 CraneCall
        world
            .run_system_cached(sync_live_audio_readonly)
            .expect("sync_live_audio_readonly frame 1");

        // SimWorld::audio_queue MUST remain completely untouched (read-only cursor, no mutable drain!)
        assert_eq!(
            world.resource::<crate::SimRes>().0.audio_queue.len(),
            initial_queue_len,
            "read-only cursor must not mutate or drain SimWorld::audio_queue"
        );
        assert_eq!(world.resource::<LiveAudioCursor>().total_dispatched(), 2);
        assert_eq!(world.resource::<LiveAudioCursor>().cursor_idx(), 2);
        assert_eq!(world.resource::<LiveAudioCursor>().last_seen_tick(), 1);
        assert_eq!(
            world.resource::<LiveAudioBank>().active_theme,
            ZoneTheme::GardenDusk
        );
        assert_eq!(
            world.resource::<LiveAudioBank>().active_soundscape,
            Some(M78BiomeSoundscape::for_region(
                WorldRegionId::QingheTown,
                SongSeason::Spring
            ))
        );
        assert_eq!(
            world
                .query_filtered::<Entity, With<M78BiomeAmbiencePlayer>>()
                .iter(&world)
                .count(),
            1
        );

        // Verify spawned spatial SFX & wildlife entities carry stereo emitter Transforms (left < 0, right > 0)
        let spatial_xs: Vec<f32> = world
            .query::<(&PlaybackSettings, &Transform)>()
            .iter(&world)
            .filter(|(s, _)| s.spatial)
            .map(|(_, tf)| tf.translation.x)
            .collect();
        assert_eq!(
            spatial_xs.len(),
            3,
            "2 SFX + 1 wildlife cue must spawn spatially"
        );
        assert!(
            spatial_xs.iter().any(|&x| x < -2.0),
            "left-panned audio must map to -X"
        );
        assert!(
            spatial_xs.iter().any(|&x| x > 2.0),
            "right-panned audio must map to +X"
        );

        // Frame 2 (no new events, player enters combat at dusk in TaishanAscent winter):
        // - Cursor dispatches 0 duplicate events
        // - CombatFrenzy overrides dusk tod_phase=0.70
        // - M78BiomeSoundscape switches to TaishanAscent Winter alpine soundscape!
        {
            let mut sim_res = world.resource_mut::<crate::SimRes>();
            sim_res.0.player.combo_timer = 90;
            sim_res.0.active_region = WorldRegionId::TaishanAscent;
            sim_res.0.day_count = 22; // SongSeason::Winter
        }
        world
            .run_system_cached(sync_live_audio_readonly)
            .expect("sync_live_audio_readonly frame 2");
        assert_eq!(
            world.resource::<LiveAudioCursor>().total_dispatched(),
            2,
            "cursor must not replay already-dispatched audio events"
        );
        assert_eq!(
            world.resource::<LiveAudioBank>().active_theme,
            ZoneTheme::CombatFrenzy,
            "combat BGM must override dusk phase in TaishanAscent"
        );
        assert_eq!(
            world.resource::<LiveAudioBank>().active_soundscape,
            Some(M78BiomeSoundscape::for_region(
                WorldRegionId::TaishanAscent,
                SongSeason::Winter
            ))
        );
    }

    fn sample_std_dev(values: &[f32]) -> f32 {
        let n = values.len() as f32;
        let mean = values.iter().sum::<f32>() / n;
        let var = values.iter().map(|&v| (v - mean) * (v - mean)).sum::<f32>() / n;
        var.sqrt()
    }

    #[test]
    fn sfx_anti_machine_gun_pitch_jitter_is_deterministic_bounded_and_meets_spread() {
        let kinds = [
            SimAudioKind::HitImpact,
            SimAudioKind::BladeArc,
            SimAudioKind::StairStep,
            SimAudioKind::PageFlip,
            SimAudioKind::Deflect,
            SimAudioKind::CoinClink,
        ];
        for kind in kinds {
            for advancing_tick in [false, true] {
                let mut speeds_a = Vec::with_capacity(16);
                let mut speeds_b = Vec::with_capacity(16);
                for seq in 0..16u64 {
                    let tick = if advancing_tick { 100 + seq } else { 100 };
                    speeds_a.push(deterministic_sfx_pitch_speed(kind, tick, seq));
                    speeds_b.push(deterministic_sfx_pitch_speed(kind, tick, seq));
                }
                assert_eq!(
                    speeds_a, speeds_b,
                    "SFX pitch jitter must be bit-exact deterministic for {kind:?}"
                );
                for &s in &speeds_a {
                    assert!(
                        (0.90..=1.12).contains(&s),
                        "speed {s} out of [0.90, 1.12] for {kind:?}"
                    );
                }
                for w in speeds_a.windows(2) {
                    assert!(
                        (w[1] - w[0]).abs() >= 0.015,
                        "consecutive identical triggers must not machine-gun for {kind:?}: {w:?}"
                    );
                }
                let std = sample_std_dev(&speeds_a);
                assert!(
                    std >= 0.03,
                    "16 consecutive {kind:?} triggers must have std_speed >= 0.03 (got {std:.4}, speeds={speeds_a:?})"
                );
            }
        }

        // End-to-end ECS check: spawning 16 consecutive HitImpact SFX via LiveAudioBank::spawn_event
        // produces varied PlaybackSettings.speed inside [0.90, 1.12] with std_speed >= 0.03!
        let mut world = World::new();
        let mut sources = Assets::<AudioSource>::default();
        let mut bank = LiveAudioBank::build(&mut sources);
        bank.ensure_all_loaded(&mut sources);
        world.insert_resource(sources);
        world.insert_resource(bank);

        world
            .run_system_cached(|mut commands: Commands, bank: Res<LiveAudioBank>| {
                for i in 0..16u64 {
                    bank.spawn_event(
                        &mut commands,
                        SimAudioEvent {
                            tick: 42 + i,
                            kind: SimAudioKind::HitImpact,
                            pan: 0.0,
                            gain: 0.80,
                        },
                    );
                }
            })
            .expect("spawn 16 consecutive HitImpact SFX");

        let spawned_speeds: Vec<f32> = world
            .query::<&PlaybackSettings>()
            .iter(&world)
            .filter(|s| s.spatial)
            .map(|s| s.speed)
            .collect();
        assert_eq!(spawned_speeds.len(), 16);
        assert!(spawned_speeds.iter().all(|&s| (0.90..=1.12).contains(&s)));
        let ecs_std = sample_std_dev(&spawned_speeds);
        assert!(
            ecs_std >= 0.03,
            "spawned ECS PlaybackSettings.speed std must be >= 0.03 (got {ecs_std:.4})"
        );
    }

    #[test]
    fn bgm_ducking_attenuates_during_dialogue_and_perilous_cues_and_recovers_smoothly() {
        use jianghu_core::ContentRegistry;
        use jianghu_sim::{PerilousKind, WuxiaLegendBossId};

        // 1. Pure BgmDuckingState smooth exponential attack, >= 3.0 dB duck, and full recovery
        let mut duck = BgmDuckingState::default();
        assert!((duck.current_gain - 1.0).abs() < 1e-6);
        assert!(duck.current_duck_db().abs() < 1e-4);

        // Step 1 frame of dialogue: smooth ramp (not an instant jump to final target on frame 1)
        let first_step = duck.step(1.0 / 60.0, true, false);
        assert!(
            first_step < 1.0 && first_step > db_to_linear_gain(BGM_DUCK_DIALOGUE_DB),
            "ducking attack must ramp smoothly (frame 1 gain={first_step})"
        );

        // After 0.5s (30 frames @ 60 Hz), settles cleanly <= -3.0 dB (~ -4.5 dB)
        for _ in 0..30 {
            duck.step(1.0 / 60.0, true, false);
        }
        assert!(
            duck.current_duck_db() <= -3.0,
            "active dialogue must duck BGM by >= 3.0 dB (got {:.2} dB)",
            duck.current_duck_db()
        );
        assert!(
            (duck.current_duck_db() - BGM_DUCK_DIALOGUE_DB).abs() < 0.25,
            "dialogue duck should converge near {BGM_DUCK_DIALOGUE_DB} dB (got {:.2} dB)",
            duck.current_duck_db()
        );

        // Clear dialogue: smooth monotonic recovery back to 1.0 (0.0 dB)
        let mut prev_g = duck.current_gain;
        for _ in 0..120 {
            let g = duck.step(1.0 / 60.0, false, false);
            assert!(g >= prev_g - 1e-6, "recovery must be monotonic");
            prev_g = g;
        }
        assert!(
            (duck.current_gain - 1.0).abs() < 0.01,
            "BGM ducking must recover cleanly to full gain (got {})",
            duck.current_gain
        );

        // 2. Full ECS integration via `sync_live_audio_readonly`:
        //    both `StoryOverlayState.open` and perilous boss telegraphs duck `LiveBgmPlayer`
        //    by >= 3.0 dB and recover cleanly to full gain once cleared!
        let mut world = World::new();
        let sim = SimWorld::new(42, 512, 24, &ContentRegistry::default());
        let mut sources = Assets::<AudioSource>::default();
        let mut bank = LiveAudioBank::build(&mut sources);
        bank.ensure_all_loaded(&mut sources);

        world.insert_resource(crate::SimRes(sim));
        world.insert_resource(crate::world_render::TimeOfDay::default());
        world.insert_resource(crate::guoman_story_ui::StoryOverlayState::default());
        world.insert_resource(sources);
        world.insert_resource(bank);
        world.insert_resource(LiveAudioCursor::default());

        // Neutral frames -> full gain (0.0 dB, 0.85 base volume)
        world
            .run_system_cached(sync_live_audio_readonly)
            .expect("neutral frame 1");
        let (neutral_duck, neutral_vol) = world
            .query::<(&LiveBgmPlayer, &PlaybackSettings)>()
            .single(&world)
            .map(|(p, s)| (p.current_duck_gain, s.volume.to_linear()))
            .expect("single LiveBgmPlayer");
        assert!((neutral_duck - 1.0).abs() < 1e-4);
        assert!((neutral_vol - LIVE_BGM_BASE_GAIN).abs() < 1e-4);

        // Open StoryOverlayState -> LiveBgmPlayer ducks >= 3.0 dB
        world
            .resource_mut::<crate::guoman_story_ui::StoryOverlayState>()
            .open = true;
        for _ in 0..35 {
            world
                .run_system_cached(sync_live_audio_readonly)
                .expect("dialogue frame");
        }
        let (dlg_duck, dlg_vol) = world
            .query::<(&LiveBgmPlayer, &PlaybackSettings)>()
            .single(&world)
            .map(|(p, s)| (p.current_duck_gain, s.volume.to_linear()))
            .expect("single LiveBgmPlayer during dialogue");
        let dlg_db = linear_gain_to_db(dlg_duck);
        assert!(
            dlg_db <= -3.0,
            "open StoryOverlayState must duck LiveBgmPlayer by >= 3.0 dB (got {dlg_db:.2} dB)"
        );
        assert!(
            (dlg_vol - LIVE_BGM_BASE_GAIN * dlg_duck).abs() < 1e-4,
            "PlaybackSettings volume must match ducked LiveBgmPlayer gain"
        );

        // Close StoryOverlayState -> LiveBgmPlayer recovers to full gain
        world
            .resource_mut::<crate::guoman_story_ui::StoryOverlayState>()
            .open = false;
        for _ in 0..120 {
            world
                .run_system_cached(sync_live_audio_readonly)
                .expect("recovery frame");
        }
        let recovered_duck = world
            .query::<&LiveBgmPlayer>()
            .single(&world)
            .expect("single LiveBgmPlayer after dialogue")
            .current_duck_gain;
        assert!(
            recovered_duck >= 0.985,
            "LiveBgmPlayer must recover after dialogue closes (got {recovered_duck})"
        );

        // Activate Legend Boss perilous Thrust cue -> LiveBgmPlayer ducks >= 3.0 dB (~ -5.0 dB)
        {
            let mut sim_res = world.resource_mut::<crate::SimRes>();
            let _ = sim_res
                .0
                .wuxia_gauntlet
                .start_duel(WuxiaLegendBossId::ShenTanhua);
            if let Some(boss) = sim_res.0.wuxia_gauntlet.active_boss_mut() {
                boss.active_perilous = PerilousKind::Thrust;
            }
            assert!(is_perilous_cue_active(&sim_res.0));
        }
        for _ in 0..35 {
            world
                .run_system_cached(sync_live_audio_readonly)
                .expect("perilous frame");
        }
        let perilous_duck = world
            .query::<&LiveBgmPlayer>()
            .single(&world)
            .expect("single LiveBgmPlayer during perilous")
            .current_duck_gain;
        let perilous_db = linear_gain_to_db(perilous_duck);
        assert!(
            perilous_db <= -3.0,
            "active perilous boss cue must duck LiveBgmPlayer by >= 3.0 dB (got {perilous_db:.2} dB)"
        );

        // Clear perilous cue -> holds briefly, then smoothly recovers to full gain!
        {
            let mut sim_res = world.resource_mut::<crate::SimRes>();
            if let Some(boss) = sim_res.0.wuxia_gauntlet.active_boss_mut() {
                boss.active_perilous = PerilousKind::None;
            }
            assert!(!is_perilous_cue_active(&sim_res.0));
        }
        for _ in 0..160 {
            world
                .run_system_cached(sync_live_audio_readonly)
                .expect("perilous recovery frame");
        }
        let post_perilous_duck = world
            .query::<&LiveBgmPlayer>()
            .single(&world)
            .expect("single LiveBgmPlayer after perilous")
            .current_duck_gain;
        assert!(
            post_perilous_duck >= 0.985,
            "LiveBgmPlayer must recover after perilous cue clears (got {post_perilous_duck})"
        );
    }

    #[test]
    fn t5_indoor_acoustics_attenuation_and_boat_hull_water_lap_ambience() {
        use jianghu_core::ContentRegistry;

        // 1. Pure acoustic attenuation curve: outdoor > indoor > subterranean
        let out_g = indoor_acoustics_gain_mul(false, false);
        let in_g = indoor_acoustics_gain_mul(true, false);
        let sub_g = indoor_acoustics_gain_mul(false, true);
        assert!((out_g - 1.0).abs() < 1e-6);
        assert!(in_g > 0.4 && in_g < 0.8);
        assert!(sub_g > 0.3 && sub_g < in_g);

        // 2. Boat-hull water-lap gain responds cleanly to West Lake pier vs boarded skiff vs inland/crypt
        let mut sim = SimWorld::new(42, 64, 8, &ContentRegistry::default());
        assert_eq!(boat_water_lap_gain(&sim), 0.0);
        sim.player.x_mm = jianghu_world::linan::PIER_X;
        sim.player.z_mm = jianghu_world::linan::PIER.rect.north + 500;
        assert!(
            (boat_water_lap_gain(&sim) - WEST_LAKE_SHORE_LAP_GAIN).abs() < 1e-5,
            "West Lake pier should play subtle shore lap"
        );
        sim.festivals.boat_ride.boarded_boat_idx = Some(0);
        assert!(
            (boat_water_lap_gain(&sim) - BOAT_WATER_LAP_BASE_GAIN).abs() < 1e-5,
            "boarded painted skiff must play full boat-hull water-lap ambience"
        );
        sim.outer_bosses_crypts.active_crypt_idx = Some(0);
        assert_eq!(
            boat_water_lap_gain(&sim),
            0.0,
            "subterranean crypt must silence surface boat lap"
        );

        // 3. Synthesized boat-hull water-lap loop WAV has valid RIFF header & bounded stereo energy
        let wav = synthesize_boat_water_lap_wav();
        assert!(wav.starts_with(b"RIFF"));
        let n = SAMPLE_RATE as usize * 2;
        let mut l = vec![0.0f32; n];
        let mut r = vec![0.0f32; n];
        mix_boat_water_lap_bed(&mut l, &mut r, 0, n, BOAT_WATER_LAP_BASE_GAIN);
        let rms = (l.iter().map(|&x| x * x).sum::<f32>() / n as f32).sqrt();
        let peak = l
            .iter()
            .chain(r.iter())
            .fold(0.0f32, |acc, &x| acc.max(x.abs()));
        assert!(rms.is_finite() && rms > 0.002, "boat lap silent: {rms}");
        assert!(peak.is_finite() && peak <= 0.65, "boat lap too hot: {peak}");

        // 4. Live ECS sync adjusts biome volume indoors & spawns BoatWaterLapAmbiencePlayer on boat
        let mut world = World::new();
        let mut sim_live = SimWorld::new(42, 64, 8, &ContentRegistry::default());
        sim_live.player.is_indoors = true;
        sim_live.festivals.boat_ride.boarded_boat_idx = Some(0);
        let mut sources = Assets::<AudioSource>::default();
        let mut bank = LiveAudioBank::build(&mut sources);
        bank.ensure_all_loaded(&mut sources);
        world.insert_resource(crate::SimRes(sim_live));
        world.insert_resource(crate::world_render::TimeOfDay::default());
        world.insert_resource(sources);
        world.insert_resource(bank);
        world.insert_resource(LiveAudioCursor::default());
        world
            .run_system_cached(sync_live_audio_readonly)
            .expect("sync live acoustics");
        let biome_vol = world
            .query_filtered::<&PlaybackSettings, With<M78BiomeAmbiencePlayer>>()
            .single(&world)
            .expect("biome player")
            .volume
            .to_linear();
        assert!(
            (biome_vol - LIVE_BIOME_BASE_GAIN * INDOOR_AMBIENCE_GAIN_MUL).abs() < 1e-4,
            "indoor biome bed must be attenuated (got {biome_vol})"
        );
        let boat_players = world
            .query_filtered::<Entity, With<BoatWaterLapAmbiencePlayer>>()
            .iter(&world)
            .count();
        assert_eq!(
            boat_players, 1,
            "boarded boat must spawn BoatWaterLapAmbiencePlayer"
        );
    }

    #[test]
    fn w10_live_and_offscreen_sku_sfx_wire_all_16_classes_with_voice_cap_and_pitch_jitter() {
        use jianghu_core::{
            ContentRegistry,
            sku_fx::{SkuSfxClass, sku_fx_profile},
        };
        use jianghu_sim::{
            character_kernel::CivicActionKind,
            sku_fx::{SkuFxActorKind, SkuInteractionFxEvent},
        };

        // 1. LiveAudioBank loads all 16 SkuSfxClass WAVs & produces ±9% deterministic pitch jitter
        let mut sources = Assets::<AudioSource>::default();
        let mut bank = LiveAudioBank::build(&mut sources);
        bank.ensure_all_loaded(&mut sources);
        let mut speeds = Vec::new();
        for &sfx in &SkuSfxClass::ALL {
            let src = sources
                .get(&bank.sku_clips[sfx as usize])
                .unwrap_or_else(|| panic!("missing live WAV for {sfx:?}"));
            assert!(src.bytes.starts_with(b"RIFF"));
            let spd = bank.next_sku_sfx_pitch_speed(sfx, 42);
            assert!((SFX_PITCH_MIN_SPEED..=SFX_PITCH_MAX_SPEED).contains(&spd));
            speeds.push(spd);
        }
        let min_s = speeds.iter().copied().fold(f32::MAX, f32::min);
        let max_s = speeds.iter().copied().fold(0.0f32, f32::max);
        assert!(
            max_s - min_s >= 0.05,
            "SKU SFX pitch jitter must spread across ±9%"
        );

        // 2. Live ECS readonly dispatch & ShowcaseAudioRecorder offscreen 48 kHz WAV both enforce
        //    <= 6 NPC voices/tick while leaving Protagonist uncapped and never mutating SimWorld!
        let mut world = World::new();
        let mut sim = SimWorld::new(42, 128, 16, &ContentRegistry::default());
        sim.tick = 12;
        let px = sim.player.x_mm;
        let pz = sim.player.z_mm;
        let reg = sim.active_region;
        let flr = sim.player.floor_level;

        // 1 Protagonist + 10 nearby NPCs on tick 12
        sim.sku_fx_ring.push(SkuInteractionFxEvent {
            seq: 0,
            tick: 12,
            actor_kind: SkuFxActorKind::Protagonist,
            actor_agent_idx: None,
            region: reg,
            x_mm: px,
            y_mm: 0,
            z_mm: pz,
            yaw_u16: 0,
            floor_level: flr,
            action: CivicActionKind::EatMeal,
            ontology_sku_id: 18,
            commodity: None,
            dish_id: Some(0),
            profile: sku_fx_profile(18),
        });
        for i in 0..10u8 {
            sim.sku_fx_ring.push(SkuInteractionFxEvent {
                seq: 0,
                tick: 12,
                actor_kind: SkuFxActorKind::QingheResident(i),
                actor_agent_idx: Some(usize::from(i)),
                region: reg,
                x_mm: px + i32::from(i) * 1_200,
                y_mm: 0,
                z_mm: pz,
                yaw_u16: 0,
                floor_level: flr,
                action: CivicActionKind::BuyHouseholdSku,
                ontology_sku_id: (i * 4) % 66,
                commodity: None,
                dish_id: None,
                profile: sku_fx_profile((i * 4) % 66),
            });
        }

        let mut rec = ShowcaseAudioRecorder::new();
        rec.record_sku_fx(sim.tick, &sim);
        assert_eq!(
            rec.sku_events.len(),
            1 + crate::sku_anim_sfx::MAX_NPC_SKU_SFX_PER_TICK,
            "offscreen recorder must keep Protagonist uncapped and cap NPCs at <= 6/tick"
        );
        let tmp_wav = std::env::temp_dir().join("jianghu_w10_sku_sfx_test.wav");
        let mixed_count = rec
            .write_wav(&tmp_wav, 1.0)
            .expect("offscreen WAV export with SKU foley must succeed");
        assert!(mixed_count >= 7);
        let bytes = std::fs::read(&tmp_wav).expect("read generated WAV");
        assert!(bytes.starts_with(b"RIFF") && bytes.len() > 10_000);
        let _ = std::fs::remove_file(&tmp_wav);

        let hash_before = sim.state_hash();
        world.insert_resource(crate::SimRes(sim));
        world.insert_resource(crate::world_render::TimeOfDay::default());
        world.insert_resource(sources);
        world.insert_resource(bank);
        world.insert_resource(LiveAudioCursor::default());
        world.insert_resource(crate::sku_anim_sfx::LiveSkuAudioCursor::default());
        world
            .run_system_cached(sync_live_audio_readonly)
            .expect("sync_live_audio_readonly with SKU cursor");
        assert_eq!(
            world.resource::<crate::SimRes>().0.state_hash(),
            hash_before
        );
        assert_eq!(
            world
                .resource::<crate::sku_anim_sfx::LiveSkuAudioCursor>()
                .total_dispatched,
            1 + crate::sku_anim_sfx::MAX_NPC_SKU_SFX_PER_TICK as u64
        );
    }

    #[test]
    fn offscreen_wav_export_enforces_2pass_neg9_dbfs_zero_clip() {
        let mut rec = ShowcaseAudioRecorder::new();
        rec.record_theme(0, ZoneTheme::CombatFrenzy);
        rec.record(
            4,
            [SimAudioEvent {
                tick: 4,
                kind: SimAudioKind::BladeArc,
                pan: 0.35,
                gain: 1.0,
            }],
        );
        let tmp_wav = std::env::temp_dir().join(format!(
            "jianghu_lwr09_neg9_dbfs_test_{}.wav",
            std::process::id()
        ));
        rec.write_wav(&tmp_wav, 0.5)
            .expect("2-pass -9.0 dBFS WAV export must succeed");
        let bytes = std::fs::read(&tmp_wav).expect("read exported WAV");
        let _ = std::fs::remove_file(&tmp_wav);
        assert!(bytes.starts_with(b"RIFF") && bytes.len() > 44);
        let mut peak_i16 = 0i32;
        let mut clips = 0usize;
        for chunk in bytes[44..].chunks_exact(2) {
            let s = i16::from_le_bytes([chunk[0], chunk[1]]);
            let a = i32::from(s).abs();
            if a >= i32::from(i16::MAX) {
                clips += 1;
            }
            peak_i16 = peak_i16.max(a);
        }
        let peak_lin = peak_i16 as f32 / f32::from(i16::MAX);
        let peak_dbfs = 20.0 * peak_lin.max(1e-6).log10();
        assert_eq!(clips, 0, "WAV export must have 0 clipped samples");
        assert!(
            peak_dbfs <= jianghu_capture::BROADCAST_TARGET_PEAK_DBFS + 0.1,
            "WAV export peak {peak_dbfs:.2} dBFS exceeds -9.0 dBFS broadcast ceiling"
        );
    }

    #[test]
    fn sota_3act_audio_rain_canal_and_tavern_reverb_zero_clip() {
        let mut l = vec![0.0_f32; SAMPLE_RATE as usize * 3];
        let mut r = vec![0.0_f32; SAMPLE_RATE as usize * 3];
        // Act III (`2.0..3.0 s`): Jiangnan rain + Qinghe Rainbow Bridge canal ambience.
        let s2 = SAMPLE_RATE as usize * 2;
        mix_jiangnan_rain_and_canal_bed(&mut l, &mut r, s2, SAMPLE_RATE as usize, 0.22, 0.14);
        let rms_act1: f32 = (l[..SAMPLE_RATE as usize].iter().map(|x| x * x).sum::<f32>()
            / SAMPLE_RATE as f32)
            .sqrt();
        let rms_act3: f32 =
            (l[s2..].iter().map(|x| x * x).sum::<f32>() / SAMPLE_RATE as f32).sqrt();
        assert!(rms_act1 < 1e-6);
        assert!(
            rms_act3 > 0.008 && rms_act3 < 0.25,
            "Act III rain+canal ambience RMS {rms_act3:.4} out of balanced range"
        );
        // Verify smooth edge fade produces zero step click at `s2`.
        assert!(
            (l[s2] - l[s2 - 1]).abs() < 0.005,
            "Act II -> Act III rain/canal onset must be click-free"
        );
        let stats = jianghu_capture::normalize_broadcast_2pass_neg9_dbfs(&mut l, &mut r);
        assert_eq!(stats.clipped_samples, 0);
        assert!(stats.normalized_peak_dbfs <= jianghu_capture::BROADCAST_TARGET_PEAK_DBFS + 0.05);
    }
}
