//! M34 — Overworld Secret Tomb Entrance Shrines & Dynamic Subterranean PCG Tomb-City Renderer.
//!
//! Spawns all 5 world-wide secret Underground Tomb-City gateways (`tomb_portal_arch.glb`) across
//! the open world, and reactively builds/rebuilds the subterranean PCG room graph at `y = -18.0 m`
//! whenever the player enters a tomb or triggers a repeatable farm reset (`layout_revision` bump):
//!   - Carved obsidian PBR floors, south-cutaway masonry walls & gilded bronze inlay channels
//!   - Carved tomb pillars, `tomb_sarcophagus.glb` imperial altars & warm flickering braziers
//!   - Live interactive Bagua Plates, Oil Braziers, Cracked Secret Walls, Shortcut Winches & Chests
//!   - Animated Terracotta Tomb Guards & 3 Unique Multi-Phase Boss Visuals (`XuanjiaGeneral` with
//!     `tomb_boss_crest.glb`, `FrostWraithMatriarch`, `CinderWyrmSovereign` `spirit_dragon_boss.glb`)
//!   - Color-coded beaming Tier 1..5 vertical WESL Mode-2 silk-shimmer Boss Loot Pillars!

use crate::{
    actors::{build_ring_mesh, m, sim_yaw_quat},
    foliage_arch::tiled_box_mesh,
    interior_gi_m87::{
        AfterlightBounceLight, ShaftKind, SongGiZone, SongVolumetricShaftExt,
        SongVolumetricShaftMaterial, SongVolumetricShaftParams, VolumetricShaftBeam,
    },
    textures::{ProceduralTextures, SongWeatheredFacadeMaterial},
};
use bevy::{ecs::system::SystemParam, light::NotShadowCaster, pbr::ExtendedMaterial, prelude::*};
use jianghu_world::{
    PropKind, TOMB_FLOOR_Y_MM, TombBossKind, TombPuzzleKind, TombRoomRole, TombSiteId,
};
use rustc_hash::FxHashMap;

#[derive(Component)]
pub struct TombCityRoot;

#[derive(Component)]
pub struct TombGateVis {
    pub id: u8,
    pub base_y: f32,
}

#[derive(Component)]
pub struct TombPuzzleVis {
    pub id: u8,
    pub kind: TombPuzzleKind,
}

#[derive(Component)]
pub struct TombChestVis {
    pub id: u8,
}

#[derive(Component)]
pub struct TombPropVis {
    pub idx: usize,
}

#[derive(Component)]
pub struct TombGuardVis {
    pub idx: usize,
}

#[derive(Component)]
pub struct TombBossVis {
    pub kind: TombBossKind,
}

#[derive(Component)]
pub struct TombLootDropVis;

/// M88 Rotating Song bronze mirror stand (`m88_song_bronze_mirror_stand.glb`).
#[derive(Component)]
pub struct TombMirrorVis {
    pub id: u8,
}

/// M88 Active optical light-beam segment connecting Skylight Oculus -> Mirrors 0..2 -> Jade Sun-Seal.
#[derive(Component)]
pub struct TombLightBeamVis {
    pub seg_idx: usize,
}

/// M88 Sculpted Imperial Jade Sun-Seal Pedestal (`m88_jade_sun_seal_pedestal.glb`) relic halo.
#[derive(Component)]
pub struct TombJadeSealHaloVis;

#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub struct TombM88OpticalParams<'w, 's> {
    shaft_mats: ResMut<'w, Assets<SongVolumetricShaftMaterial>>,
    mirror_q: Query<
        'w,
        's,
        (&'static TombMirrorVis, &'static mut Transform),
        (
            Without<TombGateVis>,
            Without<TombChestVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombLightBeamVis>,
            Without<TombJadeSealHaloVis>,
        ),
    >,
    beam_q: Query<
        'w,
        's,
        (
            &'static TombLightBeamVis,
            &'static mut Transform,
            &'static mut Visibility,
        ),
        (
            Without<TombGateVis>,
            Without<TombChestVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombPropVis>,
            Without<TombMirrorVis>,
            Without<TombJadeSealHaloVis>,
        ),
    >,
    seal_halo_q: Query<
        'w,
        's,
        (
            &'static TombJadeSealHaloVis,
            &'static mut Transform,
            &'static mut Visibility,
        ),
        (
            Without<TombGateVis>,
            Without<TombChestVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombPropVis>,
            Without<TombMirrorVis>,
            Without<TombLightBeamVis>,
        ),
    >,
}

#[derive(Resource)]
pub struct TombRenderState {
    pub spawned_revision: u32,
    pub root: Option<Entity>,
    pub cube_m: Handle<Mesh>,
    pub cyl_m: Handle<Mesh>,
    pub sphere_m: Handle<Mesh>,
    pub ring_m: Handle<Mesh>,
    pub beam_cyl_m: Handle<Mesh>,
    pub floor_mat: Handle<SongWeatheredFacadeMaterial>,
    pub boss_floor_mat: Handle<SongWeatheredFacadeMaterial>,
    pub cavern_bedrock_mat: Handle<SongWeatheredFacadeMaterial>,
    pub cavern_water_mat: Handle<StandardMaterial>,
    pub wall_mat: Handle<SongWeatheredFacadeMaterial>,
    pub secret_wall_mat: Handle<StandardMaterial>,
    pub gate_iron_mat: Handle<StandardMaterial>,
    pub gold_mat: Handle<StandardMaterial>,
    pub jade_off_mat: Handle<StandardMaterial>,
    pub jade_on_mat: Handle<StandardMaterial>,
    pub beam_core_mat: Handle<StandardMaterial>,
    pub fire_on_mat: Handle<StandardMaterial>,
    pub chest_epic_mat: Handle<StandardMaterial>,
    pub chest_rare_mat: Handle<StandardMaterial>,
    pub guard_mat: Handle<StandardMaterial>,
    pub boss_armor_mat: Handle<StandardMaterial>,
    pub boss_cloak_mat: Handle<StandardMaterial>,
    pub boss_frost_mat: Handle<StandardMaterial>,
    pub loot_spawned: FxHashMap<u32, Entity>,
}

/// Spawns the 6 Overworld Secret Tomb Entrance Archways (`tomb_portal_arch.glb`) & initializes
/// reusable 2K-weathered PBR material/mesh handles for zero-hitch dynamic PCG subterranean rebuilds.
#[allow(clippy::too_many_arguments)]
pub fn spawn_overworld_tomb_entrances(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    facade_materials: &mut Assets<SongWeatheredFacadeMaterial>,
    tex: &ProceduralTextures,
    scene: &jianghu_world::SettlementScene,
) {
    let cube_m = meshes.add(Cuboid::from_length(1.0));
    let cyl_m = meshes.add(Cylinder::new(0.5, 1.0));
    let sphere_m = meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap());
    let ring_m = meshes.add(build_ring_mesh(0.68, 1.0, 28));
    let beam_cyl_m = meshes.add(Cylinder::new(0.38, 1.0));

    // Place all 5 world-wide Secret Underground Tomb-City Overworld Archways!
    for site in TombSiteId::ALL {
        let meta = site.meta();
        let gx = m(meta.entrance_x_mm);
        let gz = m(meta.entrance_z_mm);
        let gy = m(scene
            .terrain_height_at(meta.entrance_x_mm, meta.entrance_z_mm, 20_000)
            .0);
        let accent = Color::srgb(meta.accent_rgb[0], meta.accent_rgb[1], meta.accent_rgb[2]);
        commands
            .spawn((Transform::from_xyz(gx, gy, gz), Visibility::Visible))
            .with_children(|p| {
                p.spawn((
                    WorldAssetRoot(tex.glb_tomb_portal_arch.clone()),
                    Transform::from_scale(Vec3::splat(1.12)),
                ));
                p.spawn((
                    PointLight {
                        color: accent,
                        intensity: 14_000.0,
                        range: 10.5,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.2, 0.85),
                ));
            });
    }

    // M88 Zero-Bloat 2K Weathered Basalt/Obsidian PBR + 0.85m Plinth Contact AO + Live AFTERLIGHT 6-Lobe GI!
    let floor_mat = tex.cinema_flagstone.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.56, 0.60, 0.64),
        0.70,
        0.06,
        0.94,
        0.72,
        0.35,
        1.15,
        0.26,
        0.85,
        0.24,
    );
    let boss_floor_mat = tex.cinema_flagstone.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.50, 0.55, 0.62),
        0.62,
        0.08,
        0.96,
        0.58,
        0.42,
        1.05,
        0.24,
        0.85,
        0.20,
    );
    let cavern_bedrock_mat = tex.cinema_cliff_granite.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.38, 0.42, 0.48),
        0.86,
        0.02,
        1.05,
        0.84,
        0.65,
        0.85,
        0.22,
        1.20,
        0.38,
    );
    let cavern_water_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.16, 0.22),
        normal_map_texture: Some(tex.water_normal.clone()),
        emissive: LinearRgba::new(0.015, 0.085, 0.115, 1.0),
        perceptual_roughness: 0.10,
        metallic: 0.22,
        reflectance: 0.90,
        ..default()
    });
    let wall_mat = tex.cinema_ashlar_wall.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.46, 0.50, 0.56),
        0.82,
        0.05,
        1.04,
        0.76,
        0.88,
        1.15,
        0.26,
        0.95,
        0.28,
    );
    let secret_wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.54, 0.64, 0.62),
        base_color_texture: Some(tex.cinema_ashlar_wall.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_ashlar_wall.normal.clone()),
        metallic_roughness_texture: Some(tex.cinema_ashlar_wall.arm.clone()),
        emissive: LinearRgba::new(0.004, 0.022, 0.020, 1.0),
        perceptual_roughness: 0.84,
        ..default()
    });
    let gate_iron_mat =
        tex.bare_steel
            .to_material(materials, Color::srgb(0.32, 0.36, 0.40), 0.46, 0.78);
    let gold_mat = tex
        .brass
        .to_material(materials, Color::srgb(0.88, 0.70, 0.28), 0.30, 0.86);
    let jade_off_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.56, 0.52),
        base_color_texture: Some(tex.cinema_flagstone.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_flagstone.normal.clone()),
        metallic_roughness_texture: Some(tex.cinema_flagstone.arm.clone()),
        emissive: LinearRgba::new(0.02, 0.11, 0.09, 1.0),
        perceptual_roughness: 0.52,
        ..default()
    });
    let jade_on_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.96, 0.86),
        base_color_texture: Some(tex.cinema_flagstone.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_flagstone.normal.clone()),
        emissive: LinearRgba::new(0.32, 1.95, 1.65, 1.0),
        perceptual_roughness: 0.28,
        ..default()
    });
    let beam_core_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.56, 0.98, 0.94, 0.86),
        emissive: LinearRgba::new(0.85, 2.35, 2.15, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let fire_on_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.56, 0.18),
        emissive: LinearRgba::new(4.2, 1.65, 0.24, 1.0),
        unlit: true,
        ..default()
    });
    let chest_epic_mat =
        tex.brass
            .to_material(materials, Color::srgb(0.86, 0.62, 0.20), 0.32, 0.76);
    let chest_rare_mat =
        tex.oak_timber
            .to_material(materials, Color::srgb(0.46, 0.30, 0.18), 0.58, 0.12);
    let guard_mat =
        tex.char_shanwen_armor
            .to_material(materials, Color::srgb(0.44, 0.42, 0.38), 0.56, 0.45);
    let boss_armor_mat =
        tex.char_shanwen_armor
            .to_material(materials, Color::srgb(0.22, 0.26, 0.30), 0.38, 0.78);
    let boss_cloak_mat =
        tex.char_song_brocade
            .to_material(materials, Color::srgb(0.62, 0.14, 0.12), 0.68, 0.04);
    let boss_frost_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.86, 0.98),
        emissive: LinearRgba::new(0.25, 1.25, 1.85, 1.0),
        perceptual_roughness: 0.22,
        metallic: 0.24,
        ..default()
    });

    commands.insert_resource(TombRenderState {
        spawned_revision: 0,
        root: None,
        cube_m,
        cyl_m,
        sphere_m,
        ring_m,
        beam_cyl_m,
        floor_mat,
        boss_floor_mat,
        cavern_bedrock_mat,
        cavern_water_mat,
        wall_mat,
        secret_wall_mat,
        gate_iron_mat,
        gold_mat,
        jade_off_mat,
        jade_on_mat,
        beam_core_mat,
        fire_on_mat,
        chest_epic_mat,
        chest_rare_mat,
        guard_mat,
        boss_armor_mat,
        boss_cloak_mat,
        boss_frost_mat,
        loot_spawned: FxHashMap::default(),
    });
}

/// Reactively builds/rebuilds the subterranean PCG Tomb-City whenever entering or resetting
/// (`layout_revision` changes), and animates all gates, puzzles, guards, unique boss & loot beams!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_tomb_dungeon_scene(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    tex: Res<ProceduralTextures>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut state: ResMut<TombRenderState>,
    mut optical: TombM88OpticalParams,
    mut gate_q: Query<(&TombGateVis, &mut Transform, &mut Visibility)>,
    mut puzzle_q: Query<
        (&TombPuzzleVis, &mut MeshMaterial3d<StandardMaterial>),
        Without<TombGateVis>,
    >,
    mut chest_q: Query<
        (&TombChestVis, &mut Transform),
        (
            Without<TombGateVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
        ),
    >,
    mut prop_q: Query<(&TombPropVis, &mut Visibility), Without<TombGateVis>>,
    mut guard_q: Query<
        (&TombGuardVis, &mut Transform, &mut Visibility),
        (
            Without<TombGateVis>,
            Without<TombPropVis>,
            Without<TombBossVis>,
        ),
    >,
    mut boss_q: Query<
        (&TombBossVis, &mut Transform, &mut Visibility),
        (
            Without<TombGateVis>,
            Without<TombPropVis>,
            Without<TombGuardVis>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let tomb = &sim.active_tomb;
    let floor_y = m(TOMB_FLOOR_Y_MM);
    let t = sim.tick as f32 / 60.0;

    // 1. Rebuild subterranean geometry cleanly whenever `layout_revision` changes!
    if tomb.active_inside && state.spawned_revision != tomb.layout_revision {
        if let Some(old) = state.root.take() {
            commands.entity(old).despawn();
        }
        for (_, ent) in state.loot_spawned.drain() {
            commands.entity(ent).despawn();
        }
        state.spawned_revision = tomb.layout_revision;
        let layout = &tomb.layout;
        let meta = layout.site.meta();
        let accent = Color::srgb(meta.accent_rgb[0], meta.accent_rgb[1], meta.accent_rgb[2]);

        let root_ent = commands
            .spawn((TombCityRoot, Transform::IDENTITY, Visibility::Visible))
            .with_children(|root| {
                // 0) Continuous Subterranean Basalt Cavern Bedrock + Vaulted Rock Cavern Ceiling Canopy
                //    (eliminates pitch-black void sky above cutaway walls & frames cyan skylight oculi!)
                let cx0 = m(layout.origin_x_mm);
                let cz0 = m(layout.origin_z_mm - 26_000);
                let bedrock_mesh = meshes.add(tiled_box_mesh(124.0, 0.6, 124.0, 2.8));
                root.spawn((
                    Mesh3d(bedrock_mesh),
                    MeshMaterial3d(state.cavern_bedrock_mat.clone()),
                    Transform::from_xyz(cx0, floor_y - 1.45, cz0),
                ));
                let ceiling_mesh = meshes.add(tiled_box_mesh(124.0, 0.7, 124.0, 3.0));
                root.spawn((
                    Mesh3d(ceiling_mesh),
                    MeshMaterial3d(state.cavern_bedrock_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(cx0, floor_y + 6.85, cz0),
                ));
                // Soft cavern ceiling bounce lights so carved stone roof & upper walls show rich 2K relief
                for &(rlx, rlz) in &[
                    (cx0, m(layout.origin_z_mm - 5_500)),
                    (cx0, m(layout.origin_z_mm - 13_500)),
                    (
                        m(layout.light_puzzle.seal_x_mm),
                        m(layout.light_puzzle.seal_z_mm + 2_000),
                    ),
                    (m(layout.boss_x_mm), m(layout.boss_z_mm + 1_200)),
                    (m(layout.boss_x_mm - 4_500), m(layout.boss_z_mm - 2_000)),
                    (m(layout.boss_x_mm + 4_500), m(layout.boss_z_mm - 2_000)),
                ] {
                    root.spawn((
                        PointLight {
                            color: Color::srgb(0.62, 0.82, 0.94),
                            intensity: 95_000.0,
                            range: 26.0,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(rlx, floor_y + 5.25, rlz),
                    ));
                }
                for side in [-1.0f32, 1.0f32] {
                    let water_mesh = meshes.add(tiled_box_mesh(3.8, 0.16, 66.0, 2.2));
                    root.spawn((
                        Mesh3d(water_mesh),
                        MeshMaterial3d(state.cavern_water_mat.clone()),
                        Transform::from_xyz(cx0 + side * 8.2, floor_y - 0.88, cz0),
                    ));
                }
                for k in 0..24i32 {
                    let ang = (k as f32 / 24.0) * std::f32::consts::TAU;
                    let rx = cx0 + ang.cos() * (22.0 + ((k * 7) % 11) as f32 * 1.4);
                    let rz = cz0 + ang.sin() * (28.0 + ((k * 5) % 9) as f32 * 1.5);
                    root.spawn((
                        WorldAssetRoot(tex.glb_taihu_rock.clone()),
                        Transform::from_xyz(rx, floor_y - 1.15, rz)
                            .with_rotation(Quat::from_rotation_y(ang))
                            .with_scale(Vec3::splat(1.35 + (k % 3) as f32 * 0.45)),
                    ));
                    if k % 4 == 0 {
                        root.spawn((
                            WorldAssetRoot(tex.glb_stone_lantern.clone()),
                            Transform::from_xyz(
                                rx * 0.88 + cx0 * 0.12,
                                floor_y - 1.12,
                                rz * 0.88 + cz0 * 0.12,
                            )
                            .with_scale(Vec3::splat(1.18)),
                        ));
                    }
                }

                // a) Properly UV-Tiled Subterranean Stone Floor Slabs + North/Side Cutaway Walls
                for room in &layout.rooms {
                    let cx = m((room.min_x + room.max_x) / 2);
                    let cz = m((room.min_z + room.max_z) / 2);
                    let rw = m(room.max_x - room.min_x).max(2.0);
                    let rd = m(room.max_z - room.min_z).max(2.0);
                    let fmat = if room.role == TombRoomRole::BossVault {
                        state.boss_floor_mat.clone()
                    } else {
                        state.floor_mat.clone()
                    };
                    let floor_mesh = meshes.add(tiled_box_mesh(rw + 0.8, 0.85, rd + 0.8, 2.0));
                    root.spawn((
                        Mesh3d(floor_mesh),
                        MeshMaterial3d(fmat),
                        Transform::from_xyz(cx, floor_y - 0.425, cz),
                    ));
                    if matches!(
                        room.role,
                        TombRoomRole::BossVault
                            | TombRoomRole::EntryShrine
                            | TombRoomRole::PuzzleSanctum
                            | TombRoomRole::GuardHall
                    ) {
                        root.spawn((
                            Mesh3d(state.cube_m.clone()),
                            MeshMaterial3d(state.gold_mat.clone()),
                            Transform::from_xyz(cx, floor_y + 0.025, cz).with_scale(Vec3::new(
                                rw * 0.84,
                                0.04,
                                0.20,
                            )),
                        ));
                        root.spawn((
                            Mesh3d(state.cube_m.clone()),
                            MeshMaterial3d(state.gold_mat.clone()),
                            Transform::from_xyz(cx, floor_y + 0.025, cz).with_scale(Vec3::new(
                                0.20,
                                0.04,
                                rd * 0.84,
                            )),
                        ));
                    }
                    if matches!(
                        room.role,
                        TombRoomRole::EntryShrine
                            | TombRoomRole::GuardHall
                            | TombRoomRole::PuzzleSanctum
                            | TombRoomRole::SecretAlcove
                            | TombRoomRole::ShortcutGallery
                            | TombRoomRole::BossVault
                    ) && room.id < 10
                    {
                        let wall_h = 5.4f32;
                        if matches!(
                            room.role,
                            TombRoomRole::BossVault
                                | TombRoomRole::SecretAlcove
                                | TombRoomRole::PuzzleSanctum
                                | TombRoomRole::GuardHall
                        ) {
                            let wm = meshes.add(tiled_box_mesh(rw + 1.0, wall_h, 0.8, 2.2));
                            root.spawn((
                                Mesh3d(wm),
                                MeshMaterial3d(state.wall_mat.clone()),
                                Transform::from_xyz(
                                    cx,
                                    floor_y + wall_h * 0.5,
                                    m(room.min_z) - 0.40,
                                ),
                            ));
                        }
                        if matches!(
                            room.role,
                            TombRoomRole::BossVault
                                | TombRoomRole::EntryShrine
                                | TombRoomRole::PuzzleSanctum
                        ) {
                            for side in [-1.0f32, 1.0f32] {
                                let wm = meshes.add(tiled_box_mesh(0.8, wall_h, rd + 0.6, 2.2));
                                root.spawn((
                                    Mesh3d(wm),
                                    MeshMaterial3d(state.wall_mat.clone()),
                                    Transform::from_xyz(
                                        cx + side * (rw * 0.5 + 0.40),
                                        floor_y + wall_h * 0.5,
                                        cz,
                                    ),
                                ));
                            }
                        }
                        // Overhead Song stone arch crossbeams anchoring cavern ceiling visually
                        let rib_m = meshes.add(tiled_box_mesh(rw + 1.2, 0.55, 0.65, 1.8));
                        for &rz_off in &[-rd * 0.28, rd * 0.28] {
                            root.spawn((
                                Mesh3d(rib_m.clone()),
                                MeshMaterial3d(state.wall_mat.clone()),
                                Transform::from_xyz(cx, floor_y + 5.65, cz + rz_off),
                            ));
                        }
                        for &(sx, sz) in &[(-1.0f32, -1.0f32), (1.0, -1.0)] {
                            let lx = cx + sx * (rw * 0.42);
                            let lz = cz + sz * (rd * 0.40);
                            root.spawn((
                                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                                Transform::from_xyz(lx, floor_y, lz).with_scale(Vec3::splat(1.06)),
                            ));
                            root.spawn((
                                Mesh3d(state.sphere_m.clone()),
                                MeshMaterial3d(state.fire_on_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(lx, floor_y + 1.48, lz)
                                    .with_scale(Vec3::splat(0.24)),
                            ));
                            // M35 Meshingun/Leartes-grade dense candle-shrine clusters & carved stone rubble beside corner lanterns
                            for c_idx in 0..3 {
                                let ca = c_idx as f32 * 2.1 + sx * 0.7;
                                let cx_c = lx - sx * (0.62 + ca.cos() * 0.24);
                                let cz_c = lz + 0.56 + ca.sin() * 0.22;
                                let ch = 0.24 + (c_idx as f32) * 0.08;
                                root.spawn((
                                    Mesh3d(state.cyl_m.clone()),
                                    MeshMaterial3d(state.gold_mat.clone()),
                                    Transform::from_xyz(cx_c, floor_y + ch * 0.5, cz_c)
                                        .with_scale(Vec3::new(0.06, ch, 0.06)),
                                ));
                                root.spawn((
                                    Mesh3d(state.sphere_m.clone()),
                                    MeshMaterial3d(state.fire_on_mat.clone()),
                                    NotShadowCaster,
                                    Transform::from_xyz(cx_c, floor_y + ch + 0.06, cz_c)
                                        .with_scale(Vec3::splat(0.065)),
                                ));
                            }
                            // Cracked ashlar fracture rubble + climbing root vine accent
                            root.spawn((
                                Mesh3d(state.cube_m.clone()),
                                MeshMaterial3d(state.wall_mat.clone()),
                                Transform::from_xyz(lx + sx * 0.48, floor_y + 0.14, lz + 0.52)
                                    .with_rotation(Quat::from_euler(
                                        EulerRot::YXZ,
                                        sx * 0.42,
                                        0.16,
                                        -0.20,
                                    ))
                                    .with_scale(Vec3::new(0.46, 0.26, 0.34)),
                            ));
                        }
                        // M88 Band-Free `Jimenez IGN` Cyan Skylight Oculus Shafts + Warm Sculpted Bronze Braziers!
                        // Pairs `AFTERLIGHT` 6-lobe cool-cyan skylight bounce with warm amber brazier chiaroscuro.
                        if matches!(
                            room.role,
                            TombRoomRole::EntryShrine
                                | TombRoomRole::GuardHall
                                | TombRoomRole::PuzzleSanctum
                                | TombRoomRole::BossVault
                        ) {
                            let (sx, sz, beam_w) = if room.role == TombRoomRole::PuzzleSanctum {
                                (
                                    m(layout.light_puzzle.oculus_x_mm),
                                    m(layout.light_puzzle.oculus_z_mm),
                                    1.65f32,
                                )
                            } else {
                                (cx - 1.2, cz - 0.8, 2.10f32)
                            };
                            let ign_shaft_mat = optical.shaft_mats.add(ExtendedMaterial {
                                base: StandardMaterial {
                                    base_color: Color::srgba(0.46, 0.84, 0.96, 0.115),
                                    unlit: true,
                                    alpha_mode: AlphaMode::Blend,
                                    cull_mode: None,
                                    depth_bias: 1.0,
                                    ..default()
                                },
                                extension: SongVolumetricShaftExt {
                                    shaft_cfg: SongVolumetricShaftParams {
                                        tint_opacity: Vec4::new(0.48, 0.86, 0.98, 0.115),
                                        anim_params: Vec4::new(0.0, 0.18, 2.8, 1.95),
                                    },
                                },
                            });
                            root.spawn((
                                Mesh3d(state.beam_cyl_m.clone()),
                                MeshMaterial3d(ign_shaft_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(sx, floor_y + 4.4, sz)
                                    .with_rotation(Quat::from_euler(
                                        EulerRot::XYZ,
                                        0.08,
                                        0.0,
                                        -0.10,
                                    ))
                                    .with_scale(Vec3::new(beam_w, 9.6, beam_w)),
                                VolumetricShaftBeam {
                                    kind: ShaftKind::GoldenSunbeam,
                                    base_opacity: 0.115,
                                    mat_handle: ign_shaft_mat,
                                },
                            ));
                            // Cool cyan skylight oculus bounce fill contrasting warm bronze palace braziers
                            root.spawn((
                                PointLight {
                                    color: Color::srgb(0.46, 0.82, 0.98),
                                    intensity: 68_000.0,
                                    range: 19.0,
                                    shadow_maps_enabled: false,
                                    ..default()
                                },
                                Transform::from_xyz(sx, floor_y + 6.4, sz),
                            ));
                        }
                        // M88 Sculpted Palace Bronze Braziers (`m87_palace_floor_brazier.glb`) +
                        // Warm `AFTERLIGHT` Indirect Bounce Probes flanking key subterranean halls!
                        if matches!(
                            room.role,
                            TombRoomRole::EntryShrine
                                | TombRoomRole::PuzzleSanctum
                                | TombRoomRole::BossVault
                        ) {
                            let brazier_off = if room.role == TombRoomRole::BossVault {
                                4.4f32
                            } else {
                                3.1f32
                            };
                            for (bi, &side) in [-1.0f32, 1.0f32].iter().enumerate() {
                                let bx = cx + side * brazier_off;
                                let bz = cz
                                    + if room.role == TombRoomRole::PuzzleSanctum {
                                        0.4
                                    } else {
                                        -1.2
                                    };
                                root.spawn((
                                    WorldAssetRoot(tex.glb_m87_palace_floor_brazier.clone()),
                                    Transform::from_xyz(bx, floor_y, bz)
                                        .with_rotation(Quat::from_rotation_y(side * 0.45)),
                                ));
                                root.spawn((
                                    PointLight {
                                        color: Color::srgb(1.0, 0.66, 0.28),
                                        intensity: 95_000.0,
                                        range: 17.5,
                                        shadow_maps_enabled: false,
                                        ..default()
                                    },
                                    Transform::from_xyz(bx, floor_y + 1.35, bz),
                                    AfterlightBounceLight {
                                        zone: SongGiZone::UndergroundTombHall,
                                        base_lumens: 95_000.0,
                                        phase: (room.id as f32) * 1.1 + bi as f32 * 0.8,
                                    },
                                ));
                            }
                        }
                        if room.role == TombRoomRole::BossVault {
                            // 4 flanking Soulslike stone guardian statues on carved plinths + imperial wall banners
                            for &(gx, gz) in
                                &[(-6.2f32, 4.4f32), (6.2, 4.4), (-6.2, -3.2), (6.2, -3.2)]
                            {
                                // Pedestal
                                root.spawn((
                                    Mesh3d(state.cube_m.clone()),
                                    MeshMaterial3d(state.wall_mat.clone()),
                                    Transform::from_xyz(cx + gx, floor_y + 0.45, cz + gz)
                                        .with_scale(Vec3::new(1.10, 0.90, 1.10)),
                                ));
                                // Robed warrior torso & helm
                                root.spawn((
                                    Mesh3d(state.cyl_m.clone()),
                                    MeshMaterial3d(state.guard_mat.clone()),
                                    Transform::from_xyz(cx + gx, floor_y + 1.72, cz + gz)
                                        .with_scale(Vec3::new(0.48, 1.65, 0.44)),
                                ));
                                root.spawn((
                                    Mesh3d(state.sphere_m.clone()),
                                    MeshMaterial3d(state.gold_mat.clone()),
                                    Transform::from_xyz(cx + gx, floor_y + 2.74, cz + gz)
                                        .with_scale(Vec3::new(0.26, 0.30, 0.26)),
                                ));
                                // Vertical ceremonial halberd staff
                                root.spawn((
                                    Mesh3d(state.cyl_m.clone()),
                                    MeshMaterial3d(state.gate_iron_mat.clone()),
                                    Transform::from_xyz(
                                        cx + gx - gx.signum() * 0.42,
                                        floor_y + 1.95,
                                        cz + gz,
                                    )
                                    .with_scale(Vec3::new(0.06, 2.85, 0.06)),
                                ));
                            }
                            // 4 tattered crimson-gold imperial banners along North Ashlar Wall
                            for &bx_off in &[-5.6f32, -2.4, 2.4, 5.6] {
                                root.spawn((
                                    Mesh3d(state.cube_m.clone()),
                                    MeshMaterial3d(state.boss_cloak_mat.clone()),
                                    Transform::from_xyz(
                                        cx + bx_off,
                                        floor_y + 2.15,
                                        m(room.min_z) + 0.06,
                                    )
                                    .with_scale(Vec3::new(0.76, 2.10, 0.06)),
                                ));
                                root.spawn((
                                    Mesh3d(state.cube_m.clone()),
                                    MeshMaterial3d(state.gold_mat.clone()),
                                    Transform::from_xyz(
                                        cx + bx_off,
                                        floor_y + 3.16,
                                        m(room.min_z) + 0.08,
                                    )
                                    .with_scale(Vec3::new(0.92, 0.10, 0.10)),
                                ));
                            }
                        }
                        let light_col = if room.role == TombRoomRole::BossVault {
                            accent
                        } else {
                            Color::srgb(1.0, 0.74, 0.40)
                        };
                        root.spawn((
                            PointLight {
                                color: light_col,
                                intensity: if room.role == TombRoomRole::BossVault {
                                    440_000.0
                                } else {
                                    310_000.0
                                },
                                range: 26.0,
                                shadow_maps_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(cx, floor_y + 3.8, cz),
                        ));
                    }
                }

                // b) Entry Return Archway + Reset Shrine (`归墟石龛`) + Imperial Boss Sarcophagus
                root.spawn((
                    WorldAssetRoot(tex.glb_tomb_portal_arch.clone()),
                    Transform::from_xyz(
                        m(layout.entry_spawn_x_mm),
                        floor_y,
                        m(layout.origin_z_mm - 1_500),
                    )
                    .with_scale(Vec3::splat(0.95)),
                ));
                root.spawn((
                    WorldAssetRoot(tex.glb_stone_stupa_brazier.clone()),
                    Transform::from_xyz(
                        m(layout.reset_shrine_x_mm),
                        floor_y,
                        m(layout.reset_shrine_z_mm),
                    )
                    .with_scale(Vec3::splat(1.15)),
                ));
                root.spawn((
                    WorldAssetRoot(tex.glb_tomb_sarcophagus.clone()),
                    Transform::from_xyz(m(layout.boss_x_mm), floor_y, m(layout.boss_z_mm - 3_800))
                        .with_scale(Vec3::splat(1.22)),
                ));

                // c) Carved Obsidian Pillars + Gilded Capitals
                for pil in &layout.pillars {
                    let px = m(pil.x_mm);
                    let pz = m(pil.z_mm);
                    root.spawn((
                        Mesh3d(state.cyl_m.clone()),
                        MeshMaterial3d(state.wall_mat.clone()),
                        Transform::from_xyz(px, floor_y + 2.0, pz)
                            .with_scale(Vec3::new(0.88, 4.0, 0.88)),
                    ));
                    root.spawn((
                        Mesh3d(state.cube_m.clone()),
                        MeshMaterial3d(state.gold_mat.clone()),
                        Transform::from_xyz(px, floor_y + 3.9, pz)
                            .with_scale(Vec3::new(1.12, 0.24, 1.12)),
                    ));
                }

                // d) Retractable Iron Gates & Cracked Secret Illusion Wall
                for g in &layout.gates {
                    let gx = m((g.min_x + g.max_x) / 2);
                    let gz = m((g.min_z + g.max_z) / 2);
                    let gw = m(g.max_x - g.min_x).max(0.7);
                    let gd = m(g.max_z - g.min_z).max(0.7);
                    let mat = if g.id == 2 {
                        state.secret_wall_mat.clone()
                    } else {
                        state.gate_iron_mat.clone()
                    };
                    let gate_mesh = meshes.add(tiled_box_mesh(gw, 3.3, gd, 1.8));
                    root.spawn((
                        TombGateVis {
                            id: g.id,
                            base_y: floor_y + 1.65,
                        },
                        Mesh3d(gate_mesh),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(gx, floor_y + 1.65, gz),
                    ));
                }

                // e) Interactive Puzzles (Bagua Plate, Oil Brazier, Shortcut Winch)
                for pz_node in &layout.puzzles {
                    if pz_node.kind == TombPuzzleKind::CrackedSecretWall {
                        continue;
                    }
                    let px = m(pz_node.x_mm);
                    let pz = m(pz_node.z_mm);
                    match pz_node.kind {
                        TombPuzzleKind::BaguaPlate => {
                            // Carved octagonal nephrite-jade stone relief dais + golden bronze Bagua border ring!
                            root.spawn((
                                TombPuzzleVis {
                                    id: pz_node.id,
                                    kind: pz_node.kind,
                                },
                                Mesh3d(state.cyl_m.clone()),
                                MeshMaterial3d(state.jade_off_mat.clone()),
                                Transform::from_xyz(px, floor_y + 0.07, pz)
                                    .with_scale(Vec3::new(1.85, 0.14, 1.85)),
                            ));
                            root.spawn((
                                Mesh3d(state.ring_m.clone()),
                                MeshMaterial3d(state.gold_mat.clone()),
                                Transform::from_xyz(px, floor_y + 0.145, pz)
                                    .with_scale(Vec3::new(1.06, 1.0, 1.06)),
                            ));
                        }
                        TombPuzzleKind::OilBrazier => {
                            root.spawn((
                                WorldAssetRoot(tex.glb_bronze_ding.clone()),
                                Transform::from_xyz(px, floor_y, pz).with_scale(Vec3::splat(1.18)),
                            ));
                            root.spawn((
                                TombPuzzleVis {
                                    id: pz_node.id,
                                    kind: pz_node.kind,
                                },
                                Mesh3d(state.sphere_m.clone()),
                                MeshMaterial3d(state.jade_off_mat.clone()),
                                Transform::from_xyz(px, floor_y + 1.15, pz)
                                    .with_scale(Vec3::splat(0.55)),
                            ));
                        }
                        TombPuzzleKind::ShortcutWinch => {
                            root.spawn((
                                TombPuzzleVis {
                                    id: pz_node.id,
                                    kind: pz_node.kind,
                                },
                                Mesh3d(state.cube_m.clone()),
                                MeshMaterial3d(state.gold_mat.clone()),
                                Transform::from_xyz(px, floor_y + 0.85, pz)
                                    .with_scale(Vec3::new(0.45, 1.5, 0.45)),
                            ));
                        }
                        TombPuzzleKind::CrackedSecretWall => {}
                    }
                }

                // e2) M88 Interactive 3-Mirror Skylight Optical Beam Puzzle (`青铜聚光镜` + `日晷玄玉印台`)!
                let lp = &layout.light_puzzle;
                for mir in &lp.mirrors {
                    let yaw_rad = f32::from(mir.yaw_octant & 7) * std::f32::consts::FRAC_PI_4;
                    root.spawn((
                        TombMirrorVis { id: mir.id },
                        WorldAssetRoot(tex.glb_m88_bronze_mirror_stand.clone()),
                        Transform::from_xyz(m(mir.x_mm), floor_y, m(mir.z_mm))
                            .with_rotation(Quat::from_rotation_y(yaw_rad)),
                        Visibility::Visible,
                    ));
                }
                // Sculpted Imperial Jade Sun-Seal Pedestal (`m88_jade_sun_seal_pedestal.glb`)
                let seal_x = m(lp.seal_x_mm);
                let seal_z = m(lp.seal_z_mm);
                root.spawn((
                    WorldAssetRoot(tex.glb_m88_jade_sun_seal_pedestal.clone()),
                    Transform::from_xyz(seal_x, floor_y, seal_z),
                    Visibility::Visible,
                ));
                // Glowing Relic Seal Activation Halo & Vertical Cyan-Gold Beam when puzzle solved!
                let seal_shaft_mat = optical.shaft_mats.add(ExtendedMaterial {
                    base: StandardMaterial {
                        base_color: Color::srgba(0.38, 0.96, 0.84, 0.16),
                        unlit: true,
                        alpha_mode: AlphaMode::Blend,
                        cull_mode: None,
                        depth_bias: 1.0,
                        ..default()
                    },
                    extension: SongVolumetricShaftExt {
                        shaft_cfg: SongVolumetricShaftParams {
                            tint_opacity: Vec4::new(0.42, 0.98, 0.86, 0.16),
                            anim_params: Vec4::new(0.0, 0.42, 3.6, 1.75),
                        },
                    },
                });
                root.spawn((
                    TombJadeSealHaloVis,
                    Transform::from_xyz(seal_x, floor_y + 0.08, seal_z),
                    if lp.seal_unlocked {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    },
                ))
                .with_children(|sp| {
                    sp.spawn((
                        Mesh3d(state.ring_m.clone()),
                        MeshMaterial3d(state.jade_on_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::splat(1.65)),
                    ));
                    sp.spawn((
                        Mesh3d(state.beam_cyl_m.clone()),
                        MeshMaterial3d(seal_shaft_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 3.4, 0.0).with_scale(Vec3::new(0.95, 6.8, 0.95)),
                        VolumetricShaftBeam {
                            kind: ShaftKind::IncensePlume,
                            base_opacity: 0.16,
                            mat_handle: seal_shaft_mat,
                        },
                    ));
                    sp.spawn((
                        PointLight {
                            color: Color::srgb(0.32, 0.98, 0.84),
                            intensity: 48_000.0,
                            range: 12.0,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 1.45, 0.0),
                    ));
                });

                // 4 Dynamic Horizontal/Oculus Optical Light-Beam Shafts (`Oculus -> M0 -> M1 -> M2 -> Jade Seal`)
                for seg_idx in 0..4usize {
                    let beam_halo_mat = optical.shaft_mats.add(ExtendedMaterial {
                        base: StandardMaterial {
                            base_color: Color::srgba(0.42, 0.94, 0.90, 0.14),
                            unlit: true,
                            alpha_mode: AlphaMode::Blend,
                            cull_mode: None,
                            depth_bias: 1.0,
                            ..default()
                        },
                        extension: SongVolumetricShaftExt {
                            shaft_cfg: SongVolumetricShaftParams {
                                tint_opacity: Vec4::new(0.46, 0.96, 0.92, 0.14),
                                anim_params: Vec4::new(0.0, 0.55, 3.2, 1.75),
                            },
                        },
                    });
                    root.spawn((
                        TombLightBeamVis { seg_idx },
                        Transform::from_xyz(seal_x, floor_y + 1.16, seal_z),
                        Visibility::Hidden,
                    ))
                    .with_children(|bp| {
                        // Slender luminous cyan-jade optical core (`0.09 m` diameter)
                        bp.spawn((
                            Mesh3d(state.cyl_m.clone()),
                            MeshMaterial3d(state.beam_core_mat.clone()),
                            NotShadowCaster,
                            Transform::from_scale(Vec3::new(0.18, 1.0, 0.18)),
                        ));
                        // Silky Jimenez IGN volumetric outer optical aura
                        bp.spawn((
                            Mesh3d(state.beam_cyl_m.clone()),
                            MeshMaterial3d(beam_halo_mat.clone()),
                            NotShadowCaster,
                            Transform::from_scale(Vec3::new(0.55, 1.0, 0.55)),
                            VolumetricShaftBeam {
                                kind: ShaftKind::IncensePlume,
                                base_opacity: 0.14,
                                mat_handle: beam_halo_mat,
                            },
                        ));
                    });
                }

                // f) Tomb Treasure Chests (Secret Epic Reliquary & Shortcut Coffer)
                for ch in &layout.chests {
                    let mat = if ch.is_secret_epic {
                        state.chest_epic_mat.clone()
                    } else {
                        state.chest_rare_mat.clone()
                    };
                    root.spawn((
                        TombChestVis { id: ch.id },
                        Mesh3d(state.cube_m.clone()),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(m(ch.x_mm), floor_y + 0.42, m(ch.z_mm))
                            .with_scale(Vec3::new(1.18, 0.78, 0.74)),
                    ));
                }

                // g) Tactical Substance Props inside Tomb & Boss Vault (Water Cistern / Oil Press Vat!)
                for (pi, prop) in layout.props.iter().enumerate() {
                    let glb = match prop.kind {
                        PropKind::WaterCistern => tex.glb_water_cistern.clone(),
                        PropKind::OilPressVat => tex.glb_oil_press_vat.clone(),
                        PropKind::IncenseCenser => tex.glb_incense_censer.clone(),
                        _ => tex.glb_bronze_ding.clone(),
                    };
                    root.spawn((
                        TombPropVis { idx: pi },
                        WorldAssetRoot(glb),
                        Transform::from_xyz(m(prop.x_mm), floor_y, m(prop.z_mm))
                            .with_rotation(sim_yaw_quat(prop.yaw_u16))
                            .with_scale(Vec3::splat(1.14)),
                    ));
                }

                // h) Subterranean Armored Terracotta Tomb Guardians
                for (gi, g) in tomb.guards.iter().enumerate() {
                    let sc = if g.is_elite { 1.16 } else { 1.0 };
                    root.spawn((
                        TombGuardVis { idx: gi },
                        Transform::from_xyz(m(g.x_mm), floor_y, m(g.z_mm))
                            .with_scale(Vec3::splat(sc)),
                        Visibility::Visible,
                    ))
                    .with_children(|gp| {
                        gp.spawn((
                            Mesh3d(tex.mesh_song_robe.clone()),
                            MeshMaterial3d(state.guard_mat.clone()),
                            Transform::IDENTITY,
                        ));
                        gp.spawn((
                            Mesh3d(tex.mesh_song_head.clone()),
                            MeshMaterial3d(state.boss_armor_mat.clone()),
                            Transform::from_xyz(0.0, 1.32, 0.0),
                        ));
                        gp.spawn((
                            Mesh3d(state.cube_m.clone()),
                            MeshMaterial3d(state.gold_mat.clone()),
                            Transform::from_xyz(0.45, 1.05, 0.28)
                                .with_scale(Vec3::new(1.15, 0.08, 0.06)),
                        ));
                    });
                }

                // i) Unique Multi-Phase Subterranean Tomb Boss (`XuanjiaGeneral` / `FrostWraith` / `CinderWyrm`)
                let b = &tomb.boss;
                root.spawn((
                    TombBossVis { kind: b.kind },
                    Transform::from_xyz(m(b.x_mm), floor_y, m(b.z_mm))
                        .with_rotation(sim_yaw_quat(b.yaw_u16)),
                    Visibility::Visible,
                ))
                .with_children(|bp| {
                    match b.kind {
                        TombBossKind::IronPagodaDreadlord => {
                            // M83 Sculpted Blender 5.3 Towering `镇岳铁浮屠 · 幽冥战尊` Lamellar Dreadnought!
                            bp.spawn((
                                WorldAssetRoot(tex.glb_m83_iron_pagoda_boss_statue.clone()),
                                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(1.12)),
                            ));
                            bp.spawn((
                                Mesh3d(state.ring_m.clone()),
                                MeshMaterial3d(state.fire_on_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::splat(2.15)),
                            ));
                        }
                        TombBossKind::CinderWyrmSovereign => {
                            bp.spawn((
                                WorldAssetRoot(tex.glb_spirit_dragon.clone()),
                                Transform::from_xyz(0.0, 0.35, 0.0).with_scale(Vec3::splat(1.55)),
                            ));
                        }
                        TombBossKind::FrostWraithMatriarch => {
                            bp.spawn((
                                Mesh3d(tex.mesh_song_robe.clone()),
                                MeshMaterial3d(state.boss_frost_mat.clone()),
                                Transform::from_scale(Vec3::splat(1.38)),
                            ));
                            bp.spawn((
                                Mesh3d(tex.mesh_song_head.clone()),
                                MeshMaterial3d(state.boss_frost_mat.clone()),
                                Transform::from_xyz(0.0, 1.82, 0.0).with_scale(Vec3::splat(1.32)),
                            ));
                            bp.spawn((
                                Mesh3d(state.ring_m.clone()),
                                MeshMaterial3d(state.jade_on_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 1.15, 0.0).with_scale(Vec3::splat(1.45)),
                            ));
                        }
                        TombBossKind::XuanjiaGeneral => {
                            // Towering Ironclad Terracotta Warlord with Horned Gilded Crest & Jade Halberd!
                            bp.spawn((
                                Mesh3d(tex.mesh_song_robe.clone()),
                                MeshMaterial3d(state.boss_armor_mat.clone()),
                                Transform::from_scale(Vec3::new(1.52, 1.48, 1.52)),
                            ));
                            bp.spawn((
                                WorldAssetRoot(tex.glb_hero_cuirass.clone()),
                                Transform::from_xyz(0.0, 1.42, 0.0)
                                    .with_rotation(Quat::from_rotation_y(
                                        std::f32::consts::FRAC_PI_2,
                                    ))
                                    .with_scale(Vec3::splat(1.58)),
                            ));
                            bp.spawn((
                                WorldAssetRoot(tex.glb_tomb_boss_crest.clone()),
                                Transform::from_xyz(0.0, 2.02, 0.0)
                                    .with_rotation(Quat::from_rotation_y(
                                        std::f32::consts::FRAC_PI_2,
                                    ))
                                    .with_scale(Vec3::splat(1.52)),
                            ));
                            bp.spawn((
                                Mesh3d(state.cube_m.clone()),
                                MeshMaterial3d(state.boss_cloak_mat.clone()),
                                Transform::from_xyz(-0.38, 1.25, 0.0)
                                    .with_rotation(Quat::from_rotation_z(-0.18))
                                    .with_scale(Vec3::new(0.10, 1.55, 0.84)),
                            ));
                            // Massive Gilded Dragon Halberd (`方天画戟`)
                            bp.spawn((
                                Mesh3d(state.cyl_m.clone()),
                                MeshMaterial3d(state.gold_mat.clone()),
                                Transform::from_xyz(0.55, 1.42, 0.42)
                                    .with_rotation(Quat::from_rotation_z(-0.28))
                                    .with_scale(Vec3::new(0.08, 2.95, 0.08)),
                            ));
                            bp.spawn((
                                Mesh3d(state.cube_m.clone()),
                                MeshMaterial3d(state.jade_on_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.95, 2.55, 0.42)
                                    .with_rotation(Quat::from_rotation_z(-0.28))
                                    .with_scale(Vec3::new(0.42, 0.72, 0.06)),
                            ));
                        }
                    }
                });
            })
            .id();
        state.root = Some(root_ent);
    } else if !tomb.active_inside
        && let Some(old) = state.root.take()
    {
        commands.entity(old).despawn();
        for (_, ent) in state.loot_spawned.drain() {
            commands.entity(ent).despawn();
        }
        state.spawned_revision = 0;
        return;
    }

    if !tomb.active_inside {
        return;
    }

    // 2. Sync live interactive gates, puzzles, chests, props, guards & boss!
    for (gv, mut tf, mut vis) in &mut gate_q {
        let opened = tomb
            .layout
            .gates
            .iter()
            .find(|g| g.id == gv.id)
            .is_some_and(|g| g.opened);
        if opened {
            *vis = Visibility::Hidden;
            tf.translation.y = gv.base_y - 3.6;
        } else {
            *vis = Visibility::Visible;
            tf.translation.y = gv.base_y;
        }
    }
    for (pv, mut mat_h) in &mut puzzle_q {
        let solved = tomb
            .layout
            .puzzles
            .iter()
            .find(|p| p.id == pv.id)
            .is_some_and(|p| p.solved);
        if solved {
            let target = match pv.kind {
                TombPuzzleKind::OilBrazier => &state.fire_on_mat,
                _ => &state.jade_on_mat,
            };
            if mat_h.0 != *target {
                mat_h.0 = target.clone();
            }
        }
    }
    for (cv, mut tf) in &mut chest_q {
        let opened = tomb
            .layout
            .chests
            .iter()
            .find(|c| c.id == cv.id)
            .is_some_and(|c| c.opened);
        tf.scale.y = if opened { 0.36 } else { 0.78 };
    }
    for (pv, mut vis) in &mut prop_q {
        let broken = tomb.prop_broken.get(pv.idx).copied().unwrap_or(false);
        *vis = if broken {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for (gv, mut tf, mut vis) in &mut guard_q {
        if let Some(g) = tomb.guards.get(gv.idx) {
            if !g.alive {
                *vis = Visibility::Hidden;
            } else {
                *vis = Visibility::Visible;
                let ph = (f32::from(g.anim_phase) / 65_536.0) * std::f32::consts::TAU;
                tf.translation = Vec3::new(m(g.x_mm), floor_y + ph.sin().abs() * 0.08, m(g.z_mm));
                tf.rotation = sim_yaw_quat(g.yaw_u16);
            }
        }
    }
    for (bv, mut tf, mut vis) in &mut boss_q {
        let b = &tomb.boss;
        if !b.alive {
            *vis = Visibility::Hidden;
        } else {
            *vis = Visibility::Visible;
            let ph = (f32::from(b.anim_phase) / 65_536.0) * std::f32::consts::TAU;
            let hover = if bv.kind == TombBossKind::CinderWyrmSovereign {
                0.35 + (t * 2.4).sin() * 0.18
            } else if bv.kind == TombBossKind::FrostWraithMatriarch {
                0.22 + (t * 3.0).sin() * 0.12
            } else {
                ph.sin().abs() * 0.10
            };
            let stagger_lean = if b.stagger_ticks > 0 { 0.32 } else { 0.0 };
            let enrage_scale = if b.phase >= 2 { 1.12 } else { 1.0 };
            tf.translation = Vec3::new(m(b.x_mm), floor_y + hover, m(b.z_mm));
            tf.rotation = sim_yaw_quat(b.yaw_u16) * Quat::from_rotation_z(stagger_lean);
            tf.scale = Vec3::splat(enrage_scale);
        }
    }

    // 2b. M88 Animate Rotating Bronze Mirrors, Optical Light-Beam Chain & Jade Sun-Seal Halo!
    let lp = &tomb.layout.light_puzzle;
    for (mv, mut tf) in &mut optical.mirror_q {
        if let Some(mir) = lp.mirrors.get(mv.id as usize) {
            let target_yaw = f32::from(mir.yaw_octant & 7) * std::f32::consts::FRAC_PI_4;
            tf.rotation = tf.rotation.slerp(Quat::from_rotation_y(target_yaw), 0.28);
        }
    }
    for (bv, mut tf, mut vis) in &mut optical.beam_q {
        let Some(seg) = lp.segments.get(bv.seg_idx) else {
            *vis = Visibility::Hidden;
            continue;
        };
        if !seg.active {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        if bv.seg_idx == 0 {
            // Vertical cyan skylight oculus core descending directly onto Mirror 0 disc (`y = +1.16..+6.8 m`)
            let mx = m(seg.x1_mm);
            let mz = m(seg.z1_mm);
            tf.translation = Vec3::new(mx, floor_y + 3.98, mz);
            tf.rotation = Quat::IDENTITY;
            tf.scale = Vec3::new(1.15, 5.64, 1.15);
        } else {
            let p0 = Vec3::new(m(seg.x0_mm), floor_y + 1.16, m(seg.z0_mm));
            let p1 = Vec3::new(m(seg.x1_mm), floor_y + 1.16, m(seg.z1_mm));
            let delta = p1 - p0;
            let len = delta.length().max(0.1);
            let dir = delta / len;
            tf.translation = (p0 + p1) * 0.5;
            tf.rotation = Quat::from_rotation_arc(Vec3::Y, dir);
            let pulse = 1.0 + (t * 5.2 + bv.seg_idx as f32).sin() * 0.08;
            tf.scale = Vec3::new(pulse, len, pulse);
        }
    }
    for (_, mut tf, mut vis) in &mut optical.seal_halo_q {
        if lp.seal_unlocked {
            *vis = Visibility::Visible;
            tf.rotation = Quat::from_rotation_y(t * 0.95);
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // 3. Spawn & despawn iconic Diablo/Elden-Ring-grade beaming Tier 1..5 vertical Boss Loot Pillars!
    let active_drop_ids: Vec<u32> = tomb
        .loot_drops
        .iter()
        .filter(|d| !d.collected)
        .map(|d| d.id)
        .collect();
    state.loot_spawned.retain(|id, ent| {
        let keep = active_drop_ids.contains(id);
        if !keep {
            commands.entity(*ent).despawn();
        }
        keep
    });
    for drop in &tomb.loot_drops {
        if drop.collected || state.loot_spawned.contains_key(&drop.id) {
            continue;
        }
        let (base_col, hdr_emissive, beam_h, beam_r) = match drop.rarity_code {
            4 => (
                Color::srgba(1.0, 0.72, 0.16, 0.56),
                LinearRgba::new(5.8, 2.8, 0.35, 1.0),
                7.6f32,
                0.56f32, // T5 Mythic Imperial Gold-Crimson Pillar
            ),
            3 => (
                Color::srgba(0.80, 0.36, 1.0, 0.54),
                LinearRgba::new(3.4, 0.85, 5.2, 1.0),
                6.4,
                0.48, // T4 Epic Amethyst Pillar
            ),
            2 => (
                Color::srgba(0.24, 0.76, 1.0, 0.52),
                LinearRgba::new(0.45, 2.4, 4.8, 1.0),
                5.4,
                0.44, // T3 Rare Azure Pillar
            ),
            1 => (
                Color::srgba(0.26, 0.94, 0.56, 0.48),
                LinearRgba::new(0.35, 3.2, 1.45, 1.0),
                4.6,
                0.40, // T2 Uncommon Jade Pillar
            ),
            _ => (
                Color::srgba(0.96, 0.90, 0.74, 0.46),
                LinearRgba::new(2.2, 1.95, 1.30, 1.0),
                3.8,
                0.36, // T1 Guaranteed Relic-Material Amber-Ivory Beam
            ),
        };
        let outer_beam_mat = materials.add(StandardMaterial {
            base_color: base_col,
            emissive: hdr_emissive * 0.65,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let core_beam_mat = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: hdr_emissive * 1.45,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let ring_mat = materials.add(StandardMaterial {
            base_color: base_col,
            emissive: hdr_emissive * 1.25,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let light_col = match drop.rarity_code {
            4 => Color::srgb(1.0, 0.68, 0.18),
            3 => Color::srgb(0.76, 0.36, 1.0),
            2 => Color::srgb(0.28, 0.72, 1.0),
            1 => Color::srgb(0.26, 0.92, 0.56),
            _ => Color::srgb(0.96, 0.88, 0.68),
        };
        let lx = m(drop.x_mm);
        let lz = m(drop.z_mm);
        let ent = commands
            .spawn((
                TombLootDropVis,
                Transform::from_xyz(lx, floor_y + 0.05, lz),
                Visibility::Visible,
            ))
            .with_children(|lp| {
                // Ornate gilded reliquary coffer on stone floor
                lp.spawn((
                    Mesh3d(state.cube_m.clone()),
                    MeshMaterial3d(state.gold_mat.clone()),
                    Transform::from_xyz(0.0, 0.28, 0.0)
                        .with_rotation(Quat::from_rotation_y(0.78))
                        .with_scale(Vec3::new(0.64, 0.44, 0.64)),
                ));
                // Glowing rarity ground halo ring
                lp.spawn((
                    Mesh3d(state.ring_m.clone()),
                    MeshMaterial3d(ring_mat),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.06, 0.0).with_scale(Vec3::splat(1.25)),
                ));
                // Outer translucent additive rarity light pillar
                lp.spawn((
                    Mesh3d(state.beam_cyl_m.clone()),
                    MeshMaterial3d(outer_beam_mat),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, beam_h * 0.5, 0.0).with_scale(Vec3::new(
                        beam_r * 2.2,
                        beam_h,
                        beam_r * 2.2,
                    )),
                ));
                // Brilliant central HDR skyward core needle
                lp.spawn((
                    Mesh3d(state.beam_cyl_m.clone()),
                    MeshMaterial3d(core_beam_mat),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, beam_h * 0.5, 0.0).with_scale(Vec3::new(
                        beam_r * 0.62,
                        beam_h * 1.04,
                        beam_r * 0.62,
                    )),
                ));
                lp.spawn((
                    PointLight {
                        color: light_col,
                        intensity: 26_000.0 + f32::from(drop.rarity_code) * 10_000.0,
                        range: 11.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 1.5, 0.0),
                ));
            })
            .id();
        state.loot_spawned.insert(drop.id, ent);
    }
}
