//! Wave-10 (`M118`) Per-SKU Stylized Song VFX + 16 Sculpted Transient CGI Prop Assemblies.
//!
//! Strictly one-way read-only consumer over `SimWorld::sku_fx_ring.events_since(last_seq)`:
//!   1. Pre-builds tangent-bearing (`with_tangents`), calibrated Northern Song PBR primitive
//!      assemblies for ALL **16** [`SkuCgiPropClass`] archetypes (`NotShadowCaster`, zero neon).
//!   2. Polls `SimWorld::sku_fx_ring` strictly read-only (`0` `StateHash` mutation), dispatching
//!      all **14** [`SkuVfxClass`] bursts into the existing zero-churn `1,440`-slot `ParticlePool`
//!      plus restrained diegetic `水墨音纹` / ember / jade halo rings (`SkuVfxRingVis`).
//!   3. Spawns & animates world-space `SkuCgiPropVis` entities anchored at realistic actor
//!      hand/counter height (`+1.05..1.28 m`, forward `+0.36..0.46 m` in `yaw_u16` dir), strictly
//!      capped at [`MAX_ACTIVE_SKU_CGI`] (`32`) and disjoint from `NpcRoot`/`PlayerRoot`/
//!      `Live72JBonePart`/`ActiveVfx`/`ParticleEntity` (`0` Bevy `B0001` conflicts).

use crate::{
    SimRes,
    actors::{NpcRoot, PlayerRoot, m},
    chargen_v2::Live72JBonePart,
    foliage_arch::with_tangents,
    particles::{ParticleEntity, ParticlePool},
    textures::ProceduralTextures,
    vfx::{ActiveVfx, hdr_mat},
};
use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_core::sku_fx::{SkuCgiPropClass, SkuVfxClass};
use jianghu_sim::sku_fx::SkuInteractionFxEvent;
use jianghu_world::WorldRegionId;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Hard cap on simultaneously alive transient SKU CGI prop assemblies (Protagonist prioritized).
pub const MAX_ACTIVE_SKU_CGI: usize = 32;
/// Maximum horizontal distance (meters) from player within which NPC SKU CGI props & VFX spawn.
pub const SKU_CGI_MAX_VISIBLE_DIST_M: f32 = 42.0;

/// Pre-built tangent-bearing unit meshes (`[-0.5, +0.5]^3`) and calibrated Northern Song PBR
/// materials for all 16 transient [`SkuCgiPropClass`] assemblies and restrained `SkuVfxRingVis`.
#[derive(Resource)]
pub struct SkuVfxCgiAssets {
    pub cube: Handle<Mesh>,
    pub cyl: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub hoop: Handle<Mesh>,
    pub vfx_ring: Handle<Mesh>,
    pub celadon: Handle<StandardMaterial>,
    pub cobalt: Handle<StandardMaterial>,
    pub dark_lacquer: Handle<StandardMaterial>,
    pub vermilion_lacquer: Handle<StandardMaterial>,
    pub cedar_wood: Handle<StandardMaterial>,
    pub bamboo: Handle<StandardMaterial>,
    pub silk_indigo: Handle<StandardMaterial>,
    pub silk_cinnabar: Handle<StandardMaterial>,
    pub silk_celadon: Handle<StandardMaterial>,
    pub paper_cream: Handle<StandardMaterial>,
    pub bamboo_paper: Handle<StandardMaterial>,
    pub brass: Handle<StandardMaterial>,
    pub forged_steel: Handle<StandardMaterial>,
    pub cast_iron: Handle<StandardMaterial>,
    pub herb_mugwort: Handle<StandardMaterial>,
    pub pastry_gold: Handle<StandardMaterial>,
    pub soup_broth: Handle<StandardMaterial>,
    pub incense_brown: Handle<StandardMaterial>,
    pub lamp_flame: Handle<StandardMaterial>,
    pub incense_tip: Handle<StandardMaterial>,
    pub vfx_ink_ring: Handle<StandardMaterial>,
    pub vfx_ember_ring: Handle<StandardMaterial>,
    pub vfx_jade_ring: Handle<StandardMaterial>,
    pub vfx_frost_ring: Handle<StandardMaterial>,
    pub vfx_gold_ring: Handle<StandardMaterial>,
}

fn build_unit_hoop_mesh() -> Mesh {
    let mut mesh: Mesh = Torus::new(0.42, 0.50).into();
    mesh.scale_by(Vec3::new(1.0, 12.5, 1.0));
    with_tangents(mesh)
}

fn build_vfx_ring_mesh() -> Mesh {
    with_tangents(Torus::new(0.42, 0.50).into())
}

impl SkuVfxCgiAssets {
    pub fn build(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        tex: &ProceduralTextures,
    ) -> Self {
        fn flat(
            materials: &mut Assets<StandardMaterial>,
            r: f32,
            g: f32,
            b: f32,
            rough: f32,
            metal: f32,
        ) -> Handle<StandardMaterial> {
            let cal_metal = crate::textures::PbrTriple::calibrate_dielectric_metallic(metal);
            let cal_refl =
                crate::textures::PbrTriple::calibrate_dielectric_reflectance(rough, cal_metal);
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: rough,
                reflectance: cal_refl,
                metallic: cal_metal,
                ..default()
            })
        }
        Self {
            cube: meshes.add(with_tangents(Cuboid::from_length(1.0).into())),
            cyl: meshes.add(with_tangents(Cylinder::new(0.5, 1.0).into())),
            sphere: meshes.add(with_tangents(Sphere::new(0.5).mesh().ico(2).unwrap())),
            cone: meshes.add(with_tangents(Cone::new(0.5, 1.0).into())),
            hoop: meshes.add(build_unit_hoop_mesh()),
            vfx_ring: meshes.add(build_vfx_ring_mesh()),
            celadon: tex.celadon_glaze.to_material(
                materials,
                Color::srgb(0.64, 0.78, 0.72),
                0.48,
                0.0,
            ),
            cobalt: tex.celadon_glaze.to_material(
                materials,
                Color::srgb(0.84, 0.88, 0.92),
                0.46,
                0.0,
            ),
            dark_lacquer: tex.door_timber.to_material(
                materials,
                Color::srgb(0.28, 0.16, 0.11),
                0.70,
                0.0,
            ),
            vermilion_lacquer: tex.door_timber.to_material(
                materials,
                Color::srgb(0.64, 0.18, 0.13),
                0.68,
                0.0,
            ),
            cedar_wood: tex.oak_plank.to_material(
                materials,
                Color::srgb(0.66, 0.48, 0.30),
                0.90,
                0.0,
            ),
            bamboo: tex
                .oak_plank
                .to_material(materials, Color::srgb(0.76, 0.64, 0.38), 0.86, 0.0),
            silk_indigo: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.18, 0.30, 0.48),
                0.84,
                0.0,
            ),
            silk_cinnabar: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.68, 0.22, 0.18),
                0.84,
                0.0,
            ),
            silk_celadon: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.42, 0.62, 0.54),
                0.84,
                0.0,
            ),
            paper_cream: tex.linen_fabric.to_material(
                materials,
                Color::srgb(0.90, 0.86, 0.76),
                1.0,
                0.0,
            ),
            bamboo_paper: flat(materials, 0.82, 0.75, 0.58, 0.90, 0.0),
            brass: tex
                .brass
                .to_material(materials, Color::srgb(0.76, 0.58, 0.26), 0.30, 0.80),
            forged_steel: flat(materials, 0.76, 0.80, 0.84, 0.26, 0.88),
            cast_iron: flat(materials, 0.22, 0.24, 0.26, 0.48, 0.78),
            herb_mugwort: flat(materials, 0.32, 0.46, 0.28, 0.90, 0.0),
            pastry_gold: flat(materials, 0.78, 0.56, 0.28, 0.84, 0.0),
            soup_broth: flat(materials, 0.72, 0.52, 0.24, 0.26, 0.0),
            incense_brown: flat(materials, 0.46, 0.30, 0.18, 0.88, 0.0),
            lamp_flame: hdr_mat(
                materials,
                [0.98, 0.78, 0.36],
                [1.45, 0.92, 0.30],
                0.82,
                false,
            ),
            incense_tip: hdr_mat(
                materials,
                [0.96, 0.46, 0.18],
                [1.35, 0.52, 0.16],
                0.86,
                false,
            ),
            vfx_ink_ring: hdr_mat(
                materials,
                [0.16, 0.22, 0.26],
                [0.22, 0.30, 0.34],
                0.32,
                false,
            ),
            vfx_ember_ring: hdr_mat(
                materials,
                [0.88, 0.54, 0.22],
                [1.15, 0.62, 0.22],
                0.26,
                false,
            ),
            vfx_jade_ring: hdr_mat(
                materials,
                [0.34, 0.66, 0.54],
                [0.46, 0.84, 0.68],
                0.28,
                false,
            ),
            vfx_frost_ring: hdr_mat(
                materials,
                [0.58, 0.78, 0.86],
                [0.68, 0.92, 1.05],
                0.26,
                false,
            ),
            vfx_gold_ring: hdr_mat(
                materials,
                [0.86, 0.70, 0.32],
                [1.10, 0.84, 0.34],
                0.28,
                false,
            ),
        }
    }

    #[cfg(test)]
    pub fn headless_default(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        fn solid(
            materials: &mut Assets<StandardMaterial>,
            r: f32,
            g: f32,
            b: f32,
            rough: f32,
            metal: f32,
        ) -> Handle<StandardMaterial> {
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: rough,
                metallic: metal,
                ..default()
            })
        }
        Self {
            cube: meshes.add(with_tangents(Cuboid::from_length(1.0).into())),
            cyl: meshes.add(with_tangents(Cylinder::new(0.5, 1.0).into())),
            sphere: meshes.add(with_tangents(Sphere::new(0.5).mesh().ico(2).unwrap())),
            cone: meshes.add(with_tangents(Cone::new(0.5, 1.0).into())),
            hoop: meshes.add(build_unit_hoop_mesh()),
            vfx_ring: meshes.add(build_vfx_ring_mesh()),
            celadon: solid(materials, 0.64, 0.78, 0.72, 0.22, 0.04),
            cobalt: solid(materials, 0.84, 0.88, 0.92, 0.20, 0.04),
            dark_lacquer: solid(materials, 0.28, 0.16, 0.11, 0.42, 0.05),
            vermilion_lacquer: solid(materials, 0.64, 0.18, 0.13, 0.38, 0.04),
            cedar_wood: solid(materials, 0.66, 0.48, 0.30, 0.68, 0.02),
            bamboo: solid(materials, 0.76, 0.64, 0.38, 0.66, 0.02),
            silk_indigo: solid(materials, 0.18, 0.30, 0.48, 0.62, 0.02),
            silk_cinnabar: solid(materials, 0.68, 0.22, 0.18, 0.60, 0.02),
            silk_celadon: solid(materials, 0.42, 0.62, 0.54, 0.58, 0.02),
            paper_cream: solid(materials, 0.90, 0.86, 0.76, 0.86, 0.0),
            bamboo_paper: solid(materials, 0.82, 0.75, 0.58, 0.90, 0.0),
            brass: solid(materials, 0.76, 0.58, 0.26, 0.30, 0.80),
            forged_steel: solid(materials, 0.76, 0.80, 0.84, 0.26, 0.88),
            cast_iron: solid(materials, 0.22, 0.24, 0.26, 0.48, 0.78),
            herb_mugwort: solid(materials, 0.32, 0.46, 0.28, 0.88, 0.0),
            pastry_gold: solid(materials, 0.78, 0.56, 0.28, 0.78, 0.0),
            soup_broth: solid(materials, 0.72, 0.52, 0.24, 0.26, 0.02),
            incense_brown: solid(materials, 0.46, 0.30, 0.18, 0.86, 0.0),
            lamp_flame: solid(materials, 0.98, 0.78, 0.36, 0.40, 0.0),
            incense_tip: solid(materials, 0.96, 0.46, 0.18, 0.40, 0.0),
            vfx_ink_ring: solid(materials, 0.16, 0.22, 0.26, 0.80, 0.0),
            vfx_ember_ring: solid(materials, 0.88, 0.54, 0.22, 0.60, 0.0),
            vfx_jade_ring: solid(materials, 0.34, 0.66, 0.54, 0.60, 0.0),
            vfx_frost_ring: solid(materials, 0.58, 0.78, 0.86, 0.60, 0.0),
            vfx_gold_ring: solid(materials, 0.86, 0.70, 0.32, 0.60, 0.0),
        }
    }

    #[inline]
    fn ring_mat_for_vfx(&self, vfx: SkuVfxClass) -> Handle<StandardMaterial> {
        match vfx {
            SkuVfxClass::InkWashMotes | SkuVfxClass::AcousticInkRipple => self.vfx_ink_ring.clone(),
            SkuVfxClass::WarmLampEmber
            | SkuVfxClass::KilnForgeSparks
            | SkuVfxClass::HotSteamCurl => self.vfx_ember_ring.clone(),
            SkuVfxClass::HerbalJadeMist
            | SkuVfxClass::BathSteamCloud
            | SkuVfxClass::PaperLeafFlutter => self.vfx_jade_ring.clone(),
            SkuVfxClass::ChilledFrostVapor | SkuVfxClass::WaterSplashDroplets => {
                self.vfx_frost_ring.clone()
            }
            SkuVfxClass::IncenseSmokeRibbon
            | SkuVfxClass::SilkPetalShimmer
            | SkuVfxClass::GoldCopperGlint
            | SkuVfxClass::FlourDustPuff => self.vfx_gold_ring.clone(),
        }
    }
}

/// Initializes [`SkuVfxCgiAssets`] once during `setup_scene`.
pub fn init_sku_vfx_cgi(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) {
    let assets = SkuVfxCgiAssets::build(meshes, materials, tex);
    commands.insert_resource(assets);
}

/// Transient sculpted 3D diegetic CGI prop anchored in world space for an active SKU interaction.
#[derive(Component, Clone, Copy, Debug)]
pub struct SkuCgiPropVis {
    pub seq: u64,
    pub start_tick: u64,
    pub duration_ticks: u16,
    pub prop_class: SkuCgiPropClass,
    pub region: WorldRegionId,
    pub anchor_pos: Vec3,
    pub base_yaw: f32,
    pub is_protagonist: bool,
}

/// Subtle expanding diegetic ink/ember/jade ring marking a per-SKU interaction pulse.
#[derive(Component, Clone, Copy, Debug)]
pub struct SkuVfxRingVis {
    pub start_tick: u64,
    pub duration_ticks: u16,
    pub vfx_class: SkuVfxClass,
    pub region: WorldRegionId,
    pub base_scale: f32,
}

/// Strictly read-only client cursor & telemetry over `SimWorld::sku_fx_ring`.
#[derive(Resource, Default, Clone, Debug)]
pub struct SkuVfxCgiCursor {
    pub last_seq: u64,
    pub last_sim_tick: u64,
    pub last_region: Option<WorldRegionId>,
    pub total_cgi_spawned: u64,
    pub total_vfx_bursts: u64,
    pub active_cgi_count: usize,
}

/// Wave-11 (`P2.2`): Right-hand lateral offset (`+0.18 m`) keeping forward-held transient SKU CGI
/// props (`CeladonTeaBowlPour`, `WineJugCup`, `LitIncenseSticks`, etc.) cleanly aligned with the
/// hero's/NPC's right hand rather than floating centered in front of the torso/face.
pub const SKU_CGI_RIGHT_HAND_LATERAL_OFFSET_M: f32 = 0.18;

/// Computes realistic world-space hand/counter anchor `(anchor_pos, yaw_rad)` for a SKU interaction.
#[inline]
#[must_use]
pub fn compute_sku_cgi_anchor(ev: &SkuInteractionFxEvent) -> (Vec3, f32) {
    let yaw_rad = (f32::from(ev.yaw_u16) / 65_536.0) * TAU;
    let fwd = Vec3::new(yaw_rad.cos(), 0.0, yaw_rad.sin());
    // Right-handed Y-up lateral right axis (`fwd × +Y = (-sin, 0, cos)`, matching `PlayerWeaponPivot` +Z at yaw=0).
    let right = Vec3::new(-yaw_rad.sin(), 0.0, yaw_rad.cos());
    let (hand_h, fwd_off) = match ev.profile.cgi_prop {
        SkuCgiPropClass::CeladonTeaBowlPour | SkuCgiPropClass::WineJugCup => (1.22, 0.38),
        SkuCgiPropClass::SteamingSoupBowl | SkuCgiPropClass::PastryPlatterBox => (1.16, 0.40),
        SkuCgiPropClass::LitIncenseSticks | SkuCgiPropClass::OilLampLanternGlow => (1.26, 0.42),
        SkuCgiPropClass::MugwortBathLadle | SkuCgiPropClass::BambooPaperRoll => (1.08, 0.38),
        SkuCgiPropClass::SilkGarmentSwatch | SkuCgiPropClass::CopperCoinPouchArc => (1.14, 0.40),
        SkuCgiPropClass::CraftHammerAnvil
        | SkuCgiPropClass::ApothecaryMortar
        | SkuCgiPropClass::GoChessLacquerBowl => (1.06, 0.44),
        SkuCgiPropClass::CalligraphyScrollBrush
        | SkuCgiPropClass::PipaGuqinInstrument
        | SkuCgiPropClass::PorcelainVasePiece => (1.18, 0.42),
    };
    let pos = Vec3::new(m(ev.x_mm), m(ev.y_mm) + hand_h, m(ev.z_mm))
        + fwd * fwd_off
        + right * SKU_CGI_RIGHT_HAND_LATERAL_OFFSET_M;
    (pos, yaw_rad)
}

/// Spawns the sculpted multi-part Northern Song PBR primitive assembly for any of the **16**
/// [`SkuCgiPropClass`] archetypes onto `p` (all parts tangent-bearing & `NotShadowCaster`).
#[allow(clippy::too_many_lines)]
pub fn spawn_sku_cgi_prop_geometry(
    p: &mut ChildSpawnerCommands,
    kind: SkuCgiPropClass,
    a: &SkuVfxCgiAssets,
) -> usize {
    let mut parts = 0usize;
    let mut put = |mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, tf: Transform| {
        p.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            NotShadowCaster,
            tf,
        ));
        parts += 1;
    };

    match kind {
        SkuCgiPropClass::CeladonTeaBowlPour => {
            put(
                &a.cyl,
                &a.dark_lacquer,
                Transform::from_xyz(0.0, -0.025, 0.0).with_scale(Vec3::new(0.18, 0.014, 0.18)),
            );
            put(
                &a.cyl,
                &a.celadon,
                Transform::from_xyz(0.0, 0.022, 0.0).with_scale(Vec3::new(0.135, 0.082, 0.135)),
            );
            put(
                &a.cyl,
                &a.herb_mugwort,
                Transform::from_xyz(0.0, 0.056, 0.0).with_scale(Vec3::new(0.116, 0.012, 0.116)),
            );
            put(
                &a.cyl,
                &a.bamboo,
                Transform::from_xyz(0.055, 0.095, 0.02)
                    .with_rotation(Quat::from_rotation_z(-0.34))
                    .with_scale(Vec3::new(0.028, 0.13, 0.028)),
            );
        }
        SkuCgiPropClass::WineJugCup => {
            put(
                &a.sphere,
                &a.celadon,
                Transform::from_xyz(-0.045, 0.055, 0.0).with_scale(Vec3::new(0.115, 0.145, 0.115)),
            );
            put(
                &a.cyl,
                &a.celadon,
                Transform::from_xyz(-0.045, 0.155, 0.0).with_scale(Vec3::new(0.042, 0.095, 0.042)),
            );
            put(
                &a.cyl,
                &a.brass,
                Transform::from_xyz(-0.045, 0.205, 0.0).with_scale(Vec3::new(0.048, 0.022, 0.048)),
            );
            put(
                &a.cyl,
                &a.cobalt,
                Transform::from_xyz(0.075, 0.028, 0.02).with_scale(Vec3::new(0.068, 0.056, 0.068)),
            );
        }
        SkuCgiPropClass::SteamingSoupBowl => {
            put(
                &a.cyl,
                &a.vermilion_lacquer,
                Transform::from_xyz(0.0, 0.040, 0.0).with_scale(Vec3::new(0.185, 0.092, 0.185)),
            );
            put(
                &a.cyl,
                &a.soup_broth,
                Transform::from_xyz(0.0, 0.080, 0.0).with_scale(Vec3::new(0.162, 0.014, 0.162)),
            );
            for dz in [-0.014f32, 0.014] {
                put(
                    &a.cyl,
                    &a.bamboo,
                    Transform::from_xyz(0.02, 0.094, dz)
                        .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.0, 0.15, FRAC_PI_2))
                        .with_scale(Vec3::new(0.010, 0.24, 0.010)),
                );
            }
        }
        SkuCgiPropClass::PastryPlatterBox => {
            put(
                &a.cube,
                &a.vermilion_lacquer,
                Transform::from_xyz(0.0, 0.020, 0.0).with_scale(Vec3::new(0.24, 0.036, 0.18)),
            );
            put(
                &a.cube,
                &a.dark_lacquer,
                Transform::from_xyz(0.0, 0.040, 0.0).with_scale(Vec3::new(0.21, 0.012, 0.15)),
            );
            for &(ox, oz) in &[(-0.055f32, -0.025f32), (0.048, -0.020), (0.0, 0.035)] {
                put(
                    &a.sphere,
                    &a.pastry_gold,
                    Transform::from_xyz(ox, 0.068, oz).with_scale(Vec3::new(0.072, 0.044, 0.072)),
                );
            }
        }
        SkuCgiPropClass::LitIncenseSticks => {
            put(
                &a.cyl,
                &a.vermilion_lacquer,
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.032, 0.068, 0.032)),
            );
            for &(ox, tilt) in &[(-0.012f32, 0.09f32), (0.0, 0.0), (0.012, -0.09)] {
                put(
                    &a.cyl,
                    &a.incense_brown,
                    Transform::from_xyz(ox, 0.115, 0.0)
                        .with_rotation(Quat::from_rotation_z(tilt))
                        .with_scale(Vec3::new(0.008, 0.24, 0.008)),
                );
                put(
                    &a.sphere,
                    &a.incense_tip,
                    Transform::from_xyz(ox - tilt * 0.12, 0.236, 0.0)
                        .with_scale(Vec3::splat(0.018)),
                );
            }
        }
        SkuCgiPropClass::MugwortBathLadle => {
            put(
                &a.cyl,
                &a.cedar_wood,
                Transform::from_xyz(-0.05, 0.042, 0.0).with_scale(Vec3::new(0.155, 0.088, 0.155)),
            );
            put(
                &a.cube,
                &a.cedar_wood,
                Transform::from_xyz(0.11, 0.075, 0.0)
                    .with_rotation(Quat::from_rotation_z(0.16))
                    .with_scale(Vec3::new(0.24, 0.024, 0.032)),
            );
            put(
                &a.sphere,
                &a.herb_mugwort,
                Transform::from_xyz(-0.05, 0.082, 0.0).with_scale(Vec3::new(0.095, 0.056, 0.085)),
            );
        }
        SkuCgiPropClass::BambooPaperRoll => {
            put(
                &a.cyl,
                &a.bamboo_paper,
                Transform::from_xyz(0.0, 0.045, 0.0)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
                    .with_scale(Vec3::new(0.086, 0.22, 0.086)),
            );
            put(
                &a.hoop,
                &a.silk_cinnabar,
                Transform::from_xyz(0.0, 0.045, 0.0)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
                    .with_scale(Vec3::new(0.094, 0.022, 0.094)),
            );
            put(
                &a.cube,
                &a.bamboo,
                Transform::from_xyz(0.0, 0.095, 0.02)
                    .with_rotation(Quat::from_rotation_y(0.24))
                    .with_scale(Vec3::new(0.18, 0.012, 0.034)),
            );
        }
        SkuCgiPropClass::SilkGarmentSwatch => {
            put(
                &a.cube,
                &a.silk_indigo,
                Transform::from_xyz(0.0, 0.022, 0.0)
                    .with_rotation(Quat::from_rotation_y(0.12))
                    .with_scale(Vec3::new(0.24, 0.042, 0.19)),
            );
            put(
                &a.cube,
                &a.silk_celadon,
                Transform::from_xyz(0.0, 0.062, 0.0)
                    .with_rotation(Quat::from_rotation_y(-0.08))
                    .with_scale(Vec3::new(0.21, 0.038, 0.17)),
            );
            put(
                &a.cube,
                &a.silk_cinnabar,
                Transform::from_xyz(0.0, 0.098, 0.0)
                    .with_rotation(Quat::from_rotation_y(0.06))
                    .with_scale(Vec3::new(0.18, 0.032, 0.14)),
            );
            put(
                &a.cube,
                &a.brass,
                Transform::from_xyz(0.0, 0.116, 0.0).with_scale(Vec3::new(0.19, 0.010, 0.028)),
            );
        }
        SkuCgiPropClass::CraftHammerAnvil => {
            put(
                &a.cube,
                &a.cast_iron,
                Transform::from_xyz(-0.04, 0.024, 0.0).with_scale(Vec3::new(0.18, 0.046, 0.11)),
            );
            put(
                &a.cyl,
                &a.cedar_wood,
                Transform::from_xyz(0.08, 0.11, 0.02)
                    .with_rotation(Quat::from_rotation_z(0.42))
                    .with_scale(Vec3::new(0.028, 0.24, 0.028)),
            );
            put(
                &a.cube,
                &a.forged_steel,
                Transform::from_xyz(0.03, 0.195, 0.02)
                    .with_rotation(Quat::from_rotation_z(0.42))
                    .with_scale(Vec3::new(0.135, 0.056, 0.052)),
            );
        }
        SkuCgiPropClass::ApothecaryMortar => {
            put(
                &a.cyl,
                &a.celadon,
                Transform::from_xyz(-0.02, 0.052, 0.0).with_scale(Vec3::new(0.155, 0.105, 0.155)),
            );
            put(
                &a.sphere,
                &a.herb_mugwort,
                Transform::from_xyz(-0.02, 0.098, 0.0).with_scale(Vec3::new(0.115, 0.038, 0.115)),
            );
            put(
                &a.cyl,
                &a.cedar_wood,
                Transform::from_xyz(0.01, 0.145, 0.01)
                    .with_rotation(Quat::from_rotation_z(-0.36))
                    .with_scale(Vec3::new(0.032, 0.175, 0.032)),
            );
            put(
                &a.cyl,
                &a.cobalt,
                Transform::from_xyz(0.11, 0.045, 0.02).with_scale(Vec3::new(0.052, 0.090, 0.052)),
            );
        }
        SkuCgiPropClass::CalligraphyScrollBrush => {
            put(
                &a.cube,
                &a.paper_cream,
                Transform::from_xyz(0.0, 0.025, 0.0)
                    .with_rotation(Quat::from_rotation_x(-0.22))
                    .with_scale(Vec3::new(0.28, 0.010, 0.18)),
            );
            for sx in [-0.142f32, 0.142] {
                put(
                    &a.cyl,
                    &a.dark_lacquer,
                    Transform::from_xyz(sx, 0.028, 0.0)
                        .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
                        .with_scale(Vec3::new(0.024, 0.21, 0.024)),
                );
            }
            put(
                &a.cyl,
                &a.bamboo,
                Transform::from_xyz(0.05, 0.125, 0.02)
                    .with_rotation(Quat::from_rotation_z(-0.28))
                    .with_scale(Vec3::new(0.014, 0.21, 0.014)),
            );
        }
        SkuCgiPropClass::PipaGuqinInstrument => {
            put(
                &a.sphere,
                &a.cedar_wood,
                Transform::from_xyz(-0.05, 0.05, 0.0)
                    .with_rotation(Quat::from_rotation_z(-0.24))
                    .with_scale(Vec3::new(0.22, 0.16, 0.065)),
            );
            put(
                &a.cube,
                &a.dark_lacquer,
                Transform::from_xyz(0.12, 0.095, 0.0)
                    .with_rotation(Quat::from_rotation_z(0.28))
                    .with_scale(Vec3::new(0.22, 0.044, 0.036)),
            );
            put(
                &a.cube,
                &a.brass,
                Transform::from_xyz(-0.07, 0.048, 0.036).with_scale(Vec3::new(0.042, 0.072, 0.012)),
            );
        }
        SkuCgiPropClass::CopperCoinPouchArc => {
            put(
                &a.sphere,
                &a.silk_indigo,
                Transform::from_xyz(-0.04, 0.055, 0.0).with_scale(Vec3::new(0.12, 0.135, 0.11)),
            );
            put(
                &a.hoop,
                &a.silk_cinnabar,
                Transform::from_xyz(-0.04, 0.118, 0.0).with_scale(Vec3::new(0.068, 0.020, 0.068)),
            );
            for &(ox, oy, oz) in &[
                (0.055f32, 0.085f32, 0.01f32),
                (0.095, 0.125, -0.015),
                (0.125, 0.075, 0.02),
            ] {
                put(
                    &a.hoop,
                    &a.brass,
                    Transform::from_xyz(ox, oy, oz)
                        .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.6, 0.4, 0.3))
                        .with_scale(Vec3::new(0.046, 0.012, 0.046)),
                );
            }
        }
        SkuCgiPropClass::PorcelainVasePiece => {
            put(
                &a.cyl,
                &a.dark_lacquer,
                Transform::from_xyz(0.0, 0.014, 0.0).with_scale(Vec3::new(0.12, 0.026, 0.12)),
            );
            put(
                &a.sphere,
                &a.celadon,
                Transform::from_xyz(0.0, 0.092, 0.0).with_scale(Vec3::new(0.145, 0.145, 0.145)),
            );
            put(
                &a.sphere,
                &a.celadon,
                Transform::from_xyz(0.0, 0.195, 0.0).with_scale(Vec3::new(0.105, 0.105, 0.105)),
            );
            put(
                &a.cyl,
                &a.cobalt,
                Transform::from_xyz(0.0, 0.270, 0.0).with_scale(Vec3::new(0.048, 0.072, 0.048)),
            );
        }
        SkuCgiPropClass::OilLampLanternGlow => {
            put(
                &a.cyl,
                &a.brass,
                Transform::from_xyz(0.0, 0.014, 0.0).with_scale(Vec3::new(0.13, 0.026, 0.13)),
            );
            put(
                &a.cyl,
                &a.brass,
                Transform::from_xyz(0.0, 0.072, 0.0).with_scale(Vec3::new(0.034, 0.098, 0.034)),
            );
            put(
                &a.cyl,
                &a.brass,
                Transform::from_xyz(0.0, 0.126, 0.0).with_scale(Vec3::new(0.105, 0.028, 0.105)),
            );
            put(
                &a.sphere,
                &a.lamp_flame,
                Transform::from_xyz(0.0, 0.162, 0.0).with_scale(Vec3::new(0.036, 0.058, 0.036)),
            );
            put(
                &a.cone,
                &a.brass,
                Transform::from_xyz(0.0, 0.214, 0.0).with_scale(Vec3::new(0.11, 0.044, 0.11)),
            );
        }
        SkuCgiPropClass::GoChessLacquerBowl => {
            put(
                &a.sphere,
                &a.dark_lacquer,
                Transform::from_xyz(0.0, 0.052, 0.0).with_scale(Vec3::new(0.165, 0.105, 0.165)),
            );
            for &(ox, oz, is_white) in &[
                (-0.032f32, -0.015f32, false),
                (0.028, -0.022, true),
                (0.004, 0.028, false),
                (0.034, 0.020, true),
            ] {
                put(
                    &a.cyl,
                    if is_white {
                        &a.paper_cream
                    } else {
                        &a.cast_iron
                    },
                    Transform::from_xyz(ox, 0.105, oz).with_scale(Vec3::new(0.032, 0.012, 0.032)),
                );
            }
        }
    }

    parts
}

/// Strictly read-only per-frame Bevy system polling `SimWorld::sku_fx_ring`, spawning & animating
/// sculpted transient CGI props (`<= 32` cap), expanding diegetic ink/ember rings, and dispatching
/// all 14 `SkuVfxClass` particle bursts into `ParticlePool` (`0` `StateHash` mutation, `0` `B0001`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_sku_vfx_and_cgi_props(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    assets: Option<Res<SkuVfxCgiAssets>>,
    mut cursor: ResMut<SkuVfxCgiCursor>,
    mut pool: Option<ResMut<ParticlePool>>,
    mut cgi_q: Query<
        (Entity, &SkuCgiPropVis, &mut Transform),
        (
            Without<SkuVfxRingVis>,
            Without<NpcRoot>,
            Without<PlayerRoot>,
            Without<Live72JBonePart>,
            Without<ActiveVfx>,
            Without<ParticleEntity>,
        ),
    >,
    mut ring_q: Query<
        (Entity, &SkuVfxRingVis, &mut Transform),
        (
            Without<SkuCgiPropVis>,
            Without<NpcRoot>,
            Without<PlayerRoot>,
            Without<Live72JBonePart>,
            Without<ActiveVfx>,
            Without<ParticleEntity>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let now_tick = sim.tick;
    let active_region = sim.active_region;
    let latest_seq = sim.sku_fx_ring.latest_seq();

    // 1. Cleanly despawn everything on tick/seq rewind or region teleport/change.
    let reset_needed = now_tick < cursor.last_sim_tick
        || latest_seq < cursor.last_seq
        || cursor.last_region.is_some_and(|r| r != active_region);
    if reset_needed {
        for (ent, _, _) in &cgi_q {
            commands.entity(ent).despawn();
        }
        for (ent, _, _) in &ring_q {
            commands.entity(ent).despawn();
        }
        if now_tick < cursor.last_sim_tick || latest_seq < cursor.last_seq {
            cursor.last_seq = 0;
        }
        cursor.active_cgi_count = 0;
    }
    cursor.last_region = Some(active_region);

    // 2. Animate existing transient CGI props & despawn expired ones.
    let mut alive_non_protag: Vec<(u64, Entity, Option<Entity>)> = Vec::new();
    let mut alive_total = 0usize;
    if !reset_needed {
        for (ent, vis, mut tf) in &mut cgi_q {
            let dur = u64::from(vis.duration_ticks.max(1));
            if vis.region != active_region
                || now_tick < vis.start_tick
                || now_tick - vis.start_tick >= dur
            {
                commands.entity(ent).despawn();
                continue;
            }
            alive_total += 1;
            if !vis.is_protagonist {
                alive_non_protag.push((vis.seq, ent, None));
            }
            let u = ((now_tick - vis.start_tick) as f32 / dur as f32).clamp(0.0, 1.0);
            let fade_in = (u / 0.16).clamp(0.0, 1.0);
            let fade_out = ((1.0 - u) / 0.18).clamp(0.0, 1.0);
            let env = (fade_in * fade_in * (3.0 - 2.0 * fade_in))
                * (fade_out * fade_out * (3.0 - 2.0 * fade_out));
            let (lift, pitch, yaw_sway, roll) = match vis.prop_class {
                SkuCgiPropClass::CeladonTeaBowlPour
                | SkuCgiPropClass::WineJugCup
                | SkuCgiPropClass::MugwortBathLadle => (
                    (u * PI).sin() * 0.095,
                    (u * PI).sin() * 0.34,
                    0.0,
                    (u * TAU).sin() * 0.08 * env,
                ),
                SkuCgiPropClass::CraftHammerAnvil | SkuCgiPropClass::ApothecaryMortar => (
                    (u * TAU * 3.0).sin().abs() * 0.075 * env,
                    (u * TAU * 3.0).sin() * 0.28 * env,
                    0.0,
                    0.0,
                ),
                SkuCgiPropClass::CalligraphyScrollBrush | SkuCgiPropClass::PipaGuqinInstrument => (
                    (u * PI).sin() * 0.065,
                    0.08,
                    (u * TAU * 2.0).sin() * 0.18 * env,
                    (u * TAU * 1.5).sin() * 0.06 * env,
                ),
                SkuCgiPropClass::CopperCoinPouchArc => (
                    (u * PI).sin() * 0.14,
                    (u * TAU).sin() * 0.22 * env,
                    0.0,
                    (u * PI).sin() * 0.12,
                ),
                _ => (
                    (u * PI).sin() * 0.085 + (u * TAU * 1.5).sin() * 0.022 * env,
                    (u * PI).sin() * 0.16,
                    0.0,
                    (u * TAU * 1.5).sin() * 0.06 * env,
                ),
            };
            tf.translation = vis.anchor_pos + Vec3::new(0.0, lift, 0.0);
            tf.rotation = Quat::from_rotation_y(-vis.base_yaw + yaw_sway)
                * Quat::from_euler(EulerRot::XYZ, pitch, 0.0, roll);
            tf.scale = Vec3::splat((0.28 + 0.72 * env).max(0.02));
        }

        for (ent, vis, mut tf) in &mut ring_q {
            let dur = u64::from(vis.duration_ticks.max(1));
            if vis.region != active_region
                || now_tick < vis.start_tick
                || now_tick - vis.start_tick >= dur
            {
                commands.entity(ent).despawn();
                continue;
            }
            let u = ((now_tick - vis.start_tick) as f32 / dur as f32).clamp(0.0, 1.0);
            let spread = match vis.vfx_class {
                SkuVfxClass::AcousticInkRipple | SkuVfxClass::WaterSplashDroplets => 1.75,
                SkuVfxClass::WarmLampEmber | SkuVfxClass::GoldCopperGlint => 0.95,
                _ => 1.35,
            };
            let expand = vis.base_scale * (0.45 + u * spread);
            let y_thin = (1.0 - u).clamp(0.05, 1.0) * 0.18;
            tf.scale = Vec3::new(expand, y_thin, expand);
            tf.rotation = Quat::from_rotation_y(u * 1.4);
        }
    }

    // 3. Poll new events strictly read-only from `SimWorld::sku_fx_ring`.
    let px = m(sim.player.x_mm);
    let pz = m(sim.player.z_mm);
    let max_dist_sq = SKU_CGI_MAX_VISIBLE_DIST_M * SKU_CGI_MAX_VISIBLE_DIST_M;

    if let Some(ref assets) = assets {
        alive_non_protag.sort_unstable_by_key(|&(seq, _, _)| seq);
        let mut evict_idx = 0usize;

        for ev in sim.sku_fx_ring.events_since(cursor.last_seq) {
            cursor.last_seq = cursor.last_seq.max(ev.seq);
            if ev.region != active_region {
                continue;
            }
            let is_protag = ev.actor_kind.is_protagonist();
            let (anchor, yaw_rad) = compute_sku_cgi_anchor(ev);
            if !is_protag {
                let dx = anchor.x - px;
                let dz = anchor.z - pz;
                if dx * dx + dz * dz > max_dist_sq {
                    continue;
                }
            }

            // Emit particle burst into zero-churn 1,440-slot pool for all 14 `SkuVfxClass`es.
            if let Some(ref mut p_pool) = pool {
                p_pool.burst_for_sku_vfx(ev.profile.vfx, anchor, yaw_rad, ev.profile.intensity_bps);
                cursor.total_vfx_bursts = cursor.total_vfx_bursts.saturating_add(1);
            }

            // Enforce strict `MAX_ACTIVE_SKU_CGI = 32` cap (Protagonist prioritized even within same-frame bursts).
            if alive_total >= MAX_ACTIVE_SKU_CGI {
                if is_protag && evict_idx < alive_non_protag.len() {
                    let (_, old_prop, old_ring) = alive_non_protag[evict_idx];
                    commands.entity(old_prop).despawn();
                    if let Some(r_ent) = old_ring {
                        commands.entity(r_ent).despawn();
                    }
                    evict_idx += 1;
                    alive_total = alive_total.saturating_sub(1);
                } else {
                    continue;
                }
            }

            let dur_ticks = ev.profile.duration_ticks.clamp(24, 120);
            let ring_dur = (dur_ticks / 2).clamp(18, 44);
            let prop_ent = commands
                .spawn((
                    SkuCgiPropVis {
                        seq: ev.seq,
                        start_tick: u64::from(ev.tick),
                        duration_ticks: dur_ticks,
                        prop_class: ev.profile.cgi_prop,
                        region: ev.region,
                        anchor_pos: anchor,
                        base_yaw: yaw_rad,
                        is_protagonist: is_protag,
                    },
                    Transform::from_translation(anchor)
                        .with_rotation(Quat::from_rotation_y(-yaw_rad))
                        .with_scale(Vec3::splat(0.32)),
                    Visibility::Visible,
                ))
                .with_children(|p| {
                    let _ = spawn_sku_cgi_prop_geometry(p, ev.profile.cgi_prop, assets);
                })
                .id();

            // Subtle diegetic ink/ember/jade ring pulse centered around the interaction prop
            let ring_ent = commands
                .spawn((
                    SkuVfxRingVis {
                        start_tick: u64::from(ev.tick),
                        duration_ticks: ring_dur,
                        vfx_class: ev.profile.vfx,
                        region: ev.region,
                        base_scale: if is_protag { 0.42 } else { 0.34 },
                    },
                    Mesh3d(assets.vfx_ring.clone()),
                    MeshMaterial3d(assets.ring_mat_for_vfx(ev.profile.vfx)),
                    NotShadowCaster,
                    Transform::from_translation(anchor + Vec3::new(0.0, 0.04, 0.0))
                        .with_scale(Vec3::new(0.22, 0.14, 0.22)),
                    Visibility::Visible,
                ))
                .id();

            if !is_protag {
                alive_non_protag.push((ev.seq, prop_ent, Some(ring_ent)));
            }
            alive_total += 1;
            cursor.total_cgi_spawned = cursor.total_cgi_spawned.saturating_add(1);
        }
    }

    cursor.last_seq = cursor.last_seq.max(latest_seq);
    cursor.last_sim_tick = now_tick;
    cursor.active_cgi_count = alive_total;
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::sku_fx::{SkuAnimClass, SkuFxProfile, SkuSfxClass};
    use jianghu_sim::{character_kernel::CivicActionKind, sku_fx::SkuFxActorKind};

    #[test]
    fn w10_all_16_sku_cgi_prop_classes_spawn_tangent_bearing_grounded_assemblies() {
        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let assets = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            SkuVfxCgiAssets::headless_default(&mut meshes, &mut materials)
        });

        // Verify every base primitive carries tangent attributes for PBR normal mapping.
        let meshes = world.resource::<Assets<Mesh>>();
        for h in [
            &assets.cube,
            &assets.cyl,
            &assets.sphere,
            &assets.cone,
            &assets.hoop,
            &assets.vfx_ring,
        ] {
            let m = meshes.get(h).expect("SKU CGI primitive mesh");
            assert!(
                m.attribute(Mesh::ATTRIBUTE_TANGENT).is_some(),
                "SKU CGI primitive mesh must carry tangent attribute"
            );
        }

        for &kind in &SkuCgiPropClass::ALL {
            let mut spawned = 0usize;
            let root = {
                let mut q = bevy::ecs::world::CommandQueue::default();
                let id = {
                    let mut commands = Commands::new(&mut q, &world);
                    commands
                        .spawn((Transform::IDENTITY, Visibility::Visible))
                        .with_children(|p| {
                            spawned = spawn_sku_cgi_prop_geometry(p, kind, &assets);
                        })
                        .id()
                };
                q.apply(&mut world);
                id
            };
            assert!(
                spawned >= 3,
                "{kind:?} must build a sculpted multi-part assembly (>= 3 parts, got {spawned})"
            );
            let kids: Vec<Entity> = world
                .get::<Children>(root)
                .expect("CGI prop children")
                .iter()
                .collect();
            assert_eq!(kids.len(), spawned);
            for child in kids {
                let tf = world.get::<Transform>(child).expect("child transform");
                assert!(
                    tf.translation.is_finite() && tf.rotation.is_finite() && tf.scale.is_finite(),
                    "{kind:?} child transform must be finite"
                );
                assert!(
                    world.get::<NotShadowCaster>(child).is_some(),
                    "{kind:?} child must be NotShadowCaster"
                );
            }
            world.despawn(root);
        }
    }

    #[test]
    fn w10_sku_vfx_cgi_lifecycle_cap_32_region_switch_and_expiry_despawn() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = jianghu_sim::SimWorld::new(42, 64, 8, &content);
        sim.tick = 100;
        let px = sim.player.x_mm;
        let py = sim.player.elevation_mm;
        let pz = sim.player.z_mm;
        let reg = sim.active_region;

        // Push 45 events covering all 16 CGI props & all 14 VFX classes (incl. 1 Protagonist last).
        for i in 0..45u32 {
            let actor = if i == 44 {
                SkuFxActorKind::Protagonist
            } else {
                SkuFxActorKind::QingheResident((i % 40) as u8)
            };
            let ev = SkuInteractionFxEvent {
                seq: 0,
                tick: 100,
                actor_kind: actor,
                actor_agent_idx: None,
                region: reg,
                x_mm: px + ((i % 7) as i32 - 3) * 1_200,
                y_mm: py,
                z_mm: pz + ((i / 7) as i32 - 3) * 1_200,
                yaw_u16: (i as u16).wrapping_mul(4_096),
                floor_level: 0,
                action: CivicActionKind::EatMeal,
                ontology_sku_id: (i % 66) as u8,
                commodity: None,
                dish_id: None,
                profile: SkuFxProfile {
                    anim: SkuAnimClass::from_u8(i as u8),
                    sfx: SkuSfxClass::from_u8(i as u8),
                    vfx: SkuVfxClass::from_u8(i as u8),
                    cgi_prop: SkuCgiPropClass::from_u8(i as u8),
                    accent_rgb_u8: [132, 168, 174],
                    duration_ticks: 40,
                    intensity_bps: 8_200,
                },
            };
            sim.sku_fx_ring.push(ev);
        }
        let hash_before = sim.state_hash();

        let mut world = World::new();
        world.insert_resource(SimRes(sim));
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let assets = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            SkuVfxCgiAssets::headless_default(&mut meshes, &mut materials)
        });
        world.insert_resource(assets);
        world.insert_resource(SkuVfxCgiCursor::default());
        world.insert_resource(ParticlePool::headless_default());

        let mut sched = Schedule::default();
        sched.add_systems(sync_sku_vfx_and_cgi_props);
        sched.run(&mut world);

        // 1. StateHash is 100% read-only / untouched; cap strictly <= MAX_ACTIVE_SKU_CGI (32),
        //    Protagonist prioritized, and particle bursts fired across all 45 visible events!
        assert_eq!(
            world.resource::<SimRes>().0.state_hash(),
            hash_before,
            "sync_sku_vfx_and_cgi_props must never mutate SimWorld / StateHash"
        );
        let live_cgi: Vec<SkuCgiPropVis> = world
            .query::<&SkuCgiPropVis>()
            .iter(&world)
            .copied()
            .collect();
        assert_eq!(
            live_cgi.len(),
            MAX_ACTIVE_SKU_CGI,
            "active transient CGI props must obey strict <= 32 cap"
        );
        assert!(
            live_cgi.iter().any(|c| c.is_protagonist),
            "Protagonist CGI prop must be prioritized even when at 32-entity cap"
        );
        let cursor = world.resource::<SkuVfxCgiCursor>();
        assert_eq!(cursor.total_vfx_bursts, 45);
        assert!(world.resource::<ParticlePool>().active_count() >= 45 * 4);

        // 2. Advance mid-duration (tick 120): props animate smoothly & stay alive.
        world.resource_mut::<SimRes>().0.tick = 120;
        sched.run(&mut world);
        assert_eq!(
            world.query::<&SkuCgiPropVis>().iter(&world).count(),
            MAX_ACTIVE_SKU_CGI
        );

        // 3. Advance past duration (tick 145 >= 100 + 40): 100% despawned cleanly (0 leaks)!
        world.resource_mut::<SimRes>().0.tick = 145;
        sched.run(&mut world);
        assert_eq!(
            world.query::<&SkuCgiPropVis>().iter(&world).count(),
            0,
            "expired SKU CGI props must despawn cleanly"
        );
        assert_eq!(
            world.query::<&SkuVfxRingVis>().iter(&world).count(),
            0,
            "expired SKU VFX rings must despawn cleanly"
        );

        // 4. Region switch cleans up mid-flight CGI props immediately!
        {
            let mut sim_res = world.resource_mut::<SimRes>();
            sim_res.0.tick = 150;
            sim_res.0.sku_fx_ring.push(SkuInteractionFxEvent {
                seq: 0,
                tick: 150,
                actor_kind: SkuFxActorKind::Protagonist,
                actor_agent_idx: None,
                region: reg,
                x_mm: px,
                y_mm: py,
                z_mm: pz,
                yaw_u16: 0,
                floor_level: 0,
                action: CivicActionKind::OfferIncense,
                ontology_sku_id: 51,
                commodity: None,
                dish_id: None,
                profile: SkuFxProfile {
                    anim: SkuAnimClass::OfferIncenseBow,
                    sfx: SkuSfxClass::IncenseSparkCrackle,
                    vfx: SkuVfxClass::IncenseSmokeRibbon,
                    cgi_prop: SkuCgiPropClass::LitIncenseSticks,
                    accent_rgb_u8: [204, 152, 92],
                    duration_ticks: 60,
                    intensity_bps: 8_800,
                },
            });
        }
        sched.run(&mut world);
        assert_eq!(world.query::<&SkuCgiPropVis>().iter(&world).count(), 1);
        world.resource_mut::<SimRes>().0.active_region = WorldRegionId::WuchangYellowCrane;
        world.resource_mut::<SimRes>().0.tick = 155;
        sched.run(&mut world);
        assert_eq!(
            world.query::<&SkuCgiPropVis>().iter(&world).count(),
            0,
            "region switch must immediately despawn previous region's transient CGI props"
        );
    }

    #[test]
    fn w11_sku_cgi_anchor_applies_right_hand_lateral_offset_across_headings() {
        for yaw_u16 in [0u16, 16_384, 32_768, 49_152] {
            let ev = SkuInteractionFxEvent {
                seq: 1,
                tick: 10,
                actor_kind: SkuFxActorKind::Protagonist,
                actor_agent_idx: None,
                region: WorldRegionId::QingheTown,
                x_mm: 5_000,
                y_mm: 0,
                z_mm: -3_000,
                yaw_u16,
                floor_level: 0,
                action: CivicActionKind::OfferIncense,
                ontology_sku_id: 1,
                commodity: None,
                dish_id: None,
                profile: SkuFxProfile {
                    anim: SkuAnimClass::SipTeaWine,
                    sfx: SkuSfxClass::IncenseSparkCrackle,
                    vfx: SkuVfxClass::IncenseSmokeRibbon,
                    cgi_prop: SkuCgiPropClass::CeladonTeaBowlPour,
                    accent_rgb_u8: [120, 180, 140],
                    duration_ticks: 48,
                    intensity_bps: 7_500,
                },
            };
            let (pos, yaw_rad) = compute_sku_cgi_anchor(&ev);
            let rel = pos - Vec3::new(5.0, 1.22, -3.0);
            let fwd = Vec3::new(yaw_rad.cos(), 0.0, yaw_rad.sin());
            let right = Vec3::new(-yaw_rad.sin(), 0.0, yaw_rad.cos());
            assert!(
                (rel.dot(fwd) - 0.38).abs() < 1e-4,
                "forward reach must stay 0.38 m at yaw={yaw_u16}"
            );
            assert!(
                (rel.dot(right) - SKU_CGI_RIGHT_HAND_LATERAL_OFFSET_M).abs() < 1e-4,
                "right-hand lateral offset must be +0.18 m at yaw={yaw_u16}, got {:.4}",
                rel.dot(right)
            );
        }
    }
}
