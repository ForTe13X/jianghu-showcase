//! Deterministic pure-Rust 48 kHz stereo wuxia combat SFX & ambient soundscape synthesizer.
//!
//! Collects `SimAudioEvent` entries emitted directly by `SimWorld::step` during offscreen showcase
//! recording (exact `800` stereo samples per 60 Hz sim tick) and renders a normalized 16-bit PCM
//! WAV file that FFmpeg muxes into the final H.264 showcase MP4 as AAC stereo audio.

use bevy::{
    audio::{AudioSource, PlaybackSettings, Volume},
    prelude::*,
};
use jianghu_sim::{SimAudioEvent, SimAudioKind};
use jianghu_world::PropMaterial;
use std::{
    collections::HashMap,
    f32::consts::TAU,
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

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
    pub fn pick(x_m: f32, z_m: f32, tod_phase: f32, active_combat: bool) -> Self {
        if tod_phase >= 0.34 {
            Self::GardenDusk
        } else if x_m < -24.0 && z_m > 18.0 {
            Self::SectCourtyard
        } else if active_combat {
            Self::CombatFrenzy
        } else {
            Self::MarketDay
        }
    }
}

#[derive(Resource)]
pub struct LiveAudioBank {
    pub theme_loops: [Handle<AudioSource>; 4],
    pub active_theme: ZoneTheme,
    clips: HashMap<u8, Handle<AudioSource>>,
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
    }
}

impl LiveAudioBank {
    pub fn build(sources: &mut Assets<AudioSource>) -> Self {
        let dur_s = 12.8f32;
        let frames = (dur_s * SAMPLE_RATE as f32) as usize;
        let fade = (SAMPLE_RATE / 4) as usize;
        let themes = [
            ZoneTheme::MarketDay,
            ZoneTheme::SectCourtyard,
            ZoneTheme::GardenDusk,
            ZoneTheme::CombatFrenzy,
        ];
        let theme_loops = themes.map(|theme| {
            let mut l = vec![0.0f32; frames];
            let mut r = vec![0.0f32; frames];
            let timeline = vec![(0usize, theme)];
            fill_dynamic_song_bgm(&mut l, &mut r, &timeline);
            for i in 0..fade.min(frames / 2) {
                let g = i as f32 / fade as f32;
                l[i] *= g;
                r[i] *= g;
                l[frames - 1 - i] *= g;
                r[frames - 1 - i] *= g;
            }
            sources.add(AudioSource {
                bytes: encode_wav_bytes(&l, &r).into(),
            })
        });

        let variants: &[(SimAudioKind, f32)] = &[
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
        ];
        let mut clips = HashMap::with_capacity(variants.len());
        let mut seed = 0x517c_c1b7_2722_0a95u64;
        for &(kind, dur) in variants {
            let n = (dur * SAMPLE_RATE as f32) as usize;
            let mut l = vec![0.0f32; n];
            let mut r = vec![0.0f32; n];
            mix_sfx_event(&mut l, &mut r, 0, kind, 0.78, 0.78, &mut seed);
            let h = sources.add(AudioSource {
                bytes: encode_wav_bytes(&l, &r).into(),
            });
            clips.insert(audio_kind_key(kind), h);
        }
        Self {
            theme_loops,
            active_theme: ZoneTheme::MarketDay,
            clips,
        }
    }

    pub fn spawn_event(&self, commands: &mut Commands, ev: SimAudioEvent) {
        if let Some(clip) = self.clips.get(&audio_kind_key(ev.kind)) {
            commands.spawn((
                AudioPlayer::new(clip.clone()),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(ev.gain.clamp(0.08, 1.0))),
            ));
        }
    }
}

pub const SAMPLE_RATE: u32 = 48_000;
const SAMPLES_PER_SIM_TICK: usize = (SAMPLE_RATE / 60) as usize; // 800 exact samples/tick

pub struct ShowcaseAudioRecorder {
    events: Vec<(u64, SimAudioEvent)>,
    themes: Vec<(u64, ZoneTheme)>,
    base_tick: Option<u64>,
    max_rel_tick: u64,
}

impl ShowcaseAudioRecorder {
    pub fn new() -> Self {
        Self {
            events: Vec::with_capacity(512),
            themes: Vec::with_capacity(64),
            base_tick: None,
            max_rel_tick: 0,
        }
    }

    pub fn record_theme(&mut self, current_tick: u64, theme: ZoneTheme) {
        let base = *self.base_tick.get_or_insert(current_tick.saturating_sub(2));
        let rel = current_tick.saturating_sub(base);
        if self.themes.last().map(|&(_, t)| t) != Some(theme) {
            self.themes.push((rel, theme));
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

        // 3. M18 subtle Northern Song courtyard stereo reflection shimmer + soft tanh limiter
        apply_stereo_shimmer(&mut buf_l, &mut buf_r);
        let wav = encode_wav_bytes(&buf_l, &buf_r);
        let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut w = BufWriter::new(file);
        w.write_all(&wav).map_err(|e| e.to_string())?;
        w.flush().map_err(|e| e.to_string())?;
        Ok(self.events.len())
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
    let total_frames = buf_l.len().min(buf_r.len());
    let data_bytes = (total_frames * 4) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 4).to_le_bytes());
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
            // Deep ceremonial bronze gong + rising sword-wind crescendo + golden fifth chord
            mix_bell(buf_l, buf_r, start, 110.0, 1.32, 0.58, gl, gr);
            mix_bell(buf_l, buf_r, start + 1_200, 220.0, 1.05, 0.34, gl, gr);
            mix_bell(buf_l, buf_r, start + 2_400, 330.0, 0.88, 0.26, gl, gr);
            mix_sweep(buf_l, buf_r, start, 180.0, 880.0, 0.42, 0.26, gl, gr);
            mix_sweep(buf_l, buf_r, start + 6_000, 460.0, 68.0, 0.65, 0.38, gl, gr);
            mix_noise_burst(buf_l, buf_r, start, 0.48, 0.24, 0.14, gl, gr, sfx_seed);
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
            // Monumental Shaolin cast-bronze temple bell toll + golden shockwave palm thud
            mix_bell(buf_l, buf_r, start, 146.83, 1.38, 0.56, gl, gr);
            mix_bell(buf_l, buf_r, start, 293.66, 1.15, 0.38, gl, gr);
            mix_bell(buf_l, buf_r, start + 600, 440.0, 0.92, 0.24, gl, gr);
            mix_sweep(buf_l, buf_r, start, 180.0, 52.0, 0.42, 0.46, gl, gr);
        }
        SimAudioKind::FrostLotusChime => {
            // Crystalline Emei ice-lotus arpeggio + frosty shimmer
            for (k, &hz) in [880.0f32, 1_174.66, 1_318.5, 1_760.0].iter().enumerate() {
                mix_bell(buf_l, buf_r, start + k * 1_800, hz, 0.85, 0.22, gl, gr);
            }
            mix_noise_burst(
                buf_l,
                buf_r,
                start + 1_200,
                0.64,
                0.16,
                0.16,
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
    }
}

#[inline]
fn fast_noise(state: &mut u64) -> f32 {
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
