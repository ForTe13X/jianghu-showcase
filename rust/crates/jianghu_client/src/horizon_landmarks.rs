//! Wave-6 Long-Horizon Skyline Monuments (`0.30..6.4 km`) & 3D Wuxia Horizon Beacon (`天际引标 / 引路灵风`).
//!
//! Inspired by *Crimson Desert* & *Ghost of Tsushima* physical long-horizon navigation:
//! - Spawns lightweight, tangent-bearing multi-tier Northern Song architectural silhouette proxies for
//!   all `18/18` outer continent macro-cities (`R14–R31`) directly from `EXPANSION_MACRO_DESCRIPTORS`.
//! - Elevates `WorldRegionId::WuchangYellowCrane` (`R26`, `(-400, 8.4, 1750)`) atop a battered Sheshan
//!   (`蛇山矶头`) cliff bastion + 5-tier upturned-eave Yellow Crane Grand Pagoda (`>= 42 m` spire height)
//!   so players standing on Qinghe's Rainbow Bridge (`1.80 km` north) see its golden silhouette on the
//!   southern skyline and can walk overland toward it without opening a menu.
//! - Crossfades each distant proxy monotonically (`opacity: 1.0 -> 0.0`) across `440..330 m` once
//!   `MacroRegionStreamer` has pre-streamed the real detailed city at `450 m` — guaranteeing zero pop-in
//!   and zero double-drawn architecture inside the city (`ODY-V10`)!
//! - Renders a diegetic 3D Wuxia Horizon Beacon (`ActiveHorizonBeaconTarget`): a translucent celadon-gold
//!   sky-spire (`HorizonBeaconSpire`) above the locked landmark plus 3 sinuous `引路灵风` guiding wind-ribbon
//!   wisps (`HorizonWindRibbonWisp`) flowing ahead of the hero along the overland bearing.

use std::f32::consts::{PI, TAU};

use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use jianghu_sim::SimWorld;
use jianghu_world::{
    CORE_HUB_DESCRIPTORS, EXPANSION_MACRO_DESCRIPTORS, WorldRegionId,
    sample_continent_ground_height_m,
};

use crate::{
    foliage_arch::with_tangents,
    macro_streaming::MacroRegionStreamer,
    world_render::{CameraMode, OverworldGroundSlab},
};

/// Inner cutoff distance (`330 m`): once the resident city is within `330 m`, the distant proxy is `0.0` opacity
/// so it never double-draws behind the real Yellow Crane Pagoda (`ODY-V10`).
pub const HORIZON_PROXY_MIN_DIST_M: f32 = 330.0;
/// Outer edge (`440 m`) of the `440..330 m` proxy-to-resident-city crossfade band (inside the `450 m` pre-stream radius).
pub const HORIZON_PROXY_CROSSFADE_START_M: f32 = 440.0;
/// Far atmospheric horizon fade-out start (`5.8 km`).
pub const HORIZON_PROXY_FADE_OUT_START_M: f32 = 5_800.0;
/// Maximum draw distance (`6.4 km`, safely inside the `9.0 km` sky cloud dome).
pub const HORIZON_PROXY_MAX_DIST_M: f32 = 6_400.0;
/// Minimum required spire height above base elevation for `WuchangYellowCrane` (`R26`) skyline visibility.
#[allow(dead_code)]
pub const WUCHANG_YELLOW_CRANE_MIN_SPIRE_M: f32 = 26.0;

const UNDERGROUND_SKIRT_M: f32 = 4.5;
const WIND_RIBBON_SLOTS: u8 = 3;

/// Architectural silhouette family for each of the 18 outer Northern Song macro-cities (`R14–R31`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorizonLandmarkClass {
    /// Towering 5-tier upturned-eave Yellow Crane Grand Pagoda atop Snake Hill cliff bastion (`R26`).
    YellowCraneGrandPagoda,
    /// Multi-storey octagonal Song brick/porcelain pagoda or dragon-kiln spire (`R14`, `R18`, `R20`, `R25`).
    OctagonalBrickPagoda,
    /// Sacred alpine summit cloud-gate (`南天门`) & ridge temple (`R21`, `R22`, `R27`).
    SacredMountainGate,
    /// Crenellated frontier pass fortress bastion with rising wolf-smoke beacon (`R19`, `R23`, `R24`).
    FrontierFortressBeacon,
    /// Multi-storey cliffside grotto temple facade or towering bamboo salt-derrick spire (`R16`, `R17`, `R31`).
    GrottoCliffTemple,
    /// Elevated imperial canal/river watchtower & double-eave grand pavilion (`R15`, `R28`, `R29`, `R30`).
    ImperialHallAndTower,
}

/// Deterministic world-space placement & architectural dimensions for one distant horizon monument.
#[derive(Clone, Copy, Debug)]
pub struct HorizonLandmarkSpec {
    pub region: WorldRegionId,
    pub class: HorizonLandmarkClass,
    pub anchor_xz_m: Vec2,
    pub base_elev_m: f32,
    pub bluff_height_m: f32,
    pub spire_top_m: f32,
    pub has_signal_smoke: bool,
}

/// Tangent-bearing procedural mesh bundle for one distant skyline monument.
pub struct BuiltHorizonLandmarkMeshes {
    pub body_mesh: Mesh,
    pub roof_mesh: Mesh,
    pub glow_mesh: Mesh,
    pub smoke_mesh: Option<Mesh>,
    pub max_height_m: f32,
}

/// Active player-locked horizon destination (`天际引标`).
///
/// When `Some(region)`, `sync_horizon_landmarks` illuminates the vertical celadon-gold sky-spire above
/// `region` and animates 3 subtle `引路灵风` guiding wind-ribbon wisps ahead of the hero.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveHorizonBeaconTarget(pub Option<WorldRegionId>);

/// Component tagging each of the 18 outer macro-city distant skyline monument root entities.
#[derive(Component)]
pub struct HorizonLandmarkProxy {
    pub region: WorldRegionId,
    pub anchor_xz_m: Vec2,
    pub body_mat: Handle<StandardMaterial>,
    pub roof_mat: Handle<StandardMaterial>,
    pub glow_mat: Handle<StandardMaterial>,
    pub smoke_mat: Option<Handle<StandardMaterial>>,
    pub base_body_rgb: [f32; 3],
    pub base_roof_rgb: [f32; 3],
    pub base_glow_rgb: [f32; 3],
    pub base_glow_emissive: [f32; 3],
    pub last_opacity: f32,
}

/// Component tagging the 3D vertical celadon-gold horizon beacon spire (`天际引标`).
#[derive(Component)]
pub struct HorizonBeaconSpire;

/// Component tagging each diegetic guiding wind-ribbon wisp (`引路灵风`).
#[derive(Component)]
pub struct HorizonWindRibbonWisp {
    pub slot: u8,
}

/// Runtime state tracking lazy initialization & shared beacon materials.
#[derive(Resource, Default)]
pub struct HorizonLandmarksState {
    pub spawned: bool,
    pub spire_mat: Option<Handle<StandardMaterial>>,
    pub wisp_mat: Option<Handle<StandardMaterial>>,
}

type ProxyQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut HorizonLandmarkProxy, &'static mut Visibility),
    (Without<HorizonBeaconSpire>, Without<HorizonWindRibbonWisp>),
>;

type SpireQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (
        With<HorizonBeaconSpire>,
        Without<HorizonLandmarkProxy>,
        Without<HorizonWindRibbonWisp>,
    ),
>;

type WispQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static HorizonWindRibbonWisp,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (Without<HorizonLandmarkProxy>, Without<HorizonBeaconSpire>),
>;

/// Bundled ECS parameters allowing `distant_lod::sync_distant_lod` to drive all 18 skyline monuments
/// and the 3D Wuxia horizon beacon without modifying `main.rs` system registration signatures.
#[derive(SystemParam)]
pub struct HorizonLandmarkSyncParams<'w, 's> {
    pub materials: ResMut<'w, Assets<StandardMaterial>>,
    pub landmark_state: ResMut<'w, HorizonLandmarksState>,
    pub tex: Option<Res<'w, crate::textures::ProceduralTextures>>,
    pub beacon_target: Option<Res<'w, ActiveHorizonBeaconTarget>>,
    pub macro_streamer: Option<Res<'w, MacroRegionStreamer>>,
    pub proxy_q: ProxyQuery<'w, 's>,
    pub spire_q: SpireQuery<'w, 's>,
    pub wisp_q: WispQuery<'w, 's>,
}

#[inline]
fn smoothstep01(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Computes deterministic `[0.0, 1.0]` horizon proxy opacity at horizontal distance `dist_m`.
///
/// - `>= 6,400 m`: `0.0` (safely culled inside `9.0 km` sky dome).
/// - `5,800..6,400 m`: smooth atmospheric horizon fade-in (`0.0 -> 1.0`).
/// - `440..5,800 m`: `1.0` (solid opaque silhouette).
/// - `330..440 m` (when `city_resident == true`): strictly monotonic smoothstep crossfade (`1.0 -> 0.0`).
/// - `<= 330 m` (when `city_resident == true`): `0.0` (detailed resident city owns the view).
/// - If `city_resident == false` (e.g. before pre-stream finishes), keeps proxy visible (`1.0`) so
///   the monument never blinks out prematurely!
pub fn compute_horizon_proxy_opacity(dist_m: f32, city_resident: bool) -> f32 {
    if !dist_m.is_finite() || dist_m >= HORIZON_PROXY_MAX_DIST_M {
        return 0.0;
    }
    let far_fade = if dist_m > HORIZON_PROXY_FADE_OUT_START_M {
        let t = (HORIZON_PROXY_MAX_DIST_M - dist_m)
            / (HORIZON_PROXY_MAX_DIST_M - HORIZON_PROXY_FADE_OUT_START_M);
        smoothstep01(t)
    } else {
        1.0
    };
    let near_fade = if city_resident {
        if dist_m <= HORIZON_PROXY_MIN_DIST_M {
            0.0
        } else if dist_m < HORIZON_PROXY_CROSSFADE_START_M {
            let t = (dist_m - HORIZON_PROXY_MIN_DIST_M)
                / (HORIZON_PROXY_CROSSFADE_START_M - HORIZON_PROXY_MIN_DIST_M);
            smoothstep01(t)
        } else {
            1.0
        }
    } else {
        1.0
    };
    (far_fade * near_fade).clamp(0.0, 1.0)
}

fn classify_landmark(region: WorldRegionId) -> (HorizonLandmarkClass, f32, f32, bool) {
    match region {
        WorldRegionId::WuchangYellowCrane => (
            HorizonLandmarkClass::YellowCraneGrandPagoda,
            14.0,
            42.5,
            false,
        ),
        WorldRegionId::LinanWestLake => {
            (HorizonLandmarkClass::OctagonalBrickPagoda, 8.5, 34.5, false)
        }
        WorldRegionId::YangzhouCanal => {
            (HorizonLandmarkClass::OctagonalBrickPagoda, 4.5, 31.0, false)
        }
        WorldRegionId::GuangzhouFanfang => {
            (HorizonLandmarkClass::OctagonalBrickPagoda, 4.0, 34.0, false)
        }
        WorldRegionId::JingdezhenKiln => {
            (HorizonLandmarkClass::OctagonalBrickPagoda, 5.5, 30.5, true)
        }
        WorldRegionId::TaishanAscent => {
            (HorizonLandmarkClass::SacredMountainGate, 15.0, 41.0, false)
        }
        WorldRegionId::HengshanYuelu => {
            (HorizonLandmarkClass::SacredMountainGate, 11.0, 35.5, false)
        }
        WorldRegionId::LushanWhiteDeer => {
            (HorizonLandmarkClass::SacredMountainGate, 12.5, 37.0, false)
        }
        WorldRegionId::YanyunPass => (
            HorizonLandmarkClass::FrontierFortressBeacon,
            10.5,
            33.5,
            true,
        ),
        WorldRegionId::JianmenPass => (
            HorizonLandmarkClass::FrontierFortressBeacon,
            14.5,
            38.5,
            true,
        ),
        WorldRegionId::BaidiThreeGorges => (
            HorizonLandmarkClass::FrontierFortressBeacon,
            13.5,
            36.5,
            true,
        ),
        WorldRegionId::DunhuangMogao => {
            (HorizonLandmarkClass::GrottoCliffTemple, 12.0, 35.0, false)
        }
        WorldRegionId::LuoyangLongmen => {
            (HorizonLandmarkClass::GrottoCliffTemple, 10.5, 33.5, false)
        }
        WorldRegionId::ZigongSaltWell => {
            (HorizonLandmarkClass::GrottoCliffTemple, 6.0, 34.5, false)
        }
        WorldRegionId::ChengduBrocade => {
            (HorizonLandmarkClass::ImperialHallAndTower, 5.0, 30.0, false)
        }
        WorldRegionId::BianheCanalLock => {
            (HorizonLandmarkClass::ImperialHallAndTower, 4.5, 28.5, false)
        }
        WorldRegionId::CangzhouSaltGranary => {
            (HorizonLandmarkClass::ImperialHallAndTower, 5.0, 29.5, false)
        }
        WorldRegionId::LuzhouTeaPost => {
            (HorizonLandmarkClass::ImperialHallAndTower, 8.0, 31.0, false)
        }
        _ => (HorizonLandmarkClass::ImperialHallAndTower, 5.0, 28.0, false),
    }
}

/// Per-region XZ offset aligning the distant skyline proxy 1:1 with the real resident centerpiece pagoda.
fn landmark_anchor_offset_xz_m(region: WorldRegionId) -> Vec2 {
    match region {
        // Aligns 1:1 with `wave5a_render.rs` Yellow Crane Pagoda at `(cx - 11.5, cz - 28.5)` (`V5b`/`V2b`).
        WorldRegionId::WuchangYellowCrane => {
            let (dx, dz) = crate::wave5a_render::WUCHANG_YELLOW_CRANE_PAGODA_OFFSET_XZ_M;
            Vec2::new(dx, dz)
        }
        _ => Vec2::ZERO,
    }
}

/// Returns all `18/18` deterministic outer continent macro-city skyline monument specs (`R14–R31`),
/// anchored directly to `jianghu_world::EXPANSION_MACRO_DESCRIPTORS`.
pub fn all_18_horizon_landmark_specs() -> [HorizonLandmarkSpec; 18] {
    std::array::from_fn(|idx| {
        let desc = &EXPANSION_MACRO_DESCRIPTORS[idx];
        let region = desc
            .world_region
            .unwrap_or(WorldRegionId::WuchangYellowCrane);
        let (class, bluff_height_m, spire_top_m, has_signal_smoke) = classify_landmark(region);
        let offset = landmark_anchor_offset_xz_m(region);
        HorizonLandmarkSpec {
            region,
            class,
            anchor_xz_m: Vec2::new(
                desc.anchor_mm.0 as f32 / 1_000.0 + offset.x,
                desc.anchor_mm.1 as f32 / 1_000.0 + offset.y,
            ),
            base_elev_m: desc.base_elev_mm as f32 / 1_000.0,
            bluff_height_m,
            spire_top_m,
            has_signal_smoke,
        }
    })
}

/// Resolves the 3D world-space spire/beacon anchor for any of the `31/31` Northern Song regions (`R01–R31`).
pub fn resolve_beacon_target_world_pos(region: WorldRegionId) -> Vec3 {
    for spec in all_18_horizon_landmark_specs() {
        if spec.region == region {
            return Vec3::new(
                spec.anchor_xz_m.x,
                spec.base_elev_m + spec.spire_top_m,
                spec.anchor_xz_m.y,
            );
        }
    }
    for desc in &CORE_HUB_DESCRIPTORS {
        if desc.world_region == Some(region) {
            return Vec3::new(
                desc.anchor_mm.0 as f32 * 0.001,
                desc.base_elev_mm as f32 * 0.001 + 24.0,
                desc.anchor_mm.1 as f32 * 0.001,
            );
        }
    }
    Vec3::new(0.0, 24.0, 0.0)
}

fn palette_for_region(
    _region: WorldRegionId,
    class: HorizonLandmarkClass,
) -> ([f32; 3], [f32; 3], [f32; 3]) {
    match class {
        // Wuchang Yellow Crane Tower: warm Chu sandstone bluff & cinnabar galleries + golden-amber glazed eaves!
        HorizonLandmarkClass::YellowCraneGrandPagoda => {
            ([0.64, 0.34, 0.24], [0.82, 0.58, 0.20], [0.95, 0.72, 0.32])
        }
        HorizonLandmarkClass::OctagonalBrickPagoda => {
            ([0.58, 0.44, 0.34], [0.26, 0.34, 0.38], [0.92, 0.68, 0.34])
        }
        HorizonLandmarkClass::SacredMountainGate => {
            ([0.62, 0.58, 0.54], [0.24, 0.42, 0.40], [0.94, 0.74, 0.40])
        }
        HorizonLandmarkClass::FrontierFortressBeacon => {
            ([0.52, 0.49, 0.45], [0.32, 0.34, 0.37], [0.96, 0.56, 0.24])
        }
        HorizonLandmarkClass::GrottoCliffTemple => {
            ([0.68, 0.52, 0.38], [0.34, 0.40, 0.36], [0.94, 0.70, 0.36])
        }
        HorizonLandmarkClass::ImperialHallAndTower => {
            ([0.64, 0.40, 0.30], [0.28, 0.38, 0.42], [0.94, 0.72, 0.36])
        }
    }
}

#[derive(Default)]
struct LandmarkMeshBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
    max_y: f32,
}

impl LandmarkMeshBuilder {
    fn push_quad(&mut self, p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, uv_scale: f32) {
        let e1 = p1 - p0;
        let e2 = p3 - p0;
        let n = e1.cross(e2).normalize_or(Vec3::Y);
        for p in [p0, p1, p2, p3] {
            self.max_y = self.max_y.max(p.y);
        }
        let base = self.positions.len() as u32;
        let w = e1.length().max(0.25) * uv_scale;
        let h = e2.length().max(0.25) * uv_scale;
        self.positions
            .extend([p0.to_array(), p1.to_array(), p2.to_array(), p3.to_array()]);
        let na = n.to_array();
        self.normals.extend([na, na, na, na]);
        self.uvs.extend([[0.0, h], [w, h], [w, 0.0], [0.0, 0.0]]);
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn push_tri(&mut self, p0: Vec3, p1: Vec3, p2: Vec3, uv_scale: f32) {
        let e1 = p1 - p0;
        let e2 = p2 - p0;
        let n = e1.cross(e2).normalize_or(Vec3::Y);
        for p in [p0, p1, p2] {
            self.max_y = self.max_y.max(p.y);
        }
        let base = self.positions.len() as u32;
        let w = e1.length().max(0.25) * uv_scale;
        let h = e2.length().max(0.25) * uv_scale;
        self.positions
            .extend([p0.to_array(), p1.to_array(), p2.to_array()]);
        let na = n.to_array();
        self.normals.extend([na, na, na]);
        self.uvs.extend([[0.0, h], [w, h], [w * 0.5, 0.0]]);
        self.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    /// Adds a regular `sides`-gon frustum prism centered at `center_xz` spanning `y0..y1`,
    /// with optional top & bottom caps and per-axis ellipse scaling `aspect_xz`.
    #[allow(clippy::too_many_arguments)]
    fn push_prism(
        &mut self,
        sides: usize,
        center_xz: Vec2,
        y0: f32,
        y1: f32,
        r0: f32,
        r1: f32,
        aspect_xz: Vec2,
        yaw_offset: f32,
        cap_top: bool,
        cap_bottom: bool,
    ) {
        let n_sides = sides.max(3);
        let ring_pt = |i: usize, y: f32, r: f32| -> Vec3 {
            let ang = yaw_offset + (i as f32 / n_sides as f32) * TAU;
            Vec3::new(
                center_xz.x + ang.cos() * r * aspect_xz.x,
                y,
                center_xz.y + ang.sin() * r * aspect_xz.y,
            )
        };
        for i in 0..n_sides {
            let next = (i + 1) % n_sides;
            let b0 = ring_pt(i, y0, r0);
            let b1 = ring_pt(next, y0, r0);
            let t1 = ring_pt(next, y1, r1);
            let t0 = ring_pt(i, y1, r1);
            // Outward winding when sweeping counter-clockwise from above: (b0, t0, t1, b1)
            self.push_quad(b0, t0, t1, b1, 0.16);
        }
        if cap_top && r1 > 0.05 {
            let apex = Vec3::new(center_xz.x, y1, center_xz.y);
            for i in 0..n_sides {
                let next = (i + 1) % n_sides;
                let t0 = ring_pt(i, y1, r1);
                let t1 = ring_pt(next, y1, r1);
                self.push_tri(apex, t1, t0, 0.16);
            }
        }
        if cap_bottom && r0 > 0.05 {
            let nadir = Vec3::new(center_xz.x, y0, center_xz.y);
            for i in 0..n_sides {
                let next = (i + 1) % n_sides;
                let b0 = ring_pt(i, y0, r0);
                let b1 = ring_pt(next, y0, r0);
                self.push_tri(nadir, b0, b1, 0.16);
            }
        }
    }

    /// Adds a concave two-stage *Yingzao Fashi* upturned flying-eave (*feiyan* 飞檐) Song roof skirt
    /// reading crisply as traditional Chinese silhouette architecture from `0.3..6.0 km`!
    #[allow(clippy::too_many_arguments)]
    fn push_upturned_eave_roof(
        &mut self,
        sides: usize,
        center_xz: Vec2,
        eave_y: f32,
        eave_r: f32,
        crown_r: f32,
        roof_h: f32,
        aspect_xz: Vec2,
        yaw_offset: f32,
    ) {
        let mid_y = eave_y + roof_h * 0.36;
        let mid_r = eave_r * 0.72 + crown_r * 0.28;
        // Slight flying-eave upturn lip at outer drip edge + dark under-eave soffit cap
        self.push_prism(
            sides, center_xz, eave_y, mid_y, eave_r, mid_r, aspect_xz, yaw_offset, false, true,
        );
        self.push_prism(
            sides,
            center_xz,
            mid_y,
            eave_y + roof_h,
            mid_r,
            crown_r.max(0.12),
            aspect_xz,
            yaw_offset,
            true,
            false,
        );
    }

    fn finish(self) -> (Mesh, f32) {
        let max_y = self.max_y;
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_indices(Indices::U32(self.indices));
        (with_tangents(mesh), max_y)
    }
}

/// Builds the complete multi-material Northern Song skyline silhouette meshes for `spec`.
///
/// Every returned mesh has finite vertex positions, unit normals, UVs, indices, and
/// MikkTSpace vertex tangents (`Mesh::ATTRIBUTE_TANGENT`).
pub fn build_horizon_landmark_meshes(spec: &HorizonLandmarkSpec) -> BuiltHorizonLandmarkMeshes {
    let mut body = LandmarkMeshBuilder::default();
    let mut roof = LandmarkMeshBuilder::default();
    let mut glow = LandmarkMeshBuilder::default();

    let bluff_h = spec.bluff_height_m;
    let tower_span = (spec.spire_top_m - bluff_h).max(16.0);
    let sq_yaw = PI * 0.25;
    let oct_yaw = PI * 0.125;

    match spec.class {
        HorizonLandmarkClass::YellowCraneGrandPagoda => {
            // 1. Battered Sheshan (`蛇山矶头`) stone cliff bastion + Yangtze terrace plinth
            body.push_prism(
                8,
                Vec2::ZERO,
                -UNDERGROUND_SKIRT_M,
                bluff_h * 0.65,
                21.0,
                16.2,
                Vec2::new(1.15, 0.95),
                oct_yaw,
                true,
                false,
            );
            body.push_prism(
                8,
                Vec2::ZERO,
                bluff_h * 0.65,
                bluff_h,
                15.0,
                12.4,
                Vec2::ONE,
                oct_yaw,
                true,
                false,
            );
            // 2. Five-tier stepped Yellow Crane Grand Pagoda with wide upturned golden flying eaves
            let spire_h = 5.4;
            let tiers = 5usize;
            let tier_total = (tower_span - spire_h).max(18.0);
            let tier_h = tier_total / tiers as f32;
            for t in 0..tiers {
                let frac = t as f32 / tiers as f32;
                let y0 = bluff_h + t as f32 * tier_h;
                let wall_top = y0 + tier_h * 0.66;
                let wall_r = 9.4 * (1.0 - frac * 0.50);
                body.push_prism(
                    8,
                    Vec2::ZERO,
                    y0,
                    wall_top,
                    wall_r,
                    wall_r * 0.95,
                    Vec2::ONE,
                    oct_yaw,
                    false,
                    false,
                );
                // Warm amber lantern gallery band under each flying eave
                glow.push_prism(
                    8,
                    Vec2::ZERO,
                    y0 + tier_h * 0.22,
                    wall_top - 0.15,
                    wall_r * 1.015,
                    wall_r * 0.985,
                    Vec2::ONE,
                    oct_yaw,
                    false,
                    false,
                );
                let eave_r = wall_r * 1.56;
                let crown_r = if t + 1 == tiers { 0.85 } else { wall_r * 0.82 };
                roof.push_upturned_eave_roof(
                    8,
                    Vec2::ZERO,
                    wall_top - 0.18,
                    eave_r,
                    crown_r,
                    tier_h * 0.48,
                    Vec2::ONE,
                    oct_yaw,
                );
            }
            // 3. Tall golden gourd *baoding* finial spire (`宝顶刹杆`) reaching `spec.spire_top_m` (`>= 42.5 m`)
            let finial_base = bluff_h + tier_total;
            roof.push_prism(
                8,
                Vec2::ZERO,
                finial_base - 0.3,
                spec.spire_top_m,
                1.05,
                0.16,
                Vec2::ONE,
                oct_yaw,
                true,
                false,
            );
            glow.push_prism(
                8,
                Vec2::ZERO,
                spec.spire_top_m - 2.6,
                spec.spire_top_m - 0.7,
                0.68,
                0.36,
                Vec2::ONE,
                oct_yaw,
                true,
                true,
            );
        }
        HorizonLandmarkClass::OctagonalBrickPagoda => {
            body.push_prism(
                8,
                Vec2::ZERO,
                -UNDERGROUND_SKIRT_M,
                bluff_h,
                14.5,
                11.0,
                Vec2::ONE,
                oct_yaw,
                true,
                false,
            );
            let spire_h = 4.6;
            let tiers = 7usize;
            let tier_total = (tower_span - spire_h).max(16.0);
            let tier_h = tier_total / tiers as f32;
            for t in 0..tiers {
                let frac = t as f32 / tiers as f32;
                let y0 = bluff_h + t as f32 * tier_h;
                let wall_top = y0 + tier_h * 0.68;
                let wall_r = 6.6 * (1.0 - frac * 0.52);
                body.push_prism(
                    8,
                    Vec2::ZERO,
                    y0,
                    wall_top,
                    wall_r,
                    wall_r * 0.96,
                    Vec2::ONE,
                    oct_yaw,
                    false,
                    false,
                );
                if t % 2 == 0 || t + 1 == tiers {
                    glow.push_prism(
                        8,
                        Vec2::ZERO,
                        y0 + tier_h * 0.24,
                        wall_top - 0.12,
                        wall_r * 1.02,
                        wall_r * 0.99,
                        Vec2::ONE,
                        oct_yaw,
                        false,
                        false,
                    );
                }
                roof.push_upturned_eave_roof(
                    8,
                    Vec2::ZERO,
                    wall_top - 0.12,
                    wall_r * 1.38,
                    if t + 1 == tiers { 0.65 } else { wall_r * 0.84 },
                    tier_h * 0.42,
                    Vec2::ONE,
                    oct_yaw,
                );
            }
            roof.push_prism(
                8,
                Vec2::ZERO,
                bluff_h + tier_total - 0.2,
                spec.spire_top_m,
                0.78,
                0.14,
                Vec2::ONE,
                oct_yaw,
                true,
                false,
            );
        }
        HorizonLandmarkClass::SacredMountainGate => {
            // Craggy sacred mountain stone terrace + twin cloud-gate towers (`南天门`) + summit hall spire
            body.push_prism(
                8,
                Vec2::ZERO,
                -UNDERGROUND_SKIRT_M,
                bluff_h,
                20.0,
                14.5,
                Vec2::new(1.25, 0.88),
                oct_yaw,
                true,
                false,
            );
            for sx in [-6.8_f32, 6.8_f32] {
                body.push_prism(
                    4,
                    Vec2::new(sx, 0.0),
                    bluff_h,
                    bluff_h + tower_span * 0.52,
                    4.4,
                    3.8,
                    Vec2::ONE,
                    sq_yaw,
                    true,
                    false,
                );
                roof.push_upturned_eave_roof(
                    4,
                    Vec2::new(sx, 0.0),
                    bluff_h + tower_span * 0.50,
                    6.2,
                    1.2,
                    3.2,
                    Vec2::ONE,
                    sq_yaw,
                );
            }
            // Central elevated summit palace & spire rising between the twin gate pylons
            let hall_y0 = bluff_h + tower_span * 0.34;
            let hall_y1 = bluff_h + tower_span * 0.78;
            body.push_prism(
                4,
                Vec2::ZERO,
                bluff_h,
                hall_y1,
                6.8,
                5.4,
                Vec2::new(1.18, 0.92),
                sq_yaw,
                false,
                false,
            );
            glow.push_prism(
                4,
                Vec2::ZERO,
                hall_y0 + 1.2,
                hall_y1 - 0.5,
                5.8,
                5.55,
                Vec2::new(1.18, 0.92),
                sq_yaw,
                false,
                false,
            );
            roof.push_upturned_eave_roof(
                4,
                Vec2::ZERO,
                hall_y1 - 0.25,
                9.2,
                1.1,
                (spec.spire_top_m - hall_y1 - 2.4).max(3.2),
                Vec2::new(1.16, 0.94),
                sq_yaw,
            );
            roof.push_prism(
                8,
                Vec2::ZERO,
                spec.spire_top_m - 3.0,
                spec.spire_top_m,
                0.85,
                0.15,
                Vec2::ONE,
                oct_yaw,
                true,
                false,
            );
        }
        HorizonLandmarkClass::FrontierFortressBeacon => {
            // Battered stone pass rampart + flanking gate bastions + tall signal-fire watchtower
            body.push_prism(
                4,
                Vec2::ZERO,
                -UNDERGROUND_SKIRT_M,
                bluff_h,
                22.0,
                18.0,
                Vec2::new(1.35, 0.72),
                sq_yaw,
                true,
                false,
            );
            for sx in [-9.5_f32, 9.5_f32] {
                body.push_prism(
                    4,
                    Vec2::new(sx, 0.0),
                    bluff_h,
                    bluff_h + tower_span * 0.48,
                    5.2,
                    4.4,
                    Vec2::ONE,
                    sq_yaw,
                    true,
                    false,
                );
            }
            let keep_top = bluff_h + tower_span * 0.78;
            body.push_prism(
                4,
                Vec2::ZERO,
                bluff_h,
                keep_top,
                7.2,
                5.4,
                Vec2::ONE,
                sq_yaw,
                false,
                false,
            );
            glow.push_prism(
                4,
                Vec2::ZERO,
                keep_top - 3.2,
                keep_top - 0.4,
                5.7,
                5.55,
                Vec2::ONE,
                sq_yaw,
                false,
                false,
            );
            roof.push_upturned_eave_roof(
                4,
                Vec2::ZERO,
                keep_top - 0.2,
                8.6,
                1.2,
                (spec.spire_top_m - keep_top).max(3.5),
                Vec2::ONE,
                sq_yaw,
            );
        }
        HorizonLandmarkClass::GrottoCliffTemple => {
            // Steep cliff-face buttress + multi-storey overhanging cliff temple / salt-derrick spire
            body.push_prism(
                8,
                Vec2::ZERO,
                -UNDERGROUND_SKIRT_M,
                bluff_h + tower_span * 0.45,
                17.5,
                11.8,
                Vec2::new(1.22, 0.84),
                oct_yaw,
                true,
                false,
            );
            let tiers = 4usize;
            let tier_span = (tower_span - 3.8).max(14.0);
            let tier_h = tier_span / tiers as f32;
            for t in 0..tiers {
                let frac = t as f32 / tiers as f32;
                let y0 = bluff_h + t as f32 * tier_h;
                let y1 = y0 + tier_h * 0.68;
                let r = 8.0 * (1.0 - frac * 0.48);
                body.push_prism(
                    4,
                    Vec2::new(0.0, 2.2),
                    y0,
                    y1,
                    r,
                    r * 0.92,
                    Vec2::new(1.15, 0.85),
                    sq_yaw,
                    false,
                    false,
                );
                glow.push_prism(
                    4,
                    Vec2::new(0.0, 2.2),
                    y0 + tier_h * 0.22,
                    y1 - 0.15,
                    r * 1.02,
                    r * 0.95,
                    Vec2::new(1.15, 0.85),
                    sq_yaw,
                    false,
                    false,
                );
                roof.push_upturned_eave_roof(
                    4,
                    Vec2::new(0.0, 2.2),
                    y1 - 0.15,
                    r * 1.42,
                    r * 0.70,
                    tier_h * 0.42,
                    Vec2::new(1.15, 0.85),
                    sq_yaw,
                );
            }
            roof.push_prism(
                8,
                Vec2::new(0.0, 2.2),
                bluff_h + tier_span - 0.2,
                spec.spire_top_m,
                0.95,
                0.15,
                Vec2::ONE,
                oct_yaw,
                true,
                false,
            );
        }
        HorizonLandmarkClass::ImperialHallAndTower => {
            // Double-terrace stone quay/plinth + 3-storey imperial double-eave grand pavilion tower
            body.push_prism(
                4,
                Vec2::ZERO,
                -UNDERGROUND_SKIRT_M,
                bluff_h,
                16.5,
                13.8,
                Vec2::new(1.22, 0.94),
                sq_yaw,
                true,
                false,
            );
            let tiers = 3usize;
            let tier_span = (tower_span - 3.6).max(13.5);
            let tier_h = tier_span / tiers as f32;
            for t in 0..tiers {
                let frac = t as f32 / tiers as f32;
                let y0 = bluff_h + t as f32 * tier_h;
                let y1 = y0 + tier_h * 0.65;
                let r = 8.8 * (1.0 - frac * 0.36);
                body.push_prism(
                    4,
                    Vec2::ZERO,
                    y0,
                    y1,
                    r,
                    r * 0.95,
                    Vec2::new(1.16, 0.92),
                    sq_yaw,
                    false,
                    false,
                );
                glow.push_prism(
                    4,
                    Vec2::ZERO,
                    y0 + tier_h * 0.24,
                    y1 - 0.14,
                    r * 1.015,
                    r * 0.97,
                    Vec2::new(1.16, 0.92),
                    sq_yaw,
                    false,
                    false,
                );
                roof.push_upturned_eave_roof(
                    4,
                    Vec2::ZERO,
                    y1 - 0.15,
                    r * 1.46,
                    if t + 1 == tiers { 0.95 } else { r * 0.80 },
                    tier_h * 0.46,
                    Vec2::new(1.16, 0.92),
                    sq_yaw,
                );
            }
            roof.push_prism(
                8,
                Vec2::ZERO,
                bluff_h + tier_span - 0.2,
                spec.spire_top_m,
                0.85,
                0.16,
                Vec2::ONE,
                oct_yaw,
                true,
                false,
            );
        }
    }

    let smoke_mesh = if spec.has_signal_smoke {
        let mut smoke = LandmarkMeshBuilder::default();
        let y_start = spec.spire_top_m - 1.5;
        for seg in 0..4usize {
            let f0 = seg as f32 * 0.25;
            let f1 = (seg + 1) as f32 * 0.25;
            let c0 = Vec2::new(f0 * f0 * 5.2, f0 * 3.1);
            let c1 = Vec2::new(f1 * f1 * 5.2, f1 * 3.1);
            let y0 = y_start + f0 * 24.0;
            let y1 = y_start + f1 * 24.0;
            let r0 = 0.85 + f0 * 3.4;
            let r1 = 0.85 + f1 * 3.4;
            for i in 0..6usize {
                let next = (i + 1) % 6;
                let a0 = (i as f32 / 6.0) * TAU;
                let a1 = (next as f32 / 6.0) * TAU;
                let b0 = Vec3::new(c0.x + a0.cos() * r0, y0, c0.y + a0.sin() * r0);
                let b1 = Vec3::new(c0.x + a1.cos() * r0, y0, c0.y + a1.sin() * r0);
                let t1 = Vec3::new(c1.x + a1.cos() * r1, y1, c1.y + a1.sin() * r1);
                let t0 = Vec3::new(c1.x + a0.cos() * r1, y1, c1.y + a0.sin() * r1);
                smoke.push_quad(b0, t0, t1, b1, 0.12);
            }
        }
        Some(smoke.finish().0)
    } else {
        None
    };

    let (body_mesh, body_max) = body.finish();
    let (roof_mesh, roof_max) = roof.finish();
    let (glow_mesh, glow_max) = glow.finish();
    let max_height_m = body_max.max(roof_max).max(glow_max);

    BuiltHorizonLandmarkMeshes {
        body_mesh,
        roof_mesh,
        glow_mesh,
        smoke_mesh,
        max_height_m,
    }
}

/// Builds the 3D vertical celadon-gold sky-spire mesh (`天际引标`, `180 m` tall tapered octagonal beam)
/// with smooth per-vertex vertical opacity taper (`0.0` at base & summit, subtle mist core `16..52 m`, `ODY-V17`).
pub fn build_beacon_spire_mesh() -> Mesh {
    const SIDES: usize = 8;
    const RINGS: usize = 10;
    const HEIGHT_M: f32 = 180.0;

    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(SIDES * RINGS * 4);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(SIDES * RINGS * 4);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(SIDES * RINGS * 4);
    let mut colors: Vec<[f32; 4]> = Vec::with_capacity(SIDES * RINGS * 4);
    let mut indices: Vec<u32> = Vec::with_capacity(SIDES * RINGS * 6);

    let ring_alpha = |t: f32| -> f32 {
        let fade_in = smoothstep01(t / 0.09);
        let fade_out = (1.0 - smoothstep01((t - 0.16) / 0.84)).powf(1.35);
        (fade_in * fade_out).clamp(0.0, 1.0)
    };
    let ring_radius = |t: f32| -> f32 { 1.45 * (1.0 - t) + 0.18 * t };

    for seg in 0..RINGS {
        let t0 = seg as f32 / RINGS as f32;
        let t1 = (seg + 1) as f32 / RINGS as f32;
        let y0 = t0 * HEIGHT_M;
        let y1 = t1 * HEIGHT_M;
        let r0 = ring_radius(t0);
        let r1 = ring_radius(t1);
        let a0 = ring_alpha(t0);
        let a1 = ring_alpha(t1);
        let c0 = [0.76, 0.96, 0.88, a0];
        let c1 = [0.76, 0.96, 0.88, a1];

        for i in 0..SIDES {
            let next = (i + 1) % SIDES;
            let ang0 = (i as f32 / SIDES as f32) * TAU;
            let ang1 = (next as f32 / SIDES as f32) * TAU;
            let b0 = Vec3::new(ang0.cos() * r0, y0, ang0.sin() * r0);
            let b1 = Vec3::new(ang1.cos() * r0, y0, ang1.sin() * r0);
            let tp1 = Vec3::new(ang1.cos() * r1, y1, ang1.sin() * r1);
            let tp0 = Vec3::new(ang0.cos() * r1, y1, ang0.sin() * r1);
            let n = (tp0 - b0).cross(b1 - b0).normalize_or(Vec3::X).to_array();
            let base = positions.len() as u32;
            positions.extend([b0.to_array(), tp0.to_array(), tp1.to_array(), b1.to_array()]);
            normals.extend([n, n, n, n]);
            uvs.extend([[0.0, t0], [0.0, t1], [1.0, t1], [1.0, t0]]);
            colors.extend([c0, c1, c1, c0]);
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    with_tangents(mesh)
}

/// Builds a sinuous 3D silk-like guiding wind-ribbon wisp mesh (`引路灵风`, `3.2 m` along `-Z -> +Z`).
pub fn build_wind_ribbon_wisp_mesh() -> Mesh {
    let mut b = LandmarkMeshBuilder::default();
    const SEGS: usize = 8;
    for i in 0..SEGS {
        let t0 = i as f32 / SEGS as f32;
        let t1 = (i + 1) as f32 / SEGS as f32;
        let sample = |t: f32| -> (Vec3, f32) {
            let z = (t - 0.5) * 3.2;
            let x = (t * TAU).sin() * 0.22;
            let y = (t * PI).sin() * 0.14;
            let half_w = (0.04 + (t * PI).sin() * 0.11).max(0.025);
            (Vec3::new(x, y, z), half_w)
        };
        let (c0, w0) = sample(t0);
        let (c1, w1) = sample(t1);
        // Horizontal ribbon face + vertical crossed fin so the wisp is legible from any camera pitch!
        b.push_quad(
            c0 + Vec3::X * -w0,
            c1 + Vec3::X * -w1,
            c1 + Vec3::X * w1,
            c0 + Vec3::X * w0,
            0.5,
        );
        b.push_quad(
            c0 + Vec3::Y * -w0 * 0.75,
            c1 + Vec3::Y * -w1 * 0.75,
            c1 + Vec3::Y * w1 * 0.75,
            c0 + Vec3::Y * w0 * 0.75,
            0.5,
        );
    }
    b.finish().0
}

fn spawn_all_horizon_landmarks_once(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: Option<&crate::textures::ProceduralTextures>,
    state: &mut HorizonLandmarksState,
) {
    let specs = all_18_horizon_landmark_specs();
    let mut peak_spire_m = 0.0_f32;
    for spec in &specs {
        let built = build_horizon_landmark_meshes(spec);
        peak_spire_m = peak_spire_m.max(built.max_height_m);
        let (body_rgb, roof_rgb, glow_rgb) = palette_for_region(spec.region, spec.class);
        let glow_emissive = [glow_rgb[0] * 1.45, glow_rgb[1] * 1.15, glow_rgb[2] * 0.65];

        // Wave-11 (`RC-1`): Bind scanned Song masonry & glazed tile PBR maps when live textures
        // are available so all 18 skyline monuments carry realistic surface texture instead of flat clay.
        let body_mat = materials.add(StandardMaterial {
            base_color: Color::srgba(body_rgb[0], body_rgb[1], body_rgb[2], 1.0),
            base_color_texture: tex.map(|t| t.cinema_ashlar_wall.diffuse.clone()),
            normal_map_texture: tex.map(|t| t.cinema_ashlar_wall.normal.clone()),
            metallic_roughness_texture: tex.map(|t| t.cinema_ashlar_wall.arm.clone()),
            perceptual_roughness: 0.84,
            reflectance: 0.26,
            ..default()
        });
        let roof_mat = materials.add(StandardMaterial {
            base_color: Color::srgba(roof_rgb[0], roof_rgb[1], roof_rgb[2], 1.0),
            base_color_texture: tex.map(|t| t.kawara_tile.diffuse.clone()),
            normal_map_texture: tex.map(|t| t.kawara_tile.normal.clone()),
            metallic_roughness_texture: tex.map(|t| t.kawara_tile.arm.clone()),
            perceptual_roughness: 0.56,
            reflectance: 0.44,
            ..default()
        });
        let glow_mat = materials.add(StandardMaterial {
            base_color: Color::srgba(glow_rgb[0], glow_rgb[1], glow_rgb[2], 1.0),
            base_color_texture: tex.map(|t| t.lantern_paper.clone()),
            emissive: LinearRgba::new(glow_emissive[0], glow_emissive[1], glow_emissive[2], 1.0),
            perceptual_roughness: 0.36,
            ..default()
        });
        let smoke_mat = built.smoke_mesh.as_ref().map(|_| {
            materials.add(StandardMaterial {
                base_color: Color::srgba(0.66, 0.68, 0.70, 0.30),
                base_color_texture: tex.map(|t| t.vfx_smoke_wisp.clone()),
                perceptual_roughness: 0.96,
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                cull_mode: None,
                double_sided: true,
                ..default()
            })
        });

        let body_mesh_h = meshes.add(with_tangents(built.body_mesh));
        let roof_mesh_h = meshes.add(with_tangents(built.roof_mesh));
        let glow_mesh_h = meshes.add(built.glow_mesh);
        let smoke_pair = built
            .smoke_mesh
            .zip(smoke_mat.clone())
            .map(|(m, mat)| (meshes.add(m), mat));

        commands
            .spawn((
                OverworldGroundSlab,
                HorizonLandmarkProxy {
                    region: spec.region,
                    anchor_xz_m: spec.anchor_xz_m,
                    body_mat: body_mat.clone(),
                    roof_mat: roof_mat.clone(),
                    glow_mat: glow_mat.clone(),
                    smoke_mat,
                    base_body_rgb: body_rgb,
                    base_roof_rgb: roof_rgb,
                    base_glow_rgb: glow_rgb,
                    base_glow_emissive: glow_emissive,
                    last_opacity: 1.0,
                },
                Transform::from_xyz(spec.anchor_xz_m.x, spec.base_elev_m, spec.anchor_xz_m.y),
                Visibility::Visible,
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(body_mesh_h),
                    MeshMaterial3d(body_mat),
                    Transform::IDENTITY,
                    NotShadowCaster,
                ));
                parent.spawn((
                    Mesh3d(roof_mesh_h),
                    MeshMaterial3d(roof_mat),
                    Transform::IDENTITY,
                    NotShadowCaster,
                ));
                parent.spawn((
                    Mesh3d(glow_mesh_h),
                    MeshMaterial3d(glow_mat),
                    Transform::IDENTITY,
                    NotShadowCaster,
                    NotShadowReceiver,
                ));
                if let Some((sm_mesh, sm_mat)) = smoke_pair {
                    parent.spawn((
                        Mesh3d(sm_mesh),
                        MeshMaterial3d(sm_mat),
                        Transform::IDENTITY,
                        NotShadowCaster,
                        NotShadowReceiver,
                    ));
                }
            });
    }

    // Spawn 3D Wuxia Horizon Beacon Spire (`天际引标`) + 3 Guiding Wind-Ribbon Wisps (`引路灵风`)
    let spire_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.66, 0.90, 0.80, 0.16),
        emissive: LinearRgba::new(0.42, 0.82, 0.64, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let wisp_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.74, 0.95, 0.86, 0.42),
        emissive: LinearRgba::new(0.55, 1.08, 0.84, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let spire_mesh_h = meshes.add(build_beacon_spire_mesh());
    let wisp_mesh_h = meshes.add(build_wind_ribbon_wisp_mesh());

    commands.spawn((
        OverworldGroundSlab,
        HorizonBeaconSpire,
        Mesh3d(spire_mesh_h),
        MeshMaterial3d(spire_mat.clone()),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Visibility::Hidden,
        NotShadowCaster,
        NotShadowReceiver,
    ));

    for slot in 0..WIND_RIBBON_SLOTS {
        commands.spawn((
            OverworldGroundSlab,
            HorizonWindRibbonWisp { slot },
            Mesh3d(wisp_mesh_h.clone()),
            MeshMaterial3d(wisp_mat.clone()),
            Transform::from_xyz(0.0, 0.0, 0.0),
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }

    state.spire_mat = Some(spire_mat);
    state.wisp_mat = Some(wisp_mat);
    state.spawned = true;
    println!(
        "[jianghu_horizon] spawned 18/18 Song skyline monuments (0.33..6.40 km, peak_spire={peak_spire_m:.1}m, 440->330m zero-pop crossfade) + 3D Wuxia horizon beacon"
    );
}

/// Immediately hides all skyline proxies and 3D beacon visuals while inside subterranean PCG tombs.
pub fn hide_horizon_landmarks_subterranean(params: &mut HorizonLandmarkSyncParams<'_, '_>) {
    for (_, mut vis) in &mut params.proxy_q {
        *vis = Visibility::Hidden;
    }
    for (_, mut vis) in &mut params.spire_q {
        *vis = Visibility::Hidden;
    }
    for (_, _, mut vis) in &mut params.wisp_q {
        *vis = Visibility::Hidden;
    }
}

/// Synchronizes all 18 distant Northern Song skyline monument silhouettes (`420..300 m` crossfade)
/// and updates the 3D Wuxia Horizon Beacon (`天际引标 / 引路灵风`) every overworld frame.
pub fn sync_horizon_landmarks(
    commands: &mut Commands,
    sim: &SimWorld,
    _cam_mode: CameraMode,
    meshes: &mut Assets<Mesh>,
    params: &mut HorizonLandmarkSyncParams<'_, '_>,
) {
    if !params.landmark_state.spawned {
        spawn_all_horizon_landmarks_once(
            commands,
            meshes,
            &mut params.materials,
            params.tex.as_deref(),
            &mut params.landmark_state,
        );
        return;
    }

    let px_m = sim.player.x_mm as f32 * 0.001;
    let pz_m = sim.player.z_mm as f32 * 0.001;
    let player_xz = Vec2::new(px_m, pz_m);

    // 1. Update distance crossfade (`420..300 m`) across all 18 skyline monuments
    for (mut proxy, mut vis) in &mut params.proxy_q {
        let dist_m = player_xz.distance(proxy.anchor_xz_m);
        let city_resident = params
            .macro_streamer
            .as_ref()
            .is_some_and(|s| s.lru.is_resident(proxy.region));
        let opacity = compute_horizon_proxy_opacity(dist_m, city_resident);

        if opacity <= 0.002 {
            *vis = Visibility::Hidden;
            proxy.last_opacity = 0.0;
            continue;
        }
        *vis = Visibility::Visible;

        if (opacity - proxy.last_opacity).abs() > 0.003 {
            let opaque = opacity >= 0.997;
            let mode = if opaque {
                AlphaMode::Opaque
            } else {
                AlphaMode::Blend
            };
            let a = if opaque { 1.0 } else { opacity };
            if let Some(mut m) = params.materials.get_mut(&proxy.body_mat) {
                let c = proxy.base_body_rgb;
                m.base_color = Color::srgba(c[0], c[1], c[2], a);
                m.alpha_mode = mode;
            }
            if let Some(mut m) = params.materials.get_mut(&proxy.roof_mat) {
                let c = proxy.base_roof_rgb;
                m.base_color = Color::srgba(c[0], c[1], c[2], a);
                m.alpha_mode = mode;
            }
            if let Some(mut m) = params.materials.get_mut(&proxy.glow_mat) {
                let c = proxy.base_glow_rgb;
                let em = proxy.base_glow_emissive;
                m.base_color = Color::srgba(c[0], c[1], c[2], a);
                m.emissive = LinearRgba::new(em[0] * a, em[1] * a, em[2] * a, 1.0);
                m.alpha_mode = mode;
            }
            if let Some(ref sm_h) = proxy.smoke_mat
                && let Some(mut m) = params.materials.get_mut(sm_h)
            {
                m.base_color = Color::srgba(0.66, 0.68, 0.70, 0.32 * a);
            }
            proxy.last_opacity = a;
        }
    }

    // 2. Update 3D Wuxia Horizon Beacon Spire (`天际引标`) & Guiding Wind-Ribbon Wisps (`引路灵风`)
    let locked_target = params.beacon_target.as_ref().and_then(|t| t.0);
    let Some(target_reg) = locked_target else {
        for (_, mut vis) in &mut params.spire_q {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis) in &mut params.wisp_q {
            *vis = Visibility::Hidden;
        }
        return;
    };

    let target_pos = resolve_beacon_target_world_pos(target_reg);
    let to_target_xz = Vec2::new(target_pos.x - px_m, target_pos.z - pz_m);
    let dist_m = to_target_xz.length();
    let dir_xz = if dist_m > 0.01 {
        to_target_xz / dist_m
    } else {
        Vec2::Y
    };
    let pulse = 0.88 + 0.12 * (sim.tick as f32 * 0.07).sin();

    // Attenuate sky-spire gently when arriving (`180..60 m`) so close street play stays crisp (`ODY-V17`).
    let spire_alpha = (smoothstep01((dist_m - 60.0) / 120.0) * 0.18 * pulse).clamp(0.0, 0.22);
    if let Some(ref spire_h) = params.landmark_state.spire_mat
        && let Some(mut m) = params.materials.get_mut(spire_h)
    {
        m.base_color = Color::srgba(0.66, 0.90, 0.80, spire_alpha);
    }

    for (mut tf, mut vis) in &mut params.spire_q {
        if spire_alpha <= 0.005 {
            *vis = Visibility::Hidden;
        } else {
            *vis = Visibility::Visible;
            tf.translation = Vec3::new(target_pos.x, target_pos.y - 2.0, target_pos.z);
            tf.rotation = Quat::from_rotation_y((sim.tick as f32 * 0.008) % TAU);
        }
    }

    // Guiding wind-ribbon wisps (`引路灵风`): flow forward 7..21 m ahead of the hero outdoors!
    let show_wisps = !sim.player.is_indoors && dist_m > 38.0;
    let yaw = dir_xz.x.atan2(dir_xz.y);
    let lateral = Vec2::new(-dir_xz.y, dir_xz.x);
    for (wisp, mut tf, mut vis) in &mut params.wisp_q {
        if !show_wisps {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let phase = ((sim.tick as f32 * 0.018)
            + f32::from(wisp.slot) / f32::from(WIND_RIBBON_SLOTS))
        .fract();
        let ahead_m = 6.5 + phase * 15.5;
        let sway_m = ((sim.tick as f32 * 0.05) + f32::from(wisp.slot) * 2.1).sin() * 1.15;
        let wx = px_m + dir_xz.x * ahead_m + lateral.x * sway_m;
        let wz = pz_m + dir_xz.y * ahead_m + lateral.y * sway_m;
        let ground_y = sample_continent_ground_height_m(sim.atlas.seed, wx, wz);
        let hover_y = ground_y + 1.25 + (phase * PI).sin() * 0.55;
        let scale_env = (phase * PI).sin().clamp(0.25, 1.0);
        tf.translation = Vec3::new(wx, hover_y, wz);
        tf.rotation = Quat::from_rotation_y(yaw);
        tf.scale = Vec3::new(1.0, 1.0, scale_env);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn assert_mesh_valid_with_tangents(mesh: &Mesh, label: &str) -> (f32, f32) {
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("{label}: missing Float32x3 ATTRIBUTE_POSITION");
        };
        assert!(!positions.is_empty(), "{label}: empty vertex positions");

        let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("{label}: missing Float32x3 ATTRIBUTE_NORMAL");
        };
        assert_eq!(
            normals.len(),
            positions.len(),
            "{label}: normal len mismatch"
        );

        let Some(VertexAttributeValues::Float32x4(tangents)) =
            mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
        else {
            panic!("{label}: missing Float32x4 ATTRIBUTE_TANGENT");
        };
        assert_eq!(
            tangents.len(),
            positions.len(),
            "{label}: tangent len mismatch"
        );

        let Some(indices) = mesh.indices() else {
            panic!("{label}: missing triangle indices");
        };
        assert!(
            indices.len() >= 12 && indices.len() % 3 == 0,
            "{label}: invalid index count {}",
            indices.len()
        );

        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for (i, p) in positions.iter().enumerate() {
            assert!(
                p[0].is_finite() && p[1].is_finite() && p[2].is_finite(),
                "{label}: non-finite position at {i}: {p:?}"
            );
            min_y = min_y.min(p[1]);
            max_y = max_y.max(p[1]);
            let n = Vec3::from_array(normals[i]);
            let n_len = n.length();
            assert!(
                n_len.is_finite() && (0.95..=1.05).contains(&n_len),
                "{label}: non-unit normal at {i}: {n:?} (len={n_len})"
            );
            let t = tangents[i];
            assert!(
                t[0].is_finite() && t[1].is_finite() && t[2].is_finite() && t[3].is_finite(),
                "{label}: non-finite tangent at {i}: {t:?}"
            );
        }
        (min_y, max_y)
    }

    #[test]
    fn b1_all_18_horizon_landmarks_build_valid_tangent_meshes_and_wuchang_exceeds_26m() {
        const {
            assert!(WUCHANG_YELLOW_CRANE_MIN_SPIRE_M >= 26.0);
        }
        let specs = all_18_horizon_landmark_specs();
        assert_eq!(specs.len(), 18);

        let mut saw_wuchang = false;
        for spec in &specs {
            assert!(
                spec.region.is_continent_macro(),
                "expected outer continent macro region, got {:?}",
                spec.region
            );
            let built = build_horizon_landmark_meshes(spec);
            let (b_min, b_max) = assert_mesh_valid_with_tangents(
                &built.body_mesh,
                &format!("{:?}:body", spec.region),
            );
            let (_, r_max) = assert_mesh_valid_with_tangents(
                &built.roof_mesh,
                &format!("{:?}:roof", spec.region),
            );
            let (_, g_max) = assert_mesh_valid_with_tangents(
                &built.glow_mesh,
                &format!("{:?}:glow", spec.region),
            );
            if let Some(ref sm) = built.smoke_mesh {
                assert_mesh_valid_with_tangents(sm, &format!("{:?}:smoke", spec.region));
            }
            assert!(
                b_min <= -4.0,
                "{:?}: foundation skirt must extend underground (min_y={b_min})",
                spec.region
            );
            let peak_y = b_max.max(r_max).max(g_max);
            assert!(
                (built.max_height_m - peak_y).abs() < 1e-4 && peak_y >= 26.0,
                "{:?}: horizon spire must crest >= 26m (got {peak_y:.2}m)",
                spec.region
            );

            if spec.region == WorldRegionId::WuchangYellowCrane {
                saw_wuchang = true;
                assert!((spec.anchor_xz_m - Vec2::new(-411.5, 1_721.5)).length() < 1e-3);
                assert!((spec.base_elev_m - 8.4).abs() < 1e-3);
                assert!(
                    built.max_height_m >= WUCHANG_YELLOW_CRANE_MIN_SPIRE_M,
                    "Wuchang Yellow Crane spire must exceed 26m (got {:.2}m)",
                    built.max_height_m
                );
            }
        }
        assert!(
            saw_wuchang,
            "WuchangYellowCrane (R26) must be present in 18 specs"
        );

        let spire_mesh = build_beacon_spire_mesh();
        assert_mesh_valid_with_tangents(&spire_mesh, "beacon_spire");
        // Verify `ODY-V17` subtle vertical opacity taper: base (`y=0`) & summit (`y=180`) fade to `0.0`!
        let Some(VertexAttributeValues::Float32x3(sp_pos)) =
            spire_mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("beacon_spire missing positions");
        };
        let Some(VertexAttributeValues::Float32x4(sp_col)) =
            spire_mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("beacon_spire missing vertical opacity taper ATTRIBUTE_COLOR");
        };
        let mut saw_mid_alpha = false;
        for (p, c) in sp_pos.iter().zip(sp_col.iter()) {
            if p[1] <= 0.1 || p[1] >= 179.9 {
                assert!(
                    c[3] <= 0.02,
                    "beacon spire endpoint y={} must taper alpha to <= 0.02, got {}",
                    p[1],
                    c[3]
                );
            } else if (18.0..=54.0).contains(&p[1]) && c[3] >= 0.55 {
                saw_mid_alpha = true;
            }
        }
        assert!(
            saw_mid_alpha,
            "beacon spire mid-band must remain softly visible while endpoints taper cleanly"
        );
        assert_mesh_valid_with_tangents(&build_wind_ribbon_wisp_mesh(), "wind_ribbon_wisp");
    }

    #[test]
    fn b1_horizon_proxy_crossfades_monotonically_across_440_to_330m_with_zero_pop() {
        assert_eq!(compute_horizon_proxy_opacity(6_400.0, false), 0.0);
        assert_eq!(compute_horizon_proxy_opacity(7_000.0, false), 0.0);
        assert_eq!(compute_horizon_proxy_opacity(1_800.0, false), 1.0);
        assert_eq!(compute_horizon_proxy_opacity(450.0, true), 1.0);
        assert_eq!(compute_horizon_proxy_opacity(440.0, true), 1.0);
        assert_eq!(compute_horizon_proxy_opacity(330.0, true), 0.0);
        // `ODY-V10` regression guard: `odyssey_14` at `328 m` must have `0.0` proxy opacity (zero double-draw!)
        assert_eq!(compute_horizon_proxy_opacity(328.0, true), 0.0);
        assert_eq!(compute_horizon_proxy_opacity(190.0, true), 0.0);

        // If the detailed city is NOT yet resident, proxy must stay 1.0 (never blink out early!)
        assert_eq!(compute_horizon_proxy_opacity(360.0, false), 1.0);

        // Strictly monotonic fade from 440 m -> 330 m with bounded per-5m step (zero sudden pop!)
        let mut prev = compute_horizon_proxy_opacity(440.0, true);
        let mut d = 435;
        while d >= 330 {
            let cur = compute_horizon_proxy_opacity(d as f32, true);
            assert!(
                cur < prev,
                "opacity must decrease strictly monotonically from 440m to 330m: d={d}m cur={cur} prev={prev}"
            );
            assert!(
                prev - cur <= 0.12,
                "5m crossfade step must be smooth without pop: d={d}m delta={}",
                prev - cur
            );
            prev = cur;
            d -= 5;
        }
    }

    #[test]
    fn b8_active_horizon_beacon_spawns_and_tracks_locked_wuchang_target_in_ecs() {
        fn test_sync_system(
            mut commands: Commands,
            sim: Res<crate::SimRes>,
            cam_mode: Res<CameraMode>,
            mut meshes: ResMut<Assets<Mesh>>,
            mut params: HorizonLandmarkSyncParams<'_, '_>,
        ) {
            sync_horizon_landmarks(&mut commands, &sim.0, *cam_mode, &mut meshes, &mut params);
        }

        let mut world = World::new();
        let mut sim = SimWorld::new(42, 512, 96, &jianghu_core::ContentRegistry::default());
        sim.player.x_mm = 0;
        sim.player.z_mm = 0;
        sim.player.is_indoors = false;
        sim.tick = 120;

        world.insert_resource(crate::SimRes(sim));
        world.insert_resource(CameraMode::ArchVizPerspective);
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        world.insert_resource(HorizonLandmarksState::default());
        world.insert_resource(ActiveHorizonBeaconTarget(Some(
            WorldRegionId::WuchangYellowCrane,
        )));

        // Tick 1: lazy-spawns all 18 monument hierarchies + beacon spire + 3 wind-ribbon wisps
        world.run_system_cached(test_sync_system).unwrap();
        // Tick 2: updates transforms, crossfade opacities, and locked Wuchang beacon tracking
        world.run_system_cached(test_sync_system).unwrap();

        let mut proxy_q = world.query::<(&HorizonLandmarkProxy, &Transform, &Visibility)>();
        let proxies: Vec<_> = proxy_q.iter(&world).collect();
        assert_eq!(proxies.len(), 18, "all 18 outer macro monuments must spawn");
        let (_, wuchang_tf, wuchang_vis) = proxies
            .iter()
            .find(|(p, _, _)| p.region == WorldRegionId::WuchangYellowCrane)
            .expect("WuchangYellowCrane proxy must exist");
        assert_eq!(**wuchang_vis, Visibility::Visible);
        assert!((wuchang_tf.translation.x - (-411.5)).abs() < 1e-3);
        assert!((wuchang_tf.translation.z - 1_721.5).abs() < 1e-3);

        let mut spire_q =
            world.query_filtered::<(&Transform, &Visibility), With<HorizonBeaconSpire>>();
        let (spire_tf, spire_vis) = spire_q.single(&world).expect("single HorizonBeaconSpire");
        assert_eq!(*spire_vis, Visibility::Visible);
        assert!((spire_tf.translation.x - (-411.5)).abs() < 1e-3);
        assert!((spire_tf.translation.z - 1_721.5).abs() < 1e-3);

        let expected_dir = Vec2::new(-411.5, 1_721.5).normalize();
        let mut wisp_q = world.query::<(&HorizonWindRibbonWisp, &Transform, &Visibility)>();
        let wisps: Vec<_> = wisp_q.iter(&world).collect();
        assert_eq!(wisps.len(), WIND_RIBBON_SLOTS as usize);
        for (_, wtf, wvis) in &wisps {
            assert_eq!(**wvis, Visibility::Visible);
            let wisp_dir = Vec2::new(wtf.translation.x, wtf.translation.z).normalize();
            assert!(
                wisp_dir.dot(expected_dir) > 0.96,
                "guiding wind-ribbon wisp must point along Qinghe->Wuchang bearing (dot={})",
                wisp_dir.dot(expected_dir)
            );
        }

        // Clearing `ActiveHorizonBeaconTarget(None)` hides spire and wisps cleanly (`0` clutter)
        world.resource_mut::<ActiveHorizonBeaconTarget>().0 = None;
        world.run_system_cached(test_sync_system).unwrap();
        let (_, spire_vis_off) = spire_q.single(&world).unwrap();
        assert_eq!(*spire_vis_off, Visibility::Hidden);
        for (_, _, wvis_off) in wisp_q.iter(&world) {
            assert_eq!(*wvis_off, Visibility::Hidden);
        }
    }
}
