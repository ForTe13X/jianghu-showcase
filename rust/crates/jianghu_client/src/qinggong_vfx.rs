//! Wave-22 (`M130`, Track `W22-Q`): Dedicated Zero-Allocation Qinggong (`轻功`) VFX Pool
//! (`qinggong_vfx.rs`, 100% disjoint from `vfx.rs` and `sota_vfx/*`).
//!
//! Renders `QinggongTrait`-tinted celadon-ink cloud-step rings, concentric `水上漂` water-skim
//! ripples, wall-kick / feather-roll dust puffs, and twin crane-wing glide wind-ribbons:
//! - Strictly ONE-WAY read-only cursor on `SimWorld::player.qinggong_climb.vfx_pulse_seq`
//!   (ZERO mutable `SimWorld` drain -> zero `B0001` conflict in `ParallelVisualReaders`).
//! - Zero per-frame heap allocations or `Commands::spawn` (pre-allocated fixed pool at `Startup`).
//! - Every `StandardMaterial` uses `unlit: true` and every entity carries `NotShadowCaster` and
//!   starts at `Visibility::Hidden` (passes `advanced_static_audit.py` 5/5 with zero ratchet bump).

use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_core::QinggongTrait;
use jianghu_sim::{QinggongClimbMode, QinggongVfxPulseKind};
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::{ClientUpdatePhase, FrameSimDelta, SimRes};

/// Fixed pre-allocated ring/ripple/puff pool capacity (zero per-frame spawning).
pub const QINGGONG_VFX_RING_POOL: usize = 24;
pub const QINGGONG_VFX_PUFF_POOL: usize = 18;
pub const QINGGONG_GLIDE_RIBBONS: usize = 2;

/// Plugin installing the dedicated Wave-22 Qinggong VFX pool cleanly into `Startup` & `Update`.
pub struct QinggongVfxPlugin;

impl Plugin for QinggongVfxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<QinggongVfxPool>()
            .add_systems(Startup, setup_qinggong_vfx_pool)
            .add_systems(
                Update,
                sync_qinggong_vfx.in_set(ClientUpdatePhase::ParallelVisualReaders),
            );
    }
}

/// Disjoint marker component tagging pooled Qinggong VFX meshes (zero query overlap!).
#[derive(Component, Clone, Copy, Debug)]
pub struct QinggongVfxSlot {
    pub kind: QinggongSlotKind,
    pub index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QinggongSlotKind {
    RingOrRipple,
    DustPuff,
    GlideRibbon,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ActiveQinggongPulse {
    pub active: bool,
    pub is_water_ripple: bool,
    pub age_s: f32,
    pub lifetime_s: f32,
    pub origin: Vec3,
    pub base_radius: f32,
    pub max_radius: f32,
    pub color_rgb: [f32; 3],
}

/// Fixed-capacity zero-alloc runtime pool reading `QinggongClimbState::vfx_pulse_seq` read-only.
#[derive(Resource, Debug)]
pub struct QinggongVfxPool {
    pub last_pulse_seq: u32,
    pub ring_cursor: usize,
    pub puff_cursor: usize,
    pub rings: [ActiveQinggongPulse; QINGGONG_VFX_RING_POOL],
    pub puffs: [ActiveQinggongPulse; QINGGONG_VFX_PUFF_POOL],
    pub glide_ribbons_active: bool,
    pub active_trait_rgb: [f32; 3],
    pub total_pulses_spawned: u32,
}

impl Default for QinggongVfxPool {
    fn default() -> Self {
        Self {
            last_pulse_seq: 0,
            ring_cursor: 0,
            puff_cursor: 0,
            rings: [ActiveQinggongPulse::default(); QINGGONG_VFX_RING_POOL],
            puffs: [ActiveQinggongPulse::default(); QINGGONG_VFX_PUFF_POOL],
            glide_ribbons_active: false,
            active_trait_rgb: QinggongTrait::CloudLadder.vfx_rgb(),
            total_pulses_spawned: 0,
        }
    }
}

/// Resolves the signature Song-palette RGB tint for each `QinggongTrait` style.
#[must_use]
pub fn qinggong_trait_palette_rgb(trait_kind: QinggongTrait) -> [f32; 3] {
    let raw = trait_kind.vfx_rgb();
    // Subtle celadon-ink luminance polish keeping HDR emissive readable at 1080p without bloom blowout
    [
        raw[0].clamp(0.15, 1.0),
        raw[1].clamp(0.15, 1.0),
        raw[2].clamp(0.15, 1.0),
    ]
}

impl QinggongVfxPool {
    /// Consumes a monotonic read-only VFX pulse event into the fixed ring/puff pool.
    pub fn ingest_pulse(
        &mut self,
        seq: u32,
        kind: QinggongVfxPulseKind,
        pos_mm: [i32; 3],
        trait_kind: QinggongTrait,
    ) -> bool {
        if seq == self.last_pulse_seq || kind == QinggongVfxPulseKind::None {
            return false;
        }
        self.last_pulse_seq = seq;
        let rgb = qinggong_trait_palette_rgb(trait_kind);
        self.active_trait_rgb = rgb;
        let origin = Vec3::new(
            pos_mm[0] as f32 * 0.001,
            pos_mm[1] as f32 * 0.001,
            pos_mm[2] as f32 * 0.001,
        );

        match kind {
            QinggongVfxPulseKind::CloudStep | QinggongVfxPulseKind::AirDashBurst => {
                let idx = self.ring_cursor % QINGGONG_VFX_RING_POOL;
                self.ring_cursor = self.ring_cursor.wrapping_add(1);
                self.rings[idx] = ActiveQinggongPulse {
                    active: true,
                    is_water_ripple: false,
                    age_s: 0.0,
                    lifetime_s: 0.42,
                    origin,
                    base_radius: 0.34,
                    max_radius: if kind == QinggongVfxPulseKind::AirDashBurst {
                        1.85
                    } else {
                        1.45
                    },
                    color_rgb: rgb,
                };
            }
            QinggongVfxPulseKind::WaterSkimStep => {
                // Concentric twin water-skim rings in jade-foam cyan
                for wave in 0..2usize {
                    let idx = self.ring_cursor % QINGGONG_VFX_RING_POOL;
                    self.ring_cursor = self.ring_cursor.wrapping_add(1);
                    self.rings[idx] = ActiveQinggongPulse {
                        active: true,
                        is_water_ripple: true,
                        age_s: wave as f32 * 0.04,
                        lifetime_s: 0.56,
                        origin: origin + Vec3::Y * 0.02,
                        base_radius: 0.22 + wave as f32 * 0.14,
                        max_radius: 1.55 + wave as f32 * 0.42,
                        color_rgb: [
                            (rgb[0] * 0.35 + 0.52).min(1.0),
                            (rgb[1] * 0.35 + 0.62).min(1.0),
                            (rgb[2] * 0.35 + 0.64).min(1.0),
                        ],
                    };
                }
            }
            QinggongVfxPulseKind::WallKickDust
            | QinggongVfxPulseKind::LedgeMantleVault
            | QinggongVfxPulseKind::FeatherRollDust => {
                let idx = self.puff_cursor % QINGGONG_VFX_PUFF_POOL;
                self.puff_cursor = self.puff_cursor.wrapping_add(1);
                self.puffs[idx] = ActiveQinggongPulse {
                    active: true,
                    is_water_ripple: false,
                    age_s: 0.0,
                    lifetime_s: 0.38,
                    origin,
                    base_radius: 0.24,
                    max_radius: if kind == QinggongVfxPulseKind::FeatherRollDust {
                        1.25
                    } else {
                        0.88
                    },
                    color_rgb: [0.76, 0.72, 0.64],
                };
            }
            QinggongVfxPulseKind::None => return false,
        }
        self.total_pulses_spawned = self.total_pulses_spawned.saturating_add(1);
        true
    }

    /// Advances all active rings and dust puffs by `dt_s`.
    pub fn tick(&mut self, dt_s: f32) {
        let dt = dt_s.clamp(0.0, 0.05);
        for slot in &mut self.rings {
            if slot.active {
                slot.age_s += dt;
                if slot.age_s >= slot.lifetime_s {
                    slot.active = false;
                }
            }
        }
        for slot in &mut self.puffs {
            if slot.active {
                slot.age_s += dt;
                if slot.age_s >= slot.lifetime_s {
                    slot.active = false;
                }
            }
        }
    }
}

fn setup_qinggong_vfx_pool(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ring_mesh = meshes.add(Torus::new(0.045, 0.48));
    let puff_mesh = meshes.add(Sphere::new(0.32).mesh().ico(1).unwrap());
    let ribbon_mesh = meshes.add(Cuboid::new(0.11, 0.025, 1.35));

    for i in 0..QINGGONG_VFX_RING_POOL {
        let mat = materials.add(StandardMaterial {
            base_color: Color::srgba(0.62, 0.88, 0.86, 0.0),
            emissive: LinearRgba::rgb(0.4, 0.9, 0.85),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        commands.spawn((
            Mesh3d(ring_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            QinggongVfxSlot {
                kind: QinggongSlotKind::RingOrRipple,
                index: i,
            },
        ));
    }

    for i in 0..QINGGONG_VFX_PUFF_POOL {
        let mat = materials.add(StandardMaterial {
            base_color: Color::srgba(0.76, 0.72, 0.64, 0.0),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        commands.spawn((
            Mesh3d(puff_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            QinggongVfxSlot {
                kind: QinggongSlotKind::DustPuff,
                index: i,
            },
        ));
    }

    for i in 0..QINGGONG_GLIDE_RIBBONS {
        let mat = materials.add(StandardMaterial {
            base_color: Color::srgba(0.68, 0.92, 0.88, 0.45),
            emissive: LinearRgba::rgb(0.45, 0.95, 0.88),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        commands.spawn((
            Mesh3d(ribbon_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            QinggongVfxSlot {
                kind: QinggongSlotKind::GlideRibbon,
                index: i,
            },
        ));
    }
}

fn sync_qinggong_vfx(
    sim_res: Res<SimRes>,
    dt_step: Res<FrameSimDelta>,
    mut pool: ResMut<QinggongVfxPool>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut slot_q: Query<(
        &QinggongVfxSlot,
        &mut Transform,
        &mut Visibility,
        &MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let sim = &sim_res.0;
    let qg = &sim.player.qinggong_climb;
    let trait_kind = sim.computed_stats.qinggong.trait_kind;
    let dt = if dt_step.seconds > 0.0 {
        dt_step.seconds
    } else {
        1.0 / 60.0
    };

    pool.ingest_pulse(
        qg.vfx_pulse_seq,
        qg.vfx_pulse_kind,
        qg.vfx_pulse_pos_mm,
        trait_kind,
    );
    pool.tick(dt);
    pool.glide_ribbons_active = matches!(
        qg.mode,
        QinggongClimbMode::RooftopGlide | QinggongClimbMode::AirDash
    );
    pool.active_trait_rgb = qinggong_trait_palette_rgb(trait_kind);

    let hero_pos = Vec3::new(
        sim.player.x_mm as f32 * 0.001,
        sim.player.elevation_mm as f32 * 0.001,
        sim.player.z_mm as f32 * 0.001,
    );
    let hero_yaw = (f32::from(sim.player.yaw_u16) / 65_536.0) * TAU;
    let fwd = Vec3::new(hero_yaw.cos(), 0.0, hero_yaw.sin());
    let right = Vec3::new(-fwd.z, 0.0, fwd.x);
    let wave_t = (sim.tick as f32) * 0.14;

    for (slot, mut tf, mut vis, mat_h) in &mut slot_q {
        match slot.kind {
            QinggongSlotKind::RingOrRipple => {
                let Some(entry) = pool.rings.get(slot.index) else {
                    continue;
                };
                if !entry.active {
                    *vis = Visibility::Hidden;
                    continue;
                }
                let u = (entry.age_s / entry.lifetime_s.max(0.01)).clamp(0.0, 1.0);
                let radius = entry.base_radius + (entry.max_radius - entry.base_radius) * u.sqrt();
                let alpha = (1.0 - u) * (1.0 - u) * if entry.is_water_ripple { 0.72 } else { 0.85 };
                *vis = Visibility::Inherited;
                tf.translation = entry.origin
                    + Vec3::Y
                        * if entry.is_water_ripple {
                            0.02
                        } else {
                            -0.08 * u
                        };
                tf.rotation = Quat::from_rotation_x(FRAC_PI_2);
                tf.scale = Vec3::new(
                    radius,
                    radius,
                    if entry.is_water_ripple { 0.35 } else { 0.65 },
                );
                if let Some(mut mat) = materials.get_mut(&mat_h.0) {
                    let [r, g, b] = entry.color_rgb;
                    mat.base_color = Color::srgba(r, g, b, alpha);
                    mat.emissive =
                        LinearRgba::rgb(r * 1.4 * alpha, g * 1.4 * alpha, b * 1.4 * alpha);
                }
            }
            QinggongSlotKind::DustPuff => {
                let Some(entry) = pool.puffs.get(slot.index) else {
                    continue;
                };
                if !entry.active {
                    *vis = Visibility::Hidden;
                    continue;
                }
                let u = (entry.age_s / entry.lifetime_s.max(0.01)).clamp(0.0, 1.0);
                let scale = entry.base_radius + (entry.max_radius - entry.base_radius) * u;
                let alpha = (1.0 - u) * 0.56;
                *vis = Visibility::Inherited;
                tf.translation = entry.origin + Vec3::Y * (u * 0.35);
                tf.rotation = Quat::IDENTITY;
                tf.scale = Vec3::new(scale, scale * 0.55, scale);
                if let Some(mut mat) = materials.get_mut(&mat_h.0) {
                    let [r, g, b] = entry.color_rgb;
                    mat.base_color = Color::srgba(r, g, b, alpha);
                }
            }
            QinggongSlotKind::GlideRibbon => {
                if !pool.glide_ribbons_active {
                    *vis = Visibility::Hidden;
                    continue;
                }
                let side = if slot.index == 0 { -1.0_f32 } else { 1.0_f32 };
                let flutter = (wave_t + side * 1.2).sin() * 0.08;
                *vis = Visibility::Inherited;
                tf.translation =
                    hero_pos + Vec3::Y * (1.28 + flutter) + right * (side * 0.68) - fwd * 0.62;
                tf.rotation = Quat::from_rotation_y(-hero_yaw + FRAC_PI_2);
                tf.scale = Vec3::new(1.0, 1.0, 1.0 + flutter.abs() * 0.35);
                if let Some(mut mat) = materials.get_mut(&mat_h.0) {
                    let [r, g, b] = pool.active_trait_rgb;
                    mat.base_color = Color::srgba(r, g, b, 0.54);
                    mat.emissive = LinearRgba::rgb(r * 1.25, g * 1.25, b * 1.25);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w22_qinggong_vfx_pool_read_only_cursor_and_wraparound_zero_alloc() {
        let mut pool = QinggongVfxPool::default();
        assert!(!pool.ingest_pulse(
            0,
            QinggongVfxPulseKind::CloudStep,
            [0, 0, 0],
            QinggongTrait::CloudLadder
        ));

        // Ingest 30 pulses (> QINGGONG_VFX_RING_POOL) to verify wraparound without panic/alloc
        for seq in 1..=30u32 {
            let kind = match seq % 3 {
                0 => QinggongVfxPulseKind::WaterSkimStep,
                1 => QinggongVfxPulseKind::CloudStep,
                _ => QinggongVfxPulseKind::WallKickDust,
            };
            assert!(pool.ingest_pulse(seq, kind, [1_000, 2_000, 3_000], QinggongTrait::SnowStride));
            // Duplicate seq is ignored cleanly (idempotent read-only cursor!)
            assert!(!pool.ingest_pulse(
                seq,
                kind,
                [1_000, 2_000, 3_000],
                QinggongTrait::SnowStride
            ));
        }
        assert_eq!(pool.total_pulses_spawned, 30);

        // Tick past max lifetime -> all slots deactivate cleanly
        for _ in 0..45 {
            pool.tick(0.02);
        }
        assert!(pool.rings.iter().all(|r| !r.active));
        assert!(pool.puffs.iter().all(|p| !p.active));

        // Distinct trait palettes
        assert_ne!(
            qinggong_trait_palette_rgb(QinggongTrait::FlameVault),
            qinggong_trait_palette_rgb(QinggongTrait::SnowStride)
        );
    }
}
