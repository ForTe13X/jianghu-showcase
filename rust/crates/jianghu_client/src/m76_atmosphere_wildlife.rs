//! M76/M78 Celestial Atmosphere & Interactive Reactive Song Wildlife (`游龙戏水 · 惊鹤起汀`):
//!   1. **Four-Season Atmospheric Flora & Weather Particle Pool** (`84` instances sharing leaf, petal and mote meshes)
//!      coupled strictly to `SongSeason::from_day(sim.day_count)`:
//!        - Spring (`春霁`): fluttering pink peach & plum blossom petals (`落英缤纷`)
//!        - Summer (`盛夏`): warm luminous emerald-gold fireflies & pollen motes (`流萤点翠`)
//!        - Autumn (`金秋`): spinning crimson-amber maple leaves (`红叶舞秋`)
//!        - Winter (`朔冬`): crisp drifting snowflakes (`瑞雪纷飞`)
//!
//!      Weather follows a world-space field. Fade near its wrap edges,
//!      where a fall restarts, and within 3.6 m of the lens.
//!   2. **Interactive Soaring Song Red-Crowned White Cranes (`江南丹顶鹤`)**: graceful circling flocks
//!      using sculpted Blender 5.3.0 `m76_jiangnan_white_crane.glb` across Qinghe and dynamically
//!      streamed macro-regions (tagged with `RegionEntityScope` for `<= 3/3` LRU eviction!).
//!      **M78 Reactivity**: when the Hero leaps (`Qinggong`) or casts a Wuxia skill within `36 m`,
//!      cranes flare `+3.4 m` higher with steeper banking and emit a spatial `CraneCall` (`鹤唳九皋`)!
//!   3. **Interactive Schooling Kohaku Pond Koi Carp (`锦鲤`) + Water-Surface Ripple Rings**:
//!      smooth Lissajous swimming schools using `m76_pond_koi_carp.glb` skimming beneath lotus pads
//!      in Qixia Lotus Pond, Yangzhou Canal, Lin'an West Lake, and Chengdu Jinjiang River.
//!      **M78 Reactivity**: when the Hero sprints/leaps (`<= 10.5 m`) or casts Wuxia skills (`<= 16 m`),
//!      nearby koi burst into a rapid radial dart (`2.4x` speed, `14 Hz` tail flick), emit shimmering
//!      expanding `M78WaterRippleRing` water ripples on the pond surface, and trigger `KoiSplash` audio!

use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::{
    LanternBoatLive, RiverLanternLive, SongSeason, WISHING_LANTERN_POOL, WishingLanternLive,
};
use jianghu_world::{WorldRegionId, linan as lake};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::{
    SimRes,
    audio_synth::{LiveAudioBank, M78AmbientCueKind, M78WildlifeCue},
    capture::OffscreenCapture,
    textures::ProceduralTextures,
    world_render::{OverworldGroundSlab, RegionEntityScope},
};

mod breeze;

/// Minimum distance (meters) between any atmospheric petal/leaf/snowflake and the active camera lens.
pub const M76_PARTICLE_MIN_CAM_DIST_M: f32 = 3.6;
/// Pooled atmospheric flora particle count (fixed zero-churn pool).
pub const M76_SEASON_PARTICLE_COUNT: usize = 84;
/// Pooled translucent pond surface ripple rings triggered by startled koi (`M78`).
pub const M78_WATER_RIPPLE_POOL_SIZE: usize = 16;
/// Minimum vertical flight clearance (meters above local ground/water) ensuring soaring cranes
/// stay cleanly above Northern Song pitched eaves, multi-storey winehouses, and arched bridges (`VIS-12`).
pub const M76_CRANE_MIN_ROOF_CLEARANCE_M: f32 = 15.0;

/// Shared pre-allocated materials for all 4 Song seasons (zero per-frame allocation!).
#[derive(Resource)]
pub struct M76SeasonAtmosphereState {
    pub active_season: SongSeason,
    pub spring_petal_mat: Handle<StandardMaterial>,
    pub summer_firefly_mat: Handle<StandardMaterial>,
    pub autumn_maple_mat: Handle<StandardMaterial>,
    pub winter_snow_mat: Handle<StandardMaterial>,
    petal: Handle<Mesh>,
    leaf: Handle<Mesh>,
    mote: Handle<Mesh>,
    ripples: [Handle<StandardMaterial>; breeze::STEPS],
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

/// Integral of the reaction envelope in seconds. A sudden alarm changes
/// angular speed going forward, never the angle already flown or swum.
#[derive(Clone, Copy, Default, Debug)]
struct Reaction {
    seconds: f32,
    rising: bool,
}

impl Reaction {
    fn advance(&mut self, level: f32, close: bool, dt: f32, rise: f32, decay: f32) -> (f32, bool) {
        if dt <= 0. {
            return (level, false);
        }
        let triggered = close && level < 0.25 && !self.rising;
        self.rising |= close;
        let next = if self.rising {
            let peak = (level + dt * rise).min(1.);
            self.rising = peak < 1.;
            peak
        } else {
            (level - dt * decay).max(0.)
        };
        self.seconds += dt * 0.5 * (level + next);
        (next, triggered)
    }
}

/// Graceful reactive Northern Song Red-Crowned White Crane (`江南丹顶鹤`).
#[derive(Component, Clone, Copy, Debug)]
pub struct M76SoaringCrane {
    reaction: Reaction,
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

/// Marker placed on articulated wing/tail child entities of `m76_jiangnan_white_crane.glb` so
/// `sync_m76_atmosphere_and_wildlife` drives smooth wing-flap transforms with disjoint query access.
#[derive(Component, Clone, Copy, Debug)]
pub struct CraneWingPart;

/// Cached articulated wing & tail child entity handles bound once when `m76_jiangnan_white_crane.glb` loads.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct CraneWingRig {
    pub inner_l: Option<Entity>,
    pub inner_r: Option<Entity>,
    pub outer_l: Option<Entity>,
    pub outer_r: Option<Entity>,
    pub tail: Option<Entity>,
}

/// Deterministic articulated wingbeat & soaring glide angles (radians) for a Northern Song white crane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CraneWingPose {
    /// Inner wing roll angle (`+rad` lifts right wing `+X` upward, mirrored `-rad` for left wing `-X`).
    pub inner_flap_rad: f32,
    /// Phase-lagged wrist/outer-wing flex angle (`+rad` curls right wingtip upward, mirrored for left).
    pub outer_flap_rad: f32,
    /// Subtle aerodynamic wing pitch (pronation on downstroke, supination on recovery).
    pub wing_pitch_rad: f32,
    /// Tail fan pitch stabilization counter-balancing wingbeat lift & thermal climbs.
    pub tail_pitch_rad: f32,
}

/// Evaluates graceful alternating active wingbeats and thermal soaring glides for `m76_jiangnan_white_crane.glb`.
/// When `alarm > 0`, cranes transition immediately into vigorous climbing wingbeats.
#[must_use]
pub fn eval_crane_wing_articulation(
    phase: f32,
    t: f32,
    alarm: f32,
    reaction_seconds: f32,
) -> CraneWingPose {
    let alarm = alarm.clamp(0.0, 1.0);
    // Smooth soar-vs-flap duty cycle: alternate ~5s gentle glides with ~4s rhythmic beats; always flap on alarm
    let duty_wave = ((t * 0.52 + phase * 1.37).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
    let flap_blend = (duty_wave * duty_wave * (3.0 - 2.0 * duty_wave) * 0.85 + 0.15)
        .max(alarm)
        .clamp(0.15, 1.0);
    // Continuous phase integral: ~1.35 Hz calm -> ~2.45 Hz startled climb (never jumps on alarm!)
    let beat_ang = (t * 8.48 + reaction_seconds * 6.90) + phase * 2.1;
    let glide_dihedral = 0.08 + 0.04 * (t * 0.8 + phase).sin();
    let amp_inner = (0.34 + 0.14 * alarm) * flap_blend;
    let amp_outer = (0.42 + 0.16 * alarm) * flap_blend;

    // Asymmetric natural downstroke (stronger pull down) + phase-lagged wrist whip (+0.62 rad lag)
    let raw_in = beat_ang.sin() - 0.16 * (beat_ang * 2.0).sin();
    let raw_out = (beat_ang - 0.62).sin();
    let inner_flap_rad = glide_dihedral * (1.0 - 0.55 * flap_blend) + raw_in * amp_inner;
    let outer_flap_rad = 0.10 * (1.0 - 0.5 * flap_blend) + raw_out * amp_outer;
    let wing_pitch_rad = -(beat_ang.cos()) * (0.11 + 0.05 * alarm) * flap_blend;
    let tail_pitch_rad = -0.06 * alarm - raw_in * 0.08 * flap_blend;

    CraneWingPose {
        inner_flap_rad,
        outer_flap_rad,
        wing_pitch_rad,
        tail_pitch_rad,
    }
}

/// Ensures a crane orbit center stays safely above local ground/water plus roof/bridge clearance (`VIS-12`).
#[inline]
#[must_use]
pub fn enforce_crane_roof_clearance(center_y: f32, ground_y: f32) -> f32 {
    center_y.max(ground_y + M76_CRANE_MIN_ROOF_CLEARANCE_M)
}

/// Glossy reactive Kohaku Pond Koi Carp (`锦鲤`) gliding beneath sunlit lotus pads & Song canals.
#[derive(Component, Clone, Copy, Debug)]
pub struct M76PondKoi {
    reaction: Reaction,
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

/// M82 Drifting Northern Song wooden lotus river-lantern (`西湖放河灯`), coupled to `sim.festivals.river_lanterns[sim_idx]`.
#[derive(Component, Clone, Copy, Debug)]
pub struct M82RiverLanternVis {
    pub sim_idx: usize,
}

/// M82 Painted Northern Song festival lantern pleasure skiff (`画舫灯船`), coupled to `sim.festivals.lantern_boats[sim_idx]`.
#[derive(Component, Clone, Copy, Debug)]
pub struct M82LanternBoatVis {
    pub sim_idx: usize,
}

/// M82 Cheering HM08 Northern Song `茶百戏 · 斗茶盛会` Tea-Contest master/spectator standing around a contest pavilion.
#[derive(Component, Clone, Copy, Debug)]
pub struct M82TeaContestSpectator {
    pub base_pos: Vec3,
    pub base_yaw: f32,
    pub slot: u8,
}

/// M84 Player-launched custom gilded Imperial Wishing Lotus Lantern (`皇家祈福莲灯`) pooled entity (`0..8`).
#[derive(Component, Clone, Copy, Debug)]
pub struct M84WishingLanternVis {
    pub slot: usize,
}

/// Deterministic evaluation of an M84 player-launched Imperial Wishing Lotus Lantern's `(pos, yaw, scale)`.
#[must_use]
pub fn eval_m84_wishing_lantern_pose(
    slot: usize,
    wl: &WishingLanternLive,
    t: f32,
) -> (Vec3, f32, Vec3) {
    if !wl.active {
        return (Vec3::ZERO, 0.0, Vec3::ZERO);
    }
    let ang = (f32::from(wl.progress_bps) / 10_000.0) * TAU;
    let phase = (slot as f32) * 1.17;
    let lat_m = f32::from(wl.lateral_mm) * 0.001;
    let bloom = (f32::from(wl.age_ticks) / 18.0).clamp(0.25, 1.0);
    let pos = match wl.waterway_idx {
        0 => {
            let cx = if slot.is_multiple_of(2) { 14.2 } else { 24.8 };
            let rx = (1.30 + lat_m * 0.12).clamp(0.9, 1.6);
            let rz = (3.20 + lat_m * 0.16).clamp(2.4, 3.9);
            Vec3::new(
                cx + ang.cos() * rx,
                0.044 + (t * 2.2 + phase).sin() * 0.014,
                34.2 + ang.sin() * rz,
            )
        }
        1 => {
            // Linan West Lake East Emerald Lagoon right alongside the cruising lantern boats!
            let rx = (9.8 + lat_m * 0.65).clamp(6.8, 12.8);
            let rz = (2.8 + lat_m * 0.25).clamp(1.8, 3.6);
            Vec3::new(
                lake::EAST_BOAT_X as f32 * 0.001 + ang.cos() * rx,
                1.452 + (t * 2.0 + phase).sin() * 0.018,
                2_201.5 + ang.sin() * rz,
            )
        }
        _ => {
            // Yangzhou Grand Canal East Parade Lane (`x in 2101..2107`, clear of West grain barge!)
            let rx = (1.9 + lat_m * 0.28).clamp(1.1, 2.8);
            let rz = (7.4 + lat_m * 0.45).clamp(5.2, 9.6);
            Vec3::new(
                2_103.8 + ang.cos() * rx,
                1.152 + (t * 2.1 + phase).sin() * 0.016,
                673.0 + ang.sin() * rz,
            )
        }
    };
    (pos, ang + phase, Vec3::splat(1.08 * bloom))
}

/// Deterministic evaluation of an M82 drifting Song lotus river-lantern's `(world_pos, yaw_rad)`.
#[must_use]
pub fn eval_m82_river_lantern_pose(
    sim_idx: usize,
    lantern: &RiverLanternLive,
    t: f32,
) -> (Vec3, f32) {
    let ang = (f32::from(lantern.progress_bps) / 10_000.0) * TAU;
    let phase = (f32::from(lantern.bob_phase_u16) / 65_535.0) * TAU;
    let lat_m = f32::from(lantern.lateral_mm) * 0.001;
    let (pos, yaw) = match lantern.waterway_idx {
        0 => {
            // Qinghe Qixia Lotus Pond West (`0..4`) & East (`4..8`) open basins (clear of central gazebo!)
            let cx = if sim_idx < 4 { 14.2 } else { 24.8 };
            let rx = (1.35 + lat_m * 0.08).clamp(0.95, 1.65);
            let rz = (3.40 + lat_m * 0.14).clamp(2.60, 4.10);
            let bob = (t * 2.1 + phase).sin() * 0.012;
            (
                Vec3::new(cx + ang.cos() * rx, 0.042 + bob, 34.2 + ang.sin() * rz),
                ang * 0.75 + phase,
            )
        }
        1 => {
            // Linan West Lake open emerald water corridor between Su Causeway & Santan stone lanterns
            let rx = (11.4 + lat_m * 0.55).clamp(10.0, 13.0);
            let rz = (3.35 + lat_m * 0.22).clamp(2.2, 4.2);
            let bob = (t * 1.9 + phase).sin() * 0.016;
            (
                Vec3::new(
                    lake::EAST_BOAT_X as f32 * 0.001 + ang.cos() * rx,
                    1.448 + bob,
                    2_201.8 + ang.sin() * rz,
                ),
                ang * 0.85 + phase,
            )
        }
        _ => {
            // Yangzhou Grand Canal wide-open basin south of Twenty-Four Moon Bridge (`z = 661..683`)
            let rx = (4.8 + lat_m * 0.35).clamp(2.6, 6.2);
            let rz = (9.6 + lat_m * 0.45).clamp(7.0, 11.4);
            let bob = (t * 2.0 + phase).sin() * 0.015;
            (
                Vec3::new(
                    2_100.0 + ang.cos() * rx,
                    1.148 + bob,
                    672.2 + ang.sin() * rz,
                ),
                ang * 0.8 + phase,
            )
        }
    };
    (pos, yaw)
}

pub(crate) fn lake_skiff_transform(b: &LanternBoatLive, t: f32) -> Transform {
    let (p0, p1, roll) = eval_m82_lantern_boat_pose(b, t);
    let mut tf = Transform::from_translation(p0);
    if p0.distance_squared(p1) > 1e-6 {
        tf.look_at(p1, Vec3::Y);
        tf.rotate_local_z(roll);
        let up = tf.rotation * Vec3::Y;
        tf.translation += (Vec3::Y - up) * (lake::SKIFF_FLOOR as f32 * 0.001);
    }
    tf
}

/// Deterministic evaluation of an M82 painted Song festival lantern boat's `(pos_now, pos_next, roll_rad)`.
#[must_use]
pub fn eval_m82_lantern_boat_pose(boat: &LanternBoatLive, t: f32) -> (Vec3, Vec3, f32) {
    let a0 = (f32::from(boat.progress_bps) / 10_000.0) * TAU;
    let a1 = a0 + 0.06;
    let phase = (f32::from(boat.sway_phase_u16) / 65_535.0) * TAU;
    let bob0 = (t * 1.45 + phase).sin() * 0.022;
    let bob1 = ((t + 0.12) * 1.45 + phase).sin() * 0.022;
    let roll = (t * 1.65 + phase).sin() * 0.042;
    if boat.route_idx <= 1 {
        if boat.route_idx == 0 {
            let (x, y, z) = jianghu_sim::festivals::eval_lantern_boat_deck_mm(boat);
            let p = Vec3::new(x as f32, (y - lake::SKIFF_FLOOR) as f32, z as f32) * 0.001;
            let atten = (f32::from(
                boat.progress_bps
                    .min(10_000u16.saturating_sub(boat.progress_bps)),
            ) / 450.)
                .min(1.);
            return (
                p,
                p + Vec3::new(a0.cos(), 0., -a0.sin()),
                roll * atten * 0.65,
            );
        }
        let keel = |state: &LanternBoatLive| {
            let (x, y, z) = jianghu_sim::festivals::eval_lantern_boat_deck_mm(state);
            Vec3::new(x as f32, (y - lake::SKIFF_FLOOR) as f32, z as f32) * 0.001
        };
        let ahead = LanternBoatLive {
            progress_bps: (boat.progress_bps + 96) % 10_000,
            ..*boat
        };
        return (keel(boat), keel(&ahead), roll);
    }
    // Yangzhou remains on the Grand Canal's east parade lane.
    let (center, rx, rz) = (Vec3::new(2_104.2, 1.11, 673.0), 1.6, 7.6);
    let p0 = Vec3::new(
        center.x + a0.cos() * rx,
        center.y + bob0,
        center.z + a0.sin() * rz,
    );
    let p1 = Vec3::new(
        center.x + a1.cos() * rx,
        center.y + bob1,
        center.z + a1.sin() * rz,
    );
    (p0, p1, roll)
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
    let base_ang = p.seed_phase + t * (0.026 + 0.006 * (p.slot % 5) as f32);
    let r = p.radius_m;
    let size = 0.82 + 0.055 * (p.slot % 8) as f32;

    let (dx, dy, dz, rot, scale_xyz) = match season {
        SongSeason::Spring => {
            let cycle = ((p.height_off_m - t * p.drift_speed * 0.58) % 11.0 + 11.0) % 11.0;
            let flutter = (t * 2.4 + p.seed_phase * 2.1).sin();
            let wx = base_ang.cos() * r + flutter * 0.35 + 0.29 * t;
            let wz = base_ang.sin() * r + (t * 1.8 + p.seed_phase).cos() * 0.37 - 0.14 * t;
            let q = Quat::from_euler(
                EulerRot::YXZ,
                t * 1.4 + p.seed_phase,
                0.65 * flutter,
                0.9 * (t * 2.1 + p.seed_phase).cos(),
            );
            (
                wx,
                0.85 + cycle,
                wz,
                q,
                Vec3::new(0.039, 0.035, 0.028) * size * breeze::ends(cycle, 11.),
            )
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
                Vec3::splat(0.021 * size * twinkle),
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
            (
                wx,
                0.75 + cycle,
                wz,
                q,
                Vec3::new(0.094, 0.06, 0.081) * size * breeze::ends(cycle, 12.),
            )
        }
        SongSeason::Winter => {
            let cycle = ((p.height_off_m - t * p.drift_speed * 1.08) % 13.0 + 13.0) % 13.0;
            let drift_x = p.seed_phase * 7. + t * 1.35;
            let wx = base_ang.cos() * (r * 0.72) + drift_x * 0.35;
            let wz = base_ang.sin() * (r * 0.86) + (t * 1.4 + p.seed_phase).cos() * 0.8;
            let q = Quat::from_euler(
                EulerRot::YXZ,
                t * 1.8 + p.seed_phase,
                0.4 * (t * 1.5 + p.seed_phase).sin(),
                0.4 * (t * 1.7 + p.seed_phase).cos(),
            );
            (
                wx,
                0.70 + cycle,
                wz,
                q,
                Vec3::splat(0.022 * size * breeze::ends(cycle, 13.)),
            )
        }
    };

    let (pos, gain) = breeze::locate(Vec3::new(dx, dy, dz), focus, cam_pos);
    (pos, rot, scale_xyz * gain)
}

/// Deterministic reactive crane kinematic point `(pos_now, pos_next, bank_roll_rad)`.
/// When `c.alarm_level > 0`, climbs up to `+3.4 m`, widens thermal radius `+28%`, and banks steeper!
#[must_use]
pub fn eval_crane_kinematics(c: &M76SoaringCrane, t: f32) -> (Vec3, Vec3, f32) {
    let alarm = c.alarm_level.clamp(0.0, 1.0);
    let r_mult = 1.0 + 0.28 * alarm;
    let climb_y = 3.4 * alarm;
    let spd_mult = 1.0 + 0.55 * alarm;
    let phase = c.reaction.seconds;
    let a0 = c.phase + (t + phase * 0.55) * c.speed_rad_s;
    let a1 = a0 + c.speed_rad_s.signum() * 0.08 * spd_mult;
    let beat = t * 1.25 + 1.8 * phase + c.phase;
    let p0 = Vec3::new(
        c.center.x + a0.cos() * c.rx * r_mult,
        c.center.y + climb_y + beat.sin() * c.bob_amp,
        c.center.z + a0.sin() * c.rz * r_mult,
    );
    let p1 = Vec3::new(
        c.center.x + a1.cos() * c.rx * r_mult,
        c.center.y + climb_y + (beat + 0.14 * (1.25 + 1.8 * alarm)).sin() * c.bob_amp,
        c.center.z + a1.sin() * c.rz * r_mult,
    );
    let base_bank = if c.speed_rad_s >= 0.0 {
        0.24 + 0.20 * alarm
    } else {
        -(0.24 + 0.20 * alarm)
    };
    let bank = base_bank + (t * 2.4 + phase * 2.5 + c.phase).sin() * 0.06;
    (p0, p1, bank)
}

/// Deterministic reactive pond koi Lissajous swim point `(pos_now, pos_next, swim_wag_rad)`.
/// When `k.startle_level > 0`, darts radially away from disturbance (`2.4x` speed, rapid `14 Hz` tail flick)!
#[must_use]
pub fn eval_koi_kinematics(k: &M76PondKoi, t: f32) -> (Vec3, Vec3, f32) {
    let st = k.startle_level.clamp(0.0, 1.0);
    let spd_mult = 1.0 + 1.40 * st;
    let phase = k.reaction.seconds;
    let a0 = k.phase + (t + phase * 1.40) * k.speed_rad_s;
    let a1 = a0 + k.speed_rad_s.signum() * 0.06 * spd_mult;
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
    let wag = (t * 7.2 + phase * 6.8 + k.phase * 3.).sin() * (0.11 + 0.09 * st);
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
    Vec3::new(r, 1., r)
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
        base_color: Color::srgba(0.985, 0.84, 0.87, 0.92),
        perceptual_roughness: 0.70,
        double_sided: true,
        cull_mode: None,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let summer_firefly_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.86, 0.98, 0.48, 0.88),
        base_color_texture: Some(tex.vfx_aura_flare.clone()),
        emissive: LinearRgba::new(1.8, 2.2, 0.55, 1.0),
        unlit: true,
        cull_mode: None,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let autumn_maple_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.86, 0.24, 0.09, 0.95),
        double_sided: true,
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

    let petal = meshes.add(breeze::blade(true));
    let leaf = meshes.add(breeze::blade(false));
    let mote = meshes.add(Sphere::new(0.5).mesh().ico(1).unwrap());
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
            Mesh3d(petal.clone()),
            MeshMaterial3d(spring_petal_mat.clone()),
            NotShadowCaster,
            Transform::from_scale(Vec3::ZERO),
        ));
    }

    // M78 Pre-allocated zero-churn shimmering water-surface ripple rings under startled pond koi!
    let ripple_mesh = meshes.add(breeze::wake());
    let ripples = breeze::ripple_steps(materials);
    for slot in 0..M78_WATER_RIPPLE_POOL_SIZE {
        commands.spawn((
            M78WaterRippleRing {
                slot,
                age: 2.0,
                lifetime: 1.15,
                origin: Vec3::ZERO,
            },
            Mesh3d(ripple_mesh.clone()),
            MeshMaterial3d(ripples[0].clone()),
            NotShadowCaster,
            Transform::from_scale(Vec3::ZERO),
        ));
    }

    commands.insert_resource(M76SeasonAtmosphereState {
        active_season: SongSeason::Spring,
        petal,
        leaf,
        mote,
        ripples,
        spring_petal_mat,
        summer_firefly_mat,
        autumn_maple_mat,
        winter_snow_mat,
    });
    commands.insert_resource(M78WildlifeAudioBus::default());

    // Core Hub (Qinghe Town) Soaring White Cranes circling high above Qixia Lotus Pond & Hongqiao!
    // Spaced to 3 graceful high-altitude thermal orbits (`y >= 16.4 m`) so cranes never crowd the
    // vista or clip pitched winehouse eaves / arched bridge roofs (`VIS-12`).
    let qinghe_cranes: &[(Vec3, f32, f32, f32, f32, f32)] = &[
        (Vec3::new(20.5, 16.6, 36.0), 17.5, 13.0, 0.30, 0.4, 1.02),
        (Vec3::new(19.5, 18.4, 34.5), 22.0, 16.5, 0.26, 2.6, 0.98),
        (Vec3::new(-4.5, 19.6, 18.0), 23.0, 17.0, -0.25, 4.5, 1.00),
    ];
    for &(raw_center, rx, rz, spd, phase, sc) in qinghe_cranes {
        let center = Vec3::new(
            raw_center.x,
            enforce_crane_roof_clearance(raw_center.y, 0.0),
            raw_center.z,
        );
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
                reaction: Reaction::default(),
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
                reaction: Reaction::default(),
                startle_level: 0.0,
                dart_dir: Vec2::ZERO,
            },
            WorldAssetRoot(tex.glb_m76_pond_koi_carp.clone()),
            Transform::from_translation(center).with_scale(Vec3::splat(sc)),
        ));
    }

    // M82 Qinghe Qixia Lotus Pond Drifting Carved River Lotus Lanterns (`8` lanterns across West & East basins!)
    for sim_idx in 0..8usize {
        let mut ent = commands.spawn((
            OverworldGroundSlab,
            M82RiverLanternVis { sim_idx },
            WorldAssetRoot(tex.glb_m82_song_river_lotus_lantern.clone()),
            Transform::from_xyz(if sim_idx < 4 { 14.2 } else { 24.8 }, 0.042, 34.2)
                .with_scale(Vec3::splat(1.06)),
        ));
        if sim_idx.is_multiple_of(2) {
            ent.with_children(|parent| {
                parent.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.72, 0.30),
                        intensity: 6_500.0,
                        range: 9.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.42, 0.0),
                ));
            });
        }
    }

    // M82 Qinghe Qixia Garden East-South Courtyard `茶百戏 · 斗茶盛会` Tea-Contest Pavilion & 3 Animated HM08 Song Tea Masters!
    // Placed cleanly at `(28.5, 0.0, 43.2)` — >16 m from Shen Tanhua's lair, clear of walls & framing Qixia Lotus Pond!
    let qh_stall = Vec3::new(28.5, 0.0, 43.2);
    commands
        .spawn((
            OverworldGroundSlab,
            WorldAssetRoot(tex.glb_m82_diancha_tea_contest_stall.clone()),
            Transform::from_translation(qh_stall).with_rotation(Quat::from_rotation_y(-0.35)),
        ))
        .with_children(|parent| {
            parent.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.76, 0.38),
                    intensity: 18_000.0,
                    range: 14.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 2.45, 0.35),
            ));
        });
    // Archetypes match `Hm08AnimLibrary`: `0=heroine_linwan, 1=scholar_su, 2=merchant_zhang`
    let qh_spectators: &[(Vec3, f32, u8, u8, Handle<WorldAsset>)] = &[
        (
            Vec3::new(26.6, 0.0, 42.6),
            1.15,
            0,
            1,
            tex.glb_m38_scholar_su.clone(),
        ),
        (
            Vec3::new(30.3, 0.0, 42.3),
            -1.20,
            1,
            0,
            tex.glb_m38_heroine_linwan.clone(),
        ),
        (
            Vec3::new(28.2, 0.0, 44.8),
            PI,
            2,
            2,
            tex.glb_m38_merchant_zhang.clone(),
        ),
    ];
    for (pos, yaw, slot, arch, glb) in qh_spectators {
        commands.spawn((
            OverworldGroundSlab,
            crate::actors::Hm08NpcRig {
                sim_idx: usize::MAX,
                archetype: *arch,
                mood: 1,
                active_clip: 0,
                clip_time: f32::from(*slot) * 0.7,
                seed_phase: f32::from(*slot) * 1.9,
            },
            M82TeaContestSpectator {
                base_pos: *pos,
                base_yaw: *yaw,
                slot: *slot,
            },
            WorldAssetRoot(glb.clone()),
            Transform::from_translation(*pos).with_rotation(Quat::from_rotation_y(*yaw)),
        ));
    }
    // M84 Qinghe carved rosewood `茶百戏` Diancha judging table right beside the pavilion!
    commands.spawn((
        OverworldGroundSlab,
        WorldAssetRoot(tex.glb_m84_diancha_whisk_table.clone()),
        Transform::from_xyz(28.0, 0.0, 44.3).with_rotation(Quat::from_rotation_y(-0.35)),
    ));

    // M84 Zero-churn 8-slot pool of player-launched Imperial Gilded Wishing Lotus Lanterns (`皇家祈福莲灯`)
    for slot in 0..WISHING_LANTERN_POOL {
        commands
            .spawn((
                OverworldGroundSlab,
                M84WishingLanternVis { slot },
                WorldAssetRoot(tex.glb_m84_imperial_wishing_lantern.clone()),
                Transform::from_scale(Vec3::ZERO),
            ))
            .with_children(|p| {
                if slot.is_multiple_of(2) {
                    p.spawn((
                        PointLight {
                            color: Color::srgb(1.0, 0.80, 0.32),
                            intensity: 12_000.0,
                            range: 12.0,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 0.52, 0.0),
                    ));
                }
            });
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
            (Vec3::new(2_100.0, 18.2, 654.0), 23.0, 18.5, 0.29, 0.5, 1.04),
            (
                Vec3::new(2_100.0, 20.4, 656.0),
                27.0,
                21.0,
                -0.26,
                3.4,
                0.98,
            ),
        ],
        WorldRegionId::LinanWestLake => &[
            (
                Vec3::new(1_850.0, 18.4, 2_192.0),
                25.0,
                19.0,
                0.27,
                0.3,
                1.06,
            ),
            (
                Vec3::new(1_850.0, 20.6, 2_194.0),
                29.0,
                23.0,
                -0.25,
                2.5,
                1.00,
            ),
            (
                Vec3::new(1_850.0, 22.4, 2_188.0),
                32.0,
                25.0,
                0.22,
                4.8,
                1.02,
            ),
        ],
        WorldRegionId::LuoyangLongmen => &[
            (
                Vec3::new(-1_450.0, 21.5, -1_595.0),
                24.0,
                18.0,
                0.27,
                0.7,
                1.05,
            ),
            (
                Vec3::new(-1_450.0, 23.6, -1_595.0),
                28.0,
                22.0,
                -0.24,
                3.2,
                1.00,
            ),
        ],
        WorldRegionId::ChengduBrocade => &[
            (
                Vec3::new(-3_200.0, 19.2, 1_650.0),
                22.0,
                16.0,
                0.29,
                1.0,
                1.04,
            ),
            (
                Vec3::new(-3_200.0, 21.4, 1_650.0),
                26.0,
                20.0,
                -0.25,
                3.9,
                0.98,
            ),
        ],
        WorldRegionId::GuangzhouFanfang => &[
            (
                Vec3::new(1_600.0, 18.8, 4_605.0),
                24.0,
                19.0,
                0.28,
                0.6,
                1.04,
            ),
            (
                Vec3::new(1_600.0, 21.0, 4_605.0),
                29.0,
                22.0,
                -0.24,
                3.5,
                1.00,
            ),
        ],
        WorldRegionId::TaishanAscent => &[
            (
                Vec3::new(3_400.0, 36.5, -1_500.0),
                25.0,
                19.0,
                0.26,
                0.4,
                1.06,
            ),
            (
                Vec3::new(3_400.0, 39.2, -1_496.0),
                31.0,
                23.0,
                -0.23,
                3.3,
                1.02,
            ),
        ],
        WorldRegionId::HengshanYuelu => &[
            (
                Vec3::new(-400.0, 28.5, 3_500.0),
                22.0,
                18.0,
                0.26,
                0.6,
                1.04,
            ),
            (
                Vec3::new(-400.0, 31.0, 3_496.0),
                26.0,
                20.0,
                -0.24,
                3.1,
                1.00,
            ),
        ],
        WorldRegionId::JianmenPass => &[(
            Vec3::new(-3_600.0, 35.0, -200.0),
            20.0,
            16.0,
            0.28,
            0.9,
            1.06,
        )],
        WorldRegionId::BaidiThreeGorges => &[
            (
                Vec3::new(-1_850.0, 24.5, 2_664.0),
                24.0,
                18.0,
                0.26,
                1.2,
                1.05,
            ),
            (
                Vec3::new(-1_850.0, 27.0, 2_670.0),
                28.0,
                20.0,
                -0.24,
                4.1,
                1.00,
            ),
        ],
        WorldRegionId::JingdezhenKiln => &[
            (
                Vec3::new(3_600.0, 21.5, 2_412.0),
                22.0,
                18.0,
                0.26,
                0.5,
                1.04,
            ),
            (
                Vec3::new(3_604.0, 24.0, 2_418.0),
                26.0,
                20.0,
                -0.23,
                3.4,
                1.00,
            ),
        ],
        WorldRegionId::WuchangYellowCrane => &[
            (
                Vec3::new(-400.0, 26.5, 1_762.0),
                24.0,
                18.0,
                0.27,
                0.8,
                1.08,
            ),
            (
                Vec3::new(-396.0, 29.0, 1_768.0),
                28.0,
                22.0,
                -0.24,
                3.7,
                1.04,
            ),
        ],
        WorldRegionId::LushanWhiteDeer => &[
            (
                Vec3::new(3_400.0, 30.5, 4_196.0),
                22.0,
                18.0,
                0.25,
                1.1,
                1.05,
            ),
            (
                Vec3::new(3_404.0, 33.0, 4_192.0),
                26.0,
                20.0,
                -0.22,
                4.0,
                1.00,
            ),
        ],
        WorldRegionId::BianheCanalLock => &[
            (
                Vec3::new(1_450.0, 20.0, -1_614.0),
                24.0,
                18.0,
                0.26,
                0.6,
                1.05,
            ),
            (
                Vec3::new(1_454.0, 22.4, -1_620.0),
                28.0,
                20.0,
                -0.23,
                3.5,
                1.02,
            ),
        ],
        WorldRegionId::CangzhouSaltGranary => &[
            (
                Vec3::new(1_550.0, 21.0, -3_764.0),
                24.0,
                18.0,
                0.27,
                0.9,
                1.06,
            ),
            (
                Vec3::new(1_554.0, 23.4, -3_770.0),
                28.0,
                22.0,
                -0.24,
                3.8,
                1.02,
            ),
        ],
        WorldRegionId::LuzhouTeaPost => &[
            (Vec3::new(4_100.0, 23.2, 496.0), 22.0, 18.0, 0.25, 1.2, 1.04),
            (
                Vec3::new(4_104.0, 25.6, 492.0),
                26.0,
                20.0,
                -0.22,
                4.1,
                1.00,
            ),
        ],
        WorldRegionId::ZigongSaltWell => &[
            (
                Vec3::new(-3_400.0, 25.5, 3_596.0),
                22.0,
                18.0,
                0.26,
                1.5,
                1.05,
            ),
            (
                Vec3::new(-3_396.0, 28.0, 3_592.0),
                26.0,
                20.0,
                -0.23,
                4.4,
                1.01,
            ),
        ],
        WorldRegionId::YanyunPass => &[
            (
                Vec3::new(-650.0, 27.5, -3_905.0),
                26.0,
                20.0,
                0.25,
                1.4,
                1.06,
            ),
            (
                Vec3::new(-650.0, 29.8, -3_905.0),
                31.0,
                24.0,
                -0.23,
                4.5,
                1.02,
            ),
        ],
        _ => &[],
    };
    let region_ground_y = match target {
        WorldRegionId::YangzhouCanal => 1.23,
        WorldRegionId::LinanWestLake => 1.50,
        WorldRegionId::ChengduBrocade => 3.20,
        _ => 0.0,
    };
    for &(raw_center, rx, rz, spd, phase, sc) in cranes {
        let center = Vec3::new(
            raw_center.x,
            enforce_crane_roof_clearance(raw_center.y, region_ground_y),
            raw_center.z,
        );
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
                reaction: Reaction::default(),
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
                Vec3::new(1_827.0, 1.445, 2_195.3),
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
                reaction: Reaction::default(),
                startle_level: 0.0,
                dart_dir: Vec2::ZERO,
            },
            WorldAssetRoot(tex.glb_m76_pond_koi_carp.clone()),
            Transform::from_translation(center).with_scale(Vec3::splat(sc)),
        ));
    }

    // M82 Dynamic Macro-Region Living Song Festival Spectacles (`西湖放河灯 · 画舫灯船 · 茶百戏`),
    // strictly tagged with `RegionEntityScope(target)` for clean `<= 3/3` LRU eviction & reload!
    if target == WorldRegionId::LinanWestLake {
        for sim_idx in 8..20usize {
            let mut ent = commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(target),
                M82RiverLanternVis { sim_idx },
                WorldAssetRoot(tex.glb_m82_song_river_lotus_lantern.clone()),
                Transform::from_xyz(1_868.0, 1.448, 2_201.8).with_scale(Vec3::splat(1.12)),
            ));
            if sim_idx.is_multiple_of(3) {
                ent.with_children(|parent| {
                    parent.spawn((
                        PointLight {
                            color: Color::srgb(1.0, 0.72, 0.30),
                            intensity: 11_000.0,
                            range: 13.0,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 0.48, 0.0),
                    ));
                });
            }
        }

        // The three masters share their standing places with the walk solver.
        let (judge_x, judge_z) = lake::fittings::JUDGING_CENTRE;
        for (slot, ((x, z), (arch, glb))) in lake::fittings::PERFORMERS
            .into_iter()
            .zip([
                (1u8, &tex.glb_m38_scholar_su),
                (0u8, &tex.glb_m38_heroine_linwan),
                (2u8, &tex.glb_m38_merchant_zhang),
            ])
            .enumerate()
        {
            let slot = slot as u8;
            let floor = lake::support(x, z).expect("tea performers have a surveyed stance");
            let pos = Vec3::new(x as f32, floor.y_mm as f32, z as f32) / 1000.;
            let yaw = ((judge_x - x) as f32).atan2((judge_z - z) as f32);
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(target),
                crate::actors::Hm08NpcRig {
                    sim_idx: usize::MAX,
                    archetype: arch,
                    mood: 1,
                    active_clip: 0,
                    clip_time: f32::from(slot) * 0.7,
                    seed_phase: f32::from(slot) * 1.9,
                },
                M82TeaContestSpectator {
                    base_pos: pos,
                    base_yaw: yaw,
                    slot,
                },
                WorldAssetRoot(glb.clone()),
                Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }
        // The two solid arch jambs flank the open boarding lanes.
        commands
            .spawn((
                OverworldGroundSlab,
                RegionEntityScope(target),
                crate::wave1_render::west_lake::skiff::BoardingArch { cut: 0 },
                WorldAssetRoot(tex.linan_boarding_arch.clone()),
                Transform::from_xyz(
                    lake::PIER_X as f32 * 0.001,
                    lake::PIER.top as f32 * 0.001,
                    lake::PIER_GATE_Z as f32 * 0.001,
                )
                .with_scale(Vec3::new(1.32, 1., 1.)),
            ))
            .with_children(|p| {
                p.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.78, 0.34),
                        intensity: 20_000.0,
                        range: 16.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.35, 0.0),
                ));
            });
    } else if target == WorldRegionId::YangzhouCanal {
        for sim_idx in 20..28usize {
            let mut ent = commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(target),
                M82RiverLanternVis { sim_idx },
                WorldAssetRoot(tex.glb_m82_song_river_lotus_lantern.clone()),
                Transform::from_xyz(2_100.0, 1.148, 672.2).with_scale(Vec3::splat(1.10)),
            ));
            if sim_idx.is_multiple_of(2) {
                ent.with_children(|parent| {
                    parent.spawn((
                        PointLight {
                            color: Color::srgb(1.0, 0.72, 0.30),
                            intensity: 9_500.0,
                            range: 12.0,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 0.45, 0.0),
                    ));
                });
            }
        }
        for sim_idx in 2..4usize {
            commands
                .spawn((
                    OverworldGroundSlab,
                    RegionEntityScope(target),
                    M82LanternBoatVis { sim_idx },
                    WorldAssetRoot(tex.glb_m82_festival_lantern_boat.clone()),
                    Transform::from_xyz(2_100.0, 1.11, 672.5),
                ))
                .with_children(|parent| {
                    parent.spawn((
                        PointLight {
                            color: Color::srgb(1.0, 0.68, 0.28),
                            intensity: 24_000.0,
                            range: 18.0,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 1.85, 0.0),
                    ));
                });
        }
        // Yangzhou West Willow Tea Promenade `茶百戏` Contest Pavilion + 3 Animated HM08 Song Connoisseurs
        let yz_stall = Vec3::new(2_086.8, 1.23, 666.5);
        commands
            .spawn((
                OverworldGroundSlab,
                RegionEntityScope(target),
                WorldAssetRoot(tex.glb_m82_diancha_tea_contest_stall.clone()),
                Transform::from_translation(yz_stall)
                    .with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
            ))
            .with_children(|parent| {
                parent.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.76, 0.36),
                        intensity: 19_000.0,
                        range: 15.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.45, 0.35),
                ));
            });
        for &(pos, yaw, slot, arch, ref glb) in &[
            (
                Vec3::new(2_088.6, 1.23, 664.8),
                -2.35,
                0u8,
                1u8,
                tex.glb_m38_scholar_su.clone(),
            ),
            (
                Vec3::new(2_088.6, 1.23, 668.2),
                -0.82,
                1u8,
                0u8,
                tex.glb_m38_heroine_linwan.clone(),
            ),
            (
                Vec3::new(2_089.1, 1.23, 666.5),
                -FRAC_PI_2,
                2u8,
                2u8,
                tex.glb_m38_merchant_zhang.clone(),
            ),
        ] {
            commands.spawn((
                OverworldGroundSlab,
                RegionEntityScope(target),
                crate::actors::Hm08NpcRig {
                    sim_idx: usize::MAX,
                    archetype: arch,
                    mood: 1,
                    active_clip: 0,
                    clip_time: f32::from(slot) * 0.7,
                    seed_phase: f32::from(slot) * 1.9,
                },
                M82TeaContestSpectator {
                    base_pos: pos,
                    base_yaw: yaw,
                    slot,
                },
                WorldAssetRoot(glb.clone()),
                Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
            ));
        }
        // M84 Yangzhou carved rosewood `茶百戏` judging table & East-Quay Lantern-Boat Boarding Arch!
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(target),
            WorldAssetRoot(tex.glb_m84_diancha_whisk_table.clone()),
            Transform::from_xyz(2_088.3, 1.23, 666.5)
                .with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        ));
        commands
            .spawn((
                OverworldGroundSlab,
                RegionEntityScope(target),
                WorldAssetRoot(tex.glb_m84_lantern_pier_boarding_arch.clone()),
                Transform::from_xyz(2_109.8, 1.23, 672.0)
                    .with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
            ))
            .with_children(|p| {
                p.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.78, 0.34),
                        intensity: 20_000.0,
                        range: 16.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.35, 0.0),
                ));
            });
    }
}

/// Per-frame update system driving Four-Season atmospheric particles, reactive cranes, reactive
/// pond koi with shimmering surface ripple rings, and spatial wildlife audio cues!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_m76_atmosphere_and_wildlife(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    tod: Option<Res<crate::world_render::TimeOfDay>>,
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
            Without<CraneWingPart>,
        ),
    >,
    mut particle_q: Query<
        (
            &M76SeasonParticle,
            &mut Mesh3d,
            &mut Transform,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (
            Without<M76SoaringCrane>,
            Without<M76PondKoi>,
            Without<M78WaterRippleRing>,
            Without<CraneWingPart>,
        ),
    >,
    mut crane_q: Query<
        (
            Entity,
            &mut M76SoaringCrane,
            Option<&CraneWingRig>,
            &mut Transform,
        ),
        (
            Without<M76SeasonParticle>,
            Without<M76PondKoi>,
            Without<M78WaterRippleRing>,
            Without<CraneWingPart>,
        ),
    >,
    mut koi_q: Query<
        (&mut M76PondKoi, &mut Transform),
        (
            Without<M76SeasonParticle>,
            Without<M76SoaringCrane>,
            Without<M78WaterRippleRing>,
            Without<CraneWingPart>,
        ),
    >,
    mut ripple_q: Query<
        (
            &mut M78WaterRippleRing,
            &mut Transform,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (
            Without<M76SeasonParticle>,
            Without<M76SoaringCrane>,
            Without<M76PondKoi>,
            Without<CraneWingPart>,
        ),
    >,
    crane_wings: (
        Query<&Children>,
        Query<&Name>,
        Query<
            &mut Transform,
            (
                With<CraneWingPart>,
                Without<Camera3d>,
                Without<M76SeasonParticle>,
                Without<M76SoaringCrane>,
                Without<M76PondKoi>,
                Without<M78WaterRippleRing>,
            ),
        >,
    ),
) {
    let (children_q, name_q, mut wing_tf_q) = crane_wings;
    let sim = &sim_res.0;
    let dt = dt_step.seconds.clamp(0.0, 0.1);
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
    let right = crate::acoustics_3d::listener_right(cam_tf.map(|c| c.rotation)).xz();
    let cam_pos = cam_tf.map_or(player_pos + Vec3::new(0.0, 6.0, 12.0), |c| c.translation);
    // Pick a local copy of a world-space field. The camera can hide a
    // close petal, but orbiting must never move it with the view.
    let base = match sim.active_region {
        WorldRegionId::LinanWestLake => lake::SHORE_Y as f32 * 0.001,
        WorldRegionId::QingheTown => 0.,
        _ => player_pos.y,
    };
    let focus = Vec3::new(player_pos.x, base, player_pos.z);
    // Wave-11 (`V4`): Gate summer fireflies strictly to dusk/night (`tod.phase >= 0.68`) so
    // daytime scenes never show bright yellow/green floating orbs!
    let firefly_night = tod
        .as_deref()
        .is_some_and(|td| crate::world_render::is_firefly_night_window(td.phase));
    for (p, mut mesh, mut tf, mut mat_h) in &mut particle_q {
        if let Some(ref mh) = new_mat {
            mat_h.0 = mh.clone();
            mesh.0 = match season {
                SongSeason::Spring => atmo.petal.clone(),
                SongSeason::Autumn => atmo.leaf.clone(),
                _ => atmo.mote.clone(),
            };
        }
        if season == SongSeason::Summer && !firefly_night {
            tf.scale = Vec3::ZERO;
            continue;
        }
        let (pos, rot, scale) = eval_season_particle_pose(p, season, t, focus, cam_pos);
        tf.translation = pos;
        tf.rotation = rot;
        tf.scale = if season == SongSeason::Summer {
            scale * 0.72
        } else {
            scale
        };
    }

    let mut emitted_cues: Vec<M78WildlifeCue> = Vec::new();
    let mut new_ripples: Vec<Vec3> = Vec::new();

    // M78 Reactive Cranes: flare altitude, emit spatial `CraneCall`, & drive articulated wing-flapping!
    for (crane_ent, mut c, maybe_rig, mut tf) in &mut crane_q {
        let hdist = (c.center - player_pos).xz().length();
        let old = c.alarm_level;
        let (level, called) =
            c.reaction
                .advance(old, player_wuxia_burst && hdist < 36., dt, 1.25, 0.25);
        c.alarm_level = level;
        if called && sim.tick.saturating_sub(bus.last_crane_call_tick) >= 120 {
            let pan = ((c.center - player_pos).xz().dot(right) / 24.0).clamp(-0.75, 0.75);
            emitted_cues.push(M78WildlifeCue {
                kind: M78AmbientCueKind::CraneCall,
                pan,
                gain: 0.78,
            });
            bus.last_crane_call_tick = sim.tick;
            bus.total_startles = bus.total_startles.saturating_add(1);
        }
        let (p0, p1, bank) = eval_crane_kinematics(&c, t);
        tf.translation = p0;
        if p0.distance_squared(p1) > 1e-6 {
            tf.look_at(p1, Vec3::Y);
            tf.rotate_local_z(bank);
        }
        tf.scale = Vec3::splat(c.base_scale);

        // One-time binding of articulated wing & tail nodes from `m76_jiangnan_white_crane.glb`
        let rig = if let Some(&bound) = maybe_rig {
            Some(bound)
        } else {
            let mut found = CraneWingRig::default();
            for desc in children_q.iter_descendants(crane_ent) {
                let Ok(name) = name_q.get(desc) else {
                    continue;
                };
                match name.as_str() {
                    "CraneWingInner_L" => found.inner_l = Some(desc),
                    "CraneWingInner_R" => found.inner_r = Some(desc),
                    "CraneWingOuter_L" => found.outer_l = Some(desc),
                    "CraneWingOuter_R" => found.outer_r = Some(desc),
                    "CraneTailFan" => found.tail = Some(desc),
                    _ => {}
                }
            }
            if found.inner_l.is_some() || found.inner_r.is_some() {
                for part in [
                    found.inner_l,
                    found.inner_r,
                    found.outer_l,
                    found.outer_r,
                    found.tail,
                ]
                .into_iter()
                .flatten()
                {
                    commands.entity(part).insert(CraneWingPart);
                }
                commands.entity(crane_ent).insert(found);
                Some(found)
            } else {
                None
            }
        };

        if let Some(rig) = rig {
            let pose = eval_crane_wing_articulation(c.phase, t, c.alarm_level, c.reaction.seconds);
            if let Some(e) = rig.inner_r
                && let Ok(mut wtf) = wing_tf_q.get_mut(e)
            {
                wtf.rotation = Quat::from_rotation_z(pose.inner_flap_rad)
                    * Quat::from_rotation_x(pose.wing_pitch_rad);
            }
            if let Some(e) = rig.inner_l
                && let Ok(mut wtf) = wing_tf_q.get_mut(e)
            {
                wtf.rotation = Quat::from_rotation_z(-pose.inner_flap_rad)
                    * Quat::from_rotation_x(pose.wing_pitch_rad);
            }
            if let Some(e) = rig.outer_r
                && let Ok(mut wtf) = wing_tf_q.get_mut(e)
            {
                wtf.rotation = Quat::from_rotation_z(pose.outer_flap_rad);
            }
            if let Some(e) = rig.outer_l
                && let Ok(mut wtf) = wing_tf_q.get_mut(e)
            {
                wtf.rotation = Quat::from_rotation_z(-pose.outer_flap_rad);
            }
            if let Some(e) = rig.tail
                && let Ok(mut ttf) = wing_tf_q.get_mut(e)
            {
                ttf.rotation = Quat::from_rotation_x(pose.tail_pitch_rad);
            }
        }
    }

    // M78 Reactive Pond Koi: radial dart + shimmering surface water ripples + `KoiSplash` audio!
    for (mut k, mut tf) in &mut koi_q {
        let (now, _, _) = eval_koi_kinematics(&k, t);
        let away = (now - player_pos).xz();
        let trigger_r = if player_wuxia_burst { 16.5 } else { 10.5 };
        let old = k.startle_level;
        let disturbed = player_disturbing && away.length_squared() < trigger_r * trigger_r;
        let (level, burst) = k.reaction.advance(old, disturbed, dt, 2.65, 0.30);
        if burst {
            if old <= 0.01 {
                k.dart_dir = away.normalize_or(Vec2::X);
            }
            new_ripples.push(Vec3::new(now.x, k.center.y + 0.018, now.z));
            if sim.tick.saturating_sub(bus.last_koi_splash_tick) >= 42 {
                emitted_cues.push(M78WildlifeCue {
                    kind: M78AmbientCueKind::KoiSplash,
                    pan: (away.dot(right) / 10.).clamp(-0.75, 0.75),
                    gain: 0.72,
                });
                bus.last_koi_splash_tick = sim.tick;
                bus.total_startles = bus.total_startles.saturating_add(1);
            }
        }
        k.startle_level = level;
        let (p0, p1, wag) = eval_koi_kinematics(&k, t);
        // The actual GLB reaches 127 mm above its origin. Keep the
        // back submerged and let only the dorsal fin graze the surface.
        let submerge = Vec3::Y * 0.124 * k.base_scale;
        tf.translation = p0 - submerge;
        if p0.distance_squared(p1) > 1e-7 {
            tf.look_at(p1 - submerge, Vec3::Y);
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
    for (mut rip, mut tf, mut mat) in &mut ripple_q {
        if let Some(&(_, pos)) = assigned_ripples.iter().find(|&&(s, _)| s == rip.slot) {
            rip.age = 0.0;
            rip.origin = pos;
        }
        if rip.age < rip.lifetime {
            rip.age += dt;
            tf.translation = rip.origin;
            tf.scale = eval_water_ripple_scale(rip.age, rip.lifetime);
            let layer = breeze::fade(rip.age, rip.lifetime);
            if mat.0 != atmo.ripples[layer] {
                mat.0 = atmo.ripples[layer].clone();
            }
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

/// M82 Per-frame Living Song Festival Spectacles Synchronizer:
/// Drives all 28 drifting wooden lotus river-lanterns, 4 painted festival lantern boats,
/// and animated cheering `茶百戏` Tea-Contest masters/spectators directly from deterministic `SimWorld::festivals`.
#[allow(clippy::type_complexity)]
pub fn sync_m82_song_festivals(
    sim_res: Res<SimRes>,
    mut lantern_q: Query<
        (&M82RiverLanternVis, &mut Transform),
        (
            Without<M82LanternBoatVis>,
            Without<M82TeaContestSpectator>,
            Without<M84WishingLanternVis>,
        ),
    >,
    mut boat_q: Query<
        (&M82LanternBoatVis, &mut Transform),
        (
            Without<M82RiverLanternVis>,
            Without<M82TeaContestSpectator>,
            Without<M84WishingLanternVis>,
        ),
    >,
    mut spec_q: Query<
        (&M82TeaContestSpectator, &mut Transform),
        (
            Without<M82RiverLanternVis>,
            Without<M82LanternBoatVis>,
            Without<M84WishingLanternVis>,
        ),
    >,
    mut wish_q: Query<
        (&M84WishingLanternVis, &mut Transform),
        (
            Without<M82RiverLanternVis>,
            Without<M82LanternBoatVis>,
            Without<M82TeaContestSpectator>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;

    for (vis, mut tf) in &mut lantern_q {
        if let Some(l) = sim.festivals.river_lanterns.get(vis.sim_idx) {
            let (pos, yaw) = eval_m82_river_lantern_pose(vis.sim_idx, l, t);
            tf.translation = pos;
            tf.rotation = Quat::from_rotation_y(yaw);
        }
    }

    for (vis, mut tf) in &mut boat_q {
        if let Some(b) = sim.festivals.lantern_boats.get(vis.sim_idx) {
            if b.route_idx <= 1 {
                *tf = lake_skiff_transform(b, t);
                continue;
            }
            let (p0, p1, roll) = eval_m82_lantern_boat_pose(b, t);
            tf.translation = p0;
            if p0.distance_squared(p1) > 1e-6 {
                tf.look_at(p1, Vec3::Y);
                tf.rotate_local_z(roll);
            }
        }
    }

    let champ = sim.festivals.tea_contest.champion_idx;
    let cheer_pulse = ((sim.festivals.tea_contest.round_ticks as f32) / 240.0 * TAU * 4.0)
        .sin()
        .abs();
    for (sp, mut tf) in &mut spec_q {
        let is_champ = sp.slot == champ;
        let phase = f32::from(sp.slot) * 1.9;
        let sway = (t * 2.4 + phase).sin() * if is_champ { 0.14 } else { 0.08 };
        let hop = if is_champ { cheer_pulse * 0.035 } else { 0.0 };
        tf.translation = Vec3::new(sp.base_pos.x, sp.base_pos.y + hop, sp.base_pos.z);
        tf.rotation = Quat::from_rotation_y(sp.base_yaw + sway);
    }

    // M84 Custom Player-Launched Imperial Gilded Wishing Lotus Lanterns (`0..8` zero-churn pool)
    for (wv, mut tf) in &mut wish_q {
        if let Some(wl) = sim.festivals.wishing_lanterns.get(wv.slot) {
            let (pos, yaw, sc) = eval_m84_wishing_lantern_pose(wv.slot, wl, t);
            tf.translation = pos;
            tf.rotation = Quat::from_rotation_y(yaw);
            tf.scale = sc;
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
            reaction: Reaction::default(),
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
            reaction: Reaction::default(),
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
            reaction: Reaction::default(),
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
    fn m78_reaction_integrates_forward_after_a_long_undisturbed_swim() {
        let mut k = M76PondKoi {
            center: Vec3::new(1845., 1.445, 2199.),
            rx: 3.4,
            rz: 2.6,
            speed_rad_s: -0.46,
            phase: 0.4,
            freq_z: 1.5,
            base_scale: 1.0,
            startle_level: 0.,
            dart_dir: Vec2::X,
            reaction: default(),
        };
        let t = 849.;
        let dt = 1. / 60.;
        let mut pos = eval_koi_kinematics(&k, t).0;
        let mut sounds = 0;
        for n in 1..=330 {
            let (level, burst) = k.reaction.advance(k.startle_level, n < 55, dt, 2.65, 0.30);
            k.startle_level = level;
            sounds += usize::from(burst);
            let clock = t + n as f32 * dt;
            let (next, heading, _) = eval_koi_kinematics(&k, clock);
            assert!(next.distance(pos) < 0.15, "{n}, {pos:?}, {next:?}");
            if n > 300 {
                assert!((next - pos).dot(heading - next) > 0.);
            }
            let saved = k.reaction.seconds;
            assert_eq!(
                k.reaction.advance(level, true, 0., 2.65, 0.30),
                (level, false)
            );
            assert_eq!(saved, k.reaction.seconds);
            pos = next;
        }
        assert_eq!(sounds, 1);
        assert_eq!(k.startle_level, 0.);
        assert!(k.reaction.seconds > 1. && k.reaction.seconds < 4.);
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
            reaction: Reaction::default(),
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

    #[test]
    fn m82_river_lantern_and_boat_kinematics_float_flush_and_stay_in_waterways() {
        let wl_lantern = RiverLanternLive {
            waterway_idx: 1,
            progress_bps: 2_500,
            lateral_mm: 600,
            bob_phase_u16: 8_192,
        };
        let (lp, lyaw) = eval_m82_river_lantern_pose(10, &wl_lantern, 4.2);
        assert!(lp.x > 1_832.0 && lp.x < 1_870.0 && lp.z > 2_196.0 && lp.z < 2_207.5);
        assert!((lp.y - 1.448).abs() <= 0.02);
        assert!(lyaw.is_finite());

        let wl_boat = LanternBoatLive {
            route_idx: 0,
            progress_bps: 3_750,
            sway_phase_u16: 12_000,
        };
        let (b0, b1, roll) = eval_m82_lantern_boat_pose(&wl_boat, 6.0);
        assert!(b0.distance(b1) > 0.15);
        let (x, y, z) = jianghu_sim::festivals::eval_lantern_boat_deck_mm(&wl_boat);
        let expected = Vec3::new(x as f32, (y - lake::SKIFF_FLOOR) as f32, z as f32) * 0.001;
        assert!(b0.distance(expected) < 0.0005);
        assert!(b0.x > 1832. && b0.x < 1840. && b0.z > 2190. && b0.z < 2198.);
        let moored = LanternBoatLive {
            progress_bps: 0,
            ..wl_boat
        };
        assert!(roll.abs() <= 0.05);
        let (dock, aim, dock_roll) = eval_m82_lantern_boat_pose(&moored, 12.);
        assert!((dock.z - lake::BERTH_Z as f32 * 0.001).abs() < 0.0005);
        assert_eq!((aim - dock, dock_roll), (Vec3::X, 0.));

        let yz_boat = LanternBoatLive {
            route_idx: 2,
            progress_bps: 5_000,
            sway_phase_u16: 4_000,
        };
        let (y0, y1, _) = eval_m82_lantern_boat_pose(&yz_boat, 6.0);
        assert!(y0.distance(y1) > 0.10);
        assert!(y0.x > 2_101.0 && y0.x < 2_107.0 && y0.z > 664.0 && y0.z < 682.0);
        assert!((y0.y - 1.11).abs() <= 0.03);
    }

    #[test]
    fn m84_wishing_lantern_pool_pose_matches_waterway_and_stays_bounded() {
        let inactive = WishingLanternLive {
            active: false,
            waterway_idx: 1,
            progress_bps: 0,
            lateral_mm: 0,
            age_ticks: 0,
            blessing: jianghu_sim::WishBlessingKind::MartialInsight,
        };
        let (_, _, sc0) = eval_m84_wishing_lantern_pose(0, &inactive, 1.0);
        assert_eq!(sc0, Vec3::ZERO);

        let wl_wish = WishingLanternLive {
            active: true,
            waterway_idx: 1,
            progress_bps: 2_500,
            lateral_mm: 400,
            age_ticks: 24,
            blessing: jianghu_sim::WishBlessingKind::CulinaryEpiphany,
        };
        let (p, yaw, sc) = eval_m84_wishing_lantern_pose(1, &wl_wish, 5.0);
        assert!(p.x > 1_843.0 && p.x < 1_870.0 && p.z > 2_197.0 && p.z < 2_206.0);
        assert!((p.y - 1.452).abs() <= 0.025);
        assert!(yaw.is_finite() && sc.x > 0.9);
    }

    #[test]
    fn vis12_crane_wing_articulation_beats_smoothly_and_clears_roofs() {
        // Verify full wingbeat cycle covers both upstroke and downstroke with finite bounded angles
        let mut min_in = f32::MAX;
        let mut max_in = f32::MIN;
        let mut min_out = f32::MAX;
        let mut max_out = f32::MIN;
        for step in 0..240 {
            let t = step as f32 * (1.0 / 30.0);
            let p = eval_crane_wing_articulation(0.4, t, 0.0, 0.0);
            assert!(
                p.inner_flap_rad.is_finite()
                    && p.outer_flap_rad.is_finite()
                    && p.wing_pitch_rad.is_finite()
                    && p.tail_pitch_rad.is_finite()
            );
            assert!(p.inner_flap_rad.abs() <= 0.65);
            assert!(p.outer_flap_rad.abs() <= 0.75);
            min_in = min_in.min(p.inner_flap_rad);
            max_in = max_in.max(p.inner_flap_rad);
            min_out = min_out.min(p.outer_flap_rad);
            max_out = max_out.max(p.outer_flap_rad);
        }
        assert!(
            max_in - min_in > 0.40,
            "Inner wing must articulate smoothly across upstroke/downstroke: [{min_in}, {max_in}]"
        );
        assert!(
            max_out - min_out > 0.50,
            "Outer wrist wing must exhibit dynamic phase-lagged flex: [{min_out}, {max_out}]"
        );

        // Alarmed cranes must amplify wingbeat stroke amplitude
        let mut calm_span = 0.0f32;
        let mut alarm_span = 0.0f32;
        for step in 0..90 {
            let t = step as f32 * (1.0 / 30.0);
            calm_span = calm_span.max(
                eval_crane_wing_articulation(0.0, t, 0.0, 0.0)
                    .inner_flap_rad
                    .abs(),
            );
            alarm_span = alarm_span.max(
                eval_crane_wing_articulation(0.0, t, 1.0, 0.5)
                    .inner_flap_rad
                    .abs(),
            );
        }
        assert!(
            alarm_span > calm_span * 1.15,
            "Alarmed crane wingbeat ({alarm_span}) must exceed calm glide ({calm_span})"
        );

        // Roof clearance helper enforces >= M76_CRANE_MIN_ROOF_CLEARANCE_M above ground/water
        assert!(enforce_crane_roof_clearance(11.4, 0.0) >= M76_CRANE_MIN_ROOF_CLEARANCE_M);
        assert!(enforce_crane_roof_clearance(12.4, 1.5) >= 1.5 + M76_CRANE_MIN_ROOF_CLEARANCE_M);
        assert_eq!(enforce_crane_roof_clearance(22.0, 1.5), 22.0);
    }
}
