//! M36 — Northern Song Open-Road World Renderer:
//! 1. Rural Farming & Sericulture Village (`杏花桑麻村` cottages, stone mill, mulberry racks)
//! 2. Wayside Post-Road Tea-Shed (`十里长亭 · 官道茶棚`) & Carved Milestone Steles (`青州官道里碑`)
//! 3. Woodland Creek & Carved Stone Arch Post-Road Bridge (`翠溪石桥`) + Grazing Sika Deer & Cranes
//! 4. 3 Animated Northern Song Trading Coaches (rotating spoked wheels, arched canopy, cargo, harnessed horse)
//! 5. 18 Articulated Song Road Travelers (farmers, weavers, tourists, pilgrims, peddlers, escorts, highwaymen)
//! 6. Scouting ring. Travel and discovery text lives in hud::journey.

use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::{RoadRole, SimWorld};
use jianghu_world::SettlementScene;

use crate::{
    actors::{build_ring_mesh, m},
    foliage_arch::spawn_curved_song_roof,
    textures::ProceduralTextures,
    world_render::OverworldGroundSlab,
};

/// Spoked wagon wheel outer radius (meters; cylinder scale `1.06` -> radius `0.53 m`).
pub const COACH_WHEEL_RADIUS_M: f32 = 0.53;

#[derive(Component)]
pub struct TradeCoachVis {
    pub id: u8,
}

#[derive(Component)]
pub struct CoachWheelVis {
    pub coach_id: u8,
}

/// Marker on the harnessed `glb_song_warhorse` pulling each `SimTradeCoach`, enabling
/// `actors::sync_articulated_npc_and_creature_limbs` to bind and animate its 4 legs + neck + tail
/// synced directly to `coach.wheel_phase_u16` (zero sliding frozen draft horses!).
#[derive(Component)]
pub struct CoachDraftHorseVis {
    pub coach_id: u8,
}

#[derive(Component)]
pub struct RoadTravelerVis {
    pub id: u8,
}

#[derive(Component)]
pub struct ScoutPulseRingVis;

/// Evaluates the exact flush ground elevation (meters) for open-road vehicles and travelers,
/// delegating directly to `SettlementScene::ground_height_mm` (single source of truth for the
/// `翠溪石桥` `290 mm` stone bridge deck + `1.2 m` north/south approach ramps).
#[inline]
pub fn sample_open_road_ground_y_m(scene: &SettlementScene, x_mm: i32, z_mm: i32) -> f32 {
    m(scene.ground_height_mm(x_mm, z_mm))
}

/// Evaluates smooth fore/aft terrain pitch (radians) along a coach's heading so all 4 spoked wheels
/// track stone bridge ramps cleanly without burying or hovering.
#[inline]
pub fn compute_coach_slope_pitch_rad(
    scene: &SettlementScene,
    x_mm: i32,
    z_mm: i32,
    yaw_u16: u16,
) -> f32 {
    let heading_rad = (f32::from(yaw_u16) / 65_536.0) * std::f32::consts::TAU;
    let dx = (heading_rad.cos() * 1_200.0).round() as i32;
    let dz = (heading_rad.sin() * 1_200.0).round() as i32;
    let h_front = sample_open_road_ground_y_m(scene, x_mm + dx, z_mm + dz);
    let h_back = sample_open_road_ground_y_m(scene, x_mm - dx, z_mm - dz);
    ((h_front - h_back) / 2.4).atan().clamp(-0.24, 0.24)
}

#[allow(clippy::too_many_lines)]
pub fn spawn_open_road_world(
    commands: &mut Commands,

    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
    sim: &SimWorld,
) {
    let cube = meshes.add(Cuboid::from_length(1.0));
    let cyl = meshes.add(Cylinder::new(0.5, 1.0));
    let sphere = meshes.add(Sphere::new(0.5));
    let cone = meshes.add(Cone::new(0.5, 1.0));
    let scout_ring = meshes.add(build_ring_mesh(0.86, 1.0, 48));

    let plaster_mat =
        tex.plaster_wall
            .to_material(materials, Color::srgb(0.86, 0.82, 0.74), 0.86, 0.0);
    let mud_base_mat =
        tex.flagstone
            .to_material(materials, Color::srgb(0.46, 0.44, 0.41), 0.90, 0.0);
    let timber_mat =
        tex.oak_timber
            .to_material(materials, Color::srgb(0.38, 0.25, 0.16), 0.78, 0.02);
    let roof_mat = tex
        .roof_slate
        .to_material(materials, Color::srgb(0.27, 0.29, 0.33), 0.68, 0.06);
    let thatch_mat =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.68, 0.56, 0.34), 0.88, 0.0);
    let canopy_indigo =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.20, 0.34, 0.44), 0.82, 0.0);
    let canopy_crimson =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.62, 0.18, 0.15), 0.78, 0.0);
    let stone_stele =
        tex.limestone
            .to_material(materials, Color::srgb(0.60, 0.59, 0.56), 0.82, 0.02);
    let brass_mat = tex
        .brass
        .to_material(materials, Color::srgb(0.88, 0.72, 0.34), 0.30, 0.85);
    let steel_mat =
        tex.bare_steel
            .to_material(materials, Color::srgb(0.72, 0.74, 0.78), 0.34, 0.88);
    let skin_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.66, 0.54),
        perceptual_roughness: 0.76,
        ..default()
    });
    let lamp_glow = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.84, 0.42),
        emissive: LinearRgba::new(4.2, 2.4, 0.62, 1.0),
        unlit: true,
        ..default()
    });
    let creek_water_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.11, 0.36, 0.38, 0.90),
        normal_map_texture: Some(tex.water_normal.clone()),
        perceptual_roughness: 0.12,
        metallic: 0.18,
        reflectance: 0.85,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let reed_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.42, 0.22),
        perceptual_roughness: 0.84,
        ..default()
    });

    // 1. Rural Northern Song Farming & Sericulture Cottages (`杏花桑麻村`)
    for fh in &scene.rural_farmhouses {
        let fx = m(fh.x_mm);
        let fz = m(fh.z_mm);
        let fw = m(fh.width_mm);
        let fd = m(fh.depth_mm);
        let h = 2.85f32;
        commands
            .spawn((
                OverworldGroundSlab,
                Transform::from_xyz(fx, 0.0, fz),
                Visibility::Visible,
            ))
            .with_children(|p| {
                // Stone plinth
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(mud_base_mat.clone()),
                    Transform::from_xyz(0.0, 0.22, 0.0).with_scale(Vec3::new(
                        fw + 0.35,
                        0.44,
                        fd + 0.35,
                    )),
                ));
                // Whitewashed rammed-earth plaster walls
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(plaster_mat.clone()),
                    Transform::from_xyz(0.0, 0.44 + h * 0.5, 0.0).with_scale(Vec3::new(fw, h, fd)),
                ));
                // Corner timber posts & front doorway lattice
                for &(cx, cz) in &[
                    (-fw * 0.49, -fd * 0.49),
                    (fw * 0.49, -fd * 0.49),
                    (-fw * 0.49, fd * 0.49),
                    (fw * 0.49, fd * 0.49),
                ] {
                    p.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(timber_mat.clone()),
                        Transform::from_xyz(cx, 0.44 + h * 0.5, cz).with_scale(Vec3::new(
                            0.22,
                            h + 0.1,
                            0.22,
                        )),
                    ));
                }
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(timber_mat.clone()),
                    Transform::from_xyz(fw * 0.505, 1.38, 0.0)
                        .with_scale(Vec3::new(0.08, 1.85, 1.25)),
                ));
                // Curved Song slate farm roof
                spawn_curved_song_roof(
                    p,
                    meshes,
                    &cube,
                    roof_mat.clone(),
                    timber_mat.clone(),
                    timber_mat.clone(),
                    mud_base_mat.clone(),
                    brass_mat.clone(),
                    fw + 1.4,
                    fd + 1.4,
                    0.44 + h,
                    1.32,
                    false,
                );
                // Optional stone millstone (`石磨`) or mulberry drying rack beside farmhouse eaves
                if fh.has_millstone {
                    p.spawn((
                        Mesh3d(cyl.clone()),
                        MeshMaterial3d(stone_stele.clone()),
                        Transform::from_xyz(fw * 0.68, 0.38, 1.3)
                            .with_scale(Vec3::new(1.15, 0.76, 1.15)),
                    ));
                    p.spawn((
                        Mesh3d(cyl.clone()),
                        MeshMaterial3d(stone_stele.clone()),
                        Transform::from_xyz(fw * 0.68, 0.86, 1.3)
                            .with_scale(Vec3::new(0.95, 0.28, 0.95)),
                    ));
                }
                if fh.has_mulberry_rack {
                    for &rx in &[-0.9f32, 0.9] {
                        p.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(timber_mat.clone()),
                            Transform::from_xyz(fw * 0.66, 0.85, rx)
                                .with_scale(Vec3::new(0.10, 1.70, 0.10)),
                        ));
                    }
                    p.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(thatch_mat.clone()),
                        Transform::from_xyz(fw * 0.66, 1.32, 0.0)
                            .with_scale(Vec3::new(0.55, 0.08, 2.25)),
                    ));
                }
            });
    }

    // 2. Wayside Post-Road Tea-Shed (`十里长亭 · 官道茶棚`)
    for ts in &scene.tea_sheds {
        let tx = m(ts.x_mm);
        let tz = m(ts.z_mm);
        let tw = m(ts.width_mm);
        let td = m(ts.depth_mm);
        let h = 3.15f32;
        commands
            .spawn((
                OverworldGroundSlab,
                Transform::from_xyz(tx, 0.0, tz),
                Visibility::Visible,
            ))
            .with_children(|p| {
                // Raised flagstone tea terrace
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(mud_base_mat.clone()),
                    Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::new(
                        tw + 0.8,
                        0.16,
                        td + 0.8,
                    )),
                ));
                // 4 sturdy timber pavilion columns + tie beams
                for &(cx, cz) in &[
                    (-tw * 0.44, -td * 0.42),
                    (tw * 0.44, -td * 0.42),
                    (-tw * 0.44, td * 0.42),
                    (tw * 0.44, td * 0.42),
                ] {
                    p.spawn((
                        Mesh3d(cyl.clone()),
                        MeshMaterial3d(timber_mat.clone()),
                        Transform::from_xyz(cx, h * 0.5 + 0.12, cz)
                            .with_scale(Vec3::new(0.22, h, 0.22)),
                    ));
                }
                // Warm woven-thatch & timber tea-shed roof
                spawn_curved_song_roof(
                    p,
                    meshes,
                    &cube,
                    thatch_mat.clone(),
                    timber_mat.clone(),
                    timber_mat.clone(),
                    mud_base_mat.clone(),
                    brass_mat.clone(),
                    tw + 1.8,
                    td + 1.8,
                    h + 0.12,
                    1.28,
                    false,
                );
                // Fluttering roadside indigo `茶` pennant pole facing the Imperial Highway!
                p.spawn((
                    Mesh3d(cyl.clone()),
                    MeshMaterial3d(timber_mat.clone()),
                    Transform::from_xyz(-tw * 0.54, 2.25, -td * 0.36)
                        .with_scale(Vec3::new(0.08, 4.5, 0.08)),
                ));
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(canopy_indigo.clone()),
                    Transform::from_xyz(-tw * 0.54 - 0.42, 3.65, -td * 0.36)
                        .with_scale(Vec3::new(0.84, 1.35, 0.05)),
                ));
                // Warm hanging paper lanterns beneath tea-shed eaves
                for &lz in &[-td * 0.36, td * 0.36] {
                    p.spawn((
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(lamp_glow.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(-tw * 0.46, 2.65, lz)
                            .with_scale(Vec3::new(0.28, 0.36, 0.28)),
                    ));
                }
            });
    }

    // 3. Imperial Post-Road Milestone Steles & Crossroad Signposts (`青州官道里碑`)
    for st in &scene.milestone_steles {
        let sx = m(st.x_mm);
        let sz = m(st.z_mm);
        commands
            .spawn((
                OverworldGroundSlab,
                Transform::from_xyz(sx, 0.0, sz),
                Visibility::Visible,
            ))
            .with_children(|p| {
                // Carved stone base plinth + vertical inscribed stele tablet + capstone
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(mud_base_mat.clone()),
                    Transform::from_xyz(0.0, 0.16, 0.0).with_scale(Vec3::new(1.05, 0.32, 0.72)),
                ));
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stone_stele.clone()),
                    Transform::from_xyz(0.0, 1.08, 0.0).with_scale(Vec3::new(0.76, 1.56, 0.24)),
                ));
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stone_stele.clone()),
                    Transform::from_xyz(0.0, 1.94, 0.0).with_scale(Vec3::new(0.92, 0.22, 0.36)),
                ));
                // Wooden directional fork signpost beside stele
                p.spawn((
                    Mesh3d(cyl.clone()),
                    MeshMaterial3d(timber_mat.clone()),
                    Transform::from_xyz(0.86, 1.15, 0.0).with_scale(Vec3::new(0.11, 2.30, 0.11)),
                ));
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(timber_mat.clone()),
                    Transform::from_xyz(0.86, 1.95, 0.34).with_scale(Vec3::new(0.08, 0.24, 0.92)),
                ));
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(timber_mat.clone()),
                    Transform::from_xyz(0.50, 1.66, 0.0).with_scale(Vec3::new(0.84, 0.22, 0.08)),
                ));
            });
    }

    // 4. Scenic Woodland Creek & Carved Song Stone Arch Post-Road Bridge (`翠溪石桥`)
    for ck in &scene.woodland_creeks {
        let cx = m((ck.min_x + ck.max_x) / 2);
        let cz = m((ck.min_z + ck.max_z) / 2);
        let cw = m(ck.max_x - ck.min_x);
        let cd = m(ck.max_z - ck.min_z);
        let bx = m((ck.bridge_min_x + ck.bridge_max_x) / 2);
        let bw = m(ck.bridge_max_x - ck.bridge_min_x);
        commands
            .spawn((
                OverworldGroundSlab,
                Transform::from_xyz(0.0, 0.0, 0.0),
                Visibility::Visible,
            ))
            .with_children(|p| {
                // Recessed stone streambed + glistening water ribbon
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(mud_base_mat.clone()),
                    Transform::from_xyz(cx, -0.18, cz).with_scale(Vec3::new(cw, 0.16, cd + 0.9)),
                ));
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(creek_water_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(cx, -0.02, cz).with_scale(Vec3::new(cw, 0.12, cd)),
                ));
                // Carved stone-arch highway bridge deck + balustrades & lotus-bud finials
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stone_stele.clone()),
                    Transform::from_xyz(bx, 0.14, cz).with_scale(Vec3::new(bw, 0.30, cd + 3.4)),
                ));
                for &side in &[-1.0f32, 1.0] {
                    let rx = bx + side * (bw * 0.5 - 0.18);
                    p.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(stone_stele.clone()),
                        Transform::from_xyz(rx, 0.72, cz).with_scale(Vec3::new(
                            0.26,
                            0.86,
                            cd + 3.2,
                        )),
                    ));
                    for &pz in &[-3.2f32, -1.6, 0.0, 1.6, 3.2] {
                        p.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(stone_stele.clone()),
                            Transform::from_xyz(rx, 1.24, cz + pz)
                                .with_scale(Vec3::new(0.32, 0.28, 0.32)),
                        ));
                    }
                }
                // Swaying creekside reeds & wild wildlife (Sika Deer & Red-Crowned Cranes!)
                for k in 0..14i32 {
                    let sign = if k % 2 == 0 { -1.0f32 } else { 1.0 };
                    let rx = sign * (5.6 + (k as f32) * 1.9);
                    let rz = cz + if k % 3 == 0 { -1.9 } else { 1.9 };
                    p.spawn((
                        Mesh3d(cone.clone()),
                        MeshMaterial3d(reed_mat.clone()),
                        Transform::from_xyz(rx, 0.42, rz).with_scale(Vec3::new(0.45, 0.92, 0.45)),
                    ));
                }
                // Wild Sika Deer & Red-Crowned Cranes along the scenic ecological gallery!
                for &(dx, dz, yaw) in &[(-10.8f32, 91.6f32, 0.6f32), (10.6, 98.4, -2.2)] {
                    p.spawn((
                        WorldAssetRoot(tex.glb_sika_deer.clone()),
                        Transform::from_xyz(dx, 0.04, dz)
                            .with_rotation(Quat::from_rotation_y(yaw))
                            .with_scale(Vec3::splat(1.16)),
                    ));
                }
                for &(crx, crz, yaw) in &[(-13.4f32, 96.4f32, 1.1f32), (11.8, 93.4, -1.4)] {
                    p.spawn((
                        WorldAssetRoot(tex.glb_red_crowned_crane.clone()),
                        Transform::from_xyz(crx, 0.04, crz)
                            .with_rotation(Quat::from_rotation_y(yaw))
                            .with_scale(Vec3::splat(1.12)),
                    ));
                }
            });
    }

    // 5. 3 Live Articulated Animated Northern Song Trading Coaches (`SimTradeCoach`)
    for coach in &sim.open_road.coaches {
        let canopy_mat = match coach.id {
            0 => thatch_mat.clone(),
            1 => canopy_indigo.clone(),
            _ => canopy_crimson.clone(),
        };
        let ground_y = sample_open_road_ground_y_m(scene, coach.x_mm, coach.z_mm);
        commands
            .spawn((
                OverworldGroundSlab,
                TradeCoachVis { id: coach.id },
                Transform::from_xyz(m(coach.x_mm), ground_y, m(coach.z_mm)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                // Heavy oak wagon chassis bed & side slatted cargo rails (oriented along +X local forward)
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(timber_mat.clone()),
                    Transform::from_xyz(-0.35, 0.72, 0.0).with_scale(Vec3::new(2.75, 0.22, 1.56)),
                ));
                for &sz in &[-0.74f32, 0.74] {
                    p.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(timber_mat.clone()),
                        Transform::from_xyz(-0.35, 1.08, sz)
                            .with_scale(Vec3::new(2.70, 0.56, 0.10)),
                    ));
                }
                // Arched woven-bamboo rain canopy over cargo bed
                p.spawn((
                    Mesh3d(cyl.clone()),
                    MeshMaterial3d(canopy_mat.clone()),
                    Transform::from_xyz(-0.42, 1.66, 0.0)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(1.52, 2.55, 1.58)),
                ));
                // Stacked silk chests & grain bales peeking out the rear
                p.spawn((
                    WorldAssetRoot(tex.prop_market_crates.clone()),
                    Transform::from_xyz(-1.18, 0.84, 0.0).with_scale(Vec3::splat(0.76)),
                ));
                // Warm brass front carriage lantern
                p.spawn((
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(lamp_glow.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(1.06, 1.62, 0.52).with_scale(Vec3::splat(0.24)),
                ));
                // Twin wooden draft shafts extending forward to harnessed horse
                for &sz in &[-0.44f32, 0.44] {
                    p.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(timber_mat.clone()),
                        Transform::from_xyz(1.88, 0.82, sz).with_scale(Vec3::new(2.15, 0.09, 0.09)),
                    ));
                }
                // 4 Rotating Spoked Wooden Wagon Wheels flush on ground (`y = COACH_WHEEL_RADIUS_M`)
                for &(wx, wz) in &[
                    (-1.22f32, -0.84f32),
                    (-1.22, 0.84),
                    (0.56, -0.84),
                    (0.56, 0.84),
                ] {
                    p.spawn((
                        CoachWheelVis { coach_id: coach.id },
                        Transform::from_xyz(wx, COACH_WHEEL_RADIUS_M, wz),
                        Visibility::Visible,
                    ))
                    .with_children(|w| {
                        w.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(timber_mat.clone()),
                            Transform::from_rotation(Quat::from_rotation_x(
                                std::f32::consts::FRAC_PI_2,
                            ))
                            .with_scale(Vec3::new(
                                COACH_WHEEL_RADIUS_M * 2.0,
                                0.14,
                                COACH_WHEEL_RADIUS_M * 2.0,
                            )),
                        ));
                        // Cross spokes so wheel rotation is crisp and readable in motion
                        w.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(brass_mat.clone()),
                            Transform::from_scale(Vec3::new(0.96, 0.10, 0.18)),
                        ));
                        w.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(brass_mat.clone()),
                            Transform::from_scale(Vec3::new(0.10, 0.96, 0.18)),
                        ));
                    });
                }
                // Harnessed Northern Song Draft Horse facing +X between twin wooden draft shafts,
                // bound by `sync_articulated_npc_and_creature_limbs` via `CoachDraftHorseVis`.
                p.spawn((
                    CoachDraftHorseVis { coach_id: coach.id },
                    WorldAssetRoot(tex.glb_song_warhorse.clone()),
                    Transform::from_xyz(2.42, 0.0, 0.0).with_scale(Vec3::splat(0.92)),
                ));
            });
    }

    // 6. 18 Living Articulated Northern Song Road Travelers (`SimRoadTraveler`)
    for tr in &sim.open_road.travelers {
        let robe_mat = tex.linen_fabric.to_material(
            materials,
            Color::srgb(tr.robe_rgb[0], tr.robe_rgb[1], tr.robe_rgb[2]),
            0.78,
            0.02,
        );
        let tr_ground_y = sample_open_road_ground_y_m(scene, tr.x_mm, tr.z_mm);
        commands
            .spawn((
                OverworldGroundSlab,
                RoadTravelerVis { id: tr.id },
                Transform::from_xyz(m(tr.x_mm), tr_ground_y, m(tr.z_mm)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                // Sculpted Song robe torso + head
                p.spawn((
                    Mesh3d(tex.mesh_song_robe.clone()),
                    MeshMaterial3d(robe_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(1.04)),
                ));
                p.spawn((
                    Mesh3d(tex.mesh_song_head.clone()),
                    MeshMaterial3d(skin_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(1.04)),
                ));
                // Role-authentic Song headgear & hand prop silhouettes!
                match tr.role {
                    RoadRole::Farmer
                    | RoadRole::Peddler
                    | RoadRole::CaravanEscort
                    | RoadRole::Highwayman => {
                        // Conical bamboo douli hat (`斗笠`)
                        p.spawn((
                            Mesh3d(cone.clone()),
                            MeshMaterial3d(thatch_mat.clone()),
                            Transform::from_xyz(0.0, 1.82, 0.0)
                                .with_scale(Vec3::new(0.76, 0.24, 0.76)),
                        ));
                    }
                    RoadRole::TouristScholar | RoadRole::Courier => {
                        // Song black silk scholar cap (`幞头`)
                        p.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(timber_mat.clone()),
                            Transform::from_xyz(0.0, 1.80, 0.0)
                                .with_scale(Vec3::new(0.32, 0.20, 0.32)),
                        ));
                    }
                    _ => {}
                }
                match tr.role {
                    RoadRole::Peddler => {
                        // Traditional Song shoulder carrying pole (`货郎扁担`) + twin wicker baskets
                        p.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(timber_mat.clone()),
                            Transform::from_xyz(0.0, 1.38, 0.0)
                                .with_scale(Vec3::new(0.07, 0.07, 1.85)),
                        ));
                        for &bz in &[-0.84f32, 0.84] {
                            p.spawn((
                                Mesh3d(cyl.clone()),
                                MeshMaterial3d(thatch_mat.clone()),
                                Transform::from_xyz(0.0, 0.92, bz)
                                    .with_scale(Vec3::new(0.42, 0.44, 0.42)),
                            ));
                        }
                    }
                    RoadRole::Pilgrim => {
                        // Pilgrim wooden walking staff
                        p.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(timber_mat.clone()),
                            Transform::from_xyz(0.36, 0.96, 0.22)
                                .with_scale(Vec3::new(0.055, 1.92, 0.055)),
                        ));
                    }
                    RoadRole::Highwayman | RoadRole::CaravanEscort => {
                        // Drawn forged steel saber blade
                        p.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(steel_mat.clone()),
                            Transform::from_xyz(0.48, 1.08, 0.34)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.55, 0.0, -0.3))
                                .with_scale(Vec3::new(0.06, 0.96, 0.12)),
                        ));
                    }
                    RoadRole::TouristScholar => {
                        // Ivory folding scholar fan (`折扇`)
                        p.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(plaster_mat.clone()),
                            Transform::from_xyz(0.36, 1.12, 0.24)
                                .with_rotation(Quat::from_rotation_z(-0.4))
                                .with_scale(Vec3::new(0.28, 0.24, 0.03)),
                        ));
                    }
                    _ => {}
                }
            });
    }

    // 7. Stoneshard Tracker Sense Scan Ring (`望气寻踪`)
    let scout_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.32, 0.96, 0.78, 0.85),
        emissive: LinearRgba::new(0.9, 4.4, 3.4, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        ScoutPulseRingVis,
        Mesh3d(scout_ring),
        MeshMaterial3d(scout_mat),
        NotShadowCaster,
        Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::splat(0.1)),
        Visibility::Hidden,
    ));
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_open_road_world(
    sim_res: Res<crate::SimRes>,
    mut coach_q: Query<
        (&TradeCoachVis, &mut Transform),
        (
            Without<CoachWheelVis>,
            Without<RoadTravelerVis>,
            Without<ScoutPulseRingVis>,
        ),
    >,
    mut wheel_q: Query<
        (&CoachWheelVis, &mut Transform),
        (
            Without<TradeCoachVis>,
            Without<RoadTravelerVis>,
            Without<ScoutPulseRingVis>,
        ),
    >,
    mut trav_q: Query<
        (&RoadTravelerVis, &mut Transform, &mut Visibility),
        (
            Without<TradeCoachVis>,
            Without<CoachWheelVis>,
            Without<ScoutPulseRingVis>,
        ),
    >,
    mut scout_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<ScoutPulseRingVis>,
            Without<TradeCoachVis>,
            Without<CoachWheelVis>,
            Without<RoadTravelerVis>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let orw = &sim.open_road;
    let in_tomb = crate::tomb_render::is_subterranean_active(sim);

    // 1. Sync moving Northern Song Trading Coaches & spinning spoked wheels (flush on roads & bridges)
    for (vis, mut tf) in &mut coach_q {
        if let Some(c) = orw.coaches.get(vis.id as usize) {
            let yaw = -(c.yaw_u16 as f32 / 65_536.0) * std::f32::consts::TAU;
            let ground_y = sample_open_road_ground_y_m(&sim.scene, c.x_mm, c.z_mm);
            let slope_pitch = compute_coach_slope_pitch_rad(&sim.scene, c.x_mm, c.z_mm, c.yaw_u16);
            tf.translation = Vec3::new(m(c.x_mm), ground_y, m(c.z_mm));
            tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(slope_pitch);
        }
    }
    for (wvis, mut tf) in &mut wheel_q {
        if let Some(c) = orw.coaches.get(wvis.coach_id as usize) {
            let spin = -(c.wheel_phase_u16 as f32 / 65_536.0) * std::f32::consts::TAU;
            tf.rotation = Quat::from_rotation_z(spin);
        }
    }

    // 2. Sync articulated Song Road Travelers with dynamic bridge grounding & natural stride sway
    for (tvis, mut tf, mut vis) in &mut trav_q {
        if let Some(tr) = orw.travelers.get(tvis.id as usize) {
            if !tr.alive || in_tomb {
                *vis = Visibility::Hidden;
                continue;
            }
            *vis = Visibility::Visible;
            let phase = (tr.anim_phase as f32 / 65_536.0) * std::f32::consts::TAU;
            let ground_y = sample_open_road_ground_y_m(&sim.scene, tr.x_mm, tr.z_mm);
            let stride_lift = (phase * 2.0).sin().abs() * 0.028;
            let stride_lean = phase.sin() * 0.042;
            let stride_sway = phase.cos() * 0.032;
            let yaw = -(tr.yaw_u16 as f32 / 65_536.0) * std::f32::consts::TAU;
            tf.translation = Vec3::new(m(tr.x_mm), ground_y + stride_lift, m(tr.z_mm));
            tf.rotation = Quat::from_rotation_y(yaw + std::f32::consts::FRAC_PI_2)
                * Quat::from_euler(EulerRot::XYZ, stride_lean, 0.0, stride_sway);
        }
    }

    // 3. Sync Stoneshard Tracker Sense Scan Ring (`望气寻踪`)
    if let Ok((mut tf, mut vis)) = scout_q.single_mut() {
        let ticks = orw.survival.scout_pulse_ticks;
        if ticks > 0 && !in_tomb {
            *vis = Visibility::Visible;
            let prog = 1.0 - (f32::from(ticks) / 120.0);
            let rad = 1.2 + prog * 18.0;
            tf.translation = Vec3::new(m(sim.player.x_mm), 0.16, m(sim.player.z_mm));
            tf.scale = Vec3::new(rad, 1.0, rad);
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::rng::RngService;

    #[test]
    fn t3_open_road_creek_bridge_grounding_and_flush_coach_wheels() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let ck = scene
            .woodland_creeks
            .first()
            .expect("open road must include woodland creek bridge");
        let bx = (ck.bridge_min_x + ck.bridge_max_x) / 2;
        let bz = (ck.min_z + ck.max_z) / 2;

        // Mid-bridge top deck must elevate coaches/travelers to flush `0.29 m` (290 mm)
        let bridge_y = sample_open_road_ground_y_m(&scene, bx, bz);
        assert!(
            (bridge_y - 0.29).abs() < 0.005,
            "expected creek bridge deck height ~0.29m, got {bridge_y}"
        );
        // Flat road well away from bridge stays flush at `0.0 m`, so wheels at `y=0.53` touch `0.0`!
        let flat_y = sample_open_road_ground_y_m(&scene, bx, ck.min_z - 10_000);
        assert!(
            flat_y.abs() < 0.01,
            "expected flat road y ~0.0m, got {flat_y}"
        );
        assert!((COACH_WHEEL_RADIUS_M - 0.53).abs() < 1e-4);

        // North ramp midpoint pitches coach nose up when heading south (+Z, yaw_u16 = 16384)
        let north_ramp_mid_z = ck.min_z
            - jianghu_world::settlement::CREEK_BRIDGE_DECK_PAD_Z_MM
            - jianghu_world::settlement::CREEK_BRIDGE_RAMP_Z_MM / 2;
        let ramp_pitch = compute_coach_slope_pitch_rad(&scene, bx, north_ramp_mid_z, 16_384);
        assert!(
            ramp_pitch > 0.04,
            "coach climbing north creek-bridge ramp must pitch nose up, got {ramp_pitch}"
        );
    }
}
