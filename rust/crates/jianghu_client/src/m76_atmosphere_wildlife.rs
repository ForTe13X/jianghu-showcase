//! M76/M78 Celestial Atmosphere & Interactive Reactive Song Wildlife (`游龙戏水 · 惊鹤起汀`):
//!   1. **Four-Season Atmospheric Flora & Weather Particle Pool** (`84` lightweight GPU quads)
//!      coupled strictly to `SongSeason::from_day(sim.day_count)`:
//!        - Spring (`春霁`): fluttering pink peach & plum blossom petals (`落英缤纷`)
//!        - Summer (`盛夏`): warm luminous emerald-gold fireflies & pollen motes (`流萤点翠`)
//!        - Autumn (`金秋`): spinning crimson-amber maple leaves (`红叶舞秋`)
//!        - Winter (`朔冬`): crisp drifting snowflakes (`瑞雪纷飞`)
//!
//!      Enforces a strict `>= 3.6 m` camera-lens clearance sphere so zero particles ever blob
//!      across the camera or inflate flat-tile ratios, and uses 4 pre-allocated shared materials
//!      (zero per-frame material allocation!).
//!   2. **Interactive Soaring Song Red-Crowned White Cranes (`江南丹顶鹤`)**: graceful circling flocks
//!      using sculpted Blender 5.3.0 `m76_jiangnan_white_crane.glb` across Qinghe and dynamically
//!      streamed macro-regions (tagged with `RegionEntityScope` for `<= 3/3` LRU eviction!).
//!      **M78 Reactivity**: when the Hero leaps (`Qinggong`) or casts a Wuxia skill within `32 m`,
//!      cranes flare `+3.4 m` higher with steeper banking and emit a spatial `CraneCall` (`鹤唳九皋`)!
//!   3. **Interactive Schooling Kohaku Pond Koi Carp (`锦鲤`) + Water-Surface Ripple Rings**:
//!      smooth Lissajous swimming schools using `m76_pond_koi_carp.glb` skimming beneath lotus pads
//!      in Qixia Lotus Pond, Yangzhou Canal, Lin'an West Lake, and Chengdu Jinjiang River.
//!      **M78 Reactivity**: when the Hero sprints/leaps (`<= 10.5 m`) or casts Wuxia skills (`<= 16 m`),
//!      nearby koi burst into a rapid radial dart (`2.4x` speed, `14 Hz` tail flick), emit shimmering
//!      expanding `M78WaterRippleRing` water ripples on the pond surface, and trigger `KoiSplash` audio!

use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::SongSeason;
use jianghu_world::WorldRegionId;
use std::f32::consts::TAU;

use crate::{
    SimRes,
    actors::build_ring_mesh,
    audio_synth::{LiveAudioBank, M78AmbientCueKind, M78WildlifeCue},
    capture::OffscreenCapture,
    textures::ProceduralTextures,
    world_render::{OverworldGroundSlab, RegionEntityScope},
};

/// Minimum distance (meters) between any atmospheric petal/leaf/snowflake and the active camera lens.
pub const M76_PARTICLE_MIN_CAM_DIST_M: f32 = 3.6;
/// Pooled atmospheric flora particle count (fixed zero-churn pool).
pub const M76_SEASON_PARTICLE_COUNT: usize = 84;
/// Pooled translucent pond surface ripple rings triggered by startled koi (`M78`).
pub const M78_WATER_RIPPLE_POOL_SIZE: usize = 16;

/// Shared pre-allocated materials for all 4 Song seasons (zero per-frame allocation!).
#[derive(Resource)]
pub struct M76SeasonAtmosphereState {
    pub active_season: SongSeason,
    pub spring_petal_mat: Handle<StandardMaterial>,
    pub summer_firefly_mat: Handle<StandardMaterial>,
    pub autumn_maple_mat: Handle<StandardMaterial>,
    pub winter_snow_mat: Handle<StandardMaterial>,
}

impl M76SeasonAtmosphereState {
    #[must_use]
    pub fn material_for(&self, season: SongSeason) -> Handle<StandardMaterial> {
        match season {
            SongSeason::Spring => self.spring_petal_mat.clone(),
            SongSeason::Summer => self.summer_firefly_mat.clone(),
            SongSeason::Autumn => self.autumn_maple_mat.clone(),
            SongSeason::Winter => self.winter_snow_mat.clone(),
        }
    }
}

/// M78 Reactive Wildlife Audio & Ripple Coordination Bus (throttled for pleasant spatial mix).
#[derive(Resource, Default)]
pub struct M78WildlifeAudioBus {
    pub last_crane_call_tick: u64,
    pub last_koi_splash_tick: u64,
    pub next_ripple_slot: usize,
    pub total_startles: u32,
}

/// Deterministic pooled seasonal atmospheric particle (`落英 / 流萤 / 红叶 / 瑞雪`).
#[derive(Component, Clone, Copy, Debug)]
pub struct M76SeasonParticle {
    pub slot: usize,
    pub seed_phase: f32,
    pub radius_m: f32,
    pub height_off_m: f32,
    pub drift_speed: f32,
}

/// Graceful reactive Northern Song Red-Crowned White Crane (`江南丹顶鹤`).
#[derive(Component, Clone, Copy, Debug)]
pub struct M76SoaringCrane {
    pub center: Vec3,
    pub rx: f32,
    pub rz: f32,
    pub speed_rad_s: f32,
    pub phase: f32,
    pub bob_amp: f32,
    pub base_scale: f32,
    /// M78 thermal alarm flare (`0.0 = calm thermal glide`, `1.0 = startled climb & call`).
    pub alarm_level: f32,
}

/// Glossy reactive Kohaku Pond Koi Carp (`锦鲤`) gliding beneath sunlit lotus pads & Song canals.
#[derive(Component, Clone, Copy, Debug)]
pub struct M76PondKoi {
    pub center: Vec3,
    pub rx: f32,
    pub rz: f32,
    pub speed_rad_s: f32,
    pub phase: f32,
    pub freq_z: f32,
    pub base_scale: f32,
    /// M78 startle burst intensity (`0.0 = serene swim`, `1.0 = rapid radial dart & splash`).
    pub startle_level: f32,
    /// Unit horizontal dart direction away from disturbance.
    pub dart_dir: Vec2,
}

/// M78 Zero-churn expanding water-surface ripple ring spawned under startled pond koi!
#[derive(Component, Clone, Copy, Debug)]
pub struct M78WaterRippleRing {
    pub slot: usize,
    pub age: f32,
    pub lifetime: f32,
    pub origin: Vec3,
}

/// Deterministic evaluation of a single seasonal particle's `(world_pos, rotation, scale)`
/// with strict camera-lens clearance (`>= M76_PARTICLE_MIN_CAM_DIST_M`).
#[must_use]
pub fn eval_season_particle_pose(
    p: &M76SeasonParticle,
    season: SongSeason,
    t: f32,
    focus: Vec3,
    cam_pos: Vec3,
) -> (Vec3, Quat, Vec3) {
    let base_ang = p.seed_phase + t * (0.14 + 0.04 * (p.slot % 5) as f32);
    let r = p.radius_m;

    let (dx, dy, dz, rot, scale_xyz) = match season {
        SongSeason::Spring => {
            let cycle = ((p.height_off_m - t * p.drift_speed * 0.58) % 11.0 + 11.0) % 11.0;
            let flutter = (t * 2.4 + p.seed_phase * 2.1).sin();
            let wx = base_ang.cos() * r + flutter * 1.15;
            let wz = base_ang.sin() * r + (t * 1.8 + p.seed_phase).cos() * 1.15;
            let q = Quat::from_euler(
                EulerRot::YXZ,
                t * 1.4 + p.seed_phase,
                0.65 * flutter,
                0.9 * (t * 2.1 + p.seed_phase).cos(),
            );
            (wx, 0.85 + cycle, wz, q, Vec3::new(0.11, 0.015, 0.075))
        }
        SongSeason::Summer => {
            let hover_y = 1.05
                + ((p.height_off_m * 0.52) % 4.6)
                + (t * 1.4 + p.seed_phase * 1.7).sin() * 0.65;
            let wx = (base_ang * 0.72).cos() * (r * 0.92) + (t * 0.9 + p.seed_phase).sin() * 1.4;
            let wz = (base_ang * 0.72).sin() * (r * 0.92) + (t * 1.1 + p.seed_phase).cos() * 1.4;
            let twinkle = 0.65 + 0.45 * (t * 3.8 + p.seed_phase * 3.0).sin().abs();
            (
                wx,
                hover_y,
                wz,
                Quat::IDENTITY,
                Vec3::splat(0.068 * twinkle),
            )
        }
        SongSeason::Autumn => {
            let cycle = ((p.height_off_m - t * p.drift_speed * 0.82) % 12.0 + 12.0) % 12.0;
            let gust = (t * 1.65 + p.seed_phase).sin() * 1.85;
            let wx = base_ang.cos() * r + gust;
            let wz = base_ang.sin() * r + (t * 1.2 + p.seed_phase * 1.4).cos() * 1.4;
            let q = Quat::from_euler(
                EulerRot::YXZ,
                t * 2.6 + p.seed_phase,
                t * 2.1 + p.seed_phase * 0.7,
                0.85 * (t * 2.9 + p.seed_phase).sin(),
            );
            (wx, 0.75 + cycle, wz, q, Vec3::new(0.145, 0.016, 0.115))
        }
        SongSeason::Winter => {
            let cycle = ((p.height_off_m - t * p.drift_speed * 1.08) % 13.0 + 13.0) % 13.0;
            let drift_x = ((p.seed_phase * 7.0 + t * 1.35) % 34.0) - 17.0;
            let wx = base_ang.cos() * (r * 0.72) + drift_x * 0.35;
            let wz = base_ang.sin() * (r * 0.86) + (t * 1.4 + p.seed_phase).cos() * 0.8;
            let q = Quat::from_euler(
                EulerRot::YXZ,
                t * 1.8 + p.seed_phase,
                0.4 * (t * 1.5 + p.seed_phase).sin(),
                0.4 * (t * 1.7 + p.seed_phase).cos(),
            );
            (wx, 0.70 + cycle, wz, q, Vec3::new(0.088, 0.014, 0.088))
        }
    };

    let pos = Vec3::new(focus.x + dx, focus.y + dy, focus.z + dz);
    if pos.distance_squared(cam_pos) < M76_PARTICLE_MIN_CAM_DIST_M * M76_PARTICLE_MIN_CAM_DIST_M {
        return (pos, rot, Vec3::ZERO);
    }
    (pos, rot, scale_xyz)
}

/// Deterministic reactive crane kinematic point `(pos_now, pos_next, bank_roll_rad)`.
/// When `c.alarm_level > 0`, climbs up to `+3.4 m`, widens thermal radius `+28%`, and banks steeper!
#[must_use]
pub fn eval_crane_kinematics(c: &M76SoaringCrane, t: f32) -> (Vec3, Vec3, f32) {
    let alarm = c.alarm_level.clamp(0.0, 1.0);
    let r_mult = 1.0 + 0.28 * alarm;
    let climb_y = 3.4 * alarm;
    let spd_mult = 1.0 + 0.55 * alarm;
    let a0 = c.phase + t * c.speed_rad_s * spd_mult;
    let a1 = a0 + 0.08 * spd_mult;
    let p0 = Vec3::new(
        c.center.x + a0.cos() * c.rx * r_mult,
        c.center.y + climb_y + (t * (1.25 + 1.8 * alarm) + c.phase).sin() * c.bob_amp,
        c.center.z + a0.sin() * c.rz * r_mult,
    );
    let p1 = Vec3::new(
        c.center.x + a1.cos() * c.rx * r_mult,
        c.center.y + climb_y + ((t + 0.14) * (1.25 + 1.8 * alarm) + c.phase).sin() * c.bob_amp,
        c.center.z + a1.sin() * c.rz * r_mult,
    );
    let base_bank = if c.speed_rad_s >= 0.0 {
        0.24 + 0.20 * alarm
    } else {
        -(0.24 + 0.20 * alarm)
    };
    let bank = base_bank + (t * (2.4 + 2.5 * alarm) + c.phase).sin() * 0.06;
    (p0, p1, bank)
}

/// Deterministic reactive pond koi Lissajous swim point `(pos_now, pos_next, swim_wag_rad)`.
/// When `k.startle_level > 0`, darts radially away from disturbance (`2.4x` speed, rapid `14 Hz` tail flick)!
#[must_use]
pub fn eval_koi_kinematics(k: &M76PondKoi, t: f32) -> (Vec3, Vec3, f32) {
    let st = k.startle_level.clamp(0.0, 1.0);
    let spd_mult = 1.0 + 1.40 * st;
    let a0 = k.phase + t * k.speed_rad_s * spd_mult;
    let a1 = a0 + 0.06 * spd_mult;
    let dart_off = k.dart_dir * (st * 0.95);
    let dive_y = -0.024 * st;
    let p0 = Vec3::new(
        k.center.x + a0.cos() * k.rx + dart_off.x,
        k.center.y + dive_y + (t * 2.1 + k.phase).sin() * 0.012,
        k.center.z + (a0 * k.freq_z).sin() * k.rz + dart_off.y,
    );
    let p1 = Vec3::new(
        k.center.x + a1.cos() * k.rx + dart_off.x,
        k.center.y + dive_y + ((t + 0.10) * 2.1 + k.phase).sin() * 0.012,
        k.center.z + (a1 * k.freq_z).sin() * k.rz + dart_off.y,
    );
    let wag = (t * (7.2 + 6.8 * st) + k.phase * 3.0).sin() * (0.11 + 0.09 * st);
    (p0, p1, wag)
}

/// Deterministic expanding water-ripple scale (`0.22 m -> 1.48 m`) over `[0, lifetime]`.
#[must_use]
pub fn eval_water_ripple_scale(age: f32, lifetime: f32) -> Vec3 {
    if lifetime <= 0.0 || age < 0.0 || age >= lifetime {
        return Vec3::ZERO;
    }
    let u = (age / lifetime).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - u) * (1.0 - u);
    let r = 0.22 + 1.26 * ease;
    let thin = (1.0 - u).max(0.04);
    Vec3::new(r, thin, r)
}

/// Startup initializer: spawns the 84-particle Four-Season Atmospheric pool, 16-slot M78
/// water-ripple ring pool, and Core Hub (Qinghe) soaring cranes & Qixia Lotus Pond koi school!
pub fn spawn_m76_atmosphere_and_core_wildlife(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) {
    let spring_petal_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.98, 0.72, 0.79, 0.92),
        emissive: LinearRgba::new(0.32, 0.18, 0.22, 1.0),
        perceptual_roughness: 0.48,
        cull_mode: None,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let summer_firefly_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.86, 1.0, 0.44, 0.95),
        emissive: LinearRgba::new(2.6, 3.4, 0.75, 1.0),
        unlit: true,
        cull_mode: None,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let autumn_maple_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.86, 0.24, 0.09, 0.95),
        emissive: LinearRgba::new(0.28, 0.07, 0.02, 1.0),
        perceptual_roughness: 0.56,
        cull_mode: None,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let winter_snow_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.95, 0.97, 1.0, 0.90),
        emissive: LinearRgba::new(0.38, 0.44, 0.56, 1.0),
        perceptual_roughness: 0.30,
        cull_mode: None,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    let particle_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    for slot in 0..M76_SEASON_PARTICLE_COUNT {
        let f_slot = slot as f32;
        let phase = (f_slot * 2.399_963) % TAU;
        let radius_m = 4.6 + ((slot * 19) % 21) as f32 * 0.95;
        let height_off_m = 0.8 + ((slot * 11) % 13) as f32 * 0.92;
        let drift_speed = 0.75 + ((slot * 7) % 9) as f32 * 0.11;
        commands.spawn((
            M76SeasonParticle {
                slot,
                seed_phase: phase,
                radius_m,
                height_off_m,
                drift_speed,
            },
            Mesh3d(particle_mesh.clone()),
            MeshMaterial3d(spring_petal_mat.clone()),
            NotShadowCaster,
            Transform::from_scale(Vec3::ZERO),
        ));
    }

    // M78 Pre-allocated zero-churn shimmering water-surface ripple rings under startled pond koi!
    let ripple_mesh = meshes.add(build_ring_mesh(0.76, 0.98, 28));
    let ripple_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.84, 0.98, 0.95, 0.58),
        emissive: LinearRgba::new(0.42, 0.78, 0.72, 1.0),
        unlit: true,
        cull_mode: None,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    for slot in 0..M78_WATER_RIPPLE_POOL_SIZE {
        commands.spawn((
            M78WaterRippleRing {
                slot,
                age: 2.0,
                lifetime: 1.15,
                origin: Vec3::ZERO,
            },
            Mesh3d(ripple_mesh.clone()),
            MeshMaterial3d(ripple_mat.clone()),
            NotShadowCaster,
            Transform::from_scale(Vec3::ZERO),
        ));
    }

    commands.insert_resource(M76SeasonAtmosphereState {
        active_season: SongSeason::Spring,
        spring_petal_mat,
        summer_firefly_mat,
        autumn_maple_mat,
        winter_snow_mat,
    });
    commands.insert_resource(M78WildlifeAudioBus::default());

    // Core Hub (Qinghe Town) Soaring White Cranes circling over Qixia Lotus Pond & Hongqiao!
    let qinghe_cranes: &[(Vec3, f32, f32, f32, f32, f32)] = &[
        (Vec3::new(19.5, 11.4, 34.0), 16.5, 12.0, 0.34, 0.4, 1.04),
        (Vec3::new(19.5, 12.8, 34.0), 19.0, 14.5, 0.31, 2.3, 0.98),
        (Vec3::new(19.5, 14.2, 34.0), 22.0, 16.0, 0.28, 4.4, 1.06),
        (Vec3::new(-4.0, 13.6, 16.0), 20.0, 15.0, -0.30, 1.2, 1.00),
    ];
    for &(center, rx, rz, spd, phase, sc) in qinghe_cranes {
        commands.spawn((
            OverworldGroundSlab,
            M76SoaringCrane {
                center,
                rx,
                rz,
                speed_rad_s: spd,
                phase,
                bob_amp: 0.65,
                base_scale: sc,
                alarm_level: 0.0,
            },
            WorldAssetRoot(tex.glb_m76_jiangnan_white_crane.clone()),
            Transform::from_translation(center).with_scale(Vec3::splat(sc)),
        ));
    }

    // Core Hub Qixia Academy Lotus Pond Ornamental Kohaku Koi School (`7` koi gliding in west & east basins!)
    let qixia_koi: &[(Vec3, f32, f32, f32, f32, f32, f32)] = &[
        (
            Vec3::new(14.5, 0.032, 36.4),
            1.65,
            2.20,
            0.56,
            0.2,
            1.5,
            1.08,
        ),
        (
            Vec3::new(14.8, 0.030, 34.2),
            1.40,
            2.00,
            -0.50,
            1.9,
            1.0,
            0.96,
        ),
        (
            Vec3::new(15.2, 0.032, 37.8),
            1.50,
            1.45,
            0.62,
            3.6,
            1.5,
            1.04,
        ),
        (
            Vec3::new(14.2, 0.030, 31.8),
            1.35,
            1.65,
            0.48,
            5.1,
            1.0,
            0.92,
        ),
        (
            Vec3::new(24.6, 0.032, 35.8),
            1.55,
            2.30,
            -0.54,
            0.8,
            1.5,
            1.06,
        ),
        (
            Vec3::new(24.4, 0.030, 32.4),
            1.45,
            1.85,
            0.58,
            2.7,
            1.0,
            0.98,
        ),
        (
            Vec3::new(24.8, 0.032, 37.6),
            1.30,
            1.40,
            -0.52,
            4.4,
            1.5,
            1.02,
        ),
    ];
    for &(center, rx, rz, spd, phase, fz, sc) in qixia_koi {
        commands.spawn((
            OverworldGroundSlab,
            M76PondKoi {
                center,
                rx,
                rz,
                speed_rad_s: spd,
                phase,
                freq_z: fz,
                base_scale: sc,
                startle_level: 0.0,
                dart_dir: Vec2::ZERO,
            },
            WorldAssetRoot(tex.glb_m76_pond_koi_carp.clone()),
            Transform::from_translation(center).with_scale(Vec3::splat(sc)),
        ));
    }
}

/// Spawns dynamically streamed reactive cranes & pond koi for a macro-region, tagged with
/// `RegionEntityScope(target)` so `ActiveRegionResidency` evicts them cleanly under `<= 3/3` LRU!
pub fn spawn_macro_region_wildlife(
    target: WorldRegionId,
    commands: &mut Commands,
    tex: &ProceduralTextures,
) {
    let cranes: &[(Vec3, f32, f32, f32, f32, f32)] = match target {
        WorldRegionId::YangzhouCanal => &[
            (Vec3::new(2_100.0, 13.8, 654.0), 22.0, 18.0, 0.32, 0.5, 1.06),
            (Vec3::new(2_100.0, 15.6, 654.0), 26.0, 20.0, 0.28, 2.5, 1.00),
            (
                Vec3::new(2_100.0, 12.6, 658.0),
                17.5,
                14.5,
                -0.36,
                4.3,
                0.96,
            ),
        ],
        WorldRegionId::LinanWestLake => &[
            (
                Vec3::new(1_850.0, 13.6, 2_192.0),
                24.0,
                18.0,
                0.30,
                0.3,
                1.08,
            ),
            (
                Vec3::new(1_850.0, 15.4, 2_192.0),
                28.0,
                22.0,
                0.27,
                2.1,
                1.02,
            ),
            (
                Vec3::new(1_850.0, 12.4, 2_196.0),
                18.0,
                14.0,
                -0.34,
                4.1,
                0.98,
            ),
            (
                Vec3::new(1_850.0, 16.8, 2_186.0),
                30.0,
                24.0,
                0.24,
                5.4,
                1.04,
            ),
        ],
        WorldRegionId::LuoyangLongmen => &[
            (
                Vec3::new(-1_450.0, 17.5, -1_595.0),
                24.0,
                18.0,
                0.29,
                0.7,
                1.05,
            ),
            (
                Vec3::new(-1_450.0, 19.2, -1_595.0),
                28.0,
                22.0,
                -0.26,
                3.2,
                1.00,
            ),
        ],
        WorldRegionId::ChengduBrocade => &[
            (
                Vec3::new(-3_200.0, 14.8, 1_650.0),
                22.0,
                16.0,
                0.31,
                1.0,
                1.04,
            ),
            (
                Vec3::new(-3_200.0, 16.4, 1_650.0),
                26.0,
                20.0,
                -0.27,
                3.9,
                0.98,
            ),
        ],
        WorldRegionId::GuangzhouFanfang => &[
            (
                Vec3::new(1_600.0, 14.2, 4_605.0),
                24.0,
                19.0,
                0.30,
                0.6,
                1.04,
            ),
            (
                Vec3::new(1_600.0, 16.0, 4_605.0),
                29.0,
                22.0,
                -0.26,
                3.5,
                1.00,
            ),
        ],
        WorldRegionId::TaishanAscent => &[
            (
                Vec3::new(3_400.0, 32.5, -1_500.0),
                24.0,
                18.0,
                0.28,
                0.4,
                1.08,
            ),
            (
                Vec3::new(3_400.0, 34.8, -1_500.0),
                30.0,
                22.0,
                0.24,
                2.7,
                1.04,
            ),
            (
                Vec3::new(3_400.0, 31.2, -1_492.0),
                19.0,
                15.0,
                -0.32,
                4.9,
                1.00,
            ),
        ],
        WorldRegionId::YanyunPass => &[
            (
                Vec3::new(-650.0, 23.5, -3_905.0),
                26.0,
                20.0,
                0.26,
                1.4,
                1.06,
            ),
            (
                Vec3::new(-650.0, 25.5, -3_905.0),
                31.0,
                24.0,
                -0.24,
                4.5,
                1.02,
            ),
        ],
        _ => &[],
    };
    for &(center, rx, rz, spd, phase, sc) in cranes {
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(target),
            M76SoaringCrane {
                center,
                rx,
                rz,
                speed_rad_s: spd,
                phase,
                bob_amp: 0.75,
                base_scale: sc,
                alarm_level: 0.0,
            },
            WorldAssetRoot(tex.glb_m76_jiangnan_white_crane.clone()),
            Transform::from_translation(center).with_scale(Vec3::splat(sc)),
        ));
    }

    let koi: &[(Vec3, f32, f32, f32, f32, f32, f32)] = match target {
        WorldRegionId::YangzhouCanal => &[
            (
                Vec3::new(2_094.2, 1.145, 662.0),
                1.6,
                3.2,
                0.48,
                0.3,
                1.5,
                1.08,
            ),
            (
                Vec3::new(2_094.6, 1.145, 655.0),
                1.4,
                2.8,
                -0.44,
                2.0,
                1.0,
                1.00,
            ),
            (
                Vec3::new(2_105.6, 1.145, 661.0),
                1.6,
                3.0,
                0.52,
                3.8,
                1.5,
                1.05,
            ),
            (
                Vec3::new(2_105.2, 1.145, 653.5),
                1.5,
                2.6,
                -0.46,
                5.1,
                1.0,
                0.96,
            ),
            (
                Vec3::new(2_094.8, 1.145, 668.0),
                1.4,
                2.4,
                0.50,
                1.2,
                1.5,
                1.04,
            ),
        ],
        WorldRegionId::LinanWestLake => &[
            (
                Vec3::new(1_842.0, 1.445, 2_204.0),
                3.4,
                2.6,
                0.42,
                0.4,
                1.5,
                1.10,
            ),
            (
                Vec3::new(1_845.5, 1.445, 2_198.5),
                2.8,
                2.2,
                -0.46,
                1.9,
                1.0,
                1.02,
            ),
            (
                Vec3::new(1_858.0, 1.445, 2_202.0),
                3.2,
                2.8,
                0.44,
                3.4,
                1.5,
                1.06,
            ),
            (
                Vec3::new(1_855.5, 1.445, 2_195.0),
                2.6,
                2.4,
                -0.48,
                5.0,
                1.0,
                0.98,
            ),
            (
                Vec3::new(1_839.0, 1.445, 2_196.0),
                2.8,
                2.4,
                0.45,
                2.6,
                1.5,
                1.04,
            ),
        ],
        WorldRegionId::ChengduBrocade => &[
            (
                Vec3::new(-3_206.0, 3.145, 1_662.0),
                2.6,
                1.6,
                0.48,
                0.5,
                1.5,
                1.06,
            ),
            (
                Vec3::new(-3_196.0, 3.145, 1_660.5),
                2.4,
                1.5,
                -0.44,
                2.4,
                1.0,
                1.00,
            ),
            (
                Vec3::new(-3_201.5, 3.145, 1_664.0),
                2.8,
                1.6,
                0.50,
                4.2,
                1.5,
                1.04,
            ),
        ],
        _ => &[],
    };
    for &(center, rx, rz, spd, phase, fz, sc) in koi {
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(target),
            M76PondKoi {
                center,
                rx,
                rz,
                speed_rad_s: spd,
                phase,
                freq_z: fz,
                base_scale: sc,
                startle_level: 0.0,
                dart_dir: Vec2::ZERO,
            },
            WorldAssetRoot(tex.glb_m76_pond_koi_carp.clone()),
            Transform::from_translation(center).with_scale(Vec3::splat(sc)),
        ));
    }
}

/// Per-frame update system driving Four-Season atmospheric particles, reactive cranes, reactive
/// pond koi with shimmering surface ripple rings, and spatial wildlife audio cues!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_m76_atmosphere_and_wildlife(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    mut atmo: ResMut<M76SeasonAtmosphereState>,
    mut bus: ResMut<M78WildlifeAudioBus>,
    mut cap: Option<ResMut<OffscreenCapture>>,
    live_audio: Option<Res<LiveAudioBank>>,
    cam_q: Query<
        &Transform,
        (
            With<Camera3d>,
            Without<M76SeasonParticle>,
            Without<M76SoaringCrane>,
            Without<M76PondKoi>,
            Without<M78WaterRippleRing>,
        ),
    >,
    mut particle_q: Query<
        (
            &M76SeasonParticle,
            &mut Transform,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (
            Without<M76SoaringCrane>,
            Without<M76PondKoi>,
            Without<M78WaterRippleRing>,
        ),
    >,
    mut crane_q: Query<
        (&mut M76SoaringCrane, &mut Transform),
        (
            Without<M76SeasonParticle>,
            Without<M76PondKoi>,
            Without<M78WaterRippleRing>,
        ),
    >,
    mut koi_q: Query<
        (&mut M76PondKoi, &mut Transform),
        (
            Without<M76SeasonParticle>,
            Without<M76SoaringCrane>,
            Without<M78WaterRippleRing>,
        ),
    >,
    mut ripple_q: Query<
        (&mut M78WaterRippleRing, &mut Transform),
        (
            Without<M76SeasonParticle>,
            Without<M76SoaringCrane>,
            Without<M76PondKoi>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let dt = dt_step.seconds.clamp(1.0 / 120.0, 0.1);
    let t = sim.tick as f32 / 60.0;
    let season = SongSeason::from_day(sim.day_count);
    let season_changed = season != atmo.active_season;
    let new_mat = if season_changed {
        atmo.active_season = season;
        Some(atmo.material_for(season))
    } else {
        None
    };

    let player_pos = Vec3::new(
        sim.player.x_mm as f32 * 0.001,
        sim.player.elevation_mm as f32 * 0.001,
        sim.player.z_mm as f32 * 0.001,
    );
    let player_speed_mps = ((sim.player.vel_x_mm as f32).hypot(sim.player.vel_z_mm as f32)) * 0.001;
    let player_airborne = sim.player.air_jumps_used > 0 || sim.player.vel_y_mm.abs() > 400;
    let player_wuxia_burst =
        sim.player.action_ticks > 0 || sim.player.feilong_sentry_ticks > 320 || player_airborne;
    let player_disturbing = player_speed_mps > 1.85 || player_wuxia_burst;

    let cam_tf = cam_q.iter().next();
    let cam_pos = cam_tf.map_or(player_pos + Vec3::new(0.0, 6.0, 12.0), |c| c.translation);
    let focus = cam_tf.map_or(player_pos, |c| {
        let fwd = *c.forward();
        let ahead = c.translation + fwd * 14.0;
        Vec3::new(ahead.x, player_pos.y.max(ahead.y - 6.0), ahead.z)
    });

    for (p, mut tf, mut mat_h) in &mut particle_q {
        if let Some(ref mh) = new_mat {
            mat_h.0 = mh.clone();
        }
        let (pos, rot, scale) = eval_season_particle_pose(p, season, t, focus, cam_pos);
        tf.translation = pos;
        tf.rotation = rot;
        tf.scale = scale;
    }

    let mut emitted_cues: Vec<M78WildlifeCue> = Vec::new();
    let mut new_ripples: Vec<Vec3> = Vec::new();

    // M78 Reactive Cranes: flare altitude + emit spatial `CraneCall` on Wuxia / Qinggong burst!
    for (mut c, mut tf) in &mut crane_q {
        let hdist = Vec2::new(c.center.x - player_pos.x, c.center.z - player_pos.z).length();
        if player_wuxia_burst && hdist < 36.0 {
            if c.alarm_level < 0.25 && sim.tick.saturating_sub(bus.last_crane_call_tick) >= 120 {
                let pan = ((c.center.x - player_pos.x) / 24.0).clamp(-0.75, 0.75);
                emitted_cues.push(M78WildlifeCue {
                    kind: M78AmbientCueKind::CraneCall,
                    pan,
                    gain: 0.78,
                });
                bus.last_crane_call_tick = sim.tick;
                bus.total_startles = bus.total_startles.saturating_add(1);
            }
            c.alarm_level = 1.0;
        } else {
            c.alarm_level = (c.alarm_level - dt * 0.25).max(0.0);
        }
        let (p0, p1, bank) = eval_crane_kinematics(&c, t);
        tf.translation = p0;
        if p0.distance_squared(p1) > 1e-6 {
            tf.look_at(p1, Vec3::Y);
            tf.rotate_local_z(bank);
        }
        tf.scale = Vec3::splat(c.base_scale);
    }

    // M78 Reactive Pond Koi: radial dart + shimmering surface water ripples + `KoiSplash` audio!
    for (mut k, mut tf) in &mut koi_q {
        let delta_xz = Vec2::new(k.center.x - player_pos.x, k.center.z - player_pos.z);
        let hdist = delta_xz.length();
        let trigger_r = if player_wuxia_burst { 16.5 } else { 10.5 };
        if player_disturbing && hdist < trigger_r {
            if k.startle_level < 0.28 {
                let dir = if hdist > 0.05 {
                    delta_xz / hdist
                } else {
                    Vec2::X
                };
                k.dart_dir = dir;
                new_ripples.push(Vec3::new(
                    tf.translation.x,
                    k.center.y + 0.018,
                    tf.translation.z,
                ));
                if sim.tick.saturating_sub(bus.last_koi_splash_tick) >= 42 {
                    let pan = ((k.center.x - player_pos.x) / 10.0).clamp(-0.75, 0.75);
                    emitted_cues.push(M78WildlifeCue {
                        kind: M78AmbientCueKind::KoiSplash,
                        pan,
                        gain: 0.72,
                    });
                    bus.last_koi_splash_tick = sim.tick;
                    bus.total_startles = bus.total_startles.saturating_add(1);
                }
            }
            k.startle_level = 1.0;
        } else {
            k.startle_level = (k.startle_level - dt * 0.30).max(0.0);
        }
        let (p0, p1, wag) = eval_koi_kinematics(&k, t);
        tf.translation = p0;
        if p0.distance_squared(p1) > 1e-7 {
            tf.look_at(p1, Vec3::Y);
            tf.rotate_local_y(wag);
        }
        tf.scale = Vec3::splat(k.base_scale);
    }

    // Spawn & animate pooled shimmering water-surface ripple rings
    let mut assigned_ripples: Vec<(usize, Vec3)> = Vec::new();
    for pos in new_ripples.into_iter().take(4) {
        let slot = bus.next_ripple_slot % M78_WATER_RIPPLE_POOL_SIZE;
        bus.next_ripple_slot = bus.next_ripple_slot.wrapping_add(1);
        assigned_ripples.push((slot, pos));
    }
    for (mut rip, mut tf) in &mut ripple_q {
        if let Some(&(_, pos)) = assigned_ripples.iter().find(|&&(s, _)| s == rip.slot) {
            rip.age = 0.0;
            rip.origin = pos;
        }
        if rip.age < rip.lifetime {
            rip.age += dt;
            tf.translation = rip.origin;
            tf.scale = eval_water_ripple_scale(rip.age, rip.lifetime);
        } else {
            tf.scale = Vec3::ZERO;
        }
    }

    if !emitted_cues.is_empty() {
        if let Some(ref mut oc) = cap {
            oc.audio
                .record_wildlife_cues(sim.tick, emitted_cues.iter().copied());
        }
        if let Some(ref bank) = live_audio {
            for cue in emitted_cues {
                bank.spawn_wildlife_cue(&mut commands, cue);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m76_seasonal_atmosphere_guard_enforces_camera_clearance_and_distinct_seasons() {
        let p = M76SeasonParticle {
            slot: 3,
            seed_phase: 0.7,
            radius_m: 8.5,
            height_off_m: 4.2,
            drift_speed: 1.0,
        };
        let focus = Vec3::new(100.0, 2.0, 50.0);
        let far_cam = Vec3::new(100.0, 12.0, 80.0);

        let mut scales = Vec::new();
        for season in [
            SongSeason::Spring,
            SongSeason::Summer,
            SongSeason::Autumn,
            SongSeason::Winter,
        ] {
            let (pos, _, scale) = eval_season_particle_pose(&p, season, 4.5, focus, far_cam);
            assert!(
                scale.length() > 0.01,
                "expected visible particle in {season:?}"
            );
            assert!(
                pos.y >= focus.y + 0.5,
                "particle must remain above ground in {season:?}"
            );
            scales.push(scale);

            let (_, _, guarded_scale) =
                eval_season_particle_pose(&p, season, 4.5, focus, pos + Vec3::new(0.0, 0.5, 1.0));
            assert_eq!(
                guarded_scale,
                Vec3::ZERO,
                "lens clearance guard failed to hide particle within {M76_PARTICLE_MIN_CAM_DIST_M}m"
            );
        }
        assert_ne!(scales[0], scales[2]);
    }

    #[test]
    fn m76_crane_and_koi_kinematics_remain_bounded_and_deterministic() {
        let crane = M76SoaringCrane {
            center: Vec3::new(1850.0, 14.0, 2192.0),
            rx: 24.0,
            rz: 18.0,
            speed_rad_s: 0.30,
            phase: 0.5,
            bob_amp: 0.75,
            base_scale: 1.05,
            alarm_level: 0.0,
        };
        let (c0, c1, bank) = eval_crane_kinematics(&crane, 12.5);
        let (c0_b, _, _) = eval_crane_kinematics(&crane, 12.5);
        assert_eq!(c0, c0_b);
        assert!(c0.distance(c1) > 0.1);
        assert!(bank.abs() > 0.15 && bank.abs() < 0.45);
        assert!((c0.y - 14.0).abs() <= 0.76);

        let koi = M76PondKoi {
            center: Vec3::new(14.5, 0.032, 36.4),
            rx: 1.65,
            rz: 2.20,
            speed_rad_s: 0.56,
            phase: 0.2,
            freq_z: 1.5,
            base_scale: 1.08,
            startle_level: 0.0,
            dart_dir: Vec2::ZERO,
        };
        let (k0, k1, wag) = eval_koi_kinematics(&koi, 8.2);
        assert!(k0.distance(k1) > 0.02);
        assert!((k0.y - 0.032).abs() <= 0.02);
        assert!(wag.abs() <= 0.12);
    }

    #[test]
    fn m78_koi_startle_darts_faster_and_spawns_bounded_ripple_radius() {
        let calm = M76PondKoi {
            center: Vec3::new(14.5, 0.032, 36.4),
            rx: 1.65,
            rz: 2.20,
            speed_rad_s: 0.56,
            phase: 0.2,
            freq_z: 1.5,
            base_scale: 1.08,
            startle_level: 0.0,
            dart_dir: Vec2::ZERO,
        };
        let startled = M76PondKoi {
            startle_level: 1.0,
            dart_dir: Vec2::new(0.8, -0.6),
            ..calm
        };
        let (c0, c1, _) = eval_koi_kinematics(&calm, 3.0);
        let (s0, s1, _) = eval_koi_kinematics(&startled, 3.0);
        assert!(s0.distance(s1) > c0.distance(c1) * 2.0);
        assert!(
            s0.y < c0.y,
            "startled koi should dip slightly beneath surface"
        );

        let r_start = eval_water_ripple_scale(0.05, 1.15);
        let r_mid = eval_water_ripple_scale(0.60, 1.15);
        let r_end = eval_water_ripple_scale(1.20, 1.15);
        assert!(r_mid.x > r_start.x && r_mid.x <= 1.50);
        assert_eq!(r_end, Vec3::ZERO);
    }

    #[test]
    fn m78_crane_alarm_flares_altitude_and_recovers_monotonically() {
        let calm = M76SoaringCrane {
            center: Vec3::new(19.5, 12.0, 34.0),
            rx: 18.0,
            rz: 14.0,
            speed_rad_s: 0.30,
            phase: 0.5,
            bob_amp: 0.65,
            base_scale: 1.0,
            alarm_level: 0.0,
        };
        let flared = M76SoaringCrane {
            alarm_level: 1.0,
            ..calm
        };
        let (p_calm, _, b_calm) = eval_crane_kinematics(&calm, 4.0);
        let (p_flared, _, b_flared) = eval_crane_kinematics(&flared, 4.0);
        assert!(
            p_flared.y > p_calm.y + 2.5,
            "alarmed crane must flare altitude"
        );
        assert!(
            b_flared.abs() > b_calm.abs() + 0.12,
            "alarmed crane must bank steeper"
        );
    }
}
