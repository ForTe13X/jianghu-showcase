//! Finely proportioned, multi-part Northern Song street/dock props & sculpted feathered river egrets
//! (`world_street_props.rs`, Wave-2 polish closing residual Qinghe vista defects):
//! - **Staved Wooden Cargo Casks (`漕运木桶`)** replacing untextured beige `CargoBale` cylinders,
//!   coopered vermilion `PowderKeg`s, and upright oak `OilPressVat`s with 20 fluted timber staves,
//!   beveled chimes, recessed paneled barrel-heads, 4 wrought-iron hoops, and grounded timber chock cradles.
//! - **Cast-Bronze Fire-Water Cistern (`太平水缸`)** replacing the oversized smooth metallic-teal
//!   `WaterCistern` cauldron with a waist-high carved bluestone plinth, lathed patinated cast-iron/bronze
//!   vessel with equatorial molding bands, twin *pushou* (`铺首衔环`) brass ring lugs, recessed dark
//!   tranquil water surface, and slatted cedar dust-cover + wooden ladle.
//! - **Sculpted Articulated Feathered River Egrets (`白鹭`)** with solid closed cambered airfoil
//!   inner/outer wings, 5 fanned primary pinions, S-curved neck/amber bill, trailing slate legs,
//!   strictly elevated above Qinghe roof/bridge/watchtower clearance (`>= 16.5 m`), plus poised
//!   perched river egrets resting naturally on timber canal mooring pilings.

use crate::foliage_arch::with_tangents;
use crate::textures::ProceduralTextures;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Coopered horizontal cargo cask outer length (meters).
pub const CASK_LENGTH_M: f32 = 0.74;
/// Coopered cargo cask maximum belly radius (meters, `0.51 m` diameter vs old `0.76 m`).
pub const CASK_BELLY_RADIUS_M: f32 = 0.255;
/// Coopered cargo cask tapered chime-end radius (meters).
pub const CASK_CHIME_RADIUS_M: f32 = 0.205;
/// Horizontal cargo cask axis height above ground when cradled on its timber chocks (meters).
pub const CASK_CRADLED_CENTER_Y_M: f32 = 0.295;
/// Individual timber staves sculpted around every coopered cask circumference.
pub const CASK_STAVE_COUNT: usize = 20;

/// Sculpted Northern Song street fire-water cistern (`太平水缸`) outer rim radius (meters; `0.98 m` dia).
pub const CISTERN_OUTER_RADIUS_M: f32 = 0.49;
/// Sculpted Northern Song street fire-water cistern total waist-high height (meters).
pub const CISTERN_TOTAL_HEIGHT_M: f32 = 0.80;
/// Carved octagonal bluestone plinth height beneath the street fire-water cistern (meters).
pub const CISTERN_PLINTH_HEIGHT_M: f32 = 0.14;

/// Sculpted upright oiled-oak press vat outer rim radius (meters).
pub const OIL_VAT_OUTER_RADIUS_M: f32 = 0.40;
/// Sculpted upright oiled-oak press vat height (meters).
pub const OIL_VAT_TOTAL_HEIGHT_M: f32 = 0.78;

/// Minimum guaranteed flying altitude for Qinghe canal river egrets (meters), strictly clearing
/// arched bridge canopies (~5.5 m), 2F shop roof ridges (~9.5 m), willows (~11 m), & watchtower (~13.8 m).
pub const EGRET_MIN_ROOF_CLEARANCE_M: f32 = 16.5;
/// Vertical soaring bob amplitude for Qinghe river egrets (meters).
pub const EGRET_VERTICAL_BOB_AMPLITUDE_M: f32 = 0.35;
/// Curated aerial flock count over Qinghe canal (down from 12 cluttered bridge-level birds).
pub const QINGHE_SOARING_EGRET_COUNT: usize = 5;
/// Spanwise offset from body centerline to the articulated outer-wing wrist hinge (meters).
pub const EGRET_WRIST_SPAN_M: f32 = 0.42;

/// Enforces strict roof/bridge/eave clearance for any soaring river egret (including bob trough).
#[inline]
#[must_use]
pub fn enforce_egret_roof_clearance(base_height_m: f32) -> f32 {
    base_height_m.max(EGRET_MIN_ROOF_CLEARANCE_M + EGRET_VERTICAL_BOB_AMPLITUDE_M)
}

/// Evaluates natural alternating wingbeat bursts & graceful outstretched glides for articulated
/// 2-stage river egret wings (`inner_flap_rad`, `outer_wrist_rad`, `bank_roll_rad`).
#[derive(Clone, Copy, Debug)]
pub struct EgretWingKinematics {
    pub inner_flap_rad: f32,
    pub outer_wrist_rad: f32,
    pub glide_factor: f32,
}

/// Smooth avian wingbeat + glide cycle: alternates 4–5 rhythmic beats with calm thermal glides.
#[inline]
#[must_use]
pub fn eval_egret_wingbeat(phase: f32, t: f32) -> EgretWingKinematics {
    // Slow ~7.5 s burst-vs-glide envelope in [0.18, 1.0] so birds glide naturally between beats.
    let cycle = (t * 0.84 + phase * 1.15).sin();
    let glide_factor = (0.5 + 0.5 * cycle).clamp(0.0, 1.0);
    let active_amp = 0.16 + 0.84 * (1.0 - glide_factor * 0.78);
    let stroke = t * 5.2 + phase * 1.7;
    // Slight upward glide dihedral (+0.09 rad) when soaring; deep fluid flap when beating.
    let inner_flap_rad =
        (stroke.sin() * 0.40 * active_amp + 0.085 * glide_factor).clamp(-0.48, 0.50);
    // Outer pinion wrist trails inner beat by ~0.58 rad for natural whip-flexion.
    let outer_wrist_rad =
        ((stroke - 0.58).sin() * 0.46 * active_amp - 0.05 * glide_factor).clamp(-0.56, 0.56);
    EgretWingKinematics {
        inner_flap_rad,
        outer_wrist_rad,
        glide_factor,
    }
}

/// Shared procedural meshes & calibrated Northern Song PBR materials for street/dock props & egrets.
pub struct StreetPropAssets {
    pub cask_body: Handle<Mesh>,
    pub cask_hoops: Handle<Mesh>,
    pub cask_cradle: Handle<Mesh>,
    pub cask_bung: Handle<Mesh>,
    pub cask_wood_mat: Handle<StandardMaterial>,
    pub cask_cradle_mat: Handle<StandardMaterial>,
    pub hoop_iron_mat: Handle<StandardMaterial>,
    pub keg_vermilion_mat: Handle<StandardMaterial>,

    pub cistern_plinth: Handle<Mesh>,
    pub cistern_vessel: Handle<Mesh>,
    pub cistern_handles: Handle<Mesh>,
    pub cistern_water: Handle<Mesh>,
    pub cistern_cover: Handle<Mesh>,
    pub cistern_plinth_mat: Handle<StandardMaterial>,
    pub cistern_bronze_mat: Handle<StandardMaterial>,
    pub cistern_brass_mat: Handle<StandardMaterial>,
    pub cistern_water_mat: Handle<StandardMaterial>,
    pub cistern_cedar_mat: Handle<StandardMaterial>,

    pub oil_vat_body: Handle<Mesh>,
    pub oil_vat_hoops: Handle<Mesh>,
    pub oil_vat_yoke: Handle<Mesh>,
    pub oil_vat_liquid: Handle<Mesh>,
    pub oil_vat_wood_mat: Handle<StandardMaterial>,
    pub oil_vat_liquid_mat: Handle<StandardMaterial>,

    pub egret_body: Handle<Mesh>,
    pub egret_inner_l: Handle<Mesh>,
    pub egret_inner_r: Handle<Mesh>,
    pub egret_outer_l: Handle<Mesh>,
    pub egret_outer_r: Handle<Mesh>,
    pub perched_egret: Handle<Mesh>,
    pub piling_mesh: Handle<Mesh>,
    pub piling_rope_mesh: Handle<Mesh>,
    pub piling_wood_mat: Handle<StandardMaterial>,
    pub piling_rope_mat: Handle<StandardMaterial>,
}

impl StreetPropAssets {
    pub fn build(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        tex: &ProceduralTextures,
    ) -> Self {
        let cask_wood_mat =
            tex.oak_timber
                .to_material(materials, Color::srgb(0.90, 0.74, 0.54), 0.76, 0.0);
        let cask_cradle_mat =
            tex.aged_wood
                .to_material(materials, Color::srgb(0.60, 0.44, 0.30), 0.86, 0.0);
        let hoop_iron_mat =
            tex.bare_steel
                .to_material(materials, Color::srgb(0.24, 0.25, 0.27), 0.42, 0.80);
        let keg_vermilion_mat =
            tex.aged_wood
                .to_material(materials, Color::srgb(0.76, 0.22, 0.15), 0.64, 0.0);

        let cistern_plinth_mat =
            tex.cinema_ashlar_wall
                .to_material(materials, Color::srgb(0.76, 0.74, 0.69), 0.84, 0.0);
        // Warm antique patinated Song cast-bronze — clearly readable relief bands, zero neon-teal glare!
        let cistern_bronze_mat =
            tex.brass
                .to_material(materials, Color::srgb(0.46, 0.40, 0.30), 0.48, 0.58);
        let cistern_brass_mat =
            tex.brass
                .to_material(materials, Color::srgb(0.84, 0.68, 0.38), 0.34, 0.76);
        let cistern_water_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.11, 0.24, 0.25),
            normal_map_texture: Some(tex.water_normal.clone()),
            perceptual_roughness: 0.18,
            metallic: 0.0,
            reflectance: 0.44,
            ..default()
        });
        let cistern_cedar_mat =
            tex.oak_timber
                .to_material(materials, Color::srgb(0.86, 0.72, 0.52), 0.78, 0.0);

        let oil_vat_wood_mat =
            tex.oak_timber
                .to_material(materials, Color::srgb(0.56, 0.39, 0.25), 0.76, 0.0);
        let oil_vat_liquid_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.09, 0.03),
            normal_map_texture: Some(tex.water_normal.clone()),
            perceptual_roughness: 0.14,
            metallic: 0.0,
            reflectance: 0.48,
            ..default()
        });

        let piling_wood_mat =
            tex.oak_timber
                .to_material(materials, Color::srgb(0.68, 0.54, 0.38), 0.84, 0.0);
        let piling_rope_mat =
            tex.linen_fabric
                .to_material(materials, Color::srgb(0.78, 0.68, 0.50), 0.90, 0.0);

        Self {
            cask_body: meshes.add(build_staved_cask_body_mesh()),
            cask_hoops: meshes.add(build_cask_iron_hoops_mesh()),
            cask_cradle: meshes.add(build_cask_chock_cradle_mesh()),
            cask_bung: meshes.add(build_cask_bung_mesh()),
            cask_wood_mat,
            cask_cradle_mat,
            hoop_iron_mat,
            keg_vermilion_mat,

            cistern_plinth: meshes.add(build_cistern_stone_plinth_mesh()),
            cistern_vessel: meshes.add(build_cistern_bronze_cauldron_mesh()),
            cistern_handles: meshes.add(build_cistern_brass_handles_mesh()),
            cistern_water: meshes.add(build_cistern_water_disc_mesh()),
            cistern_cover: meshes.add(build_cistern_cedar_cover_and_ladle_mesh()),
            cistern_plinth_mat,
            cistern_bronze_mat,
            cistern_brass_mat,
            cistern_water_mat,
            cistern_cedar_mat,

            oil_vat_body: meshes.add(build_oil_press_vat_body_mesh()),
            oil_vat_hoops: meshes.add(build_oil_press_vat_hoops_mesh()),
            oil_vat_yoke: meshes.add(build_oil_press_vat_yoke_mesh()),
            oil_vat_liquid: meshes.add(build_disc_mesh(0.345, 0.67, 24, [0.95, 0.92, 0.88, 1.0])),
            oil_vat_wood_mat,
            oil_vat_liquid_mat,

            egret_body: meshes.add(build_sculpted_egret_body_mesh()),
            egret_inner_l: meshes.add(build_sculpted_egret_inner_wing_mesh(-1.0)),
            egret_inner_r: meshes.add(build_sculpted_egret_inner_wing_mesh(1.0)),
            egret_outer_l: meshes.add(build_sculpted_egret_outer_wing_mesh(-1.0)),
            egret_outer_r: meshes.add(build_sculpted_egret_outer_wing_mesh(1.0)),
            perched_egret: meshes.add(build_perched_egret_mesh()),
            piling_mesh: meshes.add(build_mooring_piling_mesh()),
            piling_rope_mesh: meshes.add(build_piling_rope_collar_mesh()),
            piling_wood_mat,
            piling_rope_mat,
        }
    }
}

/// Calibrated soft parchment-ivory feather `StandardMaterial` for Qinghe river egrets (never clips pure white).
#[inline]
pub fn egret_plumage_material() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.90, 0.89, 0.85),
        perceptual_roughness: 0.74,
        metallic: 0.0,
        ..default()
    }
}

/// Spawns a finely proportioned, chocked horizontal Northern Song staved cargo cask (`CargoBale`).
pub fn spawn_cargo_cask(parent: &mut ChildSpawnerCommands, assets: &StreetPropAssets) {
    // Grounded dark-timber chock cradle (`y = 0.0..0.115 m`)
    parent.spawn((
        Mesh3d(assets.cask_cradle.clone()),
        MeshMaterial3d(assets.cask_cradle_mat.clone()),
        Transform::IDENTITY,
    ));
    // Horizontal coopered 20-stave walnut cask + 4 wrought-iron hoops + bung plug
    let cask_tf = Transform::from_xyz(0.0, CASK_CRADLED_CENTER_Y_M, 0.0)
        .with_rotation(Quat::from_rotation_z(FRAC_PI_2));
    parent.spawn((
        Mesh3d(assets.cask_body.clone()),
        MeshMaterial3d(assets.cask_wood_mat.clone()),
        cask_tf,
    ));
    parent.spawn((
        Mesh3d(assets.cask_hoops.clone()),
        MeshMaterial3d(assets.hoop_iron_mat.clone()),
        cask_tf,
    ));
    parent.spawn((
        Mesh3d(assets.cask_bung.clone()),
        MeshMaterial3d(assets.cask_cradle_mat.clone()),
        Transform::from_xyz(0.0, CASK_CRADLED_CENTER_Y_M + CASK_BELLY_RADIUS_M, 0.0),
    ));
}

/// Spawns a sculpted upright vermilion-lacquer Northern Song gunpowder keg (`PowderKeg`).
pub fn spawn_powder_keg(
    parent: &mut ChildSpawnerCommands,
    assets: &StreetPropAssets,
    cone_m: &Handle<Mesh>,
    fire_core_mat: &Handle<StandardMaterial>,
) {
    let tf =
        Transform::from_xyz(0.0, CASK_LENGTH_M * 0.5, 0.0).with_scale(Vec3::new(0.92, 1.04, 0.92));
    parent.spawn((
        Mesh3d(assets.cask_body.clone()),
        MeshMaterial3d(assets.keg_vermilion_mat.clone()),
        tf,
    ));
    parent.spawn((
        Mesh3d(assets.cask_hoops.clone()),
        MeshMaterial3d(assets.hoop_iron_mat.clone()),
        tf,
    ));
    parent.spawn((
        Mesh3d(assets.cask_bung.clone()),
        MeshMaterial3d(assets.cask_cradle_mat.clone()),
        Transform::from_xyz(0.0, CASK_LENGTH_M * 1.02, 0.0),
    ));
    parent.spawn((
        Mesh3d(cone_m.clone()),
        MeshMaterial3d(fire_core_mat.clone()),
        Transform::from_xyz(0.0, CASK_LENGTH_M * 1.04 + 0.11, 0.0)
            .with_scale(Vec3::new(0.085, 0.19, 0.085)),
    ));
}

/// Spawns a sculpted waist-high Northern Song cast-bronze fire-water cistern (`WaterCistern`).
pub fn spawn_water_cistern(parent: &mut ChildSpawnerCommands, assets: &StreetPropAssets) {
    parent.spawn((
        Mesh3d(assets.cistern_plinth.clone()),
        MeshMaterial3d(assets.cistern_plinth_mat.clone()),
        Transform::IDENTITY,
    ));
    parent.spawn((
        Mesh3d(assets.cistern_vessel.clone()),
        MeshMaterial3d(assets.cistern_bronze_mat.clone()),
        Transform::IDENTITY,
    ));
    parent.spawn((
        Mesh3d(assets.cistern_handles.clone()),
        MeshMaterial3d(assets.cistern_brass_mat.clone()),
        Transform::IDENTITY,
    ));
    parent.spawn((
        Mesh3d(assets.cistern_water.clone()),
        MeshMaterial3d(assets.cistern_water_mat.clone()),
        Transform::IDENTITY,
    ));
    parent.spawn((
        Mesh3d(assets.cistern_cover.clone()),
        MeshMaterial3d(assets.cistern_cedar_mat.clone()),
        Transform::IDENTITY,
    ));
}

/// Spawns a sculpted upright oiled-oak oil-press vat (`OilPressVat`).
pub fn spawn_oil_press_vat(parent: &mut ChildSpawnerCommands, assets: &StreetPropAssets) {
    parent.spawn((
        Mesh3d(assets.oil_vat_body.clone()),
        MeshMaterial3d(assets.oil_vat_wood_mat.clone()),
        Transform::IDENTITY,
    ));
    parent.spawn((
        Mesh3d(assets.oil_vat_hoops.clone()),
        MeshMaterial3d(assets.hoop_iron_mat.clone()),
        Transform::IDENTITY,
    ));
    parent.spawn((
        Mesh3d(assets.oil_vat_yoke.clone()),
        MeshMaterial3d(assets.cask_cradle_mat.clone()),
        Transform::IDENTITY,
    ));
    parent.spawn((
        Mesh3d(assets.oil_vat_liquid.clone()),
        MeshMaterial3d(assets.oil_vat_liquid_mat.clone()),
        Transform::IDENTITY,
    ));
}

/// Spawns timber canal mooring pilings at Qinghe pier water corners with 2 gracefully perched
/// sculpted river egrets watching the canal (zero floating or bridge-roof clipping).
pub fn spawn_canal_mooring_pilings_and_perched_egrets(
    commands: &mut Commands,
    materials: &mut Assets<StandardMaterial>,
    assets: &StreetPropAssets,
) {
    let perched_mat = materials.add(egret_plumage_material());
    // Outer water-facing corners of Qinghe's timber mooring piers (`settlement.rs:1578-1597`).
    let pilings: [(f32, f32, Option<f32>); 4] = [
        (-12.78, 14.02, Some(0.55)), // West pier east-water corner (perched egret looking across canal)
        (-18.02, 14.02, None),       // West pier west-water corner
        (3.78, 14.12, Some(-0.72)), // Central-east pier west-water corner (perched egret near bridge)
        (9.62, 14.12, None),        // Central-east pier east-water corner
    ];
    for (px, pz, bird_yaw) in pilings {
        commands
            .spawn((
                crate::world_render::OverworldGroundSlab,
                Transform::from_xyz(px, 0.0, pz),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(assets.piling_mesh.clone()),
                    MeshMaterial3d(assets.piling_wood_mat.clone()),
                    Transform::IDENTITY,
                ));
                p.spawn((
                    Mesh3d(assets.piling_rope_mesh.clone()),
                    MeshMaterial3d(assets.piling_rope_mat.clone()),
                    Transform::IDENTITY,
                ));
                if let Some(yaw) = bird_yaw {
                    p.spawn((
                        Mesh3d(assets.perched_egret.clone()),
                        MeshMaterial3d(perched_mat.clone()),
                        Transform::from_xyz(0.0, 0.62, 0.0)
                            .with_rotation(Quat::from_rotation_y(yaw)),
                    ));
                }
            });
    }
}

// =========================================================================
// LOW-LEVEL MESH BUILDER UTILITIES (Outward Normals + UVs + Vertex AO + Tangents)
// =========================================================================

#[derive(Default)]
struct MeshBuf {
    pos: Vec<[f32; 3]>,
    norm: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

impl MeshBuf {
    fn push_quad(&mut self, pts: [Vec3; 4], uvs: [[f32; 2]; 4], col: [f32; 4]) {
        let [a, b, c, _] = pts;
        let n = (b - a).cross(c - a).normalize_or_zero();
        let n = if n.length_squared() < 1e-5 {
            Vec3::Y
        } else {
            n
        };
        let base = self.pos.len() as u32;
        for i in 0..4 {
            self.pos.push(pts[i].to_array());
            self.norm.push(n.to_array());
            self.uv.push(uvs[i]);
            self.col.push(col);
        }
        self.idx
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn push_box(&mut self, center: Vec3, size: Vec3, col: [f32; 4]) {
        let h = size * 0.5;
        let corners = [
            center + Vec3::new(-h.x, -h.y, -h.z),
            center + Vec3::new(h.x, -h.y, -h.z),
            center + Vec3::new(h.x, h.y, -h.z),
            center + Vec3::new(-h.x, h.y, -h.z),
            center + Vec3::new(-h.x, -h.y, h.z),
            center + Vec3::new(h.x, -h.y, h.z),
            center + Vec3::new(h.x, h.y, h.z),
            center + Vec3::new(-h.x, h.y, h.z),
        ];
        // Six outward-wound CCW faces
        let faces: [([usize; 4], f32, f32); 6] = [
            ([4, 5, 6, 7], size.x, size.y), // +Z
            ([1, 0, 3, 2], size.x, size.y), // -Z
            ([5, 1, 2, 6], size.z, size.y), // +X
            ([0, 4, 7, 3], size.z, size.y), // -X
            ([7, 6, 2, 3], size.x, size.z), // +Y
            ([0, 1, 5, 4], size.x, size.z), // -Y
        ];
        for (f, uw, vh) in faces {
            let su = (uw * 1.8).max(0.25);
            let sv = (vh * 1.8).max(0.25);
            self.push_quad(
                [corners[f[0]], corners[f[1]], corners[f[2]], corners[f[3]]],
                [[0.0, 0.0], [su, 0.0], [su, sv], [0.0, sv]],
                col,
            );
        }
    }

    /// Appends a smooth surface of revolution around the Y axis (`profile`: `(y, radius, shade)`).
    fn push_lathe(&mut self, profile: &[(f32, f32, f32)], sides: usize, u_repeat: f32) {
        let rings = profile.len();
        if rings < 2 || sides < 3 {
            return;
        }
        let base = self.pos.len() as u32;
        let stride = (sides + 1) as u32;
        let mut arc = vec![0.0f32; rings];
        for r in 1..rings {
            let dy = profile[r].0 - profile[r - 1].0;
            let dr = profile[r].1 - profile[r - 1].1;
            arc[r] = arc[r - 1] + dy.hypot(dr);
        }
        for (ri, &(y, rad, shade)) in profile.iter().enumerate() {
            let (dy, dr) = if ri == 0 {
                (profile[1].0 - y, profile[1].1 - rad)
            } else if ri + 1 == rings {
                (y - profile[ri - 1].0, rad - profile[ri - 1].1)
            } else {
                (
                    profile[ri + 1].0 - profile[ri - 1].0,
                    profile[ri + 1].1 - profile[ri - 1].1,
                )
            };
            // Outward radial normal perpendicular to profile tangent `(dr, dy)`
            let n_rad = dy;
            let n_y = -dr;
            let n_len = n_rad.hypot(n_y).max(1e-5);
            let (nr, ny) = (n_rad / n_len, n_y / n_len);
            let col = [shade, shade, shade, 1.0];
            for s in 0..=sides {
                let frac = s as f32 / sides as f32;
                let a = frac * TAU;
                let (ca, sa) = (a.cos(), a.sin());
                self.pos.push([ca * rad, y, sa * rad]);
                self.norm.push([ca * nr, ny, sa * nr]);
                self.uv.push([frac * u_repeat, arc[ri] * 2.2]);
                self.col.push(col);
            }
        }
        for ri in 0..(rings - 1) as u32 {
            let row0 = base + ri * stride;
            let row1 = base + (ri + 1) * stride;
            for s in 0..sides as u32 {
                // Outward-facing CCW when profile ascends in Y
                self.idx.extend_from_slice(&[
                    row0 + s,
                    row1 + s,
                    row1 + s + 1,
                    row0 + s,
                    row1 + s + 1,
                    row0 + s + 1,
                ]);
            }
        }
    }

    /// Appends a smooth closed lofted tube along arbitrary 3D stations `(center, rx, ry, col)`.
    fn push_elliptic_tube(
        &mut self,
        stations: &[(Vec3, f32, f32, [f32; 4])],
        sides: usize,
        axis_hint: Vec3,
    ) {
        let n = stations.len();
        if n < 2 || sides < 3 {
            return;
        }
        let base = self.pos.len() as u32;
        let stride = (sides + 1) as u32;
        for (si, &(c, rx, ry, col)) in stations.iter().enumerate() {
            let tang = if si == 0 {
                (stations[1].0 - c).normalize_or_zero()
            } else if si + 1 == n {
                (c - stations[si - 1].0).normalize_or_zero()
            } else {
                (stations[si + 1].0 - stations[si - 1].0).normalize_or_zero()
            };
            let tang = if tang.length_squared() < 1e-5 {
                Vec3::X
            } else {
                tang
            };
            let right = if tang.cross(axis_hint).length_squared() > 1e-4 {
                tang.cross(axis_hint).normalize()
            } else {
                tang.cross(Vec3::Z).normalize()
            };
            let up = right.cross(tang).normalize();
            let v = si as f32 / (n - 1) as f32;
            for k in 0..=sides {
                let frac = k as f32 / sides as f32;
                let a = frac * TAU;
                let (ca, sa) = (a.cos(), a.sin());
                let offset = right * (ca * rx) + up * (sa * ry);
                let normal =
                    (right * (ca / rx.max(0.002)) + up * (sa / ry.max(0.002))).normalize_or_zero();
                let normal = if normal.length_squared() < 1e-5 {
                    up
                } else {
                    normal
                };
                self.pos.push((c + offset).to_array());
                self.norm.push(normal.to_array());
                self.uv.push([frac, v]);
                self.col.push(col);
            }
        }
        for si in 0..(n - 1) as u32 {
            let r0 = base + si * stride;
            let r1 = base + (si + 1) * stride;
            for k in 0..sides as u32 {
                // Outward CCW winding matching `right = tang x hint`, `up = right x tang`
                self.idx.extend_from_slice(&[
                    r0 + k,
                    r1 + k + 1,
                    r0 + k + 1,
                    r0 + k,
                    r1 + k,
                    r1 + k + 1,
                ]);
            }
        }
    }

    fn finish(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.norm);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uv);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.col);
        mesh.insert_indices(Indices::U32(self.idx));
        with_tangents(mesh)
    }
}

/// Evaluates the classic convex coopered barrel radius at normalized axial coordinate `u in [-1, 1]`.
#[inline]
pub fn coopered_cask_radius(u: f32) -> f32 {
    let uc = u.clamp(-1.0, 1.0);
    CASK_CHIME_RADIUS_M + (CASK_BELLY_RADIUS_M - CASK_CHIME_RADIUS_M) * (1.0 - uc * uc).powf(0.85)
}

/// Builds a 20-stave fluted coopered wooden cask body centered at `y = 0` (`[-L/2, +L/2]`) with
/// convex bilge, beveled chime rims, and deeply recessed paneled barrel-heads at both ends.
pub fn build_staved_cask_body_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let half_l = CASK_LENGTH_M * 0.5;
    let ring_us: [f32; 9] = [-1.0, -0.84, -0.58, -0.28, 0.0, 0.28, 0.58, 0.84, 1.0];
    let sub_per_stave = 3usize;
    let total_cols = CASK_STAVE_COUNT * sub_per_stave;

    // 1. Fluted 20-stave outer barrel wall
    let base = b.pos.len() as u32;
    let stride = (total_cols + 1) as u32;
    for (ri, &u) in ring_us.iter().enumerate() {
        let y = u * half_l;
        let base_r = coopered_cask_radius(u);
        let dr_du = if ri == 0 {
            coopered_cask_radius(ring_us[1]) - base_r
        } else if ri + 1 == ring_us.len() {
            base_r - coopered_cask_radius(ring_us[ri - 1])
        } else {
            (coopered_cask_radius(ring_us[ri + 1]) - coopered_cask_radius(ring_us[ri - 1])) * 0.5
        };
        let end_ao = 0.86 + 0.14 * (1.0 - u * u);
        for c in 0..=total_cols {
            let frac = c as f32 / total_cols as f32;
            let ang = frac * TAU;
            let in_stave = c % sub_per_stave;
            // Stave seam groove at `in_stave == 0`, subtle convex plank crown at `1, 2`
            let (groove_dr, stave_ao) = if in_stave == 0 {
                (-0.0032, 0.78)
            } else {
                (0.0012, 1.0)
            };
            let r = base_r + groove_dr;
            let shade = stave_ao * end_ao;
            let (ca, sa) = (ang.cos(), ang.sin());
            let n = Vec3::new(ca, -dr_du * 0.65, sa).normalize();
            b.pos.push([ca * r, y, sa * r]);
            b.norm.push(n.to_array());
            b.uv.push([frac * 3.0, (u + 1.0) * 1.1]);
            b.col.push([shade, shade * 0.97, shade * 0.93, 1.0]);
        }
    }
    for ri in 0..(ring_us.len() - 1) as u32 {
        let r0 = base + ri * stride;
        let r1 = base + (ri + 1) * stride;
        for c in 0..total_cols as u32 {
            b.idx
                .extend_from_slice(&[r0 + c, r1 + c, r1 + c + 1, r0 + c, r1 + c + 1, r0 + c + 1]);
        }
    }

    // 2. Beveled chime lip & recessed paneled timber head at both ends (`sign = ±1`)
    let rim_r = CASK_CHIME_RADIUS_M;
    let inner_r = CASK_CHIME_RADIUS_M - 0.022;
    let recess = 0.028;
    for sign in [-1.0f32, 1.0f32] {
        let y_lip = sign * half_l;
        let y_head = sign * (half_l - recess);
        // Beveled lip ring + inner chime collar wall
        let cap_profile: [(f32, f32, f32); 4] = if sign > 0.0 {
            [
                (y_lip, rim_r, 0.86),
                (y_lip, inner_r, 0.78),
                (y_head, inner_r - 0.003, 0.62),
                (y_head, 0.004, 0.84),
            ]
        } else {
            [
                (y_head, 0.004, 0.84),
                (y_head, inner_r - 0.003, 0.62),
                (y_lip, inner_r, 0.78),
                (y_lip, rim_r, 0.86),
            ]
        };
        b.push_lathe(&cap_profile, CASK_STAVE_COUNT, 2.0);
        // Subtle raised recessed head battens across the sunken lid for crisp end-grain detail
        for &bx in &[-0.075f32, 0.0, 0.075] {
            b.push_box(
                Vec3::new(bx, y_head + sign * 0.004, 0.0),
                Vec3::new(0.012, 0.008, inner_r * 1.52),
                [0.62, 0.59, 0.55, 1.0],
            );
        }
    }

    b.finish()
}

/// Builds 4 sculpted wrought-iron hoops (2 chime hoops + 2 quarter hoops with seam rivet bosses)
/// closely hugging the coopered wooden cask profile.
pub fn build_cask_iron_hoops_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let half_l = CASK_LENGTH_M * 0.5;
    let hoop_specs: [(f32, f32); 4] =
        [(-0.86, 0.036), (-0.42, 0.032), (0.42, 0.032), (0.86, 0.036)];
    for (u_center, width) in hoop_specs {
        let half_w = width * 0.5;
        let y0 = u_center * half_l - half_w;
        let y1 = u_center * half_l + half_w;
        let r0 = coopered_cask_radius((y0 / half_l).clamp(-1.0, 1.0));
        let r1 = coopered_cask_radius((y1 / half_l).clamp(-1.0, 1.0));
        let thick = 0.0065;
        let profile = [
            (y0, r0 - 0.002, 0.74),
            (y0, r0 + thick, 0.92),
            (y1, r1 + thick, 0.98),
            (y1, r1 - 0.002, 0.76),
        ];
        b.push_lathe(&profile, 28, 2.0);
        // Subtle wrought-iron overlap rivet lug
        let rm = 0.5 * (r0 + r1) + thick + 0.003;
        b.push_box(
            Vec3::new(rm, u_center * half_l, 0.0),
            Vec3::new(0.010, width * 0.85, 0.026),
            [0.82, 0.82, 0.84, 1.0],
        );
    }
    b.finish()
}

/// Builds a grounded notched dark-timber skid cradle (`垫木枕`) seated solidly at `y = 0.0` beneath
/// horizontal dock & street cargo casks.
pub fn build_cask_chock_cradle_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let wood_col = [0.92, 0.90, 0.87, 1.0];
    let shadow_col = [0.76, 0.74, 0.71, 1.0];
    // Twin cross skid rails under the cask quarter hoops (`x = ±0.20 m`)
    for &sx in &[-0.20f32, 0.20] {
        // Low ground runner bar
        b.push_box(
            Vec3::new(sx, 0.026, 0.0),
            Vec3::new(0.085, 0.052, 0.46),
            shadow_col,
        );
        // Left & right angled wedge chock blocks cradling the bilge curve
        for &sz in &[-0.175f32, 0.175] {
            b.push_box(
                Vec3::new(sx, 0.084, sz),
                Vec3::new(0.080, 0.068, 0.115),
                wood_col,
            );
        }
    }
    // Longitudinal tie-battens locking the two skids together
    for &sz in &[-0.185f32, 0.185] {
        b.push_box(
            Vec3::new(0.0, 0.022, sz),
            Vec3::new(0.50, 0.044, 0.055),
            shadow_col,
        );
    }
    b.finish()
}

/// Builds a chamfered wooden bung plug seated in the cask bilge or keg lid.
pub fn build_cask_bung_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    b.push_lathe(
        &[
            (-0.008, 0.032, 0.72),
            (0.012, 0.030, 0.94),
            (0.022, 0.024, 1.00),
            (0.022, 0.002, 0.90),
        ],
        12,
        1.0,
    );
    b.finish()
}

/// Builds the carved 8-sided Northern Song bluestone pedestal (`青石须弥座`, `h = 0.14 m`) under
/// the street fire-water cistern (`WaterCistern`).
pub fn build_cistern_stone_plinth_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let profile = [
        (0.000, 0.465, 0.78),
        (0.044, 0.465, 0.90),
        (0.058, 0.422, 0.85),
        (0.072, 0.386, 0.76), // recessed waist neck (xumizuo molding)
        (0.106, 0.386, 0.80),
        (0.120, 0.432, 0.95),
        (CISTERN_PLINTH_HEIGHT_M, 0.426, 0.98),
        (CISTERN_PLINTH_HEIGHT_M, 0.004, 0.84),
    ];
    b.push_lathe(&profile, 8, 2.0);
    b.finish()
}

/// Builds the lathed 28-segment cast-bronze/cast-iron Northern Song fire-water cauldron (`太平水缸`)
/// with tapered foot, raised equatorial molding hoops, thickened rolled rim, and recessed dark cavity.
pub fn build_cistern_bronze_cauldron_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let profile = [
        (0.135, 0.320, 0.76), // seated flush on bluestone plinth
        (0.180, 0.368, 0.84),
        (0.255, 0.430, 0.92),
        (0.335, 0.462, 0.97),
        // Lower sculptural relief molding rib
        (0.352, 0.478, 1.00),
        (0.374, 0.478, 0.97),
        (0.390, 0.466, 0.90),
        (0.485, 0.472, 0.97),
        // Upper shoulder relief molding rib
        (0.572, 0.466, 0.92),
        (0.590, 0.480, 1.00),
        (0.612, 0.480, 0.96),
        (0.630, 0.452, 0.88),
        (0.695, 0.432, 0.86), // slight neck constriction
        // Thickened everted rolled cauldron lip (`r = 0.49 m`, `y = 0.80 m`)
        (0.750, 0.485, 0.98),
        (0.782, CISTERN_OUTER_RADIUS_M, 1.00),
        (CISTERN_TOTAL_HEIGHT_M, 0.468, 0.97),
        (CISTERN_TOTAL_HEIGHT_M, 0.424, 0.88),
        // Deep shadowed interior rim wall descending beneath recessed water disc
        (0.750, 0.412, 0.68),
        (0.650, 0.404, 0.52),
    ];
    b.push_lathe(&profile, 28, 3.0);
    b.finish()
}

/// Builds twin symmetrical sculpted *pushou* (`铺首衔环`) brass shoulder lugs + hanging bronze rings
/// and a thin chased brass rim fillet band on the street fire-water cistern.
pub fn build_cistern_brass_handles_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let brass_hi = [1.0, 0.98, 0.92, 1.0];
    let brass_lo = [0.86, 0.82, 0.76, 1.0];

    // Chased brass collar band just beneath the rolled lip
    b.push_lathe(
        &[
            (0.712, 0.452, 0.86),
            (0.716, 0.464, 0.98),
            (0.736, 0.470, 1.00),
            (0.740, 0.458, 0.84),
        ],
        28,
        4.0,
    );

    // Twin symmetrical pushou bosses + hanging rings at ±X shoulder
    for sign in [-1.0f32, 1.0f32] {
        // Sculpted beast-mask lug boss
        b.push_box(
            Vec3::new(sign * 0.478, 0.545, 0.0),
            Vec3::new(0.052, 0.092, 0.098),
            brass_hi,
        );
        // Hanging bronze ring approximated by a clean 12-segment faceted torus loop
        let ring_center = Vec3::new(sign * 0.508, 0.472, 0.0);
        let major_r = 0.062f32;
        let minor_r = 0.013f32;
        let segs = 12usize;
        let mut ring_pts = Vec::with_capacity(segs + 1);
        for k in 0..=segs {
            let a = (k as f32 / segs as f32) * TAU;
            let p = ring_center + Vec3::new(0.0, a.cos() * major_r, a.sin() * major_r);
            ring_pts.push((p, minor_r, minor_r, brass_lo));
        }
        b.push_elliptic_tube(&ring_pts, 6, Vec3::X);
    }
    b.finish()
}

/// Builds the recessed tranquil water surface disc inside the street fire-water cistern (`y = 0.710 m`).
pub fn build_cistern_water_disc_mesh() -> Mesh {
    build_disc_mesh(0.410, 0.710, 28, [0.94, 0.96, 0.98, 1.0])
}

/// Builds a half-moon slatted cedar dust-cover and carved wooden fire-dipper ladle resting across
/// the rim of the street fire-water cistern (`太平水缸`).
pub fn build_cistern_cedar_cover_and_ladle_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let slat_col = [0.96, 0.94, 0.90, 1.0];
    let batten_col = [0.78, 0.74, 0.70, 1.0];
    let y_lid = CISTERN_TOTAL_HEIGHT_M + 0.012;
    // 4 curved-chord cedar cover slats spanning the rear half (`z in [-0.39, -0.04]`)
    for &(z_off, span_x) in &[
        (-0.08f32, 0.78f32),
        (-0.175, 0.74),
        (-0.27, 0.64),
        (-0.36, 0.46),
    ] {
        b.push_box(
            Vec3::new(0.0, y_lid, z_off),
            Vec3::new(span_x, 0.020, 0.082),
            slat_col,
        );
    }
    // Cross cleat battens & handle bar across the half-lid
    for &bx in &[-0.22f32, 0.22] {
        b.push_box(
            Vec3::new(bx, y_lid + 0.017, -0.22),
            Vec3::new(0.045, 0.016, 0.30),
            batten_col,
        );
    }
    b.push_box(
        Vec3::new(0.0, y_lid + 0.032, -0.22),
        Vec3::new(0.18, 0.022, 0.036),
        slat_col,
    );
    // Wooden dipper ladle handle resting diagonally across the open front half of the rim
    b.push_box(
        Vec3::new(0.08, y_lid + 0.010, 0.14),
        Vec3::new(0.56, 0.022, 0.030),
        batten_col,
    );
    b.push_box(
        Vec3::new(-0.17, y_lid - 0.014, 0.14),
        Vec3::new(0.13, 0.068, 0.125),
        slat_col,
    );
    b.finish()
}

/// Builds a sculpted upright oiled-oak press vat (`OilPressVat`) with 20 fluted staves & open rim.
pub fn build_oil_press_vat_body_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let profile = [
        (0.000, 0.335, 0.68),
        (0.050, 0.345, 0.78),
        (0.240, 0.382, 0.90),
        (0.480, 0.396, 0.96),
        (0.720, 0.392, 0.98),
        (OIL_VAT_TOTAL_HEIGHT_M, OIL_VAT_OUTER_RADIUS_M, 1.00),
        (OIL_VAT_TOTAL_HEIGHT_M, 0.352, 0.86),
        (0.640, 0.344, 0.56),
    ];
    b.push_lathe(&profile, 20, 3.0);
    b.finish()
}

/// Builds 3 dark wrought-iron binding hoops hugging the upright oil-press vat.
pub fn build_oil_press_vat_hoops_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    for &(y, r) in &[(0.14f32, 0.365f32), (0.42, 0.395), (0.68, 0.394)] {
        b.push_lathe(
            &[
                (y - 0.018, r - 0.002, 0.74),
                (y - 0.018, r + 0.008, 0.94),
                (y + 0.018, r + 0.008, 0.98),
                (y + 0.018, r - 0.002, 0.76),
            ],
            24,
            2.0,
        );
    }
    b.finish()
}

/// Builds a mortised oak crossbeam press yoke resting atop the upright oil-press vat.
pub fn build_oil_press_vat_yoke_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let col = [0.90, 0.88, 0.84, 1.0];
    b.push_box(
        Vec3::new(0.0, OIL_VAT_TOTAL_HEIGHT_M + 0.036, 0.0),
        Vec3::new(0.86, 0.072, 0.095),
        col,
    );
    for &sx in &[-0.38f32, 0.38] {
        b.push_box(
            Vec3::new(sx, OIL_VAT_TOTAL_HEIGHT_M - 0.012, 0.0),
            Vec3::new(0.065, 0.065, 0.145),
            col,
        );
    }
    b.finish()
}

fn build_disc_mesh(radius: f32, y: f32, sides: usize, col: [f32; 4]) -> Mesh {
    let mut b = MeshBuf::default();
    let center_idx = 0u32;
    b.pos.push([0.0, y, 0.0]);
    b.norm.push([0.0, 1.0, 0.0]);
    b.uv.push([0.5, 0.5]);
    b.col.push(col);
    for s in 0..=sides {
        let a = (s as f32 / sides as f32) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        b.pos.push([ca * radius, y, sa * radius]);
        b.norm.push([0.0, 1.0, 0.0]);
        b.uv.push([0.5 + ca * 0.5, 0.5 + sa * 0.5]);
        b.col
            .push([col[0] * 0.85, col[1] * 0.85, col[2] * 0.85, 1.0]);
    }
    for s in 0..sides as u32 {
        b.idx.extend_from_slice(&[center_idx, 1 + s + 1, 1 + s]);
    }
    b.finish()
}

// =========================================================================
// SCULPTED ARTICULATED FEATHERED RIVER EGRETS & CANAL MOORING PILINGS
// =========================================================================

/// Builds a sculpted closed-volume feathered river-egret body (flying along `+X`, dorsal `+Y`)
/// with streamlined breast, S-curved retracted neck, head + crown plume, amber-ochre slender bill,
/// layered fanned tail feathers, and dark-slate trailing legs.
pub fn build_sculpted_egret_body_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let ivory = [0.96, 0.95, 0.92, 1.0];
    let mantle = [0.85, 0.86, 0.88, 1.0];
    let beak = [0.84, 0.60, 0.24, 1.0];
    let leg = [0.22, 0.23, 0.26, 1.0];

    // 1. Streamlined feathered torso + S-curved retracted heron neck + head + amber bill
    let fuselage: [(Vec3, f32, f32, [f32; 4]); 11] = [
        (Vec3::new(-0.34, 0.005, 0.0), 0.018, 0.012, mantle),
        (Vec3::new(-0.20, 0.000, 0.0), 0.048, 0.042, ivory),
        (Vec3::new(-0.04, -0.008, 0.0), 0.072, 0.068, ivory),
        (Vec3::new(0.11, -0.004, 0.0), 0.066, 0.062, ivory),
        (Vec3::new(0.22, 0.012, 0.0), 0.036, 0.036, ivory),
        // Graceful retracted S-neck curve
        (Vec3::new(0.27, 0.045, 0.0), 0.025, 0.026, ivory),
        (Vec3::new(0.32, 0.068, 0.0), 0.024, 0.025, ivory),
        // Sculpted head & slender ochre-amber beak
        (Vec3::new(0.39, 0.074, 0.0), 0.030, 0.028, ivory),
        (Vec3::new(0.45, 0.070, 0.0), 0.016, 0.014, beak),
        (Vec3::new(0.55, 0.062, 0.0), 0.008, 0.007, beak),
        (Vec3::new(0.62, 0.056, 0.0), 0.003, 0.003, beak),
    ];
    b.push_elliptic_tube(&fuselage, 10, Vec3::Y);

    // 2. Delicate swept-back nuchal crown plume
    let plume: [(Vec3, f32, f32, [f32; 4]); 3] = [
        (Vec3::new(0.38, 0.095, 0.0), 0.009, 0.007, ivory),
        (Vec3::new(0.30, 0.112, 0.0), 0.006, 0.005, ivory),
        (Vec3::new(0.21, 0.106, 0.0), 0.003, 0.002, mantle),
    ];
    b.push_elliptic_tube(&plume, 5, Vec3::Y);

    // 3. Layered fanned tail feathers (5 overlapping solid wedge blades)
    for fi in -2i32..=2 {
        let f = fi as f32;
        let z_root = f * 0.012;
        let z_tip = f * 0.042;
        let len = 0.22 - f.abs() * 0.024;
        let y_off = 0.006 - f.abs() * 0.003;
        let tip = Vec3::new(-0.30 - len, y_off - 0.012, z_tip);
        let root = Vec3::new(-0.26, y_off, z_root);
        b.push_elliptic_tube(
            &[
                (root, 0.018, 0.006, ivory),
                (root.lerp(tip, 0.55), 0.024, 0.005, ivory),
                (tip, 0.010, 0.003, mantle),
            ],
            5,
            Vec3::Y,
        );
    }

    // 4. Twin slender dark-slate trailing legs tucked cleanly behind the tail
    for side in [-1.0f32, 1.0f32] {
        b.push_elliptic_tube(
            &[
                (Vec3::new(-0.14, -0.042, side * 0.028), 0.011, 0.011, leg),
                (Vec3::new(-0.38, -0.026, side * 0.024), 0.007, 0.007, leg),
                (Vec3::new(-0.62, -0.014, side * 0.020), 0.005, 0.005, leg),
            ],
            5,
            Vec3::Y,
        );
    }

    b.finish()
}

/// Builds a solid closed 3D cambered airfoil inner wing (`z = 0.0 .. side * EGRET_WRIST_SPAN_M`)
/// with thick rounded leading edge, convex dorsal coverts, and 5 scalloped trailing secondaries.
pub fn build_sculpted_egret_inner_wing_mesh(side: f32) -> Mesh {
    let mut b = MeshBuf::default();
    let span_stations: [(f32, f32, f32, f32, f32); 5] = [
        // (span_z, lead_x, trail_x, lift_y, thickness)
        (0.00, 0.14, -0.17, 0.015, 0.026),
        (0.11, 0.16, -0.18, 0.036, 0.024),
        (0.22, 0.15, -0.17, 0.052, 0.020),
        (0.32, 0.12, -0.16, 0.054, 0.017),
        (EGRET_WRIST_SPAN_M, 0.08, -0.15, 0.045, 0.014),
    ];
    // 8-point closed airfoil loop around chord (upper cambered coverts + lower concave underwing)
    let profile_t: [(f32, f32, f32); 8] = [
        (0.00, 0.00, 0.96),  // leading edge
        (0.22, 0.62, 1.00),  // dorsal crest
        (0.55, 0.50, 0.96),  // mid covert
        (0.85, 0.22, 0.90),  // aft covert
        (1.00, -0.02, 0.84), // trailing edge
        (0.75, -0.12, 0.72), // concave underwing aft
        (0.38, -0.18, 0.70), // underwing belly
        (0.12, -0.24, 0.78), // lower leading curve
    ];
    let base = b.pos.len() as u32;
    let ring_len = profile_t.len();
    let stride = (ring_len + 1) as u32;
    for (si, &(sp, lead, trail, lift, thick)) in span_stations.iter().enumerate() {
        let z = sp * side;
        let chord = lead - trail;
        let u = si as f32 / (span_stations.len() - 1) as f32;
        for k in 0..=ring_len {
            let (ct, ht, shade) = profile_t[k % ring_len];
            let x = lead - ct * chord;
            let y = lift + ht * thick;
            let nx = if ct < 0.05 {
                0.85
            } else if ct > 0.95 {
                -0.85
            } else {
                0.0
            };
            let ny = if k < 4 { 0.95 } else { -0.95 };
            let n = Vec3::new(nx, ny, 0.0).normalize();
            b.pos.push([x, y, z]);
            b.norm.push(n.to_array());
            b.uv.push([u, k as f32 / ring_len as f32]);
            b.col.push([shade, shade * 0.99, shade * 0.96, 1.0]);
        }
    }
    for si in 0..(span_stations.len() - 1) as u32 {
        let r0 = base + si * stride;
        let r1 = base + (si + 1) * stride;
        for k in 0..ring_len as u32 {
            if side >= 0.0 {
                b.idx.extend_from_slice(&[
                    r0 + k,
                    r0 + k + 1,
                    r1 + k + 1,
                    r0 + k,
                    r1 + k + 1,
                    r1 + k,
                ]);
            } else {
                b.idx.extend_from_slice(&[
                    r0 + k,
                    r1 + k + 1,
                    r0 + k + 1,
                    r0 + k,
                    r1 + k,
                    r1 + k + 1,
                ]);
            }
        }
    }

    // 5 scalloped overlapping secondary flight feathers extending from the trailing edge
    let sec_col = [0.90, 0.90, 0.88, 1.0];
    let sec_tip = [0.76, 0.78, 0.80, 1.0];
    for fi in 0..5usize {
        let f = (fi as f32 + 0.5) / 5.0;
        let z = (0.04 + f * (EGRET_WRIST_SPAN_M - 0.06)) * side;
        let lift = 0.032 + (f * PI).sin() * 0.020;
        b.push_elliptic_tube(
            &[
                (Vec3::new(-0.11, lift, z), 0.038, 0.007, sec_col),
                (
                    Vec3::new(-0.21, lift - 0.008, z + 0.010 * side),
                    0.034,
                    0.005,
                    sec_col,
                ),
                (
                    Vec3::new(-0.29, lift - 0.016, z + 0.018 * side),
                    0.014,
                    0.003,
                    sec_tip,
                ),
            ],
            5,
            Vec3::Y,
        );
    }

    b.finish()
}

/// Builds an articulated outer wrist hand-wing (`EgretWing { is_outer: true }`, child attached at
/// `(0.0, 0.045, side * EGRET_WRIST_SPAN_M)`) with tapered airfoil + 5 fanned slate-tipped primary pinions.
pub fn build_sculpted_egret_outer_wing_mesh(side: f32) -> Mesh {
    let mut b = MeshBuf::default();
    let ivory = [0.95, 0.95, 0.92, 1.0];
    let slate_tip = [0.32, 0.35, 0.40, 1.0];
    let mid_slate = [0.68, 0.70, 0.74, 1.0];

    // Inner hand-wing bridge cleanly overlapping the wrist hinge (prevents gap during sharp downstroke)
    b.push_elliptic_tube(
        &[
            (Vec3::new(0.01, 0.00, -0.02 * side), 0.095, 0.014, ivory),
            (Vec3::new(-0.02, 0.004, 0.12 * side), 0.088, 0.012, ivory),
            (
                Vec3::new(-0.07, -0.004, 0.26 * side),
                0.068,
                0.009,
                mid_slate,
            ),
            (
                Vec3::new(-0.13, -0.014, 0.38 * side),
                0.036,
                0.006,
                slate_tip,
            ),
        ],
        6,
        Vec3::Y,
    );

    // 5 individually separated curved primary flight pinions fanning cleanly at the wingtip
    let primaries: [(f32, f32, f32, f32); 5] = [
        // (start_z, end_z, end_x, end_y)
        (0.18, 0.56, -0.06, 0.018),
        (0.16, 0.54, -0.14, 0.008),
        (0.14, 0.50, -0.22, -0.004),
        (0.11, 0.43, -0.28, -0.014),
        (0.08, 0.35, -0.32, -0.020),
    ];
    for &(z0, z1, x1, y1) in &primaries {
        let p0 = Vec3::new(-0.03, 0.0, z0 * side);
        let p1 = Vec3::new(x1 * 0.35, y1 * 0.25 + 0.005, (z0 + (z1 - z0) * 0.38) * side);
        let p2 = Vec3::new(x1 * 0.72, y1 * 0.65 + 0.009, (z0 + (z1 - z0) * 0.74) * side);
        let p3 = Vec3::new(x1, y1 + 0.012, z1 * side);
        b.push_elliptic_tube(
            &[
                (p0, 0.022, 0.006, ivory),
                (p1, 0.020, 0.0055, ivory),
                (p2, 0.015, 0.0045, mid_slate),
                (p3, 0.006, 0.0025, slate_tip),
            ],
            5,
            Vec3::Y,
        );
    }

    b.finish()
}

/// Builds a poised perched sculpted white river egret (`y = 0.0` feet resting on piling cap)
/// with tucked feathered wings, upright graceful S-curved neck, ochre-amber bill, and slate legs.
pub fn build_perched_egret_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let ivory = [0.96, 0.95, 0.91, 1.0];
    let dove = [0.82, 0.84, 0.86, 1.0];
    let beak = [0.86, 0.62, 0.24, 1.0];
    let leg = [0.20, 0.21, 0.24, 1.0];

    // Twin slender dark-slate legs & gripping toes planted flush at y = 0.0
    for side in [-1.0f32, 1.0f32] {
        let z = side * 0.036;
        b.push_elliptic_tube(
            &[
                (Vec3::new(0.0, 0.002, z), 0.012, 0.009, leg),
                (Vec3::new(-0.012, 0.13, z), 0.008, 0.008, leg),
                (Vec3::new(0.015, 0.26, z), 0.011, 0.011, leg),
            ],
            6,
            Vec3::X,
        );
        // Three delicate splayed gripping toes on the piling cap
        for &(tx, tz) in &[(0.045f32, 0.0f32), (0.032, 0.024 * side), (-0.034, 0.0)] {
            b.push_box(
                Vec3::new(tx * 0.5, 0.006, z + tz * 0.5),
                Vec3::new(tx.abs().max(0.012), 0.008, tz.abs().max(0.010)),
                leg,
            );
        }
    }

    // Poised angled body + folded wing coverts + upright S-curved neck + head + amber bill
    let body: [(Vec3, f32, f32, [f32; 4]); 10] = [
        (Vec3::new(-0.22, 0.20, 0.0), 0.024, 0.018, dove),
        (Vec3::new(-0.10, 0.27, 0.0), 0.072, 0.068, ivory),
        (Vec3::new(0.03, 0.34, 0.0), 0.088, 0.082, ivory),
        (Vec3::new(0.11, 0.42, 0.0), 0.056, 0.054, ivory),
        // Upright watchful S-curved egret neck
        (Vec3::new(0.08, 0.52, 0.0), 0.027, 0.026, ivory),
        (Vec3::new(0.11, 0.62, 0.0), 0.024, 0.024, ivory),
        (Vec3::new(0.15, 0.68, 0.0), 0.034, 0.031, ivory), // sculpted head
        // Slender watchful amber bill angled gently toward the water
        (Vec3::new(0.21, 0.67, 0.0), 0.016, 0.014, beak),
        (Vec3::new(0.30, 0.64, 0.0), 0.008, 0.007, beak),
        (Vec3::new(0.36, 0.62, 0.0), 0.003, 0.003, beak),
    ];
    b.push_elliptic_tube(&body, 10, Vec3::Z);

    // Sculpted tucked folded wing shells hugging both flanks
    for side in [-1.0f32, 1.0f32] {
        b.push_elliptic_tube(
            &[
                (Vec3::new(0.08, 0.38, side * 0.056), 0.030, 0.050, ivory),
                (Vec3::new(-0.04, 0.31, side * 0.064), 0.032, 0.056, ivory),
                (Vec3::new(-0.18, 0.23, side * 0.038), 0.020, 0.034, dove),
                (Vec3::new(-0.27, 0.17, side * 0.012), 0.009, 0.016, dove),
            ],
            6,
            Vec3::Y,
        );
    }

    b.finish()
}

/// Builds a weathered octagonal-chamfered canal timber mooring piling (`y = -0.75..+0.62 m`).
pub fn build_mooring_piling_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let profile = [
        (-0.75, 0.145, 0.45),
        (0.00, 0.135, 0.68),
        (0.22, 0.128, 0.86),
        (0.56, 0.120, 0.96),
        (0.62, 0.106, 1.00),
        (0.62, 0.004, 0.90),
    ];
    b.push_lathe(&profile, 10, 2.0);
    b.finish()
}

/// Builds a coiled hemp mooring rope collar wrapped neatly around a canal piling (`y = 0.28..0.42 m`).
pub fn build_piling_rope_collar_mesh() -> Mesh {
    let mut b = MeshBuf::default();
    let mut profile = Vec::new();
    for k in 0..4usize {
        let y0 = 0.29 + k as f32 * 0.030;
        profile.push((y0, 0.123, 0.72));
        profile.push((y0 + 0.015, 0.142, 1.00));
        profile.push((y0 + 0.029, 0.123, 0.74));
    }
    b.push_lathe(&profile, 14, 3.0);
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh_bounds(mesh: &Mesh) -> (Vec3, Vec3, usize) {
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("mesh must carry Float32x3 positions");
        let normals = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|a| a.as_float3())
            .expect("mesh must carry normals");
        assert!(
            mesh.attribute(Mesh::ATTRIBUTE_UV_0).is_some(),
            "mesh must carry UVs"
        );
        assert!(
            mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_some(),
            "mesh must carry tangents for PBR normal maps"
        );
        // Verify outward triangle winding agrees with stored outward vertex normals!
        if let Some(Indices::U32(indices)) = mesh.indices() {
            let mut non_degen = 0usize;
            let mut outward = 0usize;
            for tri in indices.chunks_exact(3) {
                let p0 = Vec3::from_array(positions[tri[0] as usize]);
                let p1 = Vec3::from_array(positions[tri[1] as usize]);
                let p2 = Vec3::from_array(positions[tri[2] as usize]);
                let face_n = (p1 - p0).cross(p2 - p0);
                if face_n.length_squared() < 1e-10 {
                    continue;
                }
                non_degen += 1;
                let avg_n = (Vec3::from_array(normals[tri[0] as usize])
                    + Vec3::from_array(normals[tri[1] as usize])
                    + Vec3::from_array(normals[tri[2] as usize]))
                .normalize_or_zero();
                if face_n.dot(avg_n) > 0.0 {
                    outward += 1;
                }
            }
            assert!(
                non_degen > 0 && outward * 100 >= non_degen * 95,
                "Inverted triangle winding detected: only {outward}/{non_degen} outward triangles"
            );
        }
        let mut mn = Vec3::splat(f32::MAX);
        let mut mx = Vec3::splat(f32::MIN);
        for &[x, y, z] in positions {
            assert!(
                x.is_finite() && y.is_finite() && z.is_finite(),
                "non-finite vertex in street prop mesh"
            );
            mn = mn.min(Vec3::new(x, y, z));
            mx = mx.max(Vec3::new(x, y, z));
        }
        (mn, mx, positions.len())
    }

    #[test]
    fn wave2_sculpted_cargo_cask_proportions_staves_hoops_and_cradle_are_authentic() {
        let (b_mn, b_mx, b_verts) = mesh_bounds(&build_staved_cask_body_mesh());
        let (h_mn, h_mx, h_verts) = mesh_bounds(&build_cask_iron_hoops_mesh());
        let (c_mn, c_mx, _) = mesh_bounds(&build_cask_chock_cradle_mesh());

        // True coopered bilge profile: belly > chime, finely proportioned vs legacy 0.96x0.76 m tube
        assert!(
            coopered_cask_radius(0.0) > coopered_cask_radius(1.0) + 0.03,
            "Coopered cask must exhibit realistic bilge bulge"
        );
        assert!((b_mx.y - b_mn.y - CASK_LENGTH_M).abs() < 0.02);
        assert!(
            b_mx.x <= 0.27 && b_mx.x >= 0.24,
            "Cask belly radius out of range: {}",
            b_mx.x
        );
        assert!(
            b_verts >= 500,
            "20-stave fluted cask must have rich sculpted geometry: {b_verts}"
        );

        // 4 wrought-iron hoops hug the cask cleanly
        assert!(h_verts >= 300);
        assert!(
            h_mx.x > b_mx.x && h_mx.x < b_mx.x + 0.03,
            "Iron hoops must hug barrel exterior"
        );
        assert!(h_mn.y >= b_mn.y - 0.01 && h_mx.y <= b_mx.y + 0.01);

        // Timber chock cradle grounds cleanly at y = 0.0
        assert!(
            c_mn.y >= -0.002 && c_mn.y <= 0.005,
            "Chock cradle must sit flush on ground"
        );
        assert!(
            c_mx.y < CASK_CRADLED_CENTER_Y_M,
            "Chocks cradle below cask centerline"
        );
    }

    #[test]
    fn wave2_sculpted_water_cistern_and_oil_vat_eliminate_oversized_teal_cauldron() {
        let (p_mn, p_mx, _) = mesh_bounds(&build_cistern_stone_plinth_mesh());
        let (v_mn, v_mx, v_verts) = mesh_bounds(&build_cistern_bronze_cauldron_mesh());
        let (h_mn, h_mx, _) = mesh_bounds(&build_cistern_brass_handles_mesh());
        let (w_mn, w_mx, _) = mesh_bounds(&build_cistern_water_disc_mesh());
        let (_, cov_mx, _) = mesh_bounds(&build_cistern_cedar_cover_and_ladle_mesh());

        // Waist-high proportions (< 1.0 m diameter, <= 0.85 m height) vs old 2.32 m giant cauldron!
        assert!(
            p_mn.y.abs() < 0.002,
            "Bluestone plinth must rest flush at y = 0"
        );
        assert!((p_mx.y - CISTERN_PLINTH_HEIGHT_M).abs() < 0.005);
        assert!(
            v_mn.y <= p_mx.y + 0.002,
            "Cauldron foot must seat cleanly on bluestone plinth"
        );
        assert!((v_mx.y - CISTERN_TOTAL_HEIGHT_M).abs() < 0.01);
        assert!(
            v_mx.x - v_mn.x <= 1.04,
            "Street fire cistern must stay compact (< 1.04 m dia), got {:.2}",
            v_mx.x - v_mn.x
        );
        assert!(v_verts >= 400);

        // Twin brass pushou handles protrude symmetrically outside vessel shoulder
        assert!(h_mx.x > v_mx.x && h_mn.x < v_mn.x);
        // Water surface sits recessed inside rim (never flush glossy top!)
        assert!(w_mx.y < v_mx.y - 0.06 && w_mn.y > p_mx.y);
        assert!(w_mx.x < v_mx.x - 0.05);
        // Cedar cover rests cleanly atop the rim
        assert!(cov_mx.y > v_mx.y && cov_mx.y < v_mx.y + 0.08);

        // Upright oil press vat checks
        let (o_mn, o_mx, _) = mesh_bounds(&build_oil_press_vat_body_mesh());
        assert!(o_mn.y.abs() < 0.002);
        assert!((o_mx.y - OIL_VAT_TOTAL_HEIGHT_M).abs() < 0.01);
        assert!(o_mx.x - o_mn.x <= 0.86);
    }

    #[test]
    fn wave2_sculpted_feathered_egrets_articulate_smoothly_and_clear_all_qinghe_roofs() {
        let (body_mn, body_mx, body_verts) = mesh_bounds(&build_sculpted_egret_body_mesh());
        let (in_mn, in_mx, in_verts) = mesh_bounds(&build_sculpted_egret_inner_wing_mesh(1.0));
        let (out_mn, out_mx, out_verts) = mesh_bounds(&build_sculpted_egret_outer_wing_mesh(1.0));
        let (perch_mn, perch_mx, perch_verts) = mesh_bounds(&build_perched_egret_mesh());

        // Solid 3D closed-volume geometry (non-zero airfoil thickness, rich feathered verts)
        assert!(
            body_verts >= 180 && in_verts >= 100 && out_verts >= 120 && perch_verts >= 160,
            "Sculpted egret vertex counts too low: body={body_verts}, inner={in_verts}, outer={out_verts}, perched={perch_verts}"
        );
        assert!(
            body_mx.x > 0.55 && body_mn.x < -0.50,
            "Sleek beak-to-leg egret body span"
        );
        assert!(
            in_mx.y - in_mn.y > 0.03,
            "Inner wing must be a solid cambered 3D airfoil"
        );
        assert!(
            out_mx.z > 0.45 && out_mn.z < 0.0,
            "Outer pinions must overlap wrist cleanly"
        );
        assert!(
            perch_mn.y.abs() < 0.01 && perch_mx.y > 0.65,
            "Perched egret stands flush at y=0"
        );

        let (in_l_mn, in_l_mx, _) = mesh_bounds(&build_sculpted_egret_inner_wing_mesh(-1.0));
        let (out_l_mn, _, _) = mesh_bounds(&build_sculpted_egret_outer_wing_mesh(-1.0));
        assert!(in_l_mn.z < -0.35 && in_l_mx.z <= 0.02 && out_l_mn.z < -0.45);
        let (_, _, _) = mesh_bounds(&build_mooring_piling_mesh());
        let (_, _, _) = mesh_bounds(&build_piling_rope_collar_mesh());

        // Soft warm ivory plumage never clips pure blinding white
        let mat = egret_plumage_material();
        let srgb = mat.base_color.to_srgba();
        assert!(srgb.red <= 0.91 && srgb.green <= 0.91 && srgb.blue <= 0.88);
        assert!(mat.perceptual_roughness >= 0.72);

        // Strict roof/bridge/watchtower flight clearance (>= 16.5 m even at bob trough!)
        assert!(
            enforce_egret_roof_clearance(8.2) - EGRET_VERTICAL_BOB_AMPLITUDE_M
                >= EGRET_MIN_ROOF_CLEARANCE_M
        );
        assert!(
            enforce_egret_roof_clearance(12.4) - EGRET_VERTICAL_BOB_AMPLITUDE_M
                >= EGRET_MIN_ROOF_CLEARANCE_M
        );
        assert_eq!(enforce_egret_roof_clearance(21.0), 21.0);

        // Articulated wingbeat exhibits alternating glide/flap and phase-lagged wrist flexion
        let mut min_in = f32::MAX;
        let mut max_in = f32::MIN;
        let mut min_out = f32::MAX;
        let mut max_out = f32::MIN;
        let mut saw_glide = false;
        let mut saw_beat = false;
        for step in 0..300 {
            let t = step as f32 * (1.0 / 30.0);
            let k = eval_egret_wingbeat(0.5, t);
            assert!(k.inner_flap_rad.is_finite() && k.outer_wrist_rad.is_finite());
            min_in = min_in.min(k.inner_flap_rad);
            max_in = max_in.max(k.inner_flap_rad);
            min_out = min_out.min(k.outer_wrist_rad);
            max_out = max_out.max(k.outer_wrist_rad);
            if k.glide_factor > 0.85 {
                saw_glide = true;
            }
            if k.glide_factor < 0.15 {
                saw_beat = true;
            }
        }
        assert!(
            max_in - min_in > 0.55,
            "Inner wing must beat smoothly: [{min_in}, {max_in}]"
        );
        assert!(
            max_out - min_out > 0.65,
            "Outer pinion wrist must flex: [{min_out}, {max_out}]"
        );
        assert!(
            saw_glide && saw_beat,
            "Egrets must alternate active wingbeats and thermal glides"
        );
    }
}
