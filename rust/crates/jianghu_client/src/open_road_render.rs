//! M36 — Northern Song Open-Road World Renderer:
//! 1. Rural Farming & Sericulture Village (`杏花桑麻村` cottages, stone mill, mulberry racks)
//! 2. Wayside Post-Road Tea-Shed (`十里长亭 · 官道茶棚`) & Carved Milestone Steles (`青州官道里碑`)
//! 3. Woodland Creek & Carved Stone Arch Post-Road Bridge (`翠溪石桥`) + Grazing Sika Deer & Cranes
//! 4. 3 Animated Northern Song Trading Coaches (rotating spoked wheels, arched canopy, cargo, harnessed horse)
//! 5. 18 Articulated Song Road Travelers (farmers, weavers, tourists, pilgrims, peddlers, escorts, highwaymen)
//! 6. Stoneshard Tracker Sense Ring (`望气寻踪`) + Compact Travel Survival & Discovery HUD Strip

use bevy::{
    light::NotShadowCaster,
    prelude::*,
    text::{FontSize, FontSource},
};
use jianghu_sim::{RoadRole, SimWorld};
use jianghu_world::SettlementScene;

use crate::{
    actors::{build_ring_mesh, m},
    character_ui::CharacterDrawerState,
    foliage_arch::spawn_curved_song_roof,
    textures::ProceduralTextures,
    world_map::WorldMapState,
    world_render::OverworldGroundSlab,
    wuxia_mythos::M35OverlayState,
};

fn font_px(font: &Handle<Font>, px: f32) -> TextFont {
    TextFont {
        font: FontSource::Handle(font.clone()),
        font_size: FontSize::Px(px),
        ..default()
    }
}

#[derive(Component)]
pub struct TradeCoachVis {
    pub id: u8,
}

#[derive(Component)]
pub struct CoachWheelVis {
    pub coach_id: u8,
}

#[derive(Component)]
pub struct RoadTravelerVis {
    pub id: u8,
    pub base_y: f32,
}

#[derive(Component)]
pub struct ScoutPulseRingVis;

#[derive(Component)]
pub struct OpenRoadHudRoot;
#[derive(Component)]
pub struct OpenRoadVitalsText;
#[derive(Component)]
pub struct OpenRoadExploreText;

#[derive(Component)]
pub struct DiscoveryBannerRoot;
#[derive(Component)]
pub struct DiscoveryBannerTitle;
#[derive(Component)]
pub struct DiscoveryBannerSub;

#[allow(clippy::too_many_lines)]
pub fn spawn_open_road_world(
    commands: &mut Commands,
    asset_server: &AssetServer,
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
        commands
            .spawn((
                OverworldGroundSlab,
                TradeCoachVis { id: coach.id },
                Transform::from_xyz(m(coach.x_mm), 0.04, m(coach.z_mm)),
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
                // 4 Rotating Spoked Wooden Wagon Wheels!
                for &(wx, wz) in &[
                    (-1.22f32, -0.84f32),
                    (-1.22, 0.84),
                    (0.56, -0.84),
                    (0.56, 0.84),
                ] {
                    p.spawn((
                        CoachWheelVis { coach_id: coach.id },
                        Transform::from_xyz(wx, 0.54, wz),
                        Visibility::Visible,
                    ))
                    .with_children(|w| {
                        w.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(timber_mat.clone()),
                            Transform::from_rotation(Quat::from_rotation_x(
                                std::f32::consts::FRAC_PI_2,
                            ))
                            .with_scale(Vec3::new(1.06, 0.14, 1.06)),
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
                // Harnessed Northern Song Draft Horse pulling out front!
                p.spawn((
                    WorldAssetRoot(tex.glb_song_warhorse.clone()),
                    Transform::from_xyz(2.42, 0.0, 0.0)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(0.92)),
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
        commands
            .spawn((
                OverworldGroundSlab,
                RoadTravelerVis {
                    id: tr.id,
                    base_y: 0.04,
                },
                Transform::from_xyz(m(tr.x_mm), 0.04, m(tr.z_mm)),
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

    // 8. Minimalist Stoneshard Travel Survival & Site Discovery HUD Strip (stacked cleanly BELOW top-left chop + status chip!)
    let font: Handle<Font> = asset_server.load("fonts/noto_serif_sc_song.ttf");
    let ui_font: Handle<Font> = asset_server.load("fonts/noto_sans_sc_ui.otf");
    commands
        .spawn((
            OpenRoadHudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(120.0),
                left: Val::Px(24.0),
                width: Val::Px(322.0),
                flex_direction: FlexDirection::Column,
                border: UiRect::left(Val::Px(2.0)),
                border_radius: BorderRadius::right(Val::Px(3.0)),
                padding: UiRect::axes(Val::Px(9.0), Val::Px(5.5)),
                row_gap: Val::Px(2.5),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.036, 0.048, 0.78)),
            BorderColor::all(Color::srgba(0.86, 0.74, 0.42, 0.78)),
            GlobalZIndex(42),
        ))
        .with_children(|p| {
            p.spawn((
                OpenRoadVitalsText,
                Text::new(""),
                font_px(&ui_font, 10.2),
                TextColor(Color::srgb(0.96, 0.89, 0.66)),
            ));
            p.spawn((
                OpenRoadExploreText,
                Text::new(""),
                font_px(&ui_font, 9.5),
                TextColor(Color::srgb(0.80, 0.92, 0.86)),
            ));
        });

    // Centered Stoneshard Site Discovery / Encounter Banner (just below top showcase caption!)
    commands
        .spawn((
            DiscoveryBannerRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(80.0),
                left: Val::Percent(30.0),
                width: Val::Percent(40.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                row_gap: Val::Px(2.0),
                border: UiRect::all(Val::Px(1.2)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.05, 0.065, 0.86)),
            BorderColor::all(Color::srgba(0.92, 0.78, 0.44, 0.85)),
            GlobalZIndex(46),
        ))
        .with_children(|p| {
            p.spawn((
                DiscoveryBannerTitle,
                Text::new(""),
                font_px(&font, 13.5),
                TextColor(Color::srgb(0.98, 0.88, 0.54)),
            ));
            p.spawn((
                DiscoveryBannerSub,
                Text::new(""),
                font_px(&font, 10.5),
                TextColor(Color::srgb(0.88, 0.92, 0.88)),
            ));
        });
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_open_road_world_and_hud(
    sim_res: Res<crate::SimRes>,
    m35_overlay: Res<M35OverlayState>,
    drawer: Res<CharacterDrawerState>,
    world_map: Res<WorldMapState>,
    cinema: Res<crate::world_render::CinemaScopeState>,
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
    mut hud_root_q: Query<&mut Node, (With<OpenRoadHudRoot>, Without<DiscoveryBannerRoot>)>,
    mut vitals_q: Query<
        &mut Text,
        (
            With<OpenRoadVitalsText>,
            Without<OpenRoadExploreText>,
            Without<DiscoveryBannerTitle>,
            Without<DiscoveryBannerSub>,
        ),
    >,
    mut explore_q: Query<
        &mut Text,
        (
            With<OpenRoadExploreText>,
            Without<OpenRoadVitalsText>,
            Without<DiscoveryBannerTitle>,
            Without<DiscoveryBannerSub>,
        ),
    >,
    mut ban_root_q: Query<&mut Node, (With<DiscoveryBannerRoot>, Without<OpenRoadHudRoot>)>,
    mut ban_title_q: Query<
        &mut Text,
        (
            With<DiscoveryBannerTitle>,
            Without<DiscoveryBannerSub>,
            Without<OpenRoadVitalsText>,
            Without<OpenRoadExploreText>,
        ),
    >,
    mut ban_sub_q: Query<
        &mut Text,
        (
            With<DiscoveryBannerSub>,
            Without<DiscoveryBannerTitle>,
            Without<OpenRoadVitalsText>,
            Without<OpenRoadExploreText>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let orw = &sim.open_road;
    let in_tomb = sim.active_tomb.active_inside;

    // 1. Sync moving Northern Song Trading Coaches & spinning spoked wheels
    for (vis, mut tf) in &mut coach_q {
        if let Some(c) = orw.coaches.get(vis.id as usize) {
            let yaw = -(c.yaw_u16 as f32 / 65_536.0) * std::f32::consts::TAU;
            tf.translation = Vec3::new(m(c.x_mm), 0.04, m(c.z_mm));
            tf.rotation = Quat::from_rotation_y(yaw);
        }
    }
    for (wvis, mut tf) in &mut wheel_q {
        if let Some(c) = orw.coaches.get(wvis.coach_id as usize) {
            let spin = -(c.wheel_phase_u16 as f32 / 65_536.0) * std::f32::consts::TAU;
            tf.rotation = Quat::from_rotation_z(spin);
        }
    }

    // 2. Sync articulated Song Road Travelers (with bobbing walking cadence & alive visibility)
    for (tvis, mut tf, mut vis) in &mut trav_q {
        if let Some(tr) = orw.travelers.get(tvis.id as usize) {
            if !tr.alive || in_tomb {
                *vis = Visibility::Hidden;
                continue;
            }
            *vis = Visibility::Visible;
            let phase = (tr.anim_phase as f32 / 65_536.0) * std::f32::consts::TAU;
            let bob = phase.sin().abs() * 0.08;
            let yaw = -(tr.yaw_u16 as f32 / 65_536.0) * std::f32::consts::TAU;
            tf.translation = Vec3::new(m(tr.x_mm), tvis.base_y + bob, m(tr.z_mm));
            tf.rotation = Quat::from_rotation_y(yaw + std::f32::consts::FRAC_PI_2);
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

    // 4. Sync Stoneshard Travel Survival & Exploration HUD (strictly hidden when Art-Scroll/Map/Archviz/Tomb active!)
    let modal_open = drawer.open || world_map.open || cinema.hud_clean;
    let show_survival = !modal_open && !m35_overlay.archviz_mode && !in_tomb;
    if let Ok(mut node) = hud_root_q.single_mut() {
        node.display = if show_survival {
            Display::Flex
        } else {
            Display::None
        };
        // M66: In playable `[F9]` CinemaScope mode, drop travel survival pill cleanly below top-left location & festival badges!
        let want_top = if cinema.active {
            Val::Percent(27.5)
        } else {
            Val::Px(120.0)
        };
        if node.top != want_top {
            node.top = want_top;
        }
    }
    if show_survival {
        let s = &orw.survival;
        if let Ok(mut vt) = vitals_q.single_mut() {
            **vt = format!(
                "行旅生存 · 饱食 {}% · 解渴 {}% · 精力 {}% · 心神 {}%",
                s.hunger_bps / 100,
                s.thirst_bps / 100,
                (10_000u16.saturating_sub(s.fatigue_bps)) / 100,
                s.morale_bps / 100
            );
        }
        if let Ok(mut et) = explore_q.single_mut() {
            **et = format!(
                "水囊 {}/4 · 干粮 {} · 探索发现 {}/{} · 驿路传闻 {} · F8 望气寻踪",
                s.waterskin_charges,
                s.dry_rations,
                orw.discovered_count(),
                orw.pois.len(),
                s.rumors_heard
            );
        }
    }

    // 5. Sync Discovery / Roadside Encounter Banner
    if let Ok(mut node) = ban_root_q.single_mut() {
        if !modal_open
            && let Some(title) = orw.active_banner_zh
            && orw.banner_ticks > 0
        {
            node.display = Display::Flex;
            if let Ok(mut t) = ban_title_q.single_mut() {
                **t = title.to_owned();
            }
            if let Ok(mut sub) = ban_sub_q.single_mut() {
                **sub = orw.active_sub_zh.unwrap_or("").to_owned();
            }
        } else {
            node.display = Display::None;
        }
    }
}
