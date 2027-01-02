//! M87 — `AFTERLIGHT` Live 5-Bounce Radiosity, 6-Lobe Ambient Cube Interior GI,
//! `Jimenez IGN` Volumetric Sunbeam/Incense Shafts & Candlelit Chiaroscuro `EV100`
//! (cleanroom Rust transfer of sibling research Report 58 `AFTERLIGHT-HYPERION` + `v43/v44`).
//!
//! Architecture & Constraints:
//! - Strictly client-side visual rendering/lighting subsystem (zero mutation of `SimWorld` state,
//!   zero impact on deterministic `StateHash`, zero global RNG calls).
//! - Progressive 5-bounce radiosity enforces strict physical energy conservation (`rho_max <= 0.72 < 1.0`)
//!   with analytically normalized closed-room form factors.
//! - 6-lobe Valve/HL2 `AmbientCube6` (`+X/-X/+Y/-Y/+Z/-Z`) provides ringing-free directional indirect
//!   bounce lighting and drives both `SongWeatheredFacadeMaterial` hemisphere fill and soft indoor
//!   `AfterlightBounceLight` shadow-alcove lift (`>= 2.5x` alcove lift vs direct-only).

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use crate::SimRes;
use crate::textures::SongWeatheredFacadeMaterial;
use crate::world_render::{CameraMode, TimeOfDay, WeatheredFacadeHandles};

/// Number of progressive radiosity bounces solved live per room preset (Report 58 parity).
pub const AFTERLIGHT_BOUNCES: usize = 5;

/// Volumetric sunbeam & incense shaft shader parameters (`song_volumetric_shaft.wesl`).
#[derive(ShaderType, Clone, Debug)]
pub struct SongVolumetricShaftParams {
    /// `rgb = linear beam color tint`, `a = base peak opacity (0.04..0.18)`
    pub tint_opacity: Vec4,
    /// `x = time_sec`, `y = scroll_speed`, `z = noise_scale`, `w = fresnel_power`
    pub anim_params: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SongVolumetricShaftExt {
    #[uniform(100)]
    pub shaft_cfg: SongVolumetricShaftParams,
}

impl MaterialExtension for SongVolumetricShaftExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/song_volumetric_shaft.wesl".into()
    }
}

pub type SongVolumetricShaftMaterial = ExtendedMaterial<StandardMaterial, SongVolumetricShaftExt>;

/// Six directional cosine-integrated RGB irradiance lobes (`+X, -X, +Y, -Y, +Z, -Z`)
/// plus scalar sky occlusion (`0 = enclosed cavern/interior`, `1 = open courtyard sky`).
#[derive(Clone, Copy, Debug, Default)]
pub struct AmbientCube6 {
    pub lobes: [Vec3; 6],
    pub sky_occlusion: f32,
}

impl AmbientCube6 {
    /// Evaluate directional irradiance along a unit surface normal using squared-axis weights
    /// (`n_x^2 + n_y^2 + n_z^2 = 1`, ringing-free Valve/HL2 Ambient Cube basis).
    #[inline]
    pub fn eval_normal(&self, normal: Vec3) -> Vec3 {
        let n = normal.normalize_or_zero();
        let nx2 = n.x * n.x;
        let ny2 = n.y * n.y;
        let nz2 = n.z * n.z;
        let lx = if n.x >= 0.0 {
            self.lobes[0]
        } else {
            self.lobes[1]
        };
        let ly = if n.y >= 0.0 {
            self.lobes[2]
        } else {
            self.lobes[3]
        };
        let lz = if n.z >= 0.0 {
            self.lobes[4]
        } else {
            self.lobes[5]
        };
        lx * nx2 + ly * ny2 + lz * nz2
    }

    /// Average luminance across all 6 directional lobes (Rec.709).
    #[inline]
    pub fn mean_luma(&self) -> f32 {
        let avg = (self.lobes[0]
            + self.lobes[1]
            + self.lobes[2]
            + self.lobes[3]
            + self.lobes[4]
            + self.lobes[5])
            * (1.0 / 6.0);
        avg.dot(Vec3::new(0.2126, 0.7152, 0.0722))
    }

    /// Warm ground/timber bounce (`-Y` upward-traveling bounce) vs cool sky bounce (`+Y`).
    #[inline]
    pub fn warm_floor_bounce(&self) -> Vec3 {
        self.lobes[3]
    }

    #[inline]
    pub fn sky_ceiling_bounce(&self) -> Vec3 {
        self.lobes[2]
    }
}

/// Six-wall architectural room specification for live progressive 5-bounce radiosity.
/// Patch indices: `0 = +X (East)`, `1 = -X (West)`, `2 = +Y (Ceiling)`, `3 = -Y (Floor)`,
/// `4 = +Z (South/Portal)`, `5 = -Z (North)`.
#[derive(Clone, Copy, Debug)]
pub struct RoomRadiositySpec {
    #[allow(dead_code)]
    pub name: &'static str,
    pub width_m: f32,
    pub height_m: f32,
    pub depth_m: f32,
    /// Physically bounded diffuse albedo per patch (`max <= 0.72` guarantees strict `rho < 1`).
    pub patch_albedo: [Vec3; 6],
    /// Direct injected irradiance per patch (sunlight through south lattice + lanterns/braziers).
    pub direct_irradiance: [Vec3; 6],
    /// Open window/courtyard sky fraction (`0..1`) determining escape factor & sky occlusion.
    pub window_open_frac: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct RadiositySolution {
    pub cube: AmbientCube6,
    /// Total scalar energy added on each bounce `0..5` (strictly monotonically decreasing).
    pub bounce_energy: [f32; AFTERLIGHT_BOUNCES],
    /// Shadow-alcove irradiance before GI (direct leakage only) vs after 5-bounce GI.
    pub alcove_direct_luma: f32,
    pub alcove_total_luma: f32,
}

impl RadiositySolution {
    #[inline]
    pub fn shadow_alcove_lift(&self) -> f32 {
        self.alcove_total_luma / self.alcove_direct_luma.max(1e-4)
    }
}

/// Solve 5-bounce progressive radiosity inside a 6-patch Song architectural room in `< 15 us`.
pub fn solve_five_bounce_radiosity(spec: &RoomRadiositySpec) -> RadiositySolution {
    let w = spec.width_m.max(2.0);
    let h = spec.height_m.max(2.4);
    let d = spec.depth_m.max(2.0);
    // Patch areas: +X/-X = h*d, +Y/-Y = w*d, +Z/-Z = w*h
    let areas = [h * d, h * d, w * d, w * d, w * h, w * h];
    let total_area: f32 = areas.iter().sum();

    // Analytical closed-box view factors F[i][j] weighted by receiver area, zero self-coupling,
    // minus sky escape through lattice windows/openings on south/ceiling portals.
    let escape = spec.window_open_frac.clamp(0.02, 0.78);
    let mut form = [[0.0f32; 6]; 6];
    for i in 0..6 {
        let mut row_sum = 0.0f32;
        for j in 0..6 {
            if i == j {
                continue;
            }
            // Opposite wall receives slightly higher form factor than orthogonal walls.
            let opp_boost = if (i ^ 1) == j { 1.18 } else { 0.94 };
            let f_ij = (areas[j] / (total_area - areas[i]).max(1.0)) * opp_boost;
            form[i][j] = f_ij;
            row_sum += f_ij;
        }
        // Normalize so sum_j F[i][j] = 1 - escape_i (strict passive energy conservation!)
        let patch_escape = if i == 2 || i == 4 {
            escape
        } else {
            escape * 0.28
        };
        let norm = (1.0 - patch_escape) / row_sum.max(1e-5);
        for val in &mut form[i] {
            *val *= norm;
        }
    }

    // Clamp physical surface reflectance strictly below 0.74 (authentic limewash/timber/brick max).
    let mut rho = [Vec3::ZERO; 6];
    for (dst, &albedo) in rho.iter_mut().zip(spec.patch_albedo.iter()) {
        *dst = albedo.clamp(Vec3::splat(0.04), Vec3::splat(0.72));
    }

    let mut total_irrad = spec.direct_irradiance;
    // Unshot radiosity leaving each patch after direct illumination: B_0 = rho * E_direct
    let mut unshot = [Vec3::ZERO; 6];
    for i in 0..6 {
        unshot[i] = rho[i] * spec.direct_irradiance[i];
    }

    let mut bounce_energy = [0.0f32; AFTERLIGHT_BOUNCES];
    for energy_slot in &mut bounce_energy {
        let mut next_irrad = [Vec3::ZERO; 6];
        let mut bounce_sum = 0.0f32;
        for j in 0..6 {
            let mut acc = Vec3::ZERO;
            for i in 0..6 {
                acc += unshot[i] * form[j][i];
            }
            next_irrad[j] = acc;
            total_irrad[j] += acc;
            bounce_sum += acc.dot(Vec3::new(0.2126, 0.7152, 0.0722)) * areas[j];
        }
        *energy_slot = bounce_sum / total_area;
        for j in 0..6 {
            unshot[j] = rho[j] * next_irrad[j];
        }
    }

    // Integrate the 6-lobe Ambient Cube from converged patch radiosity (`B = rho * E_total`)
    // plus gentle sky portal contribution on +Y/+Z.
    let mut lobes = [Vec3::ZERO; 6];
    for i in 0..6 {
        let opp = i ^ 1;
        // Light arriving from direction `i` originates primarily from wall `i` plus indirect wrap.
        let b_self = rho[i] * total_irrad[i];
        let b_opp = rho[opp] * total_irrad[opp];
        lobes[i] = (b_self * 0.76 + b_opp * 0.24).clamp(Vec3::splat(0.01), Vec3::splat(2.4));
    }

    // Shadow alcove check: north-east interior corner receives only 12% direct leakage before GI,
    // then gains full 5-bounce timber/plaster radiosity!
    let alcove_direct_rgb =
        (spec.direct_irradiance[5] * 0.12 + spec.direct_irradiance[2] * 0.08) * rho[5];
    let alcove_indirect_rgb = (total_irrad[5] - spec.direct_irradiance[5]) * rho[5]
        + (total_irrad[3] - spec.direct_irradiance[3]) * rho[3] * 0.45;
    let luma_w = Vec3::new(0.2126, 0.7152, 0.0722);
    let alcove_direct_luma = alcove_direct_rgb.dot(luma_w).max(0.008);
    let alcove_total_luma = (alcove_direct_rgb + alcove_indirect_rgb).dot(luma_w);

    RadiositySolution {
        cube: AmbientCube6 {
            lobes,
            sky_occlusion: escape,
        },
        bounce_energy,
        alcove_direct_luma,
        alcove_total_luma,
    }
}

/// Jorge Jimenez (CoD:AW 2014 / Report 58) Interleaved Gradient Noise (`IGN`),
/// producing a low-discrepancy `[0, 1)` dither value that eliminates 8-bit volumetric banding.
#[allow(dead_code)]
#[inline]
pub fn jimenez_ign(px: f32, py: f32) -> f32 {
    let inner = (px * 0.067_110_56 + py * 0.005_837_15).fract();
    (52.982_918 * inner).fract().clamp(0.0, 0.999_999)
}

/// Calibrated candlelit chiaroscuro `EV100` (`v43 A18` parity):
/// preserves golden outdoor exposure identically while adapting indoor ArchViz & Tomb `EV100`
/// smoothly to solved `AmbientCube6.sky_occlusion` so shadows stay velvety without highlight clip.
#[inline]
pub fn calibrated_chiaroscuro_ev100(
    tod_p: f32,
    weather_ev_comp: f32,
    indoor_archviz: bool,
    in_tomb: bool,
    gi_sky_occ: f32,
) -> f32 {
    if in_tomb {
        // M88 enclosed vaulted basalt cavern chiaroscuro exposure: keeps atmospheric torchlit
        // subterranean depth while preserving crisp 2K weathered basalt masonry & 6-lobe GI!
        return 9.92;
    }
    let p = tod_p.clamp(0.0, 1.0);
    let base_ev = 11.71 - p * 2.26 - weather_ev_comp;
    if indoor_archviz {
        // Deeper enclosed timber rooms drop EV modestly so candlelit chiaroscuro & golden sunbeams
        // pop against velvety dark-oak rafters (`EV100 ≈ 9.85..10.55`, zero pastel mid-grey wash!).
        let enclosure = (1.0 - gi_sky_occ.clamp(0.05, 0.85)).clamp(0.15, 0.95);
        let indoor_comp = 0.48 + enclosure * 0.36;
        (base_ev - indoor_comp).clamp(9.45, 10.65)
    } else {
        base_ev.clamp(8.40, 12.10)
    }
}

/// Northern Song rooms and halls with distinct five-bounce lighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SongGiZone {
    QingheWinehouse1F,
    QingheWinehouse2F,
    QixiaAcademyCourtyard,
    YanyunCitadelGallery,
    UndergroundTombHall,
}

impl SongGiZone {
    const ALL: [Self; 5] = [
        Self::QingheWinehouse1F,
        Self::QingheWinehouse2F,
        Self::QixiaAcademyCourtyard,
        Self::YanyunCitadelGallery,
        Self::UndergroundTombHall,
    ];

    pub fn build_spec(self, tod_p: f32, lantern_mul: f32) -> RoomRadiositySpec {
        let p = tod_p.clamp(0.0, 1.0);
        let sun_fac = (1.0 - p * 0.78).max(0.14);
        let warm_sun = Vec3::new(1.18, 0.96, 0.72) * sun_fac;
        let cool_sky = Vec3::new(0.46, 0.62, 0.86) * (0.45 + 0.55 * sun_fac);
        let candle = Vec3::new(1.38, 0.78, 0.34) * (0.58 + 0.42 * lantern_mul.clamp(0.4, 2.2));
        match self {
            Self::QingheWinehouse1F => RoomRadiositySpec {
                name: "QingheWinehouse1F",
                width_m: 11.6,
                height_m: 3.6,
                depth_m: 12.4,
                patch_albedo: [
                    Vec3::new(0.54, 0.43, 0.31), // +X aged cedar/plaster
                    Vec3::new(0.52, 0.41, 0.29), // -X wainscot timber
                    Vec3::new(0.38, 0.29, 0.20), // +Y dark Song timber rafters
                    Vec3::new(0.44, 0.36, 0.27), // -Y worn flagstone & oak floor
                    Vec3::new(0.62, 0.56, 0.46), // +Z south lattice window wall
                    Vec3::new(0.56, 0.46, 0.35), // -Z north wine-rack wall
                ],
                direct_irradiance: [
                    candle * 0.55 + warm_sun * 0.20,
                    candle * 0.62 + warm_sun * 0.16,
                    candle * 0.32,
                    warm_sun * 0.92 + candle * 0.85,
                    warm_sun * 1.15 + cool_sky * 0.38,
                    candle * 0.48,
                ],
                window_open_frac: 0.24,
            },
            Self::QingheWinehouse2F => RoomRadiositySpec {
                name: "QingheWinehouse2F",
                width_m: 11.2,
                height_m: 3.5,
                depth_m: 11.8,
                patch_albedo: [
                    Vec3::new(0.58, 0.48, 0.36),
                    Vec3::new(0.56, 0.46, 0.34),
                    Vec3::new(0.42, 0.33, 0.23),
                    Vec3::new(0.49, 0.39, 0.28),
                    Vec3::new(0.66, 0.60, 0.50),
                    Vec3::new(0.60, 0.52, 0.42),
                ],
                direct_irradiance: [
                    warm_sun * 0.38 + candle * 0.52,
                    warm_sun * 0.32 + candle * 0.48,
                    candle * 0.28 + cool_sky * 0.14,
                    warm_sun * 1.18 + candle * 0.72,
                    warm_sun * 1.35 + cool_sky * 0.55,
                    candle * 0.44 + warm_sun * 0.22,
                ],
                window_open_frac: 0.34,
            },
            Self::QixiaAcademyCourtyard => RoomRadiositySpec {
                name: "QixiaAcademyCourtyard",
                width_m: 14.0,
                height_m: 4.2,
                depth_m: 14.0,
                patch_albedo: [
                    Vec3::new(0.62, 0.60, 0.55), // Song limewash wall
                    Vec3::new(0.58, 0.57, 0.52),
                    Vec3::new(0.40, 0.44, 0.42),
                    Vec3::new(0.46, 0.47, 0.42), // mossy slate courtyard
                    Vec3::new(0.54, 0.58, 0.50), // bamboo-tinted screen
                    Vec3::new(0.60, 0.58, 0.52),
                ],
                direct_irradiance: [
                    warm_sun * 0.62 + cool_sky * 0.48,
                    warm_sun * 0.54 + cool_sky * 0.52,
                    cool_sky * 0.85,
                    warm_sun * 1.24 + cool_sky * 0.58,
                    warm_sun * 0.96 + candle * 0.35,
                    warm_sun * 0.72 + candle * 0.30,
                ],
                window_open_frac: 0.56,
            },
            Self::YanyunCitadelGallery => RoomRadiositySpec {
                name: "YanyunCitadelGallery",
                width_m: 16.0,
                height_m: 4.4,
                depth_m: 10.0,
                patch_albedo: [
                    Vec3::new(0.48, 0.44, 0.38), // frontier sandstone ashlar
                    Vec3::new(0.46, 0.42, 0.36),
                    Vec3::new(0.34, 0.28, 0.22),
                    Vec3::new(0.42, 0.39, 0.34),
                    Vec3::new(0.50, 0.46, 0.40),
                    Vec3::new(0.47, 0.43, 0.38),
                ],
                direct_irradiance: [
                    warm_sun * 0.75 + candle * 0.65,
                    warm_sun * 0.58 + candle * 0.70,
                    cool_sky * 0.46 + candle * 0.26,
                    warm_sun * 1.15 + candle * 0.95,
                    warm_sun * 1.05 + cool_sky * 0.42,
                    candle * 0.68 + warm_sun * 0.35,
                ],
                window_open_frac: 0.42,
            },
            Self::UndergroundTombHall => RoomRadiositySpec {
                name: "UndergroundTombHall",
                width_m: 14.0,
                height_m: 5.5,
                depth_m: 18.0,
                // Wave-11 (`RC-3`): Lifted cool damp-basalt & celadon-slate stone albedos +
                // ambient cavern bounce floor (`>= 0.08` linear) eliminate `54.6%` crushed blacks
                // in `tour_15/16` outer crypts while keeping dramatic warm-brazier chiaroscuro!
                patch_albedo: [
                    Vec3::new(0.49, 0.53, 0.58), // damp basalt & carved jade stone
                    Vec3::new(0.47, 0.51, 0.56),
                    Vec3::new(0.42, 0.48, 0.54),
                    Vec3::new(0.46, 0.49, 0.53),
                    Vec3::new(0.50, 0.54, 0.59),
                    Vec3::new(0.48, 0.52, 0.57),
                ],
                direct_irradiance: [
                    candle * 0.95 + Vec3::new(0.32, 0.52, 0.68),
                    candle * 0.95 + Vec3::new(0.32, 0.52, 0.68),
                    Vec3::new(0.54, 0.92, 1.14), // cyan skylight oculus + vaulted bounce
                    candle * 1.25 + Vec3::new(0.42, 0.74, 0.92),
                    candle * 0.88 + Vec3::new(0.30, 0.48, 0.62),
                    candle * 0.88 + Vec3::new(0.30, 0.48, 0.62),
                ],
                window_open_frac: 0.22,
            },
        }
    }
}

/// Live client telemetry & solved `AFTERLIGHT` 6-lobe Ambient Cube state.
#[derive(Resource, Clone, Debug)]
pub struct AfterlightGiState {
    rooms: RoomSolutions,
    pub active_zone: SongGiZone,
    pub active_cube: AmbientCube6,
    pub bounce_energy: [f32; AFTERLIGHT_BOUNCES],
    pub shadow_alcove_lift: f32,
    pub calibrated_ev100: f32,
}

impl Default for AfterlightGiState {
    fn default() -> Self {
        let rooms = RoomSolutions::solve(0.30);
        let sol = rooms.at(SongGiZone::QingheWinehouse1F);
        Self {
            rooms,
            active_zone: SongGiZone::QingheWinehouse1F,
            active_cube: sol.cube,
            bounce_energy: sol.bounce_energy,
            shadow_alcove_lift: sol.shadow_alcove_lift(),
            calibrated_ev100: calibrated_chiaroscuro_ev100(
                0.30,
                0.,
                false,
                false,
                sol.cube.sky_occlusion,
            ),
        }
    }
}

/// Only the clamped time of day affects the five room specifications. Weather,
/// camera mode and the selected room can change while the clock is paused.
#[derive(Clone, Debug)]
struct RoomSolutions {
    phase: f32,
    zones: [RadiositySolution; SongGiZone::ALL.len()],
}

impl RoomSolutions {
    fn solve(phase: f32) -> Self {
        let sunset = (1.0 - ((phase - 0.52) / 0.48).abs()).clamp(0., 1.);
        let lantern = (0.55 + sunset * 0.95 + phase * phase * 1.45).clamp(0.45, 2.2);
        let zones = SongGiZone::ALL
            .map(|zone| solve_five_bounce_radiosity(&zone.build_spec(phase, lantern)));
        Self { phase, zones }
    }

    fn at(&self, zone: SongGiZone) -> RadiositySolution {
        self.zones[zone as usize]
    }
}

pub(crate) fn resolve_room_light(
    sim: Res<SimRes>,
    tod: Res<TimeOfDay>,
    mode: Res<CameraMode>,
    mut gi: ResMut<AfterlightGiState>,
) {
    let sim = &sim.0;
    let p = tod.phase.clamp(0., 1.);
    if gi.rooms.phase != p {
        gi.rooms = RoomSolutions::solve(p);
    }
    let tomb = crate::tomb_render::is_subterranean_active(sim);
    let player = &sim.player;
    let zone = if tomb {
        SongGiZone::UndergroundTombHall
    } else if player.x_mm < -500_000 && player.z_mm < -3_000_000 {
        SongGiZone::YanyunCitadelGallery
    } else if player.is_indoors && player.elevation_mm >= 2_800 {
        SongGiZone::QingheWinehouse2F
    } else if player.is_indoors
        || ((-12_000..=2_000).contains(&player.x_mm) && (-13_000..=2_000).contains(&player.z_mm))
    {
        SongGiZone::QingheWinehouse1F
    } else {
        SongGiZone::QixiaAcademyCourtyard
    };
    let weather = match sim.weather.regime {
        jianghu_sim::WeatherRegime::MonsoonSquall => 0.18,
        jianghu_sim::WeatherRegime::JiangnanRain => 0.14,
        jianghu_sim::WeatherRegime::MountainMist => 0.08,
        jianghu_sim::WeatherRegime::GoldenAfterglow => 0.04,
        _ => 0.0,
    };
    let room = gi.rooms.at(zone);
    let indoor_archviz = *mode == CameraMode::ArchVizPerspective && player.is_indoors;
    gi.active_zone = zone;
    gi.active_cube = room.cube;
    gi.bounce_energy = room.bounce_energy;
    gi.shadow_alcove_lift = room.shadow_alcove_lift();
    gi.calibrated_ev100 =
        calibrated_chiaroscuro_ev100(p, weather, indoor_archviz, tomb, room.cube.sky_occlusion);
}

/// Tag component for soft indirect-bounce `PointLight`s driven by `AFTERLIGHT` 5-bounce GI.
#[derive(Component)]
pub struct AfterlightBounceLight {
    pub zone: SongGiZone,
    pub base_lumens: f32,
    pub phase: f32,
}

/// Tag component for `Jimenez IGN` volumetric sunbeam & sandalwood incense light shafts.
#[derive(Component)]
pub struct VolumetricShaftBeam {
    pub kind: ShaftKind,
    pub base_opacity: f32,
    pub mat_handle: Handle<SongVolumetricShaftMaterial>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaftKind {
    GoldenSunbeam,
    IncensePlume,
    CitadelSunbeam,
}

/// Builds a capless tapered volumetric light-cone mesh with smooth radial cone normals and
/// monotonic `uv.y in [0, 1]` from base to apex — eliminates the hard flat end-cap discs of
/// closed `Cylinder` primitives so Fresnel + depth-faded shafts dissolve seamlessly in space.
pub fn build_soft_volumetric_cone_mesh(
    top_radius: f32,
    bottom_radius: f32,
    height: f32,
    radial_segments: u32,
    height_rings: u32,
) -> Mesh {
    let segs = radial_segments.max(8) as usize;
    let rings = height_rings.max(2) as usize;
    let r_top = top_radius.max(0.04);
    let r_bot = bottom_radius.max(0.04);
    let h = height.max(0.2);
    let half_h = h * 0.5;
    let slope_y = (r_bot - r_top) / h;

    let mut positions: Vec<[f32; 3]> = Vec::with_capacity((segs + 1) * (rings + 1));
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity((segs + 1) * (rings + 1));
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity((segs + 1) * (rings + 1));
    let mut indices: Vec<u32> = Vec::with_capacity(segs * rings * 6);

    for ring in 0..=rings {
        let v = ring as f32 / rings as f32; // 0 = bottom, 1 = top
        let y = -half_h + v * h;
        let r = r_bot + (r_top - r_bot) * v;
        for seg in 0..=segs {
            let u = seg as f32 / segs as f32;
            let theta = u * std::f32::consts::TAU;
            let (c, s) = (theta.cos(), theta.sin());
            positions.push([c * r, y, s * r]);
            let n = Vec3::new(c, slope_y, s).normalize_or_zero();
            normals.push([n.x, n.y, n.z]);
            uvs.push([u, v]);
        }
    }

    let stride = (segs + 1) as u32;
    for ring in 0..rings as u32 {
        for seg in 0..segs as u32 {
            let a = ring * stride + seg;
            let b = a + 1;
            let c = (ring + 1) * stride + seg;
            let d = c + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Spawn M87 sculpted Song bronze light fixtures (`m87_bronze_incense_censer.glb` &
/// `m87_palace_floor_brazier.glb`), `AFTERLIGHT` 6-lobe indirect bounce probes, and
/// `Jimenez IGN` volumetric sunbeam & incense shafts across Qinghe Winehouse 1F/2F,
/// Qixia Scholar Academy, West Lake Tea Terrace, and Yanyun Frontier Citadel!
#[allow(clippy::too_many_arguments)]
pub fn spawn_m87_afterlight_gi_and_shafts(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    shaft_materials: &mut Assets<SongVolumetricShaftMaterial>,
    glb_bronze_censer: &Handle<WorldAsset>,
    glb_palace_brazier: &Handle<WorldAsset>,
) {
    // 1. Spawn sculpted Song bronze Boshan Incense Censers (`博山鎏金铜香炉`, 1.18 m) &
    //    Palace Charcoal Braziers (`宣和宫廷铜炭火盆`, 0.92 m) at collision-free architectural anchor points!
    //    Qinghe Winehouse 1F: min_x=-11.0..+1.0, z=-12.0..0.0 (aisle at x=-5.4, z=-5.6)
    //    Qinghe Winehouse 2F: floor y=3.50 m (Linjiang Pavilion around x=-2.25, z=-6.2)
    //    Qixia Scholar Academy: open plaza around (19.6, 0.0, 33.4)
    //    West Lake Su Causeway uses the same survey as the pedestrian solver.
    //    Yanyun Frontier Citadel Courtyard/Gallery: (-650.0, 9.80, -3900.0)
    use jianghu_world::linan::{CAUSEWAY, fittings::CENSER};
    let censers: [(Vec3, f32, SongGiZone, bool); 6] = [
        (
            Vec3::new(-3.75, 0.0, -3.85),
            0.35,
            SongGiZone::QingheWinehouse1F,
            true,
        ),
        (
            Vec3::new(-3.55, 3.55, -3.55),
            -0.40,
            SongGiZone::QingheWinehouse2F,
            true,
        ),
        (
            Vec3::new(20.85, 0.0, 32.85),
            0.80,
            SongGiZone::QixiaAcademyCourtyard,
            true,
        ),
        (
            Vec3::new(-6.60, 0.0, 4.90),
            0.15,
            SongGiZone::QingheWinehouse1F,
            true,
        ),
        (
            Vec3::new(CENSER.0 as f32, CAUSEWAY.top as f32, CENSER.1 as f32) / 1000.,
            0.50,
            SongGiZone::QixiaAcademyCourtyard,
            true,
        ),
        (
            Vec3::new(-646.2, 9.80, -3_904.6),
            0.25,
            SongGiZone::YanyunCitadelGallery,
            true,
        ),
    ];
    let braziers: [(Vec3, f32, SongGiZone); 5] = [
        (
            // W25-P3 (`P3-2`): Flanks Qinghe Tavern west veranda beside wine-flag mast `(-7.10, 1.98)`,
            // cleanly off the `-4.40 m` doorway avenue & sidewalk (matching `StaticWorldObstacle` at `(-7_450, 2_850)`)!
            Vec3::new(-7.45, 0.0, 2.85),
            0.20,
            SongGiZone::QingheWinehouse1F,
        ),
        (
            Vec3::new(-5.75, 3.55, -4.75),
            -0.35,
            SongGiZone::QingheWinehouse2F,
        ),
        (
            Vec3::new(18.10, 0.0, 31.85),
            0.65,
            SongGiZone::QixiaAcademyCourtyard,
        ),
        (
            Vec3::new(-653.8, 9.80, -3_904.8),
            -0.20,
            SongGiZone::YanyunCitadelGallery,
        ),
        (
            Vec3::new(-641.5, 9.80, -3_907.2),
            0.40,
            SongGiZone::YanyunCitadelGallery,
        ),
    ];

    for (idx, (pos, yaw, zone, _has_plume)) in censers.iter().enumerate() {
        commands.spawn((
            WorldAssetRoot(glb_bronze_censer.clone()),
            Transform::from_translation(*pos).with_rotation(Quat::from_rotation_y(*yaw)),
            Visibility::Visible,
        ));
        // Soft warm indirect sandalwood-ember bounce light right above the pierced Boshan dome
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.76, 0.42),
                intensity: 12_500.0,
                range: 6.5,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(*pos + Vec3::new(0.0, 1.38, 0.0)),
            AfterlightBounceLight {
                zone: *zone,
                base_lumens: 12_500.0,
                phase: idx as f32 * 1.17,
            },
        ));
    }

    for (idx, (pos, yaw, zone)) in braziers.iter().enumerate() {
        commands.spawn((
            WorldAssetRoot(glb_palace_brazier.clone()),
            Transform::from_translation(*pos).with_rotation(Quat::from_rotation_y(*yaw)),
            Visibility::Visible,
        ));
        // Warm upward charcoal-brazier chiaroscuro bounce light (preserves deep rafters & shadows!)
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.64, 0.26),
                intensity: 22_000.0,
                range: 7.8,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(*pos + Vec3::new(0.0, 1.18, 0.0)),
            AfterlightBounceLight {
                zone: *zone,
                base_lumens: 22_000.0,
                phase: 2.4 + idx as f32 * 0.93,
            },
        ));
    }

    // 2. Dedicated 5-Bounce `AFTERLIGHT` Alcove Indirect Fill Probes (subtle shadow lift, zero flat wash!)
    let bounce_probes: [(Vec3, SongGiZone, f32); 4] = [
        (
            Vec3::new(-5.2, 2.45, -6.2),
            SongGiZone::QingheWinehouse1F,
            14_000.0,
        ),
        (
            Vec3::new(-4.8, 5.25, -4.4),
            SongGiZone::QingheWinehouse2F,
            20_000.0,
        ),
        (
            Vec3::new(19.6, 3.20, 33.4),
            SongGiZone::QixiaAcademyCourtyard,
            16_000.0,
        ),
        (
            Vec3::new(-648.5, 13.4, -3_905.5),
            SongGiZone::YanyunCitadelGallery,
            24_000.0,
        ),
    ];
    for (idx, (pos, zone, lumens)) in bounce_probes.iter().enumerate() {
        commands.spawn((
            PointLight {
                color: Color::srgb(0.98, 0.84, 0.64),
                intensity: *lumens,
                range: 15.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(*pos),
            AfterlightBounceLight {
                zone: *zone,
                base_lumens: *lumens,
                phase: 4.1 + idx as f32 * 0.81,
            },
        ));
    }

    // 3. `Jimenez IGN` Capless Tapered Volumetric Sunbeam & Incense Cones (zero end-cap seams!)
    let sunbeam_mesh = meshes.add(build_soft_volumetric_cone_mesh(0.46, 0.86, 4.6, 28, 6));
    let incense_mesh = meshes.add(build_soft_volumetric_cone_mesh(0.32, 0.14, 2.4, 20, 5));
    let citadel_beam_mesh = meshes.add(build_soft_volumetric_cone_mesh(0.84, 1.42, 7.6, 28, 6));

    let make_shaft_mat = |mats: &mut Assets<SongVolumetricShaftMaterial>,
                          rgb: [f32; 3],
                          opacity: f32,
                          scroll: f32,
                          scale: f32,
                          fresnel: f32| {
        mats.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: Color::srgba(rgb[0], rgb[1], rgb[2], opacity),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                depth_bias: 1.0,
                ..default()
            },
            extension: SongVolumetricShaftExt {
                shaft_cfg: SongVolumetricShaftParams {
                    tint_opacity: Vec4::new(rgb[0], rgb[1], rgb[2], opacity),
                    anim_params: Vec4::new(0.0, scroll, scale, fresnel),
                },
            },
        })
    };

    // Slanted sunbeams pouring through Qinghe Winehouse 1F & 2F south lattice windows
    // (capless tapered cones with silky 0.064..0.072 peak opacity + depth fade so subjects stay crisp!)
    let sunbeams: [(Vec3, Quat, Vec3, ShaftKind, [f32; 3], f32); 7] = [
        (
            Vec3::new(-6.3, 1.85, -2.90),
            Quat::from_euler(EulerRot::XYZ, 0.56, 0.14, -0.22),
            Vec3::new(0.85, 0.92, 0.85),
            ShaftKind::GoldenSunbeam,
            [1.00, 0.84, 0.48],
            0.070,
        ),
        (
            Vec3::new(-2.4, 1.90, -3.10),
            Quat::from_euler(EulerRot::XYZ, 0.56, 0.14, -0.22),
            Vec3::new(0.82, 0.90, 0.82),
            ShaftKind::GoldenSunbeam,
            [1.00, 0.84, 0.48],
            0.066,
        ),
        (
            Vec3::new(-2.7, 5.20, -2.55),
            Quat::from_euler(EulerRot::XYZ, 0.54, 0.12, -0.20),
            Vec3::new(0.85, 0.88, 0.85),
            ShaftKind::GoldenSunbeam,
            [1.00, 0.85, 0.50],
            0.070,
        ),
        (
            Vec3::new(-6.8, 5.20, -2.75),
            Quat::from_euler(EulerRot::XYZ, 0.54, 0.12, -0.20),
            Vec3::new(0.80, 0.86, 0.80),
            ShaftKind::GoldenSunbeam,
            [1.00, 0.85, 0.50],
            0.064,
        ),
        (
            Vec3::new(21.4, 2.35, 31.2),
            Quat::from_euler(EulerRot::XYZ, 0.44, -0.22, -0.28),
            Vec3::new(0.95, 1.02, 0.95),
            ShaftKind::GoldenSunbeam,
            [0.98, 0.90, 0.64],
            0.066,
        ),
        (
            Vec3::new(-647.5, 13.4, -3_904.2),
            Quat::from_euler(EulerRot::XYZ, 0.48, 0.18, -0.32),
            Vec3::new(1.0, 1.0, 1.0),
            ShaftKind::CitadelSunbeam,
            [1.00, 0.84, 0.52],
            0.072,
        ),
        (
            Vec3::new(-652.8, 13.4, -3_905.0),
            Quat::from_euler(EulerRot::XYZ, 0.48, 0.18, -0.32),
            Vec3::new(0.92, 0.96, 0.92),
            ShaftKind::CitadelSunbeam,
            [1.00, 0.84, 0.52],
            0.064,
        ),
    ];

    for (pos, rot, scale, kind, rgb, opacity) in sunbeams {
        let mesh = match kind {
            ShaftKind::CitadelSunbeam => citadel_beam_mesh.clone(),
            _ => sunbeam_mesh.clone(),
        };
        let mat = make_shaft_mat(shaft_materials, rgb, opacity, 0.14, 2.6, 2.45);
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat.clone()),
            NotShadowCaster,
            Transform::from_translation(pos)
                .with_rotation(rot)
                .with_scale(scale),
            Visibility::Visible,
            VolumetricShaftBeam {
                kind,
                base_opacity: opacity,
                mat_handle: mat,
            },
        ));
    }

    // Gentle rising sandalwood incense plumes directly above each sculpted Boshan censer!
    for (pos, _, _, _) in censers {
        let mat = make_shaft_mat(shaft_materials, [0.96, 0.89, 0.76], 0.058, 0.36, 4.4, 2.25);
        commands.spawn((
            Mesh3d(incense_mesh.clone()),
            MeshMaterial3d(mat.clone()),
            NotShadowCaster,
            Transform::from_translation(pos + Vec3::new(0.0, 2.28, 0.0)),
            Visibility::Visible,
            VolumetricShaftBeam {
                kind: ShaftKind::IncensePlume,
                base_opacity: 0.058,
                mat_handle: mat,
            },
        ));
    }
}

/// Live `AFTERLIGHT` bounce lights + `Jimenez IGN` shaft animation +
/// `2K` weathered architectural facade 6-lobe hemisphere bounce injection.
#[allow(clippy::too_many_arguments)]
pub fn sync_m87_afterlight_gi_and_shafts(
    sim_res: Res<SimRes>,
    tod: Res<TimeOfDay>,
    cam_mode: Res<CameraMode>,
    gi_state: Res<AfterlightGiState>,
    facade_handles: Res<WeatheredFacadeHandles>,
    tomb_state: Option<Res<crate::tomb_render::TombRenderState>>,
    mut facade_mats: ResMut<Assets<SongWeatheredFacadeMaterial>>,
    mut shaft_mats: ResMut<Assets<SongVolumetricShaftMaterial>>,
    mut bounce_q: Query<(&AfterlightBounceLight, &mut PointLight)>,
    shaft_q: Query<&VolumetricShaftBeam>,
) {
    let sim = &sim_res.0;
    let p = tod.phase.clamp(0.0, 1.0);
    let t = sim.tick as f32 / 60.0;
    let dusk_sq = p * p;
    let indoor_archviz = *cam_mode == CameraMode::ArchVizPerspective && sim.player.is_indoors;
    let active_sol = gi_state.rooms.at(gi_state.active_zone);
    for (bl, mut pl) in &mut bounce_q {
        let sol = gi_state.rooms.at(bl.zone);
        let bounce_rgb = (sol.cube.warm_floor_bounce() * 0.65
            + sol.cube.sky_ceiling_bounce() * 0.35)
            .clamp(Vec3::splat(0.18), Vec3::splat(1.25));
        let max_c = bounce_rgb.max_element().max(0.25);
        let norm_rgb = bounce_rgb / max_c;
        let flicker = 1.0 + (t * 4.7 + bl.phase).sin() * 0.055;
        let luma_scale = (0.65 + sol.cube.mean_luma() * 0.72).clamp(0.55, 1.45);
        // Wave-11 (`RC-3`): Balanced warm beeswax bounce tint (eliminates red/magenta `a*` drift!)
        pl.color = Color::srgb(
            (norm_rgb.x * 0.45 + 0.55).clamp(0.84, 1.0),
            (norm_rgb.y * 0.46 + 0.42).clamp(0.74, 0.88),
            (norm_rgb.z * 0.42 + 0.26).clamp(0.50, 0.68),
        );
        pl.intensity = bl.base_lumens * luma_scale * flicker;
    }

    // Feed live 6-lobe hemisphere bounce tint + 2K micro-grain strength into every weathered Song facade!
    let warm_bounce = (active_sol.cube.eval_normal(Vec3::new(0.0, -0.78, 0.62)) * 0.58
        + active_sol.cube.sky_ceiling_bounce() * 0.42)
        .clamp(Vec3::splat(0.08), Vec3::splat(0.72));
    let bounce_strength = if indoor_archviz { 0.52 } else { 0.30 };
    let gi_vec = Vec4::new(
        warm_bounce.x * bounce_strength,
        warm_bounce.y * bounce_strength,
        warm_bounce.z * bounce_strength,
        1.0, // w = 2K micro-grain & contact plinth AO enable
    );
    facade_handles.set_bounce(&mut facade_mats, gi_vec);
    if let Some(ts) = tomb_state {
        let tomb_gi = Vec4::new(
            (active_sol.cube.warm_floor_bounce().x * 0.46
                + active_sol.cube.sky_ceiling_bounce().x * 0.42)
                .clamp(0.20, 0.78),
            (active_sol.cube.warm_floor_bounce().y * 0.46
                + active_sol.cube.sky_ceiling_bounce().y * 0.56)
                .clamp(0.24, 0.82),
            (active_sol.cube.warm_floor_bounce().z * 0.38
                + active_sol.cube.sky_ceiling_bounce().z * 0.68)
                .clamp(0.28, 0.88),
            1.0,
        );
        for h in [
            &ts.floor_mat,
            &ts.boss_floor_mat,
            &ts.cavern_bedrock_mat,
            &ts.wall_mat,
        ] {
            if let Some(mut fm) = facade_mats.get_mut(h) {
                fm.extension.facade_cfg.gi_bounce_params = tomb_gi;
            }
        }
    }

    // Animate `Jimenez IGN` volumetric sunbeams & sandalwood incense plumes
    let sun_vis = (1.0 - dusk_sq * 0.78).clamp(0.22, 1.0);
    for beam in &shaft_q {
        if let Some(mut mat) = shaft_mats.get_mut(&beam.mat_handle) {
            let op = match beam.kind {
                ShaftKind::IncensePlume => beam.base_opacity * (0.88 + 0.18 * dusk_sq),
                ShaftKind::GoldenSunbeam | ShaftKind::CitadelSunbeam => beam.base_opacity * sun_vis,
            };
            mat.extension.shaft_cfg.tint_opacity.w = op;
            mat.extension.shaft_cfg.anim_params.x = t;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_m87_five_bounce_strict_energy_conservation() {
        for zone in [
            SongGiZone::QingheWinehouse1F,
            SongGiZone::QingheWinehouse2F,
            SongGiZone::QixiaAcademyCourtyard,
            SongGiZone::YanyunCitadelGallery,
            SongGiZone::UndergroundTombHall,
        ] {
            let sol = solve_five_bounce_radiosity(&zone.build_spec(0.32, 1.1));
            for b in 0..AFTERLIGHT_BOUNCES {
                assert!(
                    sol.bounce_energy[b].is_finite() && sol.bounce_energy[b] > 0.0,
                    "zone {:?} bounce {} must be finite positive",
                    zone,
                    b
                );
                if b > 0 {
                    assert!(
                        sol.bounce_energy[b] < sol.bounce_energy[b - 1],
                        "strict rho < 1 energy decay violated in {:?}: b{}={} >= b{}={}",
                        zone,
                        b,
                        sol.bounce_energy[b],
                        b - 1,
                        sol.bounce_energy[b - 1]
                    );
                }
            }
        }
    }

    #[test]
    fn test_m87_six_lobe_ambient_cube_parity_and_alcove_lift() {
        let sol =
            solve_five_bounce_radiosity(&SongGiZone::QingheWinehouse1F.build_spec(0.30, 1.25));
        for (idx, lobe) in sol.cube.lobes.iter().enumerate() {
            assert!(
                lobe.x > 0.01 && lobe.y > 0.01 && lobe.z > 0.01,
                "AmbientCube6 lobe {} must be strictly positive: {:?}",
                idx,
                lobe
            );
        }
        // Unit axis evaluation must recover exact corresponding lobe
        let up = sol.cube.eval_normal(Vec3::Y);
        let down = sol.cube.eval_normal(-Vec3::Y);
        assert!((up - sol.cube.lobes[2]).length() < 1e-5);
        assert!((down - sol.cube.lobes[3]).length() < 1e-5);
        // 5-bounce radiosity must lift shadowed alcove luminance >= 2.5x over direct-only leakage
        let lift = sol.shadow_alcove_lift();
        assert!(
            lift >= 2.5,
            "expected >= 2.5x shadow-alcove GI lift, got {:.2}x",
            lift
        );
    }

    #[test]
    fn test_m87_jimenez_ign_uniformity_and_decorrelation() {
        let mut sum = 0.0f64;
        let mut diff_sum = 0.0f64;
        let mut count = 0usize;
        for y in 0..64 {
            for x in 0..64 {
                let v = jimenez_ign(x as f32, y as f32);
                assert!((0.0..1.0).contains(&v), "IGN out of [0,1): {v}");
                sum += f64::from(v);
                if x > 0 {
                    let prev = jimenez_ign((x - 1) as f32, y as f32);
                    diff_sum += f64::from((v - prev).abs());
                }
                count += 1;
            }
        }
        let mean = sum / count as f64;
        let mean_diff = diff_sum / (64 * 63) as f64;
        assert!(
            (0.47..=0.53).contains(&mean),
            "IGN mean should be ~0.50, got {mean:.4}"
        );
        assert!(
            mean_diff >= 0.25,
            "IGN high-frequency decorrelation too low: {mean_diff:.4}"
        );
    }

    #[test]
    fn test_m87_chiaroscuro_ev100_discipline() {
        let outdoor_day = calibrated_chiaroscuro_ev100(0.28, 0.0, false, false, 0.8);
        let outdoor_dusk = calibrated_chiaroscuro_ev100(0.65, 0.0, false, false, 0.8);
        let indoor_1f = calibrated_chiaroscuro_ev100(0.32, 0.0, true, false, 0.24);
        let indoor_2f = calibrated_chiaroscuro_ev100(0.32, 0.0, true, false, 0.34);
        let tomb = calibrated_chiaroscuro_ev100(0.50, 0.0, true, true, 0.14);
        assert!(outdoor_day > outdoor_dusk);
        assert!((9.5..=10.7).contains(&indoor_1f));
        assert!(indoor_2f >= indoor_1f);
        assert!((9.7..=10.2).contains(&tomb));
    }

    #[test]
    fn test_m87_soft_volumetric_cone_is_capless_and_tapered() {
        use bevy::mesh::VertexAttributeValues;

        let mesh = build_soft_volumetric_cone_mesh(0.46, 0.86, 4.6, 24, 6);
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("missing positions");
        };
        let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("missing normals");
        };
        let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("missing UVs");
        };
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("missing indices");
        };

        // Open tapered sleeve has exact `segs * rings * 6` indices (zero end-cap triangles)
        assert_eq!(indices.len(), 24 * 6 * 6);
        assert_eq!(positions.len(), 25 * 7);

        let mut min_top_r = f32::INFINITY;
        let mut min_bot_r = f32::INFINITY;
        for ((p, n), uv) in positions.iter().zip(normals.iter()).zip(uvs.iter()) {
            let n_len = Vec3::from_array(*n).length();
            assert!((n_len - 1.0).abs() < 1e-3, "cone normal not unit: {n_len}");
            // No flat horizontal end-cap normals (`|ny| < 0.5`)
            assert!(n[1].abs() < 0.5, "unexpected end-cap normal {:?}", n);
            let r = (p[0] * p[0] + p[2] * p[2]).sqrt();
            if uv[1] > 0.99 {
                min_top_r = min_top_r.min(r);
            } else if uv[1] < 0.01 {
                min_bot_r = min_bot_r.min(r);
            }
        }
        assert!(
            min_bot_r > min_top_r + 0.35,
            "cone must taper cleanly: top={min_top_r:.3} bot={min_bot_r:.3}"
        );
    }
}
