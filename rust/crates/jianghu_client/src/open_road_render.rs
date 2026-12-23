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
    chargen_v2::{
        self, CharGenMorphWeights, Live72JBonePart, Live72JBoneRig, Live72JGaitState,
        LiveSong72JRigSpawned, PreservedActorPropChild, ResidentDnaComponent,
    },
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

#[derive(Component, Clone, Copy, Debug)]
pub struct RoadTravelerVis {
    pub id: u8,
    pub role: RoadRole,
}

/// Socketed Northern Song role prop attached to a rigged 72J `RoadTravelerVis` (`N2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoadTravelerPropKind {
    CarryingPole,
    PeddlerBasket { side_z: i8 },
    PilgrimStaff,
    DrawnSaber,
    FoldingFan,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct RoadTravelerPropVis {
    pub traveler_id: u8,
    pub kind: RoadTravelerPropKind,
    pub socketed_to_bone: bool,
}

/// Computes bounded local head-look `(yaw_rad, pitch_rad)` for an open-road traveler toward the
/// closest passing mounted warhorse, player, or rolling `SimTradeCoach` within peripheral sight.
#[must_use]
pub fn compute_traveler_head_look_rad(
    tr_xz_m: Vec2,
    tr_sim_yaw_rad: f32,
    hero_xz_m: Vec2,
    hero_mounted: bool,
    coach_positions_xz_m: &[Vec2],
) -> (f32, f32) {
    let fwd = Vec2::new(tr_sim_yaw_rad.cos(), tr_sim_yaw_rad.sin());
    // In 72J mesh space (+Z forward, +X left), world left is (sin(yaw), -cos(yaw)).
    let left = Vec2::new(tr_sim_yaw_rad.sin(), -tr_sim_yaw_rad.cos());

    let mut best_score = f32::MAX;
    let mut best_yaw = 0.0f32;
    let mut best_pitch = 0.0f32;

    let hero_radius = if hero_mounted { 9.5 } else { 4.8 };
    let mut consider = |target_xz: Vec2, max_dist: f32, pitch_bias: f32, priority_scale: f32| {
        let delta = target_xz - tr_xz_m;
        let dist = delta.length();
        if !(0.35..=max_dist).contains(&dist) {
            return;
        }
        let local_fwd = delta.dot(fwd);
        // Keep head turns within natural +-122 deg frontal/peripheral field (no owl neck twists).
        if local_fwd < -0.53 * dist {
            return;
        }
        let local_left = delta.dot(left);
        let score = dist * priority_scale;
        if score < best_score {
            best_score = score;
            best_yaw = local_left.atan2(local_fwd.max(0.20)).clamp(-0.78, 0.78);
            let proximity = (1.0 - dist / max_dist).clamp(0.25, 1.0);
            best_pitch = (pitch_bias * proximity).clamp(-0.28, 0.22);
        }
    };

    consider(
        hero_xz_m,
        hero_radius,
        if hero_mounted { -0.12 } else { -0.02 },
        if hero_mounted { 0.75 } else { 1.0 },
    );
    for &coach_xz in coach_positions_xz_m {
        consider(coach_xz, 8.8, -0.06, 0.90);
    }

    (best_yaw, best_pitch)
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

struct TravelerPropAssets {
    cube: Handle<Mesh>,
    cyl: Handle<Mesh>,
    sphere: Handle<Mesh>,
    timber_mat: Handle<StandardMaterial>,
    thatch_mat: Handle<StandardMaterial>,
    brass_mat: Handle<StandardMaterial>,
    steel_mat: Handle<StandardMaterial>,
    plaster_mat: Handle<StandardMaterial>,
}

fn spawn_open_road_travelers(
    commands: &mut Commands,
    props: &TravelerPropAssets,
    scene: &SettlementScene,
    sim: &SimWorld,
) {
    let root_seed = sim.rng.root_seed();
    for tr in &sim.open_road.travelers {
        let dna = chargen_v2::derive_dna_for_road_traveler(root_seed, tr.id, tr.role);
        let comp = ResidentDnaComponent::from_dna(dna, Vec3::ONE);
        let morph = CharGenMorphWeights::from_dna_and_facs(&comp.dna, &comp.facs_24);
        let bio = chargen_v2::calibrate_biomech_for_dna(&dna, f32::from(tr.id) * 0.67);
        let carry_load = if tr.role == RoadRole::Peddler {
            0.75
        } else {
            0.0
        };
        let mut gait = Live72JGaitState::with_seed_and_load(dna.dna_hash, carry_load);
        gait.last_xz = Some(Vec2::new(m(tr.x_mm), m(tr.z_mm)));
        gait.last_sim_tick = sim.tick;

        let tr_ground_y = sample_open_road_ground_y_m(scene, tr.x_mm, tr.z_mm);
        let sim_yaw = (f32::from(tr.yaw_u16) / 65_536.0) * std::f32::consts::TAU;
        commands
            .spawn((
                OverworldGroundSlab,
                RoadTravelerVis {
                    id: tr.id,
                    role: tr.role,
                },
                LiveSong72JRigSpawned,
                comp,
                morph,
                bio,
                gait,
                Transform::from_xyz(m(tr.x_mm), tr_ground_y, m(tr.z_mm))
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - sim_yaw))
                    .with_scale(comp.applied_scale),
                Visibility::Visible,
            ))
            .with_children(|p| {
                // Socketed role-authentic Northern Song props (`PreservedActorPropChild` protects
                // props from garment dyeing or 72J scene-swap cleanup).
                match tr.role {
                    RoadRole::Peddler => {
                        // Traditional Song shoulder carrying pole (`货郎扁担`) + twin swaying bamboo baskets
                        p.spawn((
                            PreservedActorPropChild,
                            RoadTravelerPropVis {
                                traveler_id: tr.id,
                                kind: RoadTravelerPropKind::CarryingPole,
                                socketed_to_bone: false,
                            },
                            Mesh3d(props.cube.clone()),
                            MeshMaterial3d(props.timber_mat.clone()),
                            Transform::from_xyz(0.06, 1.40, 0.0)
                                .with_scale(Vec3::new(0.055, 0.050, 1.84)),
                        ));
                        for &(side_z, bz) in &[(-1i8, -0.82f32), (1i8, 0.82f32)] {
                            p.spawn((
                                PreservedActorPropChild,
                                RoadTravelerPropVis {
                                    traveler_id: tr.id,
                                    kind: RoadTravelerPropKind::PeddlerBasket { side_z },
                                    socketed_to_bone: false,
                                },
                                Transform::from_xyz(0.06, 0.92, bz),
                                Visibility::Inherited,
                            ))
                            .with_children(|bk| {
                                bk.spawn((
                                    PreservedActorPropChild,
                                    Mesh3d(props.cyl.clone()),
                                    MeshMaterial3d(props.thatch_mat.clone()),
                                    Transform::from_scale(Vec3::new(0.38, 0.36, 0.38)),
                                ));
                                bk.spawn((
                                    PreservedActorPropChild,
                                    Mesh3d(props.cyl.clone()),
                                    MeshMaterial3d(props.timber_mat.clone()),
                                    Transform::from_xyz(0.0, 0.30, 0.0)
                                        .with_scale(Vec3::new(0.025, 0.36, 0.025)),
                                ));
                            });
                        }
                    }
                    RoadRole::Pilgrim => {
                        // Pilgrim wooden walking staff (`行脚锡杖`) with brass ring finial
                        p.spawn((
                            PreservedActorPropChild,
                            RoadTravelerPropVis {
                                traveler_id: tr.id,
                                kind: RoadTravelerPropKind::PilgrimStaff,
                                socketed_to_bone: false,
                            },
                            Transform::from_xyz(-0.28, 0.94, 0.24),
                            Visibility::Inherited,
                        ))
                        .with_children(|st| {
                            st.spawn((
                                PreservedActorPropChild,
                                Mesh3d(props.cyl.clone()),
                                MeshMaterial3d(props.timber_mat.clone()),
                                Transform::from_scale(Vec3::new(0.045, 1.84, 0.045)),
                            ));
                            st.spawn((
                                PreservedActorPropChild,
                                Mesh3d(props.sphere.clone()),
                                MeshMaterial3d(props.brass_mat.clone()),
                                Transform::from_xyz(0.0, 0.94, 0.0).with_scale(Vec3::splat(0.095)),
                            ));
                        });
                    }
                    RoadRole::Highwayman | RoadRole::CaravanEscort => {
                        // Drawn forged steel Song saber blade + brass handguard (`腰刀`)
                        p.spawn((
                            PreservedActorPropChild,
                            RoadTravelerPropVis {
                                traveler_id: tr.id,
                                kind: RoadTravelerPropKind::DrawnSaber,
                                socketed_to_bone: false,
                            },
                            Transform::from_xyz(-0.30, 1.02, 0.28).with_rotation(Quat::from_euler(
                                EulerRot::XYZ,
                                0.52,
                                0.0,
                                0.18,
                            )),
                            Visibility::Inherited,
                        ))
                        .with_children(|sb| {
                            sb.spawn((
                                PreservedActorPropChild,
                                Mesh3d(props.cube.clone()),
                                MeshMaterial3d(props.steel_mat.clone()),
                                Transform::from_xyz(0.0, 0.36, 0.0)
                                    .with_scale(Vec3::new(0.035, 0.82, 0.085)),
                            ));
                            sb.spawn((
                                PreservedActorPropChild,
                                Mesh3d(props.cyl.clone()),
                                MeshMaterial3d(props.brass_mat.clone()),
                                Transform::from_xyz(0.0, -0.05, 0.0)
                                    .with_scale(Vec3::new(0.13, 0.03, 0.13)),
                            ));
                        });
                    }
                    RoadRole::TouristScholar => {
                        // Ivory & bamboo folding scholar fan (`折扇`)
                        p.spawn((
                            PreservedActorPropChild,
                            RoadTravelerPropVis {
                                traveler_id: tr.id,
                                kind: RoadTravelerPropKind::FoldingFan,
                                socketed_to_bone: false,
                            },
                            Mesh3d(props.cube.clone()),
                            MeshMaterial3d(props.plaster_mat.clone()),
                            Transform::from_xyz(-0.26, 1.12, 0.24)
                                .with_rotation(Quat::from_rotation_z(0.36))
                                .with_scale(Vec3::new(0.26, 0.20, 0.024)),
                        ));
                    }
                    _ => {}
                }
            });
    }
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

    // 6. 18 Living 72-Joint Rigged Northern Song Road Travelers (`SimRoadTraveler`, `N2`)
    let traveler_props = TravelerPropAssets {
        cube: cube.clone(),
        cyl: cyl.clone(),
        sphere: sphere.clone(),
        timber_mat: timber_mat.clone(),
        thatch_mat: thatch_mat.clone(),
        brass_mat: brass_mat.clone(),
        steel_mat: steel_mat.clone(),
        plaster_mat: plaster_mat.clone(),
    };
    spawn_open_road_travelers(commands, &traveler_props, scene, sim);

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
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    mut coach_q: Query<
        (&TradeCoachVis, &mut Transform),
        (
            Without<CoachWheelVis>,
            Without<RoadTravelerVis>,
            Without<RoadTravelerPropVis>,
            Without<Live72JBonePart>,
            Without<ScoutPulseRingVis>,
        ),
    >,
    mut wheel_q: Query<
        (&CoachWheelVis, &mut Transform),
        (
            Without<TradeCoachVis>,
            Without<RoadTravelerVis>,
            Without<RoadTravelerPropVis>,
            Without<Live72JBonePart>,
            Without<ScoutPulseRingVis>,
        ),
    >,
    mut trav_q: Query<
        (
            &RoadTravelerVis,
            &mut Transform,
            &mut Visibility,
            Option<&mut Live72JGaitState>,
            Option<&Live72JBoneRig>,
        ),
        (
            Without<TradeCoachVis>,
            Without<CoachWheelVis>,
            Without<RoadTravelerPropVis>,
            Without<Live72JBonePart>,
            Without<ScoutPulseRingVis>,
        ),
    >,
    mut prop_q: Query<
        (Entity, &mut RoadTravelerPropVis, &mut Transform),
        (
            Without<TradeCoachVis>,
            Without<CoachWheelVis>,
            Without<RoadTravelerVis>,
            Without<Live72JBonePart>,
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
            Without<RoadTravelerPropVis>,
            Without<Live72JBonePart>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let orw = &sim.open_road;
    let in_tomb = crate::tomb_render::is_subterranean_active(sim);

    // 1. Sync moving Northern Song Trading Coaches & spinning spoked wheels (flush on roads & bridges)
    let mut coach_positions_xz = Vec::with_capacity(orw.coaches.len());
    for c in &orw.coaches {
        coach_positions_xz.push(Vec2::new(m(c.x_mm), m(c.z_mm)));
    }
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

    // 2. Sync 72J-rigged Song Road Travelers: flush bridge/terrain grounding, forward-aligned heading,
    //    head-look toward passing warhorses/coaches, and socketed role-prop pendulum physics (`N2`)!
    let hero_xz = Vec2::new(m(sim.player.x_mm), m(sim.player.z_mm));
    let hero_mounted = sim.player.mounted_horse_idx.is_some();
    let mut traveler_prop_drivers: [(f32, f32, Option<Entity>); 32] = [(0.0, 0.0, None); 32];

    for (tvis, mut tf, mut vis, maybe_gait, maybe_bones) in &mut trav_q {
        if let Some(tr) = orw.travelers.get(tvis.id as usize) {
            if !tr.alive || in_tomb {
                *vis = Visibility::Hidden;
                continue;
            }
            *vis = Visibility::Visible;
            let tx = m(tr.x_mm);
            let tz = m(tr.z_mm);
            let ground_y = sample_open_road_ground_y_m(&sim.scene, tr.x_mm, tr.z_mm);
            let sim_yaw = (f32::from(tr.yaw_u16) / 65_536.0) * std::f32::consts::TAU;
            tf.translation = Vec3::new(tx, ground_y, tz);
            tf.rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - sim_yaw);

            let (look_yaw, look_pitch) = compute_traveler_head_look_rad(
                Vec2::new(tx, tz),
                sim_yaw,
                hero_xz,
                hero_mounted,
                &coach_positions_xz,
            );
            let mut phase_rad = 0.0f32;
            let mut env = 0.0f32;
            if let Some(mut gait) = maybe_gait {
                gait.look_yaw_rad = look_yaw;
                gait.look_pitch_rad = look_pitch;
                phase_rad = gait.gait_phase_rad;
                env = gait.stride_envelope;
            }
            if (tvis.id as usize) < traveler_prop_drivers.len() {
                let hand_r = maybe_bones.and_then(|b| b.hand_r);
                traveler_prop_drivers[tvis.id as usize] = (phase_rad, env, hand_r);
            }
        }
    }

    // 2b. Socket handheld props onto live 72J `HandR` once glTF bones instantiate, and drive
    //     elastic stride-coupled basket sway on peddler carrying poles (zero motion when stopped!).
    for (prop_ent, mut pvis, mut ptf) in &mut prop_q {
        let Some(&(phase_rad, env, hand_r)) = traveler_prop_drivers.get(pvis.traveler_id as usize)
        else {
            continue;
        };
        match pvis.kind {
            RoadTravelerPropKind::CarryingPole => {
                let bounce_y = (2.0 * phase_rad).cos() * 0.014 * env;
                let pitch_x = (2.0 * phase_rad).sin() * 0.025 * env;
                ptf.translation = Vec3::new(0.06, 1.40 + bounce_y, 0.0);
                ptf.rotation = Quat::from_rotation_x(pitch_x);
            }
            RoadTravelerPropKind::PeddlerBasket { side_z } => {
                let s = f32::from(side_z);
                let bz = 0.82 * s;
                // Elastic counter-bounce & pendulum sway proportional to displacement stride_envelope
                let bounce_y = -(2.0 * phase_rad + s * 0.45).cos() * 0.026 * env;
                let swing_x = (phase_rad + s * 0.6).sin() * 0.085 * env;
                let swing_z = (2.0 * phase_rad).sin() * 0.045 * s * env;
                ptf.translation = Vec3::new(0.06, 0.92 + bounce_y, bz);
                ptf.rotation = Quat::from_euler(EulerRot::XYZ, swing_x, 0.0, swing_z);
            }
            RoadTravelerPropKind::PilgrimStaff => {
                if !pvis.socketed_to_bone
                    && let Some(hr) = hand_r
                {
                    commands.entity(prop_ent).insert(ChildOf(hr));
                    ptf.translation = Vec3::new(0.0, -0.10, 0.06);
                    ptf.rotation = Quat::from_rotation_x(0.32);
                    pvis.socketed_to_bone = true;
                }
            }
            RoadTravelerPropKind::DrawnSaber => {
                if !pvis.socketed_to_bone
                    && let Some(hr) = hand_r
                {
                    commands.entity(prop_ent).insert(ChildOf(hr));
                    ptf.translation = Vec3::new(0.0, -0.04, 0.08);
                    ptf.rotation = Quat::from_euler(EulerRot::XYZ, 0.68, 0.0, 0.12);
                    pvis.socketed_to_bone = true;
                }
            }
            RoadTravelerPropKind::FoldingFan => {
                if !pvis.socketed_to_bone
                    && let Some(hr) = hand_r
                {
                    commands.entity(prop_ent).insert(ChildOf(hr));
                    ptf.translation = Vec3::new(0.0, -0.04, 0.10);
                    pvis.socketed_to_bone = true;
                }
                let flutter = if pvis.socketed_to_bone { 0.22 } else { 0.36 };
                ptf.rotation = Quat::from_rotation_z(flutter + (phase_rad * 0.5).sin() * 0.08);
            }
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

    #[test]
    fn n2_open_road_travelers_upgrade_to_rigged_72j_props_and_track_passing_warhorses() {
        use jianghu_core::ContentRegistry;

        let sim = SimWorld::new(42, 400, 32, &ContentRegistry::default());
        assert_eq!(sim.open_road.travelers.len(), 18);

        // 1. Verify every open-road traveler receives valid historical 72J ResidentDNA + role goal
        let mut unique_hashes = std::collections::HashSet::new();
        for tr in &sim.open_road.travelers {
            let dna = chargen_v2::derive_dna_for_road_traveler(sim.rng.root_seed(), tr.id, tr.role);
            assert!(
                dna.first_coherence_issue().is_none(),
                "Traveler {} ({:?}) breached Song attire coherence",
                tr.id,
                tr.role
            );
            unique_hashes.insert(dna.dna_hash);
        }
        assert_eq!(
            unique_hashes.len(),
            18,
            "All 18 open-road travelers must receive unique 72J ResidentDNA profiles"
        );

        // 2. Verify head-look tracks a passing warhorse/coach on left or right and ignores targets behind back!
        // Traveler at (0, 95) walking due south (+Z, sim_yaw = PI/2 -> local +X left is +X world!)
        let tr_pos = Vec2::new(0.0, 95.0);
        let south_yaw = std::f32::consts::FRAC_PI_2;
        let (yaw_left_horse, pitch_horse) = compute_traveler_head_look_rad(
            tr_pos,
            south_yaw,
            Vec2::new(2.4, 98.0), // Passing warhorse to traveler's left-front (+X, +Z)
            true,
            &[],
        );
        assert!(
            yaw_left_horse > 0.25 && yaw_left_horse <= 0.78,
            "Traveler must turn head toward passing left warhorse (got {yaw_left_horse})"
        );
        assert!(
            pitch_horse < -0.04,
            "Traveler must glance slightly upward toward mounted rider (got {pitch_horse})"
        );

        let (yaw_right_coach, _) = compute_traveler_head_look_rad(
            tr_pos,
            south_yaw,
            Vec2::new(100.0, 100.0),
            false,
            &[Vec2::new(-2.6, 97.5)], // Rolling coach passing on right (-X, +Z)
        );
        assert!(
            (-0.78..-0.25).contains(&yaw_right_coach),
            "Traveler must turn head toward passing right trade coach (got {yaw_right_coach})"
        );

        // Target directly behind traveler (-Z) or > 10 m away produces 0.0 head twist
        let (yaw_behind, _) =
            compute_traveler_head_look_rad(tr_pos, south_yaw, Vec2::new(0.0, 90.0), true, &[]);
        assert_eq!(
            yaw_behind, 0.0,
            "Must never twist neck backward like an owl"
        );

        // 3. ECS spawn + CharGen 72J scene-attach + handheld bone socketing verification
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let images = Assets::<Image>::default();
        let props = TravelerPropAssets {
            cube: meshes.add(Cuboid::from_length(1.0)),
            cyl: meshes.add(Cylinder::new(0.5, 1.0)),
            sphere: meshes.add(Sphere::new(0.5)),
            timber_mat: materials.add(StandardMaterial::default()),
            thatch_mat: materials.add(StandardMaterial::default()),
            brass_mat: materials.add(StandardMaterial::default()),
            steel_mat: materials.add(StandardMaterial::default()),
            plaster_mat: materials.add(StandardMaterial::default()),
        };
        world.insert_resource(meshes);
        world.insert_resource(materials);
        world.insert_resource(images);
        world.insert_resource(chargen_v2::CharGenV2Telemetry::default());
        world.insert_resource(chargen_v2::Song72JRigSceneHandle(Handle::default()));
        world.insert_resource(crate::SimRes(sim));

        let mut spawn_sched = Schedule::default();
        spawn_sched.add_systems(move |mut commands: Commands, sim_res: Res<crate::SimRes>| {
            spawn_open_road_travelers(&mut commands, &props, &sim_res.0.scene, &sim_res.0);
        });
        spawn_sched.run(&mut world);

        let traveler_count = world
            .query_filtered::<Entity, (
                With<RoadTravelerVis>,
                With<LiveSong72JRigSpawned>,
                With<ResidentDnaComponent>,
                With<Live72JGaitState>,
            )>()
            .iter(&world)
            .count();
        assert_eq!(
            traveler_count, 18,
            "All 18 RoadTravelerVis entities must carry LiveSong72JRigSpawned + ResidentDnaComponent + Live72JGaitState"
        );

        let prop_kinds: Vec<RoadTravelerPropKind> = world
            .query_filtered::<&RoadTravelerPropVis, With<PreservedActorPropChild>>()
            .iter(&world)
            .map(|p| p.kind)
            .collect();
        assert!(prop_kinds.contains(&RoadTravelerPropKind::CarryingPole));
        assert!(prop_kinds.contains(&RoadTravelerPropKind::PeddlerBasket { side_z: -1 }));
        assert!(prop_kinds.contains(&RoadTravelerPropKind::PeddlerBasket { side_z: 1 }));
        assert!(prop_kinds.contains(&RoadTravelerPropKind::PilgrimStaff));
        assert!(prop_kinds.contains(&RoadTravelerPropKind::DrawnSaber));
        assert!(prop_kinds.contains(&RoadTravelerPropKind::FoldingFan));
        let initial_prop_count = prop_kinds.len();

        // Run CharGen-ECS + sync_open_road_world: attaches WorldAssetRoot(72j) and preserves all role props!
        let mut schedule = Schedule::default();
        schedule.add_systems((chargen_v2::sync_chargen_v2_residents, sync_open_road_world));
        schedule.run(&mut world);
        schedule.run(&mut world);

        let attached_72j = world
            .query_filtered::<Entity, (
                With<RoadTravelerVis>,
                With<LiveSong72JRigSpawned>,
                With<WorldAssetRoot>,
            )>()
            .iter(&world)
            .count();
        assert_eq!(
            attached_72j, 18,
            "All 18 open-road travelers must attach 72J WorldAssetRoot"
        );
        let surviving_props = world
            .query_filtered::<Entity, With<RoadTravelerPropVis>>()
            .iter(&world)
            .count();
        assert_eq!(
            surviving_props, initial_prop_count,
            "72J rig attach must preserve 100% of socketed role props"
        );
    }
}
