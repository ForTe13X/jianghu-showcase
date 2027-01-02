//! High-density zero-churn pooled dynamic VFX particle system (`640` pre-allocated textured
//! billboard & velocity-stretched sprite cards).
//!
//! Supplies true volumetric density & silhouettes missing from bare geometric primitives:
//! - Billowing sumi-ink watercolor smoke plumes (dark anchor pillows beneath glowing bursts).
//! - Swirling curl-like roaring flame tongues, drifting incandescent ember wisps & basalt sparks.
//! - Velocity-stretched tangential metallic/jade slash needles & plummeting sword-rain sky streaks.
//! - Tumbling faceted glacial ice shards & lingering swirling cobalt-cyan frost vapor clouds.
//! - Crackle blue-violet electric spark forks & ambient windborne blossoms / dust / chest motes.
//!
//! Purely visual presentation layer using a local SplitMix64 aesthetic seed so core `SimWorld`
//! RNG cursors and determinism hashes remain completely untouched.

use crate::loco_sota::{FootSurface, LocomotionStepEvent, StepEventKind};
use crate::vfx::{GroundArea, SoleRipplePool, classify_locomotion_step_vfx};
use crate::{FrameSimDelta, SimRes, actors::m, textures::ProceduralTextures};
use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_core::sku_fx::SkuVfxClass;
use jianghu_sim::{BattleCueEvent, BattleCueKind, SimVfxKind, SkillFieldKind, WeaponFamily};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MAX_PARTICLES: usize = 1_440;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ParticleKind {
    InkSmoke = 0,
    DustSmoke = 1,
    FlameTongue = 2,
    EmberSpark = 3,
    JadeSlashSpark = 4,
    JadePetal = 5,
    FrostCrystal = 6,
    FrostMist = 7,
    VioletSpark = 8,
    GoldFlare = 9,
    SwordRainStreak = 10,
    BlossomPetal = 11,
    // M35 Mythological Radiance & Fine-Scale Physics Particles
    WhiteHotCoreSpark = 12,
    AzureDragonScale = 13,
    CrimsonPhoenixPlume = 14,
    StarlightRuneMote = 15,
}

impl ParticleKind {
    pub const COUNT: usize = 16;
}

#[derive(Clone, Copy)]
struct ParticleSlot {
    active: bool,
    kind: ParticleKind,
    pos: Vec3,
    vel: Vec3,
    gravity: f32,
    drag: f32,
    swirl_center: Vec2,
    swirl_omega: f32,
    curl_amp: f32,
    restitution: f32,
    source_floor: Option<f32>,
    age: f32,
    lifetime: f32,
    size_start: Vec2,
    size_end: Vec2,
    spin: f32,
    roll: f32,
    stretch_vel: bool,
    ground_flat: bool,
}

impl Default for ParticleSlot {
    fn default() -> Self {
        Self {
            active: false,
            kind: ParticleKind::InkSmoke,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            gravity: 0.0,
            drag: 0.96,
            swirl_center: Vec2::ZERO,
            swirl_omega: 0.0,
            curl_amp: 0.0,
            restitution: 0.25,
            source_floor: None,
            age: 0.0,
            lifetime: 0.5,
            size_start: Vec2::splat(0.4),
            size_end: Vec2::splat(0.1),
            spin: 0.0,
            roll: 0.0,
            stretch_vel: false,
            ground_flat: false,
        }
    }
}

#[derive(Component)]
pub struct ParticleEntity(pub usize);

#[derive(Resource)]
pub struct ParticlePool {
    slots: Vec<ParticleSlot>,
    cursor: usize,
    seed: u64,
    last_loco_vfx_frame_seq: u64,
    last_battle_cue_seq: u64,
    pub materials: [Handle<StandardMaterial>; ParticleKind::COUNT],
}

impl ParticlePool {
    const START_SEED: u64 = 0x243f_6a88_85a3_08d3;

    /// Keep the sprite entities and shared materials across slot changes.
    pub(crate) fn clear_for_world_load(&mut self) {
        self.slots.fill(ParticleSlot::default());
        self.cursor = 0;
        self.seed = Self::START_SEED;
        self.last_loco_vfx_frame_seq = 0;
        self.last_battle_cue_seq = 0;
    }

    #[inline]
    fn rand01(&mut self) -> f32 {
        self.seed = self.seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z >> 40) as f32) / 16_777_216.0
    }

    #[inline]
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.rand01()
    }

    #[allow(clippy::too_many_arguments)]
    fn emit(&mut self, slot_data: ParticleSlot) {
        let idx = self.cursor % self.slots.len();
        self.cursor = self.cursor.wrapping_add(1);
        self.slots[idx] = ParticleSlot {
            active: true,
            ..slot_data
        };
    }

    /// Wave-10 (`M118`): Emits restrained, diegetic Northern Song particles into the zero-churn
    /// `1,440`-slot pool for ALL `14` [`SkuVfxClass`] archetypes (keeping HDR/counts calibrated so
    /// `blown_rgb245` stays `<= 0.15%` and 40 autonomous residents never starve combat pools).
    #[allow(clippy::too_many_lines)]
    pub fn burst_for_sku_vfx(
        &mut self,
        kind: SkuVfxClass,
        pos: Vec3,
        yaw_rad: f32,
        intensity_bps: u16,
    ) {
        let scale_mul = (f32::from(intensity_bps) / 8_500.0).clamp(0.65, 1.15);
        let fwd = Vec3::new(yaw_rad.cos(), 0.0, yaw_rad.sin());
        match kind {
            SkuVfxClass::HotSteamCurl => {
                for _ in 0..6 {
                    let a = self.range(0.0, TAU);
                    let rad = self.range(0.02, 0.14);
                    let slot = ParticleSlot {
                        kind: ParticleKind::DustSmoke,
                        pos: pos + Vec3::new(a.cos() * rad, self.range(0.02, 0.12), a.sin() * rad),
                        vel: Vec3::new(
                            a.cos() * self.range(0.04, 0.14),
                            self.range(0.32, 0.62) * scale_mul,
                            a.sin() * self.range(0.04, 0.14),
                        ),
                        gravity: 0.25,
                        drag: 0.94,
                        curl_amp: 0.55,
                        lifetime: self.range(0.65, 1.15),
                        size_start: Vec2::splat(self.range(0.08, 0.14) * scale_mul),
                        size_end: Vec2::splat(self.range(0.18, 0.28) * scale_mul),
                        spin: self.range(-1.4, 1.4),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::ChilledFrostVapor => {
                for _ in 0..5 {
                    let a = self.range(0.0, TAU);
                    let rad = self.range(0.03, 0.16);
                    let slot = ParticleSlot {
                        kind: ParticleKind::FrostMist,
                        pos: pos + Vec3::new(a.cos() * rad, self.range(0.02, 0.10), a.sin() * rad),
                        vel: Vec3::new(
                            a.cos() * self.range(0.08, 0.22),
                            self.range(-0.18, 0.08),
                            a.sin() * self.range(0.08, 0.22),
                        ),
                        gravity: -0.35,
                        drag: 0.92,
                        curl_amp: 0.45,
                        lifetime: self.range(0.55, 0.95),
                        size_start: Vec2::splat(self.range(0.09, 0.15) * scale_mul),
                        size_end: Vec2::splat(self.range(0.18, 0.26) * scale_mul),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
                for _ in 0..2 {
                    let a = self.range(0.0, TAU);
                    let slot = ParticleSlot {
                        kind: ParticleKind::FrostCrystal,
                        pos: pos + Vec3::new(a.cos() * 0.08, 0.06, a.sin() * 0.08),
                        vel: Vec3::new(a.cos() * 0.35, self.range(0.20, 0.55), a.sin() * 0.35),
                        gravity: -1.6,
                        drag: 0.95,
                        lifetime: self.range(0.35, 0.60),
                        size_start: Vec2::splat(0.065 * scale_mul),
                        size_end: Vec2::splat(0.02),
                        spin: self.range(-3.0, 3.0),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::HerbalJadeMist => {
                for i in 0..7 {
                    let a = self.range(0.0, TAU);
                    let rad = self.range(0.04, 0.20);
                    let slot = ParticleSlot {
                        kind: if i % 2 == 0 {
                            ParticleKind::JadePetal
                        } else {
                            ParticleKind::FrostMist
                        },
                        pos: pos + Vec3::new(a.cos() * rad, self.range(0.02, 0.16), a.sin() * rad),
                        vel: Vec3::new(
                            a.cos() * 0.12,
                            self.range(0.24, 0.52) * scale_mul,
                            a.sin() * 0.12,
                        ),
                        gravity: 0.18,
                        drag: 0.94,
                        swirl_center: Vec2::new(pos.x, pos.z),
                        swirl_omega: 1.8,
                        curl_amp: 0.45,
                        lifetime: self.range(0.65, 1.15),
                        size_start: Vec2::splat(self.range(0.07, 0.13) * scale_mul),
                        size_end: Vec2::splat(self.range(0.14, 0.22) * scale_mul),
                        spin: self.range(-2.2, 2.2),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::BathSteamCloud => {
                for i in 0..8 {
                    let a = self.range(0.0, TAU);
                    let rad = self.range(0.06, 0.28);
                    let slot = ParticleSlot {
                        kind: if i < 6 {
                            ParticleKind::DustSmoke
                        } else {
                            ParticleKind::JadePetal
                        },
                        pos: pos + Vec3::new(a.cos() * rad, self.range(-0.04, 0.14), a.sin() * rad),
                        vel: Vec3::new(
                            a.cos() * self.range(0.05, 0.16),
                            self.range(0.28, 0.58) * scale_mul,
                            a.sin() * self.range(0.05, 0.16),
                        ),
                        gravity: 0.28,
                        drag: 0.94,
                        curl_amp: 0.60,
                        lifetime: self.range(0.80, 1.35),
                        size_start: Vec2::splat(self.range(0.11, 0.18) * scale_mul),
                        size_end: Vec2::splat(self.range(0.24, 0.34) * scale_mul),
                        spin: self.range(-1.2, 1.2),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::IncenseSmokeRibbon => {
                for i in 0..7 {
                    let frac = i as f32 / 7.0;
                    let a = frac * TAU;
                    let slot = ParticleSlot {
                        kind: if i % 3 == 0 {
                            ParticleKind::InkSmoke
                        } else {
                            ParticleKind::DustSmoke
                        },
                        pos: pos + Vec3::new(a.cos() * 0.03, frac * 0.22, a.sin() * 0.03),
                        vel: Vec3::new(
                            a.cos() * 0.04,
                            self.range(0.36, 0.58) * scale_mul,
                            a.sin() * 0.04,
                        ),
                        gravity: 0.20,
                        drag: 0.95,
                        swirl_center: Vec2::new(pos.x, pos.z),
                        swirl_omega: 2.4,
                        curl_amp: 0.38,
                        lifetime: self.range(0.85, 1.45),
                        size_start: Vec2::splat(0.055 * scale_mul),
                        size_end: Vec2::splat(0.16 * scale_mul),
                        spin: self.range(-1.5, 1.5),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::WarmLampEmber => {
                for i in 0..5 {
                    let a = self.range(0.0, TAU);
                    let slot = ParticleSlot {
                        kind: if i == 0 {
                            ParticleKind::FlameTongue
                        } else {
                            ParticleKind::EmberSpark
                        },
                        pos: pos
                            + Vec3::new(a.cos() * 0.04, self.range(0.04, 0.14), a.sin() * 0.04),
                        vel: Vec3::new(a.cos() * 0.09, self.range(0.28, 0.55), a.sin() * 0.09),
                        gravity: 0.20,
                        drag: 0.94,
                        curl_amp: 0.40,
                        lifetime: self.range(0.45, 0.85),
                        size_start: Vec2::splat(self.range(0.045, 0.085) * scale_mul),
                        size_end: Vec2::splat(0.015),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::SilkPetalShimmer => {
                for i in 0..6 {
                    let a = self.range(0.0, TAU);
                    let rad = self.range(0.06, 0.24);
                    let slot = ParticleSlot {
                        kind: if i < 4 {
                            ParticleKind::BlossomPetal
                        } else {
                            ParticleKind::GoldFlare
                        },
                        pos: pos + Vec3::new(a.cos() * rad, self.range(-0.04, 0.22), a.sin() * rad),
                        vel: Vec3::new(a.cos() * 0.22, self.range(0.10, 0.34), a.sin() * 0.22),
                        gravity: -0.45,
                        drag: 0.92,
                        curl_amp: 0.55,
                        lifetime: self.range(0.65, 1.15),
                        size_start: Vec2::splat(self.range(0.065, 0.11) * scale_mul),
                        size_end: Vec2::splat(0.025),
                        spin: self.range(-3.6, 3.6),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::KilnForgeSparks => {
                for i in 0..9 {
                    let a = self.range(0.0, TAU);
                    let spd = self.range(1.1, 2.8) * scale_mul;
                    let slot = ParticleSlot {
                        kind: if i < 7 {
                            ParticleKind::EmberSpark
                        } else {
                            ParticleKind::FlameTongue
                        },
                        pos: pos + Vec3::new(a.cos() * 0.05, self.range(0.0, 0.10), a.sin() * 0.05),
                        vel: Vec3::new(a.cos() * spd, self.range(1.2, 2.8), a.sin() * spd)
                            + fwd * 0.45,
                        gravity: -9.5,
                        drag: 0.96,
                        restitution: 0.48,
                        lifetime: self.range(0.32, 0.68),
                        size_start: Vec2::new(self.range(0.09, 0.16), 0.032) * scale_mul,
                        size_end: Vec2::new(0.02, 0.01),
                        stretch_vel: true,
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::GoldCopperGlint => {
                for i in 0..6 {
                    let a = self.range(0.0, TAU);
                    let slot = ParticleSlot {
                        kind: if i % 2 == 0 {
                            ParticleKind::GoldFlare
                        } else {
                            ParticleKind::EmberSpark
                        },
                        pos: pos
                            + Vec3::new(a.cos() * 0.08, self.range(0.02, 0.14), a.sin() * 0.08),
                        vel: Vec3::new(
                            a.cos() * self.range(0.25, 0.65),
                            self.range(0.65, 1.35) * scale_mul,
                            a.sin() * self.range(0.25, 0.65),
                        ),
                        gravity: -3.2,
                        drag: 0.94,
                        lifetime: self.range(0.38, 0.72),
                        size_start: Vec2::splat(self.range(0.065, 0.11) * scale_mul),
                        size_end: Vec2::splat(0.018),
                        spin: self.range(-4.0, 4.0),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::InkWashMotes => {
                for i in 0..7 {
                    let a = self.range(0.0, TAU);
                    let rad = self.range(0.04, 0.22);
                    let slot = ParticleSlot {
                        kind: if i < 5 {
                            ParticleKind::InkSmoke
                        } else {
                            ParticleKind::AzureDragonScale
                        },
                        pos: pos + Vec3::new(a.cos() * rad, self.range(0.02, 0.18), a.sin() * rad),
                        vel: Vec3::new(a.cos() * 0.18, self.range(0.18, 0.45), a.sin() * 0.18),
                        gravity: 0.08,
                        drag: 0.93,
                        swirl_center: Vec2::new(pos.x, pos.z),
                        swirl_omega: 1.6,
                        curl_amp: 0.50,
                        lifetime: self.range(0.65, 1.15),
                        size_start: Vec2::splat(self.range(0.07, 0.13) * scale_mul),
                        size_end: Vec2::splat(self.range(0.14, 0.22) * scale_mul),
                        spin: self.range(-2.0, 2.0),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::AcousticInkRipple => {
                for i in 0..8 {
                    let a = (i as f32 / 8.0) * TAU;
                    let slot = ParticleSlot {
                        kind: if i % 2 == 0 {
                            ParticleKind::InkSmoke
                        } else {
                            ParticleKind::JadePetal
                        },
                        pos: pos + Vec3::new(a.cos() * 0.12, 0.04, a.sin() * 0.12),
                        vel: Vec3::new(a.cos() * 0.65, 0.12, a.sin() * 0.65) * scale_mul,
                        gravity: 0.0,
                        drag: 0.91,
                        lifetime: self.range(0.55, 0.95),
                        size_start: Vec2::splat(0.085 * scale_mul),
                        size_end: Vec2::splat(0.17 * scale_mul),
                        roll: a,
                        ground_flat: true,
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::WaterSplashDroplets => {
                for i in 0..8 {
                    let a = self.range(0.0, TAU);
                    let spd = self.range(0.55, 1.45) * scale_mul;
                    let slot = ParticleSlot {
                        kind: if i < 5 {
                            ParticleKind::FrostMist
                        } else {
                            ParticleKind::FrostCrystal
                        },
                        pos: pos + Vec3::new(a.cos() * 0.06, 0.02, a.sin() * 0.06),
                        vel: Vec3::new(a.cos() * spd, self.range(0.95, 2.1), a.sin() * spd),
                        gravity: -8.8,
                        drag: 0.95,
                        restitution: 0.20,
                        lifetime: self.range(0.32, 0.62),
                        size_start: Vec2::splat(self.range(0.055, 0.095) * scale_mul),
                        size_end: Vec2::splat(0.018),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::PaperLeafFlutter => {
                for i in 0..6 {
                    let a = self.range(0.0, TAU);
                    let rad = self.range(0.05, 0.22);
                    let slot = ParticleSlot {
                        kind: if i % 2 == 0 {
                            ParticleKind::JadePetal
                        } else {
                            ParticleKind::BlossomPetal
                        },
                        pos: pos + Vec3::new(a.cos() * rad, self.range(0.04, 0.22), a.sin() * rad),
                        vel: Vec3::new(a.cos() * 0.30, self.range(0.16, 0.42), a.sin() * 0.30),
                        gravity: -0.75,
                        drag: 0.90,
                        curl_amp: 0.70,
                        lifetime: self.range(0.70, 1.20),
                        size_start: Vec2::splat(self.range(0.065, 0.105) * scale_mul),
                        size_end: Vec2::splat(0.035),
                        spin: self.range(-4.5, 4.5),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SkuVfxClass::FlourDustPuff => {
                for _ in 0..7 {
                    let a = self.range(0.0, TAU);
                    let spd = self.range(0.35, 0.85) * scale_mul;
                    let slot = ParticleSlot {
                        kind: ParticleKind::DustSmoke,
                        pos: pos + Vec3::new(a.cos() * 0.06, self.range(0.0, 0.08), a.sin() * 0.06),
                        vel: Vec3::new(a.cos() * spd, self.range(0.12, 0.36), a.sin() * spd),
                        gravity: -0.35,
                        drag: 0.88,
                        curl_amp: 0.35,
                        lifetime: self.range(0.55, 1.00),
                        size_start: Vec2::splat(self.range(0.09, 0.14) * scale_mul),
                        size_end: Vec2::splat(self.range(0.20, 0.30) * scale_mul),
                        spin: self.range(-1.8, 1.8),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
        }
    }

    /// Emits restrained, grounded sole dust puffs (`Dirt`/`Stone` sprint, hard plant, or
    /// `PivotScuff`) and subtle wet water ripples/micro-droplets (`Water` or rain-slicked `Stone`)
    /// strictly at `ev.world_pos` using the zero-churn particle pool (`W15-6A`, NOT horse
    /// `HoofDustPuff`). Returns the number of pool slots activated.
    pub fn emit_locomotion_step(&mut self, ev: &LocomotionStepEvent, is_rain_wet: bool) -> usize {
        if !ev.world_pos.is_finite() {
            return 0;
        }
        let decision = classify_locomotion_step_vfx(ev, is_rain_wet);
        let mut emitted = 0usize;

        if decision.emit_dust {
            let count = match ev.kind {
                StepEventKind::PivotScuff => 4,
                StepEventKind::HeelStrike if decision.intensity >= 0.72 => 4,
                StepEventKind::HeelStrike => 3,
                StepEventKind::ToeOff => 2,
            };
            let spread = 0.07 + 0.06 * decision.intensity;
            let spd_base = 0.34 + 0.56 * decision.intensity;
            for _ in 0..count {
                let a = self.range(0.0, TAU);
                let r = self.range(0.02, spread);
                let sz0 = self.range(0.095, 0.145) * (0.85 + 0.30 * decision.intensity);
                let sz1 = self.range(0.24, 0.38) * (0.85 + 0.35 * decision.intensity);
                let slot = ParticleSlot {
                    kind: ParticleKind::DustSmoke,
                    pos: ev.world_pos
                        + Vec3::new(a.cos() * r, self.range(0.025, 0.075), a.sin() * r),
                    vel: Vec3::new(
                        a.cos() * spd_base * self.range(0.65, 1.15),
                        self.range(0.16, 0.42) * (0.75 + 0.35 * decision.intensity),
                        a.sin() * spd_base * self.range(0.65, 1.15),
                    ),
                    gravity: -0.45,
                    drag: 0.90,
                    restitution: 0.05,
                    source_floor: Some(ev.world_pos.y + 0.02),
                    lifetime: self.range(0.28, 0.44),
                    size_start: Vec2::splat(sz0),
                    size_end: Vec2::splat(sz1),
                    spin: self.range(-1.8, 1.8),
                    roll: self.range(0.0, TAU),
                    ground_flat: false,
                    ..Default::default()
                };
                self.emit(slot);
                emitted += 1;
            }
        }

        if decision.emit_ripple {
            // Restrained ground-flat expanding mist ripple strictly anchored to the sole contact point.
            let ripple_cards = if ev.surface == FootSurface::Water
                && matches!(
                    ev.kind,
                    StepEventKind::HeelStrike | StepEventKind::PivotScuff
                ) {
                2
            } else {
                1
            };
            for k in 0..ripple_cards {
                let sz0 = 0.14 + k as f32 * 0.04;
                let sz1 = 0.36 + 0.20 * decision.intensity + k as f32 * 0.08;
                let slot = ParticleSlot {
                    kind: ParticleKind::FrostMist,
                    pos: Vec3::new(
                        ev.world_pos.x,
                        ev.world_pos.y + 0.018 + k as f32 * 0.002,
                        ev.world_pos.z,
                    ),
                    vel: Vec3::ZERO,
                    gravity: 0.0,
                    drag: 0.98,
                    source_floor: Some(ev.world_pos.y + 0.015),
                    lifetime: self.range(0.40, 0.56),
                    size_start: Vec2::splat(sz0),
                    size_end: Vec2::splat(sz1),
                    spin: self.range(-0.4, 0.4),
                    roll: self.range(0.0, TAU),
                    ground_flat: true,
                    ..Default::default()
                };
                self.emit(slot);
                emitted += 1;
            }
            // Delicate fine water droplets on Water surfaces or forceful rain-slicked Stone steps.
            let droplet_count = if ev.surface == FootSurface::Water {
                match ev.kind {
                    StepEventKind::HeelStrike => 4,
                    StepEventKind::PivotScuff => 4,
                    StepEventKind::ToeOff => 2,
                }
            } else if decision.intensity >= 0.50 {
                2
            } else {
                0
            };
            for _ in 0..droplet_count {
                let a = self.range(0.0, TAU);
                let out_v = self.range(0.45, 1.15) * (0.75 + 0.40 * decision.intensity);
                let slot = ParticleSlot {
                    kind: ParticleKind::AzureDragonScale,
                    pos: ev.world_pos + Vec3::new(a.cos() * 0.05, 0.035, a.sin() * 0.05),
                    vel: Vec3::new(
                        a.cos() * out_v,
                        self.range(0.55, 1.25) * (0.70 + 0.45 * decision.intensity),
                        a.sin() * out_v,
                    ),
                    gravity: -7.8,
                    drag: 0.95,
                    restitution: 0.12,
                    source_floor: Some(ev.world_pos.y + 0.012),
                    lifetime: self.range(0.20, 0.34),
                    size_start: Vec2::new(0.065, 0.038),
                    size_end: Vec2::new(0.028, 0.018),
                    spin: self.range(-4.0, 4.0),
                    roll: self.range(0.0, TAU),
                    stretch_vel: true,
                    ground_flat: false,
                    ..Default::default()
                };
                self.emit(slot);
                emitted += 1;
            }
        }

        emitted
    }

    /// Emits grounded sole dust puffs & puddle ripples for a frame's batch of [`LocomotionStepEvent`]s.
    pub fn emit_locomotion_steps(
        &mut self,
        sim: &jianghu_sim::SimWorld,
        events: &[LocomotionStepEvent],
    ) -> usize {
        let is_rain_wet = SoleRipplePool::is_rain_wet_surface(sim);
        let mut total = 0usize;
        for ev in events {
            total += self.emit_locomotion_step(ev, is_rain_wet);
        }
        total
    }

    /// Number of currently active particle slots (useful for telemetry & unit tests).
    #[cfg(test)]
    pub fn active_count(&self) -> usize {
        self.slots.iter().filter(|s| s.active).count()
    }

    #[cfg(test)]
    pub fn headless_default() -> Self {
        Self {
            slots: vec![ParticleSlot::default(); MAX_PARTICLES],
            cursor: 0,
            seed: Self::START_SEED,
            last_loco_vfx_frame_seq: 0,
            last_battle_cue_seq: 0,
            materials: std::array::from_fn(|_| Handle::default()),
        }
    }

    /// Wave-16 (`W16-6`): Emits restrained, velocity-stretched forged-steel spark needles and
    /// compact ground dust motes from read-only `SimWorld::battle_cues` inside the zero-churn
    /// pre-allocated particle ring (zero entity spawn/despawn, zero pink/magenta tints).
    pub fn emit_battle_cues(&mut self, sim: &jianghu_sim::SimWorld) -> usize {
        let latest = sim.battle_cues.latest_seq();
        if latest < self.last_battle_cue_seq {
            self.last_battle_cue_seq = 0;
        }
        let mut emitted = 0usize;
        for ev in sim.battle_cues.events_since(self.last_battle_cue_seq) {
            self.last_battle_cue_seq = self.last_battle_cue_seq.max(ev.seq);
            emitted += self.emit_single_battle_cue(ev);
        }
        self.last_battle_cue_seq = self.last_battle_cue_seq.max(latest);
        emitted
    }

    fn emit_single_battle_cue(&mut self, ev: BattleCueEvent) -> usize {
        let pos = Vec3::new(m(ev.x_mm), m(ev.y_mm), m(ev.z_mm));
        let yaw = -(f32::from(ev.yaw_u16) / 65_536.0) * TAU;
        let fwd = Vec3::new(yaw.cos(), 0.0, -yaw.sin()).normalize_or(Vec3::X);
        match ev.kind {
            BattleCueKind::ParryDeflect => {
                let origin = pos + fwd * 0.45 + Vec3::Y * 1.10;
                for i in 0..5 {
                    let ang = self.range(0.0, TAU);
                    let spd = self.range(3.6, 6.8);
                    let slot = ParticleSlot {
                        kind: if i % 2 == 0 {
                            ParticleKind::WhiteHotCoreSpark
                        } else {
                            ParticleKind::GoldFlare
                        },
                        pos: origin,
                        vel: Vec3::new(ang.cos() * spd, self.range(1.6, 4.2), ang.sin() * spd),
                        gravity: -8.5,
                        drag: 0.94,
                        source_floor: Some(pos.y + 0.06),
                        lifetime: self.range(0.18, 0.34),
                        size_start: Vec2::new(0.24, 0.03),
                        size_end: Vec2::new(0.08, 0.012),
                        stretch_vel: true,
                        ..Default::default()
                    };
                    self.emit(slot);
                }
                5
            }
            BattleCueKind::BladeHitImpact => {
                let origin = pos + Vec3::Y * 1.02;
                let spark_kind = match ev.weapon {
                    WeaponFamily::Dadao | WeaponFamily::Unarmed => ParticleKind::EmberSpark,
                    WeaponFamily::Tieshan => ParticleKind::JadeSlashSpark,
                    _ => ParticleKind::GoldFlare,
                };
                for _ in 0..4 {
                    let ang = self.range(0.0, TAU);
                    let spd = self.range(2.8, 5.4);
                    let slot = ParticleSlot {
                        kind: spark_kind,
                        pos: origin,
                        vel: Vec3::new(ang.cos() * spd, self.range(1.1, 3.2), ang.sin() * spd),
                        gravity: -7.8,
                        drag: 0.94,
                        source_floor: Some(pos.y + 0.06),
                        lifetime: self.range(0.16, 0.30),
                        size_start: Vec2::new(0.20, 0.026),
                        size_end: Vec2::new(0.07, 0.010),
                        stretch_vel: true,
                        ..Default::default()
                    };
                    self.emit(slot);
                }
                4
            }
            BattleCueKind::EvadeLaunch | BattleCueKind::EvadeBrake => {
                for _ in 0..3 {
                    let ang = self.range(0.0, TAU);
                    let rad = self.range(0.06, 0.22);
                    let slot = ParticleSlot {
                        kind: ParticleKind::DustSmoke,
                        pos: Vec3::new(
                            pos.x + ang.cos() * rad,
                            pos.y + 0.08,
                            pos.z + ang.sin() * rad,
                        ),
                        vel: Vec3::new(ang.cos() * 0.45, self.range(0.22, 0.50), ang.sin() * 0.45),
                        gravity: -0.35,
                        drag: 0.91,
                        source_floor: Some(pos.y + 0.05),
                        lifetime: self.range(0.32, 0.52),
                        size_start: Vec2::splat(self.range(0.12, 0.18)),
                        size_end: Vec2::splat(self.range(0.28, 0.42)),
                        spin: self.range(-1.6, 1.6),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
                3
            }
            _ => 0,
        }
    }

    /// Dispatches rich multi-layer particle bursts matched to each `SimVfxKind` + M35 hyperbolic
    /// mythological fine-scale curl-noise & bouncing micro-spark radiance bursts!
    /// When `sota_physical` is true (`combat_physics_v2_enabled`), replaces oversized 4-point RPG
    /// starbursts with razor-thin velocity-aligned forged-steel sparks, hot cinder flecks, and fine
    /// water/ink droplets matching `@HKRealTimeVFX` & `@LongmireLocomotion`.
    #[allow(clippy::too_many_lines)]
    pub fn burst_for_vfx(
        &mut self,
        kind: SimVfxKind,
        pos: Vec3,
        yaw_rad: f32,
        r: f32,
        stage: u8,
        sota_physical: bool,
    ) {
        if sota_physical && kind != SimVfxKind::GuqinResonance {
            // Crisp physical forged-steel sparks (`0.18 m x 0.014 m`), fine hot cinders & ink-water droplets
            let n_steel = match kind {
                SimVfxKind::BladeArcWave
                | SimVfxKind::WhirlwindVortex
                | SimVfxKind::DeflectRing
                | SimVfxKind::SeeThroughCounterFlash
                | SimVfxKind::HitSpark => 18usize,
                SimVfxKind::FireMeteorLotus
                | SimVfxKind::MagmaCalderaUltimate
                | SimVfxKind::ThunderSkyBolt
                | SimVfxKind::StormJudgementUltimate => 22usize,
                _ => 10usize,
            };
            let is_water_slash = matches!(
                kind,
                SimVfxKind::BladeArcWave
                    | SimVfxKind::WhirlwindVortex
                    | SimVfxKind::LiumaiWaveCast
                    | SimVfxKind::SwordRainUltimate
                    | SimVfxKind::LingboMirageRing
                    | SimVfxKind::QinggongLeapRing
            );
            let is_fire = matches!(
                kind,
                SimVfxKind::FireMeteorLotus
                    | SimVfxKind::MagmaCalderaUltimate
                    | SimVfxKind::MeltReactionBurst
                    | SimVfxKind::FeilongOrbitBurst
            );
            for i in 0..n_steel {
                let a = yaw_rad + self.range(-1.55, 1.55);
                let spd = self.range(5.8, 13.4) * (0.88 + f32::from(stage) * 0.12);
                let dir = Vec3::new(a.cos(), 0.0, -a.sin());
                let tang = Vec3::new(-dir.z, 0.0, dir.x);
                let p = pos
                    + dir * self.range(0.18, r.min(1.35) * 0.78)
                    + Vec3::Y * self.range(0.45, 1.25);
                let spark_kind = if is_fire && i % 2 == 0 {
                    ParticleKind::EmberSpark
                } else if i % 3 == 0 {
                    ParticleKind::GoldFlare
                } else {
                    ParticleKind::WhiteHotCoreSpark
                };
                let slot = ParticleSlot {
                    kind: spark_kind,
                    pos: p,
                    vel: tang * (spd * 0.65) + dir * (spd * 0.45) + Vec3::Y * self.range(1.2, 5.2),
                    gravity: -14.2,
                    drag: 0.955,
                    curl_amp: 0.85,
                    restitution: 0.54,
                    lifetime: self.range(0.24, 0.56),
                    size_start: if spark_kind == ParticleKind::GoldFlare
                        || spark_kind == ParticleKind::EmberSpark
                    {
                        Vec2::new(self.range(0.16, 0.21), self.range(0.010, 0.013))
                    } else {
                        Vec2::new(self.range(0.15, 0.21), self.range(0.011, 0.015))
                    },
                    size_end: Vec2::new(0.045, 0.005),
                    stretch_vel: true,
                    ..Default::default()
                };
                self.emit(slot);
            }
            if is_water_slash {
                // Fine physical ink-water spray droplets whipped off the curling water wave crest
                for i in 0..16 {
                    let a = yaw_rad + self.range(-1.45, 1.45);
                    let dist = r.min(1.55) * self.range(0.35, 0.96);
                    let dir = Vec3::new(a.cos(), 0.0, -a.sin());
                    let tang = Vec3::new(-dir.z, 0.0, dir.x);
                    let slot = ParticleSlot {
                        kind: if i % 3 == 0 {
                            ParticleKind::AzureDragonScale
                        } else {
                            ParticleKind::JadeSlashSpark
                        },
                        pos: pos + dir * dist + Vec3::Y * self.range(0.42, 1.32),
                        vel: tang * self.range(4.2, 8.8)
                            + dir * self.range(1.4, 3.8)
                            + Vec3::Y * self.range(0.8, 3.2),
                        gravity: -10.4,
                        drag: 0.93,
                        lifetime: self.range(0.22, 0.48),
                        size_start: Vec2::new(self.range(0.055, 0.115), self.range(0.012, 0.022)),
                        size_end: Vec2::new(0.022, 0.008),
                        stretch_vel: true,
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            } else if is_fire {
                // Fine drifting charcoal cinder flecks rising briefly above fiery impacts
                for _ in 0..14 {
                    let a = self.range(0.0, TAU);
                    let rad = self.range(0.12, r.min(1.45) * 0.68);
                    let slot = ParticleSlot {
                        kind: ParticleKind::EmberSpark,
                        pos: pos + Vec3::new(a.cos() * rad, self.range(0.22, 0.95), a.sin() * rad),
                        vel: Vec3::new(
                            a.cos() * self.range(0.8, 2.8),
                            self.range(1.4, 4.2),
                            a.sin() * self.range(0.8, 2.8),
                        ),
                        gravity: -2.4,
                        drag: 0.94,
                        curl_amp: 1.6,
                        lifetime: self.range(0.35, 0.72),
                        size_start: Vec2::new(self.range(0.11, 0.16), self.range(0.009, 0.012)),
                        size_end: Vec2::new(0.042, 0.005),
                        stretch_vel: true,
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            return;
        }
        if let Some(myth) = crate::wuxia_mythos::manifestation_for_vfx(kind) {
            // 1. Dazzling pinpoint bouncing white-hot core micro-sparks (high restitution ricochet!)
            for _ in 0..myth.fine_sparks {
                let a = self.range(0.0, TAU);
                let spd = self.range(4.2, 14.8) * (0.85 + f32::from(stage) * 0.16);
                let elev = self.range(1.6, 8.8);
                let p = pos
                    + Vec3::new(
                        a.cos() * self.range(0.05, r * 0.45),
                        self.range(0.05, 0.85),
                        -a.sin() * self.range(0.05, r * 0.45),
                    );
                let slot = ParticleSlot {
                    kind: ParticleKind::WhiteHotCoreSpark,
                    pos: p,
                    vel: Vec3::new(a.cos() * spd, elev, -a.sin() * spd),
                    gravity: -14.5,
                    drag: 0.965,
                    curl_amp: 1.4,
                    restitution: 0.58,
                    lifetime: self.range(0.42, 0.98),
                    size_start: Vec2::new(self.range(0.24, 0.48), self.range(0.045, 0.085)),
                    size_end: Vec2::new(0.05, 0.015),
                    stretch_vel: true,
                    ..Default::default()
                };
                self.emit(slot);
            }
            // 2. Buoyant curl-turbulence mythic dragon scales / phoenix plumes orbiting upward!
            let mote_kind = match kind {
                SimVfxKind::FireMeteorLotus
                | SimVfxKind::MagmaCalderaUltimate
                | SimVfxKind::MeltReactionBurst
                | SimVfxKind::ZhongchongBazooka => ParticleKind::CrimsonPhoenixPlume,
                SimVfxKind::ThunderSkyBolt
                | SimVfxKind::StormJudgementUltimate
                | SimVfxKind::StarChartMythicArray
                | SimVfxKind::SubstanceReactionBurst => ParticleKind::StarlightRuneMote,
                _ => ParticleKind::AzureDragonScale,
            };
            for _ in 0..myth.scale_or_plume_motes {
                let a = self.range(0.0, TAU);
                let rad = self.range(0.22, r * 0.92);
                let sign = if self.rand01() > 0.5 { 1.0 } else { -1.0 };
                let slot = ParticleSlot {
                    kind: mote_kind,
                    pos: pos + Vec3::new(a.cos() * rad, self.range(0.10, 1.35), -a.sin() * rad),
                    vel: Vec3::new(
                        a.cos() * self.range(0.6, 2.8),
                        self.range(1.8, 5.4),
                        -a.sin() * self.range(0.6, 2.8),
                    ),
                    gravity: 0.45, // Warm buoyant thermal lift!
                    drag: 0.945,
                    swirl_center: Vec2::new(pos.x, pos.z),
                    swirl_omega: self.range(2.2, 5.2) * sign,
                    curl_amp: 2.8,
                    restitution: 0.30,
                    lifetime: self.range(0.75, 1.55),
                    size_start: Vec2::new(self.range(0.18, 0.34), self.range(0.10, 0.20)),
                    size_end: Vec2::new(0.03, 0.02),
                    spin: self.range(-7.5, 7.5),
                    roll: self.range(0.0, TAU),
                    ..Default::default()
                };
                self.emit(slot);
            }
            // 3. Celestial radiant starburst rune glimmers anchoring dramatic silhouette contrast
            for _ in 0..myth.rune_flares {
                let a = self.range(0.0, TAU);
                let rad = self.range(0.35, r * 0.85);
                let slot = ParticleSlot {
                    kind: ParticleKind::GoldFlare,
                    pos: pos + Vec3::new(a.cos() * rad, self.range(0.25, 2.4), -a.sin() * rad),
                    vel: Vec3::new(0.0, self.range(0.8, 2.2), 0.0),
                    gravity: 0.0,
                    drag: 0.97,
                    swirl_center: Vec2::new(pos.x, pos.z),
                    swirl_omega: 1.8,
                    curl_amp: 1.1,
                    lifetime: self.range(0.45, 0.92),
                    size_start: Vec2::splat(self.range(0.32, 0.62)),
                    size_end: Vec2::splat(0.04),
                    spin: self.range(-4.0, 4.0),
                    roll: self.range(0.0, TAU),
                    ..Default::default()
                };
                self.emit(slot);
            }
        }
        let mult = 1.0 + f32::from(stage) * 0.25;
        let fwd = Vec3::new(yaw_rad.cos(), 0.0, -yaw_rad.sin());
        let right = Vec3::new(-fwd.z, 0.0, fwd.x);
        match kind {
            SimVfxKind::BladeArcWave => {
                // Dark ink trail puffs + high-speed stretched emerald-jade tangent needles + fluttering leaves
                for _ in 0..16 {
                    let a = yaw_rad + self.range(-1.25, 1.25);
                    let dist = r * self.range(0.45, 1.04);
                    let dir = Vec3::new(a.cos(), 0.0, -a.sin());
                    let tang = Vec3::new(-dir.z, 0.0, dir.x);
                    let p = pos + dir * dist + Vec3::Y * self.range(-0.18, 0.42);
                    let vel = tang * self.range(7.0, 14.5)
                        + dir * self.range(2.2, 5.8)
                        + Vec3::Y * self.range(0.6, 2.8);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::JadeSlashSpark,
                            pos: p,
                            vel,
                            gravity: -2.4,
                            drag: 0.90,
                            lifetime: self.range(0.24, 0.44),
                            size_start: Vec2::new(self.range(0.72, 1.38), self.range(0.14, 0.24)),
                            size_end: Vec2::new(0.18, 0.03),
                            stretch_vel: true,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..14 {
                    let a = yaw_rad + self.range(-1.15, 1.15);
                    let dist = r * self.range(0.50, 1.08);
                    let dir = Vec3::new(a.cos(), 0.0, -a.sin());
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::JadePetal,
                            pos: pos + dir * dist + Vec3::Y * self.range(-0.1, 0.6),
                            vel: dir * self.range(2.4, 6.2) + Vec3::Y * self.range(1.4, 3.8),
                            gravity: -2.8,
                            drag: 0.94,
                            lifetime: self.range(0.48, 0.88),
                            size_start: Vec2::new(self.range(0.28, 0.46), self.range(0.12, 0.19)),
                            size_end: Vec2::new(0.10, 0.05),
                            spin: self.range(-9.0, 9.0),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..10 {
                    let a = yaw_rad + self.range(-1.1, 1.1);
                    let dist = r * self.range(0.38, 0.96);
                    let dir = Vec3::new(a.cos(), 0.0, -a.sin());
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::InkSmoke,
                            pos: pos + dir * dist + Vec3::Y * self.range(-0.35, 0.20),
                            vel: dir * self.range(1.2, 3.4) + Vec3::Y * self.range(0.5, 1.4),
                            drag: 0.91,
                            lifetime: self.range(0.32, 0.56),
                            size_start: Vec2::splat(self.range(0.65, 1.15)),
                            size_end: Vec2::splat(self.range(1.45, 2.25)),
                            spin: self.range(-2.6, 2.6),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::WhirlwindVortex => {
                // Orbiting swirling sumi-ink smoke ribbon + tangential jade/gold sparks + drifting bamboo petals
                let count = (28.0 * mult) as usize;
                for i in 0..count {
                    let a = (i as f32 / count as f32) * TAU + self.range(-0.14, 0.14);
                    let rad = r * self.range(0.52, 1.06);
                    let dir = Vec3::new(a.cos(), 0.0, a.sin());
                    let tang = Vec3::new(-dir.z, 0.0, dir.x);
                    {
                        let slot = ParticleSlot {
                            kind: if i % 4 == 0 {
                                ParticleKind::GoldFlare
                            } else {
                                ParticleKind::JadeSlashSpark
                            },
                            pos: pos + dir * rad + Vec3::Y * self.range(-0.25, 0.95),
                            vel: tang * self.range(6.8, 12.6)
                                + dir * self.range(1.6, 4.2)
                                + Vec3::Y * self.range(0.9, 3.2),
                            gravity: -1.8,
                            drag: 0.92,
                            swirl_center: Vec2::new(pos.x, pos.z),
                            swirl_omega: 6.4,
                            lifetime: self.range(0.34, 0.62),
                            size_start: if i % 4 == 0 {
                                Vec2::splat(self.range(0.34, 0.58))
                            } else {
                                Vec2::new(self.range(0.68, 1.28), self.range(0.13, 0.22))
                            },
                            size_end: Vec2::splat(0.06),
                            stretch_vel: i % 4 != 0,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..20 {
                    let a = self.range(0.0, TAU);
                    let rad = r * self.range(0.36, 1.02);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::JadePetal,
                            pos: pos
                                + Vec3::new(a.cos() * rad, self.range(-0.1, 1.1), a.sin() * rad),
                            vel: Vec3::new(a.cos() * 2.6, self.range(1.8, 4.8), a.sin() * 2.6),
                            gravity: -2.4,
                            drag: 0.95,
                            swirl_center: Vec2::new(pos.x, pos.z),
                            swirl_omega: 5.2,
                            lifetime: self.range(0.56, 1.05),
                            size_start: Vec2::new(self.range(0.28, 0.48), self.range(0.12, 0.20)),
                            size_end: Vec2::new(0.09, 0.04),
                            spin: self.range(-10.0, 10.0),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..16 {
                    let a = self.range(0.0, TAU);
                    let rad = r * self.range(0.42, 0.95);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::InkSmoke,
                            pos: pos
                                + Vec3::new(a.cos() * rad, self.range(-0.45, 0.35), a.sin() * rad),
                            vel: Vec3::new(a.cos() * 2.1, self.range(0.5, 1.7), a.sin() * 2.1),
                            drag: 0.91,
                            swirl_center: Vec2::new(pos.x, pos.z),
                            swirl_omega: 4.0,
                            lifetime: self.range(0.38, 0.68),
                            size_start: Vec2::splat(self.range(0.78, 1.32)),
                            size_end: Vec2::splat(self.range(1.65, 2.55)),
                            spin: self.range(-3.0, 3.0),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::FireMeteorLotus | SimVfxKind::MagmaCalderaUltimate => {
                // Restrained billowing soot + ember storm complementing 6-way optical-flow `WuxiaPyro6WayMaterial`
                // (prevents redundant billboard overdraw & keeps `max_blown_rgb245_pct <= 1.2%`)
                let big = kind == SimVfxKind::MagmaCalderaUltimate;
                let n_smoke = if big { 10 } else { 6 };
                let n_flame = if big { 10 } else { 6 };
                let n_ember = if big { 38 } else { 24 };
                for _ in 0..n_smoke {
                    let a = self.range(0.0, TAU);
                    let rad = r * self.range(0.22, 0.92);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::InkSmoke,
                            pos: pos
                                + Vec3::new(a.cos() * rad, self.range(0.18, 0.9), a.sin() * rad),
                            vel: Vec3::new(
                                a.cos() * self.range(1.8, 4.6),
                                self.range(1.4, 3.6),
                                a.sin() * self.range(1.8, 4.6),
                            ),
                            drag: 0.92,
                            lifetime: self.range(0.52, 0.95),
                            size_start: Vec2::splat(self.range(1.05, 1.75)),
                            size_end: Vec2::splat(self.range(2.2, 3.5)),
                            spin: self.range(-2.2, 2.2),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..n_flame {
                    let a = self.range(0.0, TAU);
                    let rad = r * self.range(0.06, 0.72);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::FlameTongue,
                            pos: pos
                                + Vec3::new(a.cos() * rad, self.range(0.25, 0.95), a.sin() * rad),
                            vel: Vec3::new(
                                a.cos() * self.range(1.2, 3.8),
                                self.range(2.6, 6.2),
                                a.sin() * self.range(1.2, 3.8),
                            ),
                            drag: 0.91,
                            lifetime: self.range(0.32, 0.62),
                            size_start: Vec2::new(self.range(1.15, 1.95), self.range(1.55, 2.75)),
                            size_end: Vec2::new(self.range(1.65, 2.55), self.range(2.4, 3.8)),
                            roll: self.range(-0.35, 0.35),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..n_ember {
                    let a = self.range(0.0, TAU);
                    let spd = self.range(4.2, if big { 14.5 } else { 11.2 });
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::EmberSpark,
                            pos: pos
                                + Vec3::new(
                                    a.cos() * self.range(0.1, r * 0.5),
                                    self.range(0.3, 1.2),
                                    a.sin() * self.range(0.1, r * 0.5),
                                ),
                            vel: Vec3::new(a.cos() * spd, self.range(4.2, 11.4), a.sin() * spd),
                            gravity: -8.6,
                            drag: 0.94,
                            lifetime: self.range(0.36, 0.86),
                            size_start: Vec2::new(self.range(0.55, 1.18), self.range(0.12, 0.22)),
                            size_end: Vec2::new(0.14, 0.03),
                            stretch_vel: true,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::FrostSpikeFan => {
                // Restrained ice vapor + tumbling crystal shards complementing 6-way `frost_vapor_6way`
                for _ in 0..8 {
                    let a = yaw_rad + self.range(-0.82, 0.82);
                    let dist = r * self.range(0.18, 0.98);
                    let dir = Vec3::new(a.cos(), 0.0, -a.sin());
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::FrostMist,
                            pos: pos + dir * dist + Vec3::Y * self.range(0.20, 0.78),
                            vel: dir * self.range(2.2, 5.2) + Vec3::Y * self.range(0.4, 1.8),
                            drag: 0.91,
                            lifetime: self.range(0.48, 0.88),
                            size_start: Vec2::splat(self.range(0.95, 1.65)),
                            size_end: Vec2::splat(self.range(2.05, 3.10)),
                            spin: self.range(-2.4, 2.4),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..28 {
                    let a = yaw_rad + self.range(-0.85, 0.85);
                    let dist = r * self.range(0.16, 0.96);
                    let dir = Vec3::new(a.cos(), 0.0, -a.sin());
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::FrostCrystal,
                            pos: pos + dir * dist + Vec3::Y * self.range(0.35, 1.35),
                            vel: dir * self.range(3.2, 8.2) + Vec3::Y * self.range(3.0, 7.6),
                            gravity: -10.5,
                            drag: 0.95,
                            lifetime: self.range(0.38, 0.76),
                            size_start: Vec2::new(self.range(0.28, 0.56), self.range(0.48, 0.94)),
                            size_end: Vec2::splat(0.08),
                            spin: self.range(-7.5, 7.5),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..16 {
                    let a = yaw_rad + self.range(-0.80, 0.80);
                    let dir = Vec3::new(a.cos(), 0.0, -a.sin());
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::SwordRainStreak,
                            pos: pos
                                + dir * self.range(0.5, r * 0.85)
                                + Vec3::Y * self.range(0.4, 1.6),
                            vel: dir * self.range(7.0, 14.0) + Vec3::Y * self.range(1.2, 4.4),
                            drag: 0.89,
                            lifetime: self.range(0.22, 0.42),
                            size_start: Vec2::new(self.range(0.65, 1.25), 0.14),
                            size_end: Vec2::new(0.16, 0.03),
                            stretch_vel: true,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::ThunderSkyBolt | SimVfxKind::StormJudgementUltimate => {
                // Dark shockwave crater smoke + crackling blue-violet shooting arcs + bright flare cores
                let big = kind == SimVfxKind::StormJudgementUltimate;
                for _ in 0..if big { 24 } else { 15 } {
                    let a = self.range(0.0, TAU);
                    let rad = r * self.range(0.20, 0.88);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::InkSmoke,
                            pos: pos + Vec3::new(a.cos() * rad, 0.32, a.sin() * rad),
                            vel: Vec3::new(
                                a.cos() * self.range(3.2, 7.6),
                                self.range(0.8, 2.6),
                                a.sin() * self.range(3.2, 7.6),
                            ),
                            drag: 0.89,
                            lifetime: self.range(0.42, 0.78),
                            size_start: Vec2::splat(self.range(0.95, 1.55)),
                            size_end: Vec2::splat(self.range(2.1, 3.2)),
                            spin: self.range(-3.5, 3.5),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..if big { 46 } else { 32 } {
                    let a = self.range(0.0, TAU);
                    let spd = self.range(6.2, 15.8);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::VioletSpark,
                            pos: pos
                                + Vec3::new(
                                    a.cos() * self.range(0.1, r * 0.45),
                                    self.range(0.4, 5.2),
                                    a.sin() * self.range(0.1, r * 0.45),
                                ),
                            vel: Vec3::new(a.cos() * spd, self.range(-3.0, 9.5), a.sin() * spd),
                            gravity: -6.5,
                            drag: 0.90,
                            lifetime: self.range(0.22, 0.50),
                            size_start: Vec2::new(self.range(0.85, 1.68), self.range(0.13, 0.24)),
                            size_end: Vec2::new(0.18, 0.03),
                            stretch_vel: true,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..10 {
                    let a = self.range(0.0, TAU);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::GoldFlare,
                            pos: pos
                                + Vec3::new(
                                    a.cos() * self.range(0.0, r * 0.5),
                                    self.range(0.6, 3.8),
                                    a.sin() * self.range(0.0, r * 0.5),
                                ),
                            vel: Vec3::Y * self.range(0.8, 2.8),
                            drag: 0.90,
                            lifetime: self.range(0.20, 0.38),
                            size_start: Vec2::splat(self.range(0.75, 1.35)),
                            size_end: Vec2::splat(0.10),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::SwordRainUltimate => {
                // High-density storm of descending sword-wind streaks, emerald blossoms, golden glints & dark ink cloud ring
                for _ in 0..42 {
                    let a = self.range(0.0, TAU);
                    let rad = r * self.range(0.10, 0.98);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::SwordRainStreak,
                            pos: pos
                                + Vec3::new(a.cos() * rad, self.range(4.2, 9.6), a.sin() * rad),
                            vel: Vec3::new(
                                self.range(-0.6, 0.6),
                                self.range(-19.0, -12.5),
                                self.range(-0.6, 0.6),
                            ),
                            drag: 0.99,
                            lifetime: self.range(0.32, 0.58),
                            size_start: Vec2::new(self.range(1.25, 2.25), self.range(0.14, 0.24)),
                            size_end: Vec2::new(0.45, 0.05),
                            stretch_vel: true,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..24 {
                    let a = self.range(0.0, TAU);
                    let rad = r * self.range(0.30, 1.02);
                    {
                        let slot = ParticleSlot {
                            kind: if self.rand01() < 0.45 {
                                ParticleKind::GoldFlare
                            } else {
                                ParticleKind::JadePetal
                            },
                            pos: pos
                                + Vec3::new(a.cos() * rad, self.range(0.4, 3.2), a.sin() * rad),
                            vel: Vec3::new(a.cos() * 3.4, self.range(2.2, 6.2), a.sin() * 3.4),
                            gravity: -2.2,
                            drag: 0.95,
                            swirl_center: Vec2::new(pos.x, pos.z),
                            swirl_omega: 4.6,
                            lifetime: self.range(0.55, 1.05),
                            size_start: Vec2::splat(self.range(0.36, 0.68)),
                            size_end: Vec2::splat(0.08),
                            spin: self.range(-8.0, 8.0),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for _ in 0..18 {
                    let a = self.range(0.0, TAU);
                    let rad = r * self.range(0.48, 0.98);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::InkSmoke,
                            pos: pos + Vec3::new(a.cos() * rad, 0.28, a.sin() * rad),
                            vel: Vec3::new(a.cos() * 3.8, self.range(0.6, 2.0), a.sin() * 3.8),
                            drag: 0.90,
                            swirl_center: Vec2::new(pos.x, pos.z),
                            swirl_omega: 3.2,
                            lifetime: self.range(0.48, 0.85),
                            size_start: Vec2::splat(self.range(1.10, 1.75)),
                            size_end: Vec2::splat(self.range(2.4, 3.4)),
                            spin: self.range(-2.6, 2.6),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::MeltReactionBurst => {
                // High-contrast colliding flame plumes + cyan steam mist + golden starburst flares
                for i in 0..24 {
                    let a = (i as f32 / 24.0) * TAU + self.range(-0.1, 0.1);
                    let spd = self.range(4.0, 10.5);
                    {
                        let slot = ParticleSlot {
                            kind: if i % 2 == 0 {
                                ParticleKind::EmberSpark
                            } else {
                                ParticleKind::SwordRainStreak
                            },
                            pos: pos + Vec3::Y * 0.4,
                            vel: Vec3::new(a.cos() * spd, self.range(3.5, 9.2), a.sin() * spd),
                            gravity: -6.8,
                            drag: 0.92,
                            lifetime: self.range(0.34, 0.64),
                            size_start: Vec2::new(self.range(0.68, 1.24), 0.16),
                            size_end: Vec2::new(0.14, 0.03),
                            stretch_vel: true,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                for i in 0..14 {
                    let a = self.range(0.0, TAU);
                    {
                        let slot = ParticleSlot {
                            kind: if i % 2 == 0 {
                                ParticleKind::FlameTongue
                            } else {
                                ParticleKind::FrostMist
                            },
                            pos: pos + Vec3::new(a.cos() * 0.8, 0.45, a.sin() * 0.8),
                            vel: Vec3::new(a.cos() * 3.2, self.range(1.8, 4.4), a.sin() * 3.2),
                            drag: 0.90,
                            lifetime: self.range(0.36, 0.68),
                            size_start: Vec2::splat(1.05),
                            size_end: Vec2::splat(2.35),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::SuperconductChain | SimVfxKind::CancelFlash | SimVfxKind::DeflectRing => {
                let pkind = match kind {
                    SimVfxKind::SuperconductChain => ParticleKind::VioletSpark,
                    SimVfxKind::CancelFlash => ParticleKind::JadeSlashSpark,
                    _ => ParticleKind::GoldFlare,
                };
                for _ in 0..18 {
                    let a = self.range(0.0, TAU);
                    let spd = self.range(5.0, 11.5);
                    {
                        let slot = ParticleSlot {
                            kind: pkind,
                            pos,
                            vel: Vec3::new(a.cos() * spd, self.range(1.2, 5.8), a.sin() * spd),
                            gravity: -3.2,
                            drag: 0.89,
                            lifetime: self.range(0.24, 0.48),
                            size_start: Vec2::new(0.75, 0.16),
                            size_end: Vec2::splat(0.05),
                            stretch_vel: pkind != ParticleKind::GoldFlare,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::ChestLootBurst => {
                // Celebratory geyser of soaring imperial-gold starbursts, embers & shimmering trails!
                for _ in 0..48 {
                    let a = self.range(0.0, TAU);
                    let spd = self.range(1.8, 7.6);
                    let flare = self.rand01() < 0.42;
                    {
                        let slot = ParticleSlot {
                            kind: if flare {
                                ParticleKind::GoldFlare
                            } else {
                                ParticleKind::EmberSpark
                            },
                            pos: pos + Vec3::new(a.cos() * 0.35, 0.45, a.sin() * 0.35),
                            vel: Vec3::new(a.cos() * spd, self.range(5.5, 13.8), a.sin() * spd),
                            gravity: -8.2,
                            drag: 0.95,
                            lifetime: self.range(0.55, 1.18),
                            size_start: if flare {
                                Vec2::splat(self.range(0.42, 0.86))
                            } else {
                                Vec2::new(self.range(0.62, 1.15), 0.15)
                            },
                            size_end: Vec2::splat(0.06),
                            stretch_vel: !flare,
                            spin: self.range(-5.0, 5.0),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::HitSpark => {
                for _ in 0..10 {
                    let a = yaw_rad + self.range(-1.4, 1.4);
                    let spd = self.range(5.2, 11.8);
                    {
                        let slot = ParticleSlot {
                            kind: if stage >= 2 {
                                ParticleKind::EmberSpark
                            } else {
                                ParticleKind::GoldFlare
                            },
                            pos,
                            vel: Vec3::new(a.cos() * spd, self.range(1.8, 6.2), -a.sin() * spd),
                            gravity: -9.5,
                            drag: 0.91,
                            lifetime: self.range(0.18, 0.36),
                            size_start: Vec2::new(0.56, 0.13),
                            size_end: Vec2::splat(0.04),
                            stretch_vel: stage >= 2,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::PropShatterPuff => {
                for _ in 0..8 {
                    let a = self.range(0.0, TAU);
                    let spd = self.range(1.5, 4.4);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::DustSmoke,
                            pos: pos + Vec3::new(a.cos() * 0.25, 0.15, a.sin() * 0.25),
                            vel: Vec3::new(a.cos() * spd, self.range(0.9, 2.8), a.sin() * spd),
                            drag: 0.90,
                            lifetime: self.range(0.32, 0.62),
                            size_start: Vec2::splat(self.range(0.48, 0.88)),
                            size_end: Vec2::splat(self.range(1.30, 2.05)),
                            spin: self.range(-3.0, 3.0),
                            roll: self.range(0.0, TAU),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::DashAfterimage | SimVfxKind::MeridianPierceCone => {
                for _ in 0..12 {
                    let lat = right * self.range(-0.55, 0.55);
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::JadeSlashSpark,
                            pos: pos + lat + Vec3::Y * self.range(0.4, 1.35),
                            vel: -fwd * self.range(4.5, 10.5) + Vec3::Y * self.range(0.4, 2.2),
                            drag: 0.90,
                            lifetime: self.range(0.20, 0.38),
                            size_start: Vec2::new(0.75, 0.13),
                            size_end: Vec2::new(0.15, 0.03),
                            stretch_vel: true,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::ChargeStageGlint
            | SimVfxKind::QiEmpowerDome
            | SimVfxKind::SnareNetBurst => {
                for _ in 0..16 {
                    let a = self.range(0.0, TAU);
                    let rad = self.range(0.6, r.min(2.8));
                    {
                        let slot = ParticleSlot {
                            kind: ParticleKind::GoldFlare,
                            pos: pos
                                + Vec3::new(a.cos() * rad, self.range(0.2, 1.6), a.sin() * rad),
                            vel: Vec3::new(-a.cos() * 2.2, self.range(1.8, 4.6), -a.sin() * 2.2),
                            drag: 0.93,
                            lifetime: self.range(0.28, 0.54),
                            size_start: Vec2::splat(self.range(0.28, 0.56)),
                            size_end: Vec2::splat(0.04),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
            SimVfxKind::QinggongLeapRing => {
                // Swirling luminous bamboo-wind petals + silk cloud sparks under boots during `轻功`!
                for i in 0..18 {
                    let a = (i as f32 / 18.0) * TAU + self.range(-0.15, 0.15);
                    let rad = self.range(0.25, 0.95);
                    let slot = ParticleSlot {
                        kind: if i % 3 == 0 {
                            ParticleKind::GoldFlare
                        } else {
                            ParticleKind::JadePetal
                        },
                        pos: pos + Vec3::new(a.cos() * rad, 0.12, a.sin() * rad),
                        vel: Vec3::new(a.cos() * 3.4, self.range(0.6, 2.6), a.sin() * 3.4),
                        gravity: -1.4,
                        drag: 0.93,
                        swirl_center: Vec2::new(pos.x, pos.z),
                        swirl_omega: 5.5,
                        lifetime: self.range(0.32, 0.62),
                        size_start: Vec2::new(0.34, 0.16),
                        size_end: Vec2::splat(0.05),
                        spin: self.range(-9.0, 9.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::GaibangDragonAoE => {
                // Monumental `丐帮 · 天下无狗` emerald-gold dragon-spirit cyclone + tectonic earth dust!
                for i in 0..64 {
                    let a = (i as f32 / 64.0) * TAU + self.range(-0.12, 0.12);
                    let rad = r * self.range(0.14, 0.98);
                    let dir = Vec3::new(a.cos(), 0.0, a.sin());
                    let tang = Vec3::new(-dir.z, 0.0, dir.x);
                    let slot = ParticleSlot {
                        kind: match i % 3 {
                            0 => ParticleKind::GoldFlare,
                            1 => ParticleKind::JadeSlashSpark,
                            _ => ParticleKind::JadePetal,
                        },
                        pos: pos + dir * rad + Vec3::Y * self.range(0.05, 1.8),
                        vel: tang * self.range(5.5, 11.8)
                            + dir * self.range(1.5, 4.2)
                            + Vec3::Y * self.range(2.6, 7.2),
                        gravity: -2.2,
                        drag: 0.94,
                        swirl_center: Vec2::new(pos.x, pos.z),
                        swirl_omega: 5.8,
                        lifetime: self.range(0.65, 1.28),
                        size_start: if i % 3 == 1 {
                            Vec2::new(self.range(0.95, 1.65), 0.22)
                        } else {
                            Vec2::splat(self.range(0.38, 0.72))
                        },
                        size_end: Vec2::splat(0.08),
                        stretch_vel: i % 3 == 1,
                        spin: self.range(-8.0, 8.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
                for _ in 0..24 {
                    let a = self.range(0.0, TAU);
                    let rad = r * self.range(0.25, 0.95);
                    let slot = ParticleSlot {
                        kind: ParticleKind::InkSmoke,
                        pos: pos + Vec3::new(a.cos() * rad, 0.15, a.sin() * rad),
                        vel: Vec3::new(a.cos() * 3.8, self.range(1.2, 3.6), a.sin() * 3.8),
                        drag: 0.91,
                        lifetime: self.range(0.55, 0.98),
                        size_start: Vec2::splat(self.range(1.1, 1.85)),
                        size_end: Vec2::splat(self.range(2.3, 3.6)),
                        spin: self.range(-2.6, 2.6),
                        roll: self.range(0.0, TAU),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::FeilongOrbitBurst => {
                // Swirling golden-vermilion dragon-fire vortex around hero
                for i in 0..38 {
                    let a = (i as f32 / 38.0) * TAU;
                    let rad = self.range(1.2, 3.6);
                    let tang = Vec3::new(-a.sin(), 0.0, a.cos());
                    let slot = ParticleSlot {
                        kind: if i % 2 == 0 {
                            ParticleKind::GoldFlare
                        } else {
                            ParticleKind::EmberSpark
                        },
                        pos: pos + Vec3::new(a.cos() * rad, self.range(0.2, 2.2), a.sin() * rad),
                        vel: tang * self.range(6.0, 11.5) + Vec3::Y * self.range(1.4, 4.5),
                        drag: 0.94,
                        swirl_center: Vec2::new(pos.x, pos.z),
                        swirl_omega: 6.4,
                        lifetime: self.range(0.45, 0.92),
                        size_start: Vec2::splat(self.range(0.32, 0.62)),
                        size_end: Vec2::splat(0.05),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::LiumaiWaveCast => {
                // Crisp fast finger-Qi cyan spark trail along aim vector
                for _ in 0..8 {
                    let lat = right * self.range(-0.42, 0.42);
                    let slot = ParticleSlot {
                        kind: ParticleKind::SwordRainStreak,
                        pos: pos + lat + Vec3::Y * self.range(-0.18, 0.25),
                        vel: fwd * self.range(12.0, 22.0) + lat * 2.4,
                        drag: 0.92,
                        lifetime: self.range(0.14, 0.28),
                        size_start: Vec2::new(0.85, 0.12),
                        size_end: Vec2::new(0.16, 0.03),
                        stretch_vel: true,
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::ZhongchongBazooka => {
                // High-caliber 16 m Qi bazooka scorching blast sparks & recoil embers along beam corridor
                for i in 0..56 {
                    let dist = self.range(0.4, 15.6);
                    let lat = right * self.range(-1.1, 1.1);
                    let slot = ParticleSlot {
                        kind: match i % 3 {
                            0 => ParticleKind::GoldFlare,
                            1 => ParticleKind::EmberSpark,
                            _ => ParticleKind::FlameTongue,
                        },
                        pos: pos + fwd * dist + lat + Vec3::Y * self.range(-0.35, 0.75),
                        vel: fwd * self.range(14.0, 30.0)
                            + lat * self.range(2.2, 5.5)
                            + Vec3::Y * self.range(0.8, 4.4),
                        drag: 0.90,
                        lifetime: self.range(0.28, 0.66),
                        size_start: if i % 3 == 1 {
                            Vec2::new(self.range(1.1, 1.9), 0.20)
                        } else {
                            Vec2::splat(self.range(0.45, 0.95))
                        },
                        size_end: Vec2::splat(0.08),
                        stretch_vel: i % 3 == 1,
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::ShaoshangControlPulse => {
                // Deliberately clean, low-profile ground frost-cyan tactical needle ripples
                for i in 0..18 {
                    let a = (i as f32 / 18.0) * TAU;
                    let slot = ParticleSlot {
                        kind: ParticleKind::FrostCrystal,
                        pos: pos + Vec3::new(a.cos() * 1.4, 0.14, a.sin() * 1.4),
                        vel: Vec3::new(a.cos() * 9.5, 0.35, a.sin() * 9.5),
                        drag: 0.89,
                        lifetime: self.range(0.30, 0.52),
                        size_start: Vec2::splat(0.26),
                        size_end: Vec2::splat(0.04),
                        spin: self.range(-6.0, 6.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::GuqinResonance => {
                // Five short fans of gold along the strings. No sword rain
                // or overhead guardian masking the hands or partner.
                for band in -2..=2 {
                    let line = band as f32;
                    for side in [-1., 1.] {
                        for lane in 0..3 {
                            let speed = 1.35 + lane as f32 * 0.83;
                            self.emit(ParticleSlot {
                                kind: ParticleKind::GoldFlare,
                                pos: pos + right * (side * 0.18) + Vec3::Y * (line * 0.048),
                                vel: right * (side * speed)
                                    + fwd * (0.18 * line)
                                    + Vec3::Y * (0.52 + line * 0.12),
                                gravity: -1.75,
                                drag: 0.984,
                                lifetime: 0.42 + 0.055 * lane as f32,
                                size_start: Vec2::new(0.115, 0.012),
                                size_end: Vec2::new(0.036, 0.003),
                                stretch_vel: true,
                                ..Default::default()
                            });
                        }
                    }
                }
            }
            SimVfxKind::StarChartMythicArray => {
                // Celestial starlight swords raining into Big Dipper astrology chart + golden astral dust!
                for i in 0..52 {
                    let a = (i as f32 / 52.0) * TAU + self.range(-0.1, 0.1);
                    let rad = r * self.range(0.10, 0.96);
                    let slot = ParticleSlot {
                        kind: if i % 2 == 0 {
                            ParticleKind::SwordRainStreak
                        } else {
                            ParticleKind::GoldFlare
                        },
                        pos: pos
                            + Vec3::new(
                                a.cos() * rad,
                                if i % 2 == 0 {
                                    self.range(5.2, 11.4)
                                } else {
                                    self.range(0.4, 4.8)
                                },
                                a.sin() * rad,
                            ),
                        vel: if i % 2 == 0 {
                            Vec3::new(0.0, self.range(-21.0, -14.0), 0.0)
                        } else {
                            Vec3::new(-a.sin() * 2.8, self.range(1.2, 3.8), a.cos() * 2.8)
                        },
                        drag: 0.97,
                        lifetime: self.range(0.36, 0.78),
                        size_start: if i % 2 == 0 {
                            Vec2::new(self.range(1.4, 2.4), 0.18)
                        } else {
                            Vec2::splat(self.range(0.36, 0.68))
                        },
                        size_end: Vec2::splat(0.06),
                        stretch_vel: i % 2 == 0,
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::LingboMirageRing
            | SimVfxKind::GoldenPalmBellDome
            | SimVfxKind::FrostLotusEruption
            | SimVfxKind::PeachBlossomDance => {
                let pkind = match kind {
                    SimVfxKind::GoldenPalmBellDome => ParticleKind::GoldFlare,
                    SimVfxKind::FrostLotusEruption => ParticleKind::FrostCrystal,
                    SimVfxKind::PeachBlossomDance => ParticleKind::BlossomPetal,
                    _ => ParticleKind::JadePetal,
                };
                for i in 0..44 {
                    let a = (i as f32 / 44.0) * TAU + self.range(-0.12, 0.12);
                    let rad = r * self.range(0.12, 0.95);
                    let slot = ParticleSlot {
                        kind: pkind,
                        pos: pos + Vec3::new(a.cos() * rad, self.range(0.25, 3.6), a.sin() * rad),
                        vel: Vec3::new(-a.sin() * 4.4, self.range(1.6, 5.2), a.cos() * 4.4),
                        drag: 0.95,
                        lifetime: self.range(0.45, 0.95),
                        size_start: Vec2::splat(self.range(0.28, 0.56)),
                        size_end: Vec2::splat(0.05),
                        spin: self.range(-6.0, 6.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::ActivityEmoteBurst => {
                let pkind = match stage {
                    1 | 2 => ParticleKind::DustSmoke,
                    3 => ParticleKind::FrostMist,
                    4 | 8 => ParticleKind::GoldFlare,
                    9 => ParticleKind::VioletSpark,
                    7 | 11 => ParticleKind::EmberSpark,
                    10 | 12 => ParticleKind::BlossomPetal,
                    _ => ParticleKind::JadePetal,
                };
                for i in 0..20 {
                    let a = (i as f32 / 20.0) * TAU;
                    let slot = ParticleSlot {
                        kind: pkind,
                        pos: pos
                            + Vec3::new(a.cos() * 0.55, self.range(-0.15, 0.65), a.sin() * 0.55),
                        vel: Vec3::new(a.cos() * 1.2, self.range(1.2, 2.8), a.sin() * 1.2),
                        drag: 0.94,
                        lifetime: self.range(0.55, 1.05),
                        size_start: Vec2::splat(self.range(0.22, 0.42)),
                        size_end: Vec2::splat(0.04),
                        spin: self.range(-4.0, 4.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::AzureDragonTornado => {
                // High-density swirling azure-gold storm dragon tempest + electric streaks
                for i in 0..72 {
                    let a = (i as f32 / 72.0) * TAU + self.range(-0.1, 0.1);
                    let rad = r * self.range(0.10, 0.95);
                    let pkind = match i % 3 {
                        0 => ParticleKind::JadeSlashSpark,
                        1 => ParticleKind::GoldFlare,
                        _ => ParticleKind::VioletSpark,
                    };
                    let slot = ParticleSlot {
                        kind: pkind,
                        pos: pos + Vec3::new(a.cos() * rad, self.range(0.2, 5.4), a.sin() * rad),
                        vel: Vec3::new(-a.sin() * 6.2, self.range(2.2, 7.0), a.cos() * 6.2),
                        drag: 0.94,
                        swirl_center: Vec2::new(pos.x, pos.z),
                        swirl_omega: 4.8,
                        lifetime: self.range(0.45, 1.05),
                        size_start: Vec2::splat(self.range(0.32, 0.68)),
                        size_end: Vec2::splat(0.06),
                        spin: self.range(-6.0, 6.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::SubstanceReactionBurst => {
                let pkind = if stage == 1 {
                    ParticleKind::FrostCrystal
                } else if r > 3.7 {
                    ParticleKind::FlameTongue
                } else {
                    ParticleKind::JadePetal
                };
                for i in 0..42 {
                    let a = (i as f32 / 42.0) * TAU + self.range(-0.12, 0.12);
                    let rad = r * self.range(0.08, 0.88);
                    let slot = ParticleSlot {
                        kind: if i % 4 == 0 && pkind == ParticleKind::FlameTongue {
                            ParticleKind::EmberSpark
                        } else {
                            pkind
                        },
                        pos: pos + Vec3::new(a.cos() * rad, self.range(0.15, 2.2), a.sin() * rad),
                        vel: Vec3::new(a.cos() * 2.8, self.range(1.8, 5.4), a.sin() * 2.8),
                        drag: 0.93,
                        lifetime: self.range(0.42, 0.95),
                        size_start: Vec2::splat(self.range(0.30, 0.62)),
                        size_end: Vec2::splat(0.06),
                        spin: self.range(-5.0, 5.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::HoofDustPuff => {
                for _ in 0..10 {
                    let a = self.range(0.0, TAU);
                    let slot = ParticleSlot {
                        kind: ParticleKind::DustSmoke,
                        pos: pos
                            + Vec3::new(a.cos() * 0.45, self.range(0.04, 0.25), a.sin() * 0.45),
                        vel: Vec3::new(a.cos() * 1.4, self.range(0.5, 1.4), a.sin() * 1.4),
                        drag: 0.92,
                        lifetime: self.range(0.38, 0.72),
                        size_start: Vec2::splat(self.range(0.24, 0.42)),
                        size_end: Vec2::splat(0.55),
                        spin: self.range(-2.0, 2.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::PerilousWarningSeal => {
                for _ in 0..22 {
                    let a = self.range(0.0, TAU);
                    let slot = ParticleSlot {
                        kind: ParticleKind::CrimsonPhoenixPlume,
                        pos: pos + Vec3::new(a.cos() * 0.55, self.range(-0.2, 0.5), a.sin() * 0.55),
                        vel: Vec3::new(a.cos() * 4.2, self.range(1.2, 3.8), a.sin() * 4.2),
                        drag: 0.91,
                        lifetime: self.range(0.32, 0.62),
                        size_start: Vec2::new(0.14, 0.42),
                        size_end: Vec2::splat(0.04),
                        spin: self.range(-6.0, 6.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::SanfenTriElementSphere => {
                for i in 0..36 {
                    let a = self.range(0.0, TAU);
                    let rad = self.range(0.5, 2.8);
                    let pkind = match i % 3 {
                        0 => ParticleKind::FrostCrystal,
                        1 => ParticleKind::GoldFlare,
                        _ => ParticleKind::JadeSlashSpark,
                    };
                    let slot = ParticleSlot {
                        kind: pkind,
                        pos: pos + Vec3::new(a.cos() * rad, self.range(0.1, 2.6), a.sin() * rad),
                        vel: Vec3::new(-a.sin() * 4.4, self.range(0.8, 3.6), a.cos() * 4.4),
                        drag: 0.94,
                        lifetime: self.range(0.55, 1.15),
                        size_start: Vec2::splat(self.range(0.24, 0.46)),
                        size_end: Vec2::splat(0.05),
                        spin: self.range(-5.0, 5.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::SeeThroughCounterFlash | SimVfxKind::DeathblowExecution => {
                let count = if matches!(kind, SimVfxKind::DeathblowExecution) {
                    42
                } else {
                    26
                };
                for i in 0..count {
                    let a = self.range(0.0, TAU);
                    let spd = self.range(3.5, 8.6);
                    let slot = ParticleSlot {
                        kind: if i % 2 == 0 {
                            ParticleKind::GoldFlare
                        } else {
                            ParticleKind::CrimsonPhoenixPlume
                        },
                        pos: pos + Vec3::new(a.cos() * 0.4, self.range(-0.3, 0.8), a.sin() * 0.4),
                        vel: Vec3::new(a.cos() * spd, self.range(1.4, 5.2), a.sin() * spd),
                        drag: 0.90,
                        lifetime: self.range(0.32, 0.72),
                        size_start: Vec2::new(0.16, 0.52),
                        size_end: Vec2::splat(0.04),
                        spin: self.range(-7.0, 7.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
            SimVfxKind::ShadowCloneDecoy => {
                for _ in 0..24 {
                    let a = self.range(0.0, TAU);
                    let slot = ParticleSlot {
                        kind: ParticleKind::GoldFlare,
                        pos: pos + Vec3::new(a.cos() * 0.6, self.range(-0.6, 1.1), a.sin() * 0.6),
                        vel: Vec3::new(a.cos() * 2.4, self.range(1.5, 3.8), a.sin() * 2.4),
                        drag: 0.93,
                        lifetime: self.range(0.42, 0.85),
                        size_start: Vec2::splat(self.range(0.20, 0.38)),
                        size_end: Vec2::splat(0.04),
                        spin: self.range(-4.0, 4.0),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
        }
    }

    // Persistent V2 flames stay on their source mesh. Only wind-carried
    // cinders enter the particle pool. No camera-facing fire above the field.
    fn emit_cinders(&mut self, area: GroundArea, count: usize) {
        let GroundArea { center, radius, .. } = area;
        for _ in 0..count {
            let a = self.range(0., TAU);
            let offset = Vec3::new(a.cos(), 0., a.sin());
            let slot = ParticleSlot {
                kind: ParticleKind::EmberSpark,
                pos: center + offset * (radius * self.range(0.38, 0.92)) + Vec3::Y * 0.12,
                vel: offset * self.range(-0.45, 0.68) + Vec3::Y * self.range(1.7, 4.3),
                drag: 0.963,
                gravity: -1.8,
                curl_amp: 1.35,
                source_floor: Some(center.y),
                lifetime: self.range(0.28, 0.66),
                size_start: Vec2::new(self.range(0.065, 0.15), 0.012),
                size_end: Vec2::new(0.023, 0.003),
                stretch_vel: true,
                ..default()
            };
            self.emit(slot);
        }
    }

    fn emit_continuous_world(&mut self, sim: &jianghu_sim::SimWorld) {
        // 1. Continuous lively particles streaming inside every active lingering `SimSkillField`
        for f in &sim.skill_fields {
            let cx = m(f.x_mm);
            let cz = m(f.z_mm);
            let r = m(f.radius_mm).max(1.4);
            match f.kind {
                SkillFieldKind::SwordRainUlt => {
                    for _ in 0..6 {
                        let a = self.range(0.0, TAU);
                        let rad = r * self.range(0.08, 0.95);
                        {
                            let slot = ParticleSlot {
                                kind: ParticleKind::SwordRainStreak,
                                pos: Vec3::new(
                                    cx + a.cos() * rad,
                                    self.range(4.8, 9.2),
                                    cz + a.sin() * rad,
                                ),
                                vel: Vec3::new(0.0, self.range(-18.5, -12.0), 0.0),
                                drag: 0.99,
                                lifetime: self.range(0.26, 0.44),
                                size_start: Vec2::new(self.range(1.2, 2.1), 0.16),
                                size_end: Vec2::new(0.4, 0.04),
                                stretch_vel: true,
                                ..Default::default()
                            };
                            self.emit(slot);
                        }
                    }
                    for _ in 0..2 {
                        let a = self.range(0.0, TAU);
                        let rad = r * self.range(0.15, 0.88);
                        {
                            let slot = ParticleSlot {
                                kind: ParticleKind::JadePetal,
                                pos: Vec3::new(cx + a.cos() * rad, 0.35, cz + a.sin() * rad),
                                vel: Vec3::new(a.cos() * 2.4, self.range(2.4, 5.2), a.sin() * 2.4),
                                gravity: -2.0,
                                drag: 0.95,
                                swirl_center: Vec2::new(cx, cz),
                                swirl_omega: 4.5,
                                lifetime: self.range(0.45, 0.82),
                                size_start: Vec2::new(0.36, 0.16),
                                size_end: Vec2::splat(0.06),
                                spin: self.range(-8.0, 8.0),
                                ..Default::default()
                            };
                            self.emit(slot);
                        }
                    }
                }
                SkillFieldKind::FlameCaldera | SkillFieldKind::MagmaDomainUlt => {
                    if sim.combat_physics_v2_enabled {
                        if let Some(area) = GroundArea::field(sim, f) {
                            self.emit_cinders(area, 2);
                        }
                        continue;
                    }
                    for _ in 0..3 {
                        let a = self.range(0.0, TAU);
                        let rad = r * self.range(0.12, 0.88);
                        {
                            let slot = ParticleSlot {
                                kind: if self.rand01() < 0.42 {
                                    ParticleKind::FlameTongue
                                } else {
                                    ParticleKind::EmberSpark
                                },
                                pos: Vec3::new(cx + a.cos() * rad, 0.28, cz + a.sin() * rad),
                                vel: Vec3::new(
                                    self.range(-1.2, 1.2),
                                    self.range(2.6, 6.4),
                                    self.range(-1.2, 1.2),
                                ),
                                drag: 0.95,
                                lifetime: self.range(0.36, 0.68),
                                size_start: Vec2::new(0.68, 0.98),
                                size_end: Vec2::new(0.28, 0.42),
                                ..Default::default()
                            };
                            self.emit(slot);
                        }
                    }
                }
                SkillFieldKind::FrostStorm => {
                    for _ in 0..3 {
                        let a = self.range(0.0, TAU);
                        let rad = r * self.range(0.18, 0.92);
                        {
                            let slot = ParticleSlot {
                                kind: if self.rand01() < 0.55 {
                                    ParticleKind::FrostCrystal
                                } else {
                                    ParticleKind::FrostMist
                                },
                                pos: Vec3::new(
                                    cx + a.cos() * rad,
                                    self.range(0.25, 1.4),
                                    cz + a.sin() * rad,
                                ),
                                vel: Vec3::new(-a.sin() * 3.0, self.range(0.5, 1.8), a.cos() * 3.0),
                                drag: 0.94,
                                swirl_center: Vec2::new(cx, cz),
                                swirl_omega: 3.4,
                                lifetime: self.range(0.45, 0.85),
                                size_start: Vec2::splat(0.48),
                                size_end: Vec2::splat(0.18),
                                spin: self.range(-5.0, 5.0),
                                ..Default::default()
                            };
                            self.emit(slot);
                        }
                    }
                }
                SkillFieldKind::ThunderArray | SkillFieldKind::StormJudgementUlt => {
                    for _ in 0..4 {
                        let a = self.range(0.0, TAU);
                        let rad = r * self.range(0.12, 0.90);
                        {
                            let slot = ParticleSlot {
                                kind: ParticleKind::VioletSpark,
                                pos: Vec3::new(
                                    cx + a.cos() * rad,
                                    self.range(0.3, 3.8),
                                    cz + a.sin() * rad,
                                ),
                                vel: Vec3::new(
                                    self.range(-4.5, 4.5),
                                    self.range(1.5, 6.2),
                                    self.range(-4.5, 4.5),
                                ),
                                drag: 0.89,
                                lifetime: self.range(0.18, 0.36),
                                size_start: Vec2::new(0.88, 0.14),
                                size_end: Vec2::new(0.16, 0.03),
                                stretch_vel: true,
                                ..Default::default()
                            };
                            self.emit(slot);
                        }
                    }
                }
                SkillFieldKind::DragonGroundRoar => {
                    let fy = m(sim
                        .scene
                        .terrain_height_at(f.x_mm, f.z_mm, sim.player.elevation_mm + 1_500)
                        .0);
                    for i in 0..5 {
                        let a = self.range(0.0, TAU);
                        let rad = r * self.range(0.14, 0.92);
                        let slot = ParticleSlot {
                            kind: if i % 2 == 0 {
                                ParticleKind::JadeSlashSpark
                            } else {
                                ParticleKind::GoldFlare
                            },
                            pos: Vec3::new(
                                cx + a.cos() * rad,
                                fy + self.range(0.22, 2.4),
                                cz + a.sin() * rad,
                            ),
                            vel: Vec3::new(-a.sin() * 4.2, self.range(2.2, 5.8), a.cos() * 4.2),
                            drag: 0.94,
                            swirl_center: Vec2::new(cx, cz),
                            swirl_omega: 4.8,
                            lifetime: self.range(0.36, 0.68),
                            size_start: if i % 2 == 0 {
                                Vec2::new(0.92, 0.18)
                            } else {
                                Vec2::splat(0.42)
                            },
                            size_end: Vec2::splat(0.06),
                            stretch_vel: i % 2 == 0,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                SkillFieldKind::StarChartDomain => {
                    let fy = m(sim
                        .scene
                        .terrain_height_at(f.x_mm, f.z_mm, sim.player.elevation_mm + 1_500)
                        .0);
                    for i in 0..6 {
                        let a = self.range(0.0, TAU);
                        let rad = r * self.range(0.08, 0.94);
                        let falling = i < 4;
                        let slot = ParticleSlot {
                            kind: if falling {
                                ParticleKind::SwordRainStreak
                            } else {
                                ParticleKind::GoldFlare
                            },
                            pos: Vec3::new(
                                cx + a.cos() * rad,
                                fy + if falling {
                                    self.range(5.6, 10.8)
                                } else {
                                    self.range(0.25, 3.4)
                                },
                                cz + a.sin() * rad,
                            ),
                            vel: if falling {
                                Vec3::new(0.0, self.range(-20.0, -13.5), 0.0)
                            } else {
                                Vec3::new(-a.sin() * 2.4, self.range(1.4, 3.2), a.cos() * 2.4)
                            },
                            drag: 0.98,
                            lifetime: self.range(0.28, 0.56),
                            size_start: if falling {
                                Vec2::new(self.range(1.3, 2.2), 0.16)
                            } else {
                                Vec2::splat(0.38)
                            },
                            size_end: Vec2::splat(0.05),
                            stretch_vel: falling,
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
                SkillFieldKind::FrostLotusField
                | SkillFieldKind::PeachBlossomCyclone
                | SkillFieldKind::AzureDragonVortex => {
                    let fy = m(sim
                        .scene
                        .terrain_height_at(f.x_mm, f.z_mm, sim.player.elevation_mm + 1_500)
                        .0);
                    let pkind = match f.kind {
                        SkillFieldKind::FrostLotusField => ParticleKind::FrostCrystal,
                        SkillFieldKind::AzureDragonVortex => ParticleKind::JadeSlashSpark,
                        _ => ParticleKind::BlossomPetal,
                    };
                    for _ in 0..6 {
                        let a = self.range(0.0, TAU);
                        let rad = r * self.range(0.15, 0.95);
                        let slot = ParticleSlot {
                            kind: pkind,
                            pos: Vec3::new(
                                cx + a.cos() * rad,
                                fy + self.range(0.3, 4.2),
                                cz + a.sin() * rad,
                            ),
                            vel: Vec3::new(-a.sin() * 4.2, self.range(0.8, 3.2), a.cos() * 4.2),
                            drag: 0.95,
                            swirl_center: Vec2::new(cx, cz),
                            swirl_omega: 3.8,
                            lifetime: self.range(0.38, 0.78),
                            size_start: Vec2::splat(self.range(0.24, 0.46)),
                            size_end: Vec2::splat(0.04),
                            spin: self.range(-5.0, 5.0),
                            ..Default::default()
                        };
                        self.emit(slot);
                    }
                }
            }
        }

        // 1b. M33 Continuous particles rising from active `SubstancePool`s & intact IncenseCensers / TeaKettleStoves
        for pool in &sim.substance_pools {
            let cx = m(pool.x_mm);
            if sim.combat_physics_v2_enabled && pool.kind == jianghu_sim::SubstancePoolKind::FireSea
            {
                if let Some(area) = GroundArea::pool(pool) {
                    self.emit_cinders(area, 1);
                }
                continue;
            }
            if sim.combat_physics_v2_enabled
                && pool.kind == jianghu_sim::SubstancePoolKind::SteamCloud
            {
                // Restrained airy steam wisps rising off extinguished fire pools (never a thick
                // opaque grey fog wall veiling Hero's legs or lowering Act I readability!).
                if !sim.tick.is_multiple_of(5) {
                    continue;
                }
                let cy = m(pool.y_mm.max(20));
                let cz = m(pool.z_mm);
                let pr = m(pool.radius_mm).clamp(0.8, 2.2);
                let a = self.range(0.0, TAU);
                let rad = pr * self.range(0.12, 0.84);
                let slot = ParticleSlot {
                    kind: ParticleKind::DustSmoke,
                    pos: Vec3::new(cx + a.cos() * rad, cy + 0.14, cz + a.sin() * rad),
                    vel: Vec3::new(
                        self.range(-0.35, 0.35),
                        self.range(1.0, 2.0),
                        self.range(-0.35, 0.35),
                    ),
                    drag: 0.95,
                    lifetime: self.range(0.32, 0.58),
                    size_start: Vec2::splat(0.20),
                    size_end: Vec2::splat(0.42),
                    spin: self.range(-2.0, 2.0),
                    ..Default::default()
                };
                self.emit(slot);
                continue;
            }
            let cy = m(pool.y_mm.max(20));
            let cz = m(pool.z_mm);
            let pr = m(pool.radius_mm).max(1.2);
            let (count, pkind, vy_lo, vy_hi) = match pool.kind {
                jianghu_sim::SubstancePoolKind::FireSea => (4, ParticleKind::FlameTongue, 1.8, 4.4),
                jianghu_sim::SubstancePoolKind::ElectrifiedWater => (
                    if sim.combat_physics_v2_enabled { 1 } else { 3 },
                    ParticleKind::VioletSpark,
                    0.8,
                    2.8,
                ),
                jianghu_sim::SubstancePoolKind::IceSheet => (
                    if sim.combat_physics_v2_enabled {
                        usize::from(sim.tick.is_multiple_of(2))
                    } else {
                        2
                    },
                    ParticleKind::FrostMist,
                    0.3,
                    1.1,
                ),
                jianghu_sim::SubstancePoolKind::HerbalMist => (
                    if sim.combat_physics_v2_enabled {
                        usize::from(sim.tick.is_multiple_of(2))
                    } else {
                        3
                    },
                    ParticleKind::JadePetal,
                    0.6,
                    1.9,
                ),
                jianghu_sim::SubstancePoolKind::CharcoalEmbers => (
                    if sim.combat_physics_v2_enabled { 1 } else { 2 },
                    ParticleKind::EmberSpark,
                    0.8,
                    2.4,
                ),
                jianghu_sim::SubstancePoolKind::SteamCloud => {
                    (4, ParticleKind::DustSmoke, 1.2, 2.8)
                }
                _ => (0, ParticleKind::DustSmoke, 0.0, 0.0),
            };
            for k in 0..count {
                let a = self.range(0.0, TAU);
                let rad = pr * self.range(0.05, 0.86);
                let pk = if pkind == ParticleKind::FlameTongue && k == 0 {
                    ParticleKind::EmberSpark
                } else {
                    pkind
                };
                let is_v2_spark = sim.combat_physics_v2_enabled
                    && matches!(pk, ParticleKind::EmberSpark | ParticleKind::VioletSpark);
                let slot = ParticleSlot {
                    kind: pk,
                    pos: Vec3::new(cx + a.cos() * rad, cy + 0.16, cz + a.sin() * rad),
                    vel: Vec3::new(
                        self.range(-0.6, 0.6),
                        self.range(vy_lo, vy_hi),
                        self.range(-0.6, 0.6),
                    ),
                    drag: 0.95,
                    lifetime: self.range(0.45, 1.05),
                    size_start: if is_v2_spark {
                        Vec2::new(0.15, 0.011)
                    } else {
                        Vec2::splat(if pk == ParticleKind::DustSmoke {
                            0.44
                        } else {
                            0.30
                        })
                    },
                    size_end: if is_v2_spark {
                        Vec2::new(0.04, 0.004)
                    } else {
                        Vec2::splat(if pk == ParticleKind::DustSmoke {
                            0.92
                        } else {
                            0.06
                        })
                    },
                    stretch_vel: is_v2_spark,
                    spin: self.range(-3.0, 3.0),
                    ..Default::default()
                };
                self.emit(slot);
            }
        }
        // Subtle rising temple incense curls & boiling tea-kettle steam wisps near player
        if sim.tick.is_multiple_of(3) {
            let ppx = m(sim.player.x_mm);
            let ppz = m(sim.player.z_mm);
            for prop in &sim.scene.props {
                if prop.is_destroyed {
                    continue;
                }
                let is_incense = prop.kind == jianghu_world::PropKind::IncenseCenser;
                let is_kettle = prop.kind == jianghu_world::PropKind::TeaKettleStove;
                if !is_incense && !is_kettle {
                    continue;
                }
                let ox = m(prop.x_mm);
                let oz = m(prop.z_mm);
                if (ox - ppx).powi(2) + (oz - ppz).powi(2) > 42.0 * 42.0 {
                    continue;
                }
                let oy = m(prop.y_mm) + if is_incense { 1.72 } else { 1.38 };
                let slot = ParticleSlot {
                    kind: if is_incense {
                        ParticleKind::DustSmoke
                    } else {
                        ParticleKind::FrostMist
                    },
                    pos: Vec3::new(
                        ox + self.range(-0.08, 0.08),
                        oy,
                        oz + self.range(-0.08, 0.08),
                    ),
                    vel: Vec3::new(
                        self.range(-0.14, 0.18),
                        self.range(0.65, 1.15),
                        self.range(-0.14, 0.14),
                    ),
                    drag: 0.98,
                    lifetime: self.range(1.1, 1.9),
                    size_start: Vec2::splat(0.14),
                    size_end: Vec2::splat(0.56),
                    spin: self.range(-1.0, 1.0),
                    ..Default::default()
                };
                self.emit(slot);
            }
        }

        // 2. Converging spiral qi sparks while holding `RT` charge trigger
        let px = m(sim.player.x_mm);
        let pz = m(sim.player.z_mm);
        if sim.deck.charging {
            let ratio = sim.deck.charge_ratio();
            let pkind = if sim.deck.charge_stage() >= 2 {
                if sim.combat_physics_v2_enabled {
                    ParticleKind::WhiteHotCoreSpark
                } else {
                    ParticleKind::GoldFlare
                }
            } else {
                ParticleKind::JadeSlashSpark
            };
            let spark_sz = if sim.combat_physics_v2_enabled {
                Vec2::new(0.16, 0.014)
            } else {
                Vec2::new(0.55, 0.14)
            };
            for _ in 0..3 {
                let a = self.range(0.0, TAU);
                let rad = self.range(1.4, 3.0 - ratio * 0.8);
                {
                    let slot = ParticleSlot {
                        kind: pkind,
                        pos: Vec3::new(
                            px + a.cos() * rad,
                            self.range(0.35, 1.85),
                            pz + a.sin() * rad,
                        ),
                        vel: Vec3::new(-a.cos() * 4.8, self.range(-0.4, 0.9), -a.sin() * 4.8),
                        drag: 0.93,
                        swirl_center: Vec2::new(px, pz),
                        swirl_omega: 5.5,
                        lifetime: self.range(0.24, 0.42),
                        size_start: spark_sz,
                        size_end: Vec2::splat(if sim.combat_physics_v2_enabled {
                            0.01
                        } else {
                            0.05
                        }),
                        stretch_vel: sim.combat_physics_v2_enabled
                            || pkind == ParticleKind::JadeSlashSpark,
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
        }

        // 3. Soft shimmering treasure motes drifting skyward off nearby unopened outdoor/imperial chests.
        //    M42: suppress bright floating spark diamonds inside quiet town buildings (e.g. 清河酒楼 1F)
        //    and during SOTA physical combat (`combat_physics_v2_enabled`) so grounded Song streets never
        //    have arcade-like floating sparkle diamonds hovering over props.
        if sim.tick.is_multiple_of(3) && !sim.combat_physics_v2_enabled {
            for (idx, ch) in sim.scene.chests.iter().enumerate() {
                if sim.chest_opened.get(idx).copied().unwrap_or(true) {
                    continue;
                }
                if !ch.is_imperial && sim.scene.building_containing(ch.x_mm, ch.z_mm).is_some() {
                    continue;
                }
                let cx = m(ch.x_mm);
                let cz = m(ch.z_mm);
                if (cx - px).powi(2) + (cz - pz).powi(2) > 28.0 * 28.0 {
                    continue;
                }
                let a = self.range(0.0, TAU);
                let rad = self.range(0.12, 0.55);
                {
                    let slot = ParticleSlot {
                        kind: if ch.min_stars >= 6 {
                            ParticleKind::GoldFlare
                        } else {
                            ParticleKind::VioletSpark
                        },
                        pos: Vec3::new(cx + a.cos() * rad, 0.55, cz + a.sin() * rad),
                        vel: Vec3::new(
                            self.range(-0.28, 0.28),
                            self.range(1.6, 3.2),
                            self.range(-0.28, 0.28),
                        ),
                        drag: 0.98,
                        lifetime: self.range(0.55, 1.00),
                        size_start: Vec2::splat(self.range(0.14, 0.26)),
                        size_end: Vec2::splat(0.03),
                        ..Default::default()
                    };
                    self.emit(slot);
                }
            }
        }

        // 4. Gentle atmospheric floating blossoms / willow dust in daylight & twilight around hero
        if sim.tick.is_multiple_of(3) {
            let ox = self.range(-15.0, 15.0);
            let oz = self.range(-12.0, 12.0);
            {
                let slot = ParticleSlot {
                    kind: ParticleKind::BlossomPetal,
                    pos: Vec3::new(px + ox, self.range(4.2, 8.8), pz + oz),
                    vel: Vec3::new(
                        self.range(0.8, 2.0),
                        self.range(-1.1, -0.45),
                        self.range(0.3, 1.1),
                    ),
                    drag: 0.995,
                    lifetime: self.range(2.2, 3.8),
                    size_start: Vec2::new(0.22, 0.14),
                    size_end: Vec2::new(0.14, 0.09),
                    spin: self.range(-3.6, 3.6),
                    roll: self.range(0.0, TAU),
                    ground_flat: false,
                    ..Default::default()
                };
                self.emit(slot);
            }
        }
    }
}

pub fn init_particle_pool(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) {
    let quad = meshes.add(Rectangle::new(1.0, 1.0));
    let mk = |mats: &mut Assets<StandardMaterial>, img: Handle<Image>, lin: [f32; 4], add: bool| {
        // Bevy 0.20 unlit `StandardMaterial` reads HDR energy directly from linear `base_color`
        // (ignoring `emissive`), so drive glow saturation cleanly through `Color::linear_rgba`.
        mats.add(StandardMaterial {
            base_color_texture: Some(img),
            base_color: Color::linear_rgba(lin[0], lin[1], lin[2], lin[3]),
            alpha_mode: if add {
                AlphaMode::Add
            } else {
                AlphaMode::Blend
            },
            unlit: true,
            cull_mode: None,
            depth_bias: 2.0,
            ..default()
        })
    };
    let particle_mats: [Handle<StandardMaterial>; ParticleKind::COUNT] = [
        // 0: InkSmoke — bold dark sumi watercolor pillow anchoring contrast beneath radiant bursts
        mk(
            materials,
            tex.vfx_smoke_wisp.clone(),
            [0.018, 0.024, 0.032, 0.78],
            false,
        ),
        // 1: DustSmoke — airy translucent Song plaster & steam wisp (never opaque grey mud!)
        mk(
            materials,
            tex.vfx_smoke_wisp.clone(),
            [0.44, 0.37, 0.28, 0.34],
            false,
        ),
        // 2: FlameTongue — curl-warped calibrated painted fire wisp (zero neon oversat!)
        mk(
            materials,
            tex.vfx_flame_plume.clone(),
            [1.85, 0.92, 0.36, 0.80],
            false,
        ),
        // 3: EmberSpark — calibrated molten HDR needle streak (AgX RGB>245 safe!)
        mk(
            materials,
            tex.vfx_spark_streak.clone(),
            [2.95, 1.18, 0.16, 0.94],
            true,
        ),
        // 4: JadeSlashSpark — crisp ink-water spray streak
        mk(
            materials,
            tex.vfx_spark_streak.clone(),
            [0.34, 1.85, 2.08, 0.90],
            true,
        ),
        // 5: JadePetal — saturated emerald bamboo leaf / energy petal
        mk(
            materials,
            tex.vfx_spark_streak.clone(),
            [0.10, 1.48, 0.88, 0.94],
            false,
        ),
        // 6: FrostCrystal — sculpted textured crystalline cerulean ice shard
        mk(
            materials,
            tex.vfx_frost_shard.clone(),
            [0.52, 1.65, 2.65, 0.92],
            false,
        ),
        // 7: FrostMist — creeping glacial indigo-cyan dry-ice vapor cloud
        mk(
            materials,
            tex.vfx_smoke_wisp.clone(),
            [0.22, 0.72, 1.18, 0.48],
            false,
        ),
        // 8: VioletSpark — crisp cool electric sky-indigo thunder needle fork (`P3-5` zero magenta!)
        mk(
            materials,
            tex.vfx_spark_streak.clone(),
            [0.34, 1.38, 3.15, 0.92],
            true,
        ),
        // 9: GoldFlare — crisp forged-steel hot cinder streak (zero 4-point RPG star sticker!)
        mk(
            materials,
            tex.vfx_spark_streak.clone(),
            [2.45, 1.38, 0.42, 0.90],
            true,
        ),
        // 10: SwordRainStreak — celadon-silver descending atmospheric slash needle
        mk(
            materials,
            tex.vfx_spark_streak.clone(),
            [0.68, 2.65, 2.25, 0.94],
            true,
        ),
        // 11: BlossomPetal — warm pale parchment-amber drifting seasonal petal
        mk(
            materials,
            tex.vfx_spark_streak.clone(),
            [0.92, 0.78, 0.50, 0.86],
            false,
        ),
        // 12: WhiteHotCoreSpark — crisp forged-steel bouncing micro-sparks (zero whiteout!)
        mk(
            materials,
            tex.vfx_spark_streak.clone(),
            [2.85, 2.55, 1.95, 0.95],
            true,
        ),
        // 13: AzureDragonScale — fine ink-water spray droplet glint (zero 4-point RPG star sticker!)
        mk(
            materials,
            tex.vfx_spark_streak.clone(),
            [0.45, 1.25, 1.48, 0.78],
            false,
        ),
        // 14: CrimsonPhoenixPlume — vibrant vermilion-gold swirling fire embers
        mk(
            materials,
            tex.vfx_flame_plume.clone(),
            [3.05, 0.92, 0.16, 0.94],
            true,
        ),
        // 15: StarlightRuneMote — cold metallic steel-silver spark streak (zero 4-point RPG star sticker!)
        mk(
            materials,
            tex.vfx_spark_streak.clone(),
            [1.55, 1.68, 2.05, 0.88],
            true,
        ),
    ];

    for idx in 0..MAX_PARTICLES {
        commands.spawn((
            ParticleEntity(idx),
            Mesh3d(quad.clone()),
            MeshMaterial3d(particle_mats[0].clone()),
            NotShadowCaster,
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    commands.insert_resource(ParticlePool {
        slots: vec![ParticleSlot::default(); MAX_PARTICLES],
        cursor: 0,
        seed: ParticlePool::START_SEED,
        last_loco_vfx_frame_seq: 0,
        last_battle_cue_seq: 0,
        materials: particle_mats,
    });
}

pub fn tick_particle_pool(
    sim_res: Res<SimRes>,
    dt_step: Res<FrameSimDelta>,
    mut pool: ResMut<ParticlePool>,
    view: Res<crate::framing::PlayView>,
    step_vfx_opt: Option<Res<crate::acoustics_3d::LocomotionStepVfxFrame>>,
    mut ent_q: Query<(
        &ParticleEntity,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let dt = dt_step.seconds;
    if dt > 0.0 {
        pool.emit_continuous_world(&sim_res.0);
        let _ = pool.emit_battle_cues(&sim_res.0);
        if let Some(step_vfx) = step_vfx_opt.as_deref()
            && step_vfx.frame_seq != pool.last_loco_vfx_frame_seq
        {
            pool.last_loco_vfx_frame_seq = step_vfx.frame_seq;
            if !step_vfx.events.is_empty() {
                pool.emit_locomotion_steps(&sim_res.0, &step_vfx.events);
            }
        }
        let step_scale = dt * 60.0;
        for s in &mut pool.slots {
            if !s.active {
                continue;
            }
            s.age += dt;
            if s.age >= s.lifetime {
                s.active = false;
                continue;
            }
            s.vel.y += s.gravity * dt;
            if s.curl_amp > 0.01 {
                // 3D divergence-free-inspired trigonometric air turbulence for fluid ember/scale drift
                let phase = s.age * 4.6 + s.roll;
                let cx = (s.pos.z * 1.15 + phase).sin() * s.curl_amp;
                let cy = (s.pos.x * 0.95 - phase * 0.8).cos() * (s.curl_amp * 0.45);
                let cz = (s.pos.x * 1.15 + phase * 1.1).cos() * s.curl_amp;
                s.vel += Vec3::new(cx, cy, cz) * dt;
            }
            let damping = s.drag.powf(step_scale);
            s.vel *= damping;
            if s.swirl_omega.abs() > 0.01 {
                let rx = s.pos.x - s.swirl_center.x;
                let rz = s.pos.z - s.swirl_center.y;
                let d = s.swirl_omega * dt;
                let (c, sn) = (d.cos(), d.sin());
                s.pos.x = s.swirl_center.x + rx * c - rz * sn;
                s.pos.z = s.swirl_center.y + rx * sn + rz * c;
            }
            s.pos += s.vel * dt;
            // A cinder crossing a room height threshold still belongs to its source floor.
            let floor_y = s
                .source_floor
                .unwrap_or(if s.pos.y < -5.0 { -17.92 } else { 0.08 });
            if s.pos.y < floor_y {
                s.pos.y = floor_y;
                s.vel.y = s.vel.y.abs() * s.restitution;
                s.vel.x *= 0.78;
                s.vel.z *= 0.78;
            }
            s.roll += s.spin * dt;
        }
    }

    let cam_pos = view.camera_position();
    let cam_rot = view.rotation;
    let cam_fwd = (cam_rot * Vec3::Z).normalize_or_zero();

    let sota_physical = sim_res.0.combat_physics_v2_enabled;
    let min_cam_dist = if sim_res.0.player.is_indoors {
        2.45
    } else {
        2.20
    };
    let global_sz_mul = if sota_physical { 1.0 } else { 1.48 };
    let stretch_y_mul = if sota_physical { 0.70 } else { 1.55 };

    for (pe, mut tf, mut vis, mut mat_h) in &mut ent_q {
        let s = pool.slots[pe.0];
        if !s.active {
            *vis = Visibility::Hidden;
            continue;
        }
        let cam_dist = s.pos.distance(cam_pos);
        // Smoothly shrink and hide translucent spark/smoke billboards approaching `PlayCamera`
        // so velocity-stretched particle cones never clip the near plane indoors!
        if cam_dist <= min_cam_dist {
            *vis = Visibility::Hidden;
            continue;
        }
        let near_cam_scale = ((cam_dist - min_cam_dist) / 0.55).clamp(0.0, 1.0);
        let u = (s.age / s.lifetime).clamp(0.0, 1.0);
        let pop = (u / 0.14).min(1.0);
        let fade = (1.0 - ((u - 0.52).max(0.0) / 0.48)).clamp(0.0, 1.0);
        let sz = s.size_start.lerp(s.size_end, u)
            * (pop * (0.34 + 0.66 * fade) * near_cam_scale)
            * global_sz_mul;
        if sz.x < 0.006 || sz.y < 0.004 {
            *vis = Visibility::Hidden;
            continue;
        }
        let is_needle_spark = sota_physical
            && matches!(
                s.kind,
                ParticleKind::GoldFlare
                    | ParticleKind::EmberSpark
                    | ParticleKind::WhiteHotCoreSpark
                    | ParticleKind::JadeSlashSpark
                    | ParticleKind::VioletSpark
                    | ParticleKind::SwordRainStreak
                    | ParticleKind::AzureDragonScale
                    | ParticleKind::StarlightRuneMote
            );
        if is_needle_spark && s.vel.length_squared() <= 0.25 {
            // Hide stalled sparks cleanly so no near-zero-velocity spark falls back to a square diamond quad!
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        tf.translation = s.pos;
        if s.ground_flat {
            tf.rotation = Quat::from_rotation_y(s.roll) * Quat::from_rotation_x(-FRAC_PI_2);
            tf.scale = Vec3::new(sz.x, sz.y, 1.0);
        } else if (s.stretch_vel || is_needle_spark) && s.vel.length_squared() > 0.25 {
            let axis_x = s.vel.normalize();
            let axis_y = cam_fwd.cross(axis_x).normalize_or_zero();
            let axis_z = axis_x.cross(axis_y).normalize_or_zero();
            if axis_y.length_squared() > 0.1 && axis_z.length_squared() > 0.1 {
                tf.rotation = Quat::from_mat3(&Mat3::from_cols(axis_x, axis_y, axis_z));
            } else {
                tf.rotation = cam_rot * Quat::from_rotation_z(s.roll);
            }
            let spd_stretch = (s.vel.length() * 0.14).clamp(1.05, 2.35);
            let scale_x = sz.x * spd_stretch;
            let scale_y = if is_needle_spark {
                // Strict >= 8.3:1 razor-thin forged-steel needle aspect (scale_y <= scale_x * 0.12 — zero diamond quads!)
                (sz.y * stretch_y_mul).min(scale_x * 0.12)
            } else {
                sz.y * stretch_y_mul
            };
            tf.scale = Vec3::new(scale_x, scale_y, 1.0);
        } else {
            tf.rotation = cam_rot * Quat::from_rotation_z(s.roll);
            tf.scale = Vec3::new(sz.x, sz.y, 1.0);
        }
        let desired = &pool.materials[s.kind as usize];
        if mat_h.0 != *desired {
            mat_h.0 = desired.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ground_fire_cinders_stay_at_their_source_elevation() {
        use jianghu_sim::{SimSubstancePool, SimWorld, SubstancePoolKind};
        let mut sim = SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        sim.set_combat_physics_v2_enabled(true);
        sim.substance_pools = vec![SimSubstancePool {
            id: 1,
            kind: SubstancePoolKind::FireSea,
            x_mm: 0,
            y_mm: -5000,
            z_mm: 0,
            radius_mm: 750,
            age_ticks: 24,
            duration_ticks: 90,
        }];
        let before = sim.state_hash();
        let mut app = App::new();
        app.insert_resource(SimRes(sim))
            .insert_resource(FrameSimDelta {
                seconds: 1.0 / 60.,
                move_requested: false,
            })
            .insert_resource(ParticlePool::headless_default())
            .init_resource::<crate::framing::PlayView>()
            .add_systems(Update, tick_particle_pool);
        app.update();
        let pool = app.world().resource::<ParticlePool>();
        let mut cinders = pool
            .slots
            .iter()
            .filter(|s| s.active && s.source_floor == Some(-5.));
        let cinder = cinders.next().expect("the burning pool must emit a cinder");
        assert!(cinders.next().is_none());
        assert!(matches!(cinder.kind, ParticleKind::EmberSpark));
        assert!(cinder.stretch_vel && (-4.88..-4.80).contains(&cinder.pos.y));
        assert!(cinder.pos.xz().length() < 0.75);
        assert_eq!(app.world().resource::<SimRes>().0.state_hash(), before);
    }

    #[test]
    fn scholar_wave_stays_near_the_cast_on_both_render_paths() {
        let start = Vec3::new(-3.2, -11.5, 2.);
        for physical in [false, true] {
            let mut pool = ParticlePool::headless_default();
            pool.burst_for_vfx(SimVfxKind::GuqinResonance, start, 0.6, 3.2, 2, physical);
            assert_eq!(pool.active_count(), 30);
            for p in pool.slots.iter().filter(|s| s.active) {
                assert!(matches!(p.kind, ParticleKind::GoldFlare));
                assert!((p.pos - start).length() < 0.22 && p.vel.is_finite());
                assert!(p.stretch_vel && p.lifetime < 0.6);
            }
        }
    }

    #[test]
    fn w10_particle_pool_burst_for_all_14_sku_vfx_classes() {
        let mut pool = ParticlePool::headless_default();
        assert_eq!(pool.active_count(), 0);
        let mut prev_cursor = 0usize;
        for (idx, &vfx_class) in SkuVfxClass::ALL.iter().enumerate() {
            let pos = Vec3::new(idx as f32 * 1.5, 1.15, 2.0);
            pool.burst_for_sku_vfx(vfx_class, pos, idx as f32 * 0.4, 8_200);
            let emitted = pool.cursor - prev_cursor;
            assert!(
                (4..=12).contains(&emitted),
                "{vfx_class:?} should emit a restrained 4..=12 particle burst (got {emitted})"
            );
            prev_cursor = pool.cursor;
        }
        assert!(pool.active_count() >= 14 * 4 && pool.active_count() <= MAX_PARTICLES);
        for slot in pool.slots.iter().filter(|s| s.active) {
            assert!(
                slot.pos.is_finite()
                    && slot.vel.is_finite()
                    && slot.lifetime > 0.20
                    && slot.size_start.x > 0.0
                    && slot.size_start.x <= 0.40,
                "SKU VFX particle slot must be finite and restrained (size={:?})",
                slot.size_start
            );
        }
    }

    #[test]
    fn w15_sole_dust_and_water_ripples_are_grounded_restrained_and_surface_selective() {
        use crate::loco_sota::FootSide;

        let mut pool = ParticlePool::headless_default();
        let dirt_pos = Vec3::new(4.2, 0.0, -3.5);
        let stone_pos = Vec3::new(10.0, 0.25, 2.0);
        let water_pos = Vec3::new(-6.5, 0.0, 14.0);

        // 1. Dirt sprint HeelStrike emits restrained grounded DustSmoke strictly near `dirt_pos` (NOT HoofDustPuff).
        let dirt_n = pool.emit_locomotion_step(
            &LocomotionStepEvent {
                tick: 12,
                kind: StepEventKind::HeelStrike,
                foot: FootSide::Left,
                world_pos: dirt_pos,
                impact_speed_mps: 5.2,
                surface: FootSurface::Dirt,
                on_stairs: false,
            },
            false,
        );
        assert!(
            (2..=5).contains(&dirt_n),
            "expected 2..=5 sole dust puffs, got {dirt_n}"
        );
        for s in pool.slots.iter().filter(|s| s.active) {
            assert_eq!(s.kind, ParticleKind::DustSmoke);
            assert!(
                s.pos.xz().distance(dirt_pos.xz()) <= 0.16 && s.pos.y <= dirt_pos.y + 0.10,
                "sole dust must spawn tightly at event.world_pos (got {:?} vs {dirt_pos:?})",
                s.pos
            );
            assert!(
                s.size_start.x <= 0.22 && s.size_end.x <= 0.50,
                "sole dust must be smaller & more restrained than horse HoofDustPuff ({:?} -> {:?})",
                s.size_start,
                s.size_end
            );
        }

        // 2. Dry Stone slow stroll emits 0 dust, while dry Stone PivotScuff emits crisp sole dust.
        let mut stone_pool = ParticlePool::headless_default();
        assert_eq!(
            stone_pool.emit_locomotion_step(
                &LocomotionStepEvent {
                    tick: 20,
                    kind: StepEventKind::HeelStrike,
                    foot: FootSide::Right,
                    world_pos: stone_pos,
                    impact_speed_mps: 1.45,
                    surface: FootSurface::Stone,
                    on_stairs: false,
                },
                false,
            ),
            0,
            "calm dry-stone stroll must not spam dust puffs"
        );
        let scuff_n = stone_pool.emit_locomotion_step(
            &LocomotionStepEvent {
                tick: 21,
                kind: StepEventKind::PivotScuff,
                foot: FootSide::Right,
                world_pos: stone_pos,
                impact_speed_mps: 3.1,
                surface: FootSurface::Stone,
                on_stairs: false,
            },
            false,
        );
        assert!((2..=5).contains(&scuff_n));

        // 3. Water HeelStrike & rain-slicked Stone emit ground_flat wet ripples + spray droplets (0 dry dust!).
        let mut water_pool = ParticlePool::headless_default();
        let water_n = water_pool.emit_locomotion_step(
            &LocomotionStepEvent {
                tick: 30,
                kind: StepEventKind::HeelStrike,
                foot: FootSide::Left,
                world_pos: water_pos,
                impact_speed_mps: 2.8,
                surface: FootSurface::Water,
                on_stairs: false,
            },
            false,
        );
        assert!(water_n >= 4);
        assert!(
            water_pool
                .slots
                .iter()
                .filter(|s| s.active)
                .all(|s| s.kind != ParticleKind::DustSmoke),
            "Water footsteps must emit ripples/droplets, never dry dust"
        );
        assert!(
            water_pool
                .slots
                .iter()
                .any(|s| s.active && s.ground_flat && s.pos.xz().distance(water_pos.xz()) < 0.02),
            "Water footsteps must emit ground-flat puddle ripple strictly at event.world_pos"
        );

        let mut rain_pool = ParticlePool::headless_default();
        let rain_n = rain_pool.emit_locomotion_step(
            &LocomotionStepEvent {
                tick: 32,
                kind: StepEventKind::HeelStrike,
                foot: FootSide::Right,
                world_pos: stone_pos,
                impact_speed_mps: 2.4,
                surface: FootSurface::Stone,
                on_stairs: false,
            },
            true,
        );
        assert!(rain_n >= 1);
        assert!(rain_pool.slots.iter().any(|s| s.active && s.ground_flat));

        // 4. Clean swept Timber deck emits 0 dust & 0 puddle ripples.
        let mut timber_pool = ParticlePool::headless_default();
        assert_eq!(
            timber_pool.emit_locomotion_step(
                &LocomotionStepEvent {
                    tick: 40,
                    kind: StepEventKind::HeelStrike,
                    foot: FootSide::Left,
                    world_pos: Vec3::new(0.0, 2.5, 12.0),
                    impact_speed_mps: 4.5,
                    surface: FootSurface::Timber,
                    on_stairs: true,
                },
                false,
            ),
            0
        );
    }

    #[test]
    fn w16_particle_pool_battle_cues_emit_restrained_non_magenta_sparks_and_dust() {
        use jianghu_sim::{CombatBeatKind, EvadeDirection, SimWorld};

        let mut sim = SimWorld::new(42, 128, 16, &jianghu_core::ContentRegistry::default());
        sim.tick = 24;
        sim.battle_cues.push(BattleCueEvent {
            seq: 0,
            tick: 24,
            kind: BattleCueKind::ParryDeflect,
            weapon: WeaponFamily::Jian,
            beat: CombatBeatKind::Riposte,
            evade_dir: EvadeDirection::Forward,
            actor_id: -1,
            target_id: 2,
            x_mm: 1_000,
            y_mm: 0,
            z_mm: -2_000,
            yaw_u16: 0,
            intensity_bps: 9_500,
            hitstop_ticks: 3,
        });
        sim.battle_cues.push(BattleCueEvent {
            seq: 0,
            tick: 24,
            kind: BattleCueKind::EvadeLaunch,
            weapon: WeaponFamily::Jian,
            beat: CombatBeatKind::Light1,
            evade_dir: EvadeDirection::Right,
            actor_id: -1,
            target_id: -1,
            x_mm: 1_000,
            y_mm: 0,
            z_mm: -2_000,
            yaw_u16: 0,
            intensity_bps: 8_500,
            hitstop_ticks: 0,
        });
        let hash_before = sim.state_hash();
        let mut pool = ParticlePool::headless_default();
        let count = pool.emit_battle_cues(&sim);
        assert_eq!(
            count, 8,
            "ParryDeflect (5) + EvadeLaunch (3) must emit 8 particles"
        );
        assert_eq!(
            pool.emit_battle_cues(&sim),
            0,
            "monotonic cursor must prevent duplicate emission"
        );
        assert_eq!(sim.state_hash(), hash_before);
        for slot in pool.slots.iter().filter(|s| s.active) {
            assert!(slot.pos.is_finite() && slot.vel.is_finite());
            assert!(matches!(
                slot.kind,
                ParticleKind::WhiteHotCoreSpark
                    | ParticleKind::GoldFlare
                    | ParticleKind::EmberSpark
                    | ParticleKind::JadeSlashSpark
                    | ParticleKind::DustSmoke
            ));
        }
    }
}
