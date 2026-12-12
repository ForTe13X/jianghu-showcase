//! Sculpted Song Dynasty hero (*Xingzhe* wearing Blender-baked `gourd_douli.glb`), authentic
//! multi-role citizens/scholars/monks/winged-`futou` Six Doors constables/armored Bandit Captains
//! (18 Song mineral dyes, zero per-NPC mesh allocation!), quadruped wildlings (`梅花鹿` sika deer,
//! `苍狼` mountain wolves, `山猪` wild boars), focus aim telegraph, and airborne projectiles.

use crate::textures::ProceduralTextures;
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use jianghu_core::Faction;
use jianghu_sim::{
    AI_DEAD, ANIM_ATTACK, ANIM_DASH, ANIM_DEAD, ANIM_GUARD, ANIM_RUN, ANIM_WALK, ProjectileKind,
    SimWorld, deck::DeliveryKind,
};
use rustc_hash::FxHashMap;

#[inline]
pub fn m(mm: i32) -> f32 {
    mm as f32 * 0.001
}

#[inline]
pub fn sim_yaw_quat(yaw_u16: u16) -> Quat {
    Quat::from_rotation_y(-(f32::from(yaw_u16) / 65_536.0) * std::f32::consts::TAU)
}

#[derive(Component)]
pub struct PlayerRoot;
#[derive(Component)]
pub struct PlayerTorso;
#[derive(Component)]
pub struct PlayerDefaultCoat;
#[derive(Component)]
pub struct PlayerUniformCoatMesh;
#[derive(Component)]
pub struct PlayerUniformPauldron;
#[derive(Component)]
pub struct PlayerDefaultDouli;
#[derive(Component)]
pub struct PlayerCrestCrown;
#[derive(Component)]
pub struct PlayerSuperArmorHalo;
#[derive(Component)]
pub struct PlayerSkinnedRig;
#[derive(Component)]
pub struct PlayerStaticHead;
#[derive(Component)]
pub struct HeroRigMatBound;
#[derive(Component)]
pub struct HeroBladeHilt;
#[derive(Component)]
pub struct HeroBladeTip;
#[derive(Component)]
pub struct WeaponSocketBound;

/// GPU-skinned 15-bone skeletal rig shared onto named Tier-0 raid bosses (`style`:
/// `0 = Fortress Warlord`, `1 = Underground Palace Sentinel`, `2 = Bandit Captain`).
#[derive(Component)]
pub struct BossSkinnedRig {
    pub idx: usize,
    pub style: u8,
    pub active_clip: usize,
    pub clip_time: f32,
}

const RIG_CLIP_ULT: usize = 0;
const RIG_CLIP_DASH: usize = 1;
const RIG_CLIP_IDLE: usize = 2;
const RIG_CLIP_RUN: usize = 3;
const RIG_CLIP_SLASH: usize = 4;

/// Runtime Bevy `AnimationGraph` state machine binding `rig_humanoid_song.glb` (15 joints, 5 clips)
/// to deterministic `SimWorld::player` locomotion, slash, dash, and `绝学` ultimate states.
#[derive(Resource)]
pub struct HeroRigController {
    pub graph: Handle<AnimationGraph>,
    pub nodes: [AnimationNodeIndex; 5],
    pub linked: bool,
    pub active_clip: usize,
    pub clip_time: f32,
}
#[derive(Component)]
pub struct PlayerCloak {
    pub segment: usize,
}
#[derive(Component)]
pub struct PlayerWeaponPivot;
#[derive(Component)]
pub struct PlayerLeg {
    pub side: f32,
}
#[derive(Component)]
pub struct PlayerGuardBubble;
#[derive(Component)]
pub struct PlayerEmpowerOrb {
    pub index: usize,
}
#[derive(Component)]
pub struct FocusTelegraphRoot;
#[derive(Component)]
pub struct FocusTelegraphFill;
#[derive(Component)]
pub struct FocusTelegraphChargeRing;

#[derive(Component)]
pub struct NpcRoot {
    pub idx: usize,
    pub is_wildling: bool,
    pub base_scale: f32,
}
#[derive(Component)]
pub struct NpcVisualBody {
    pub idx: usize,
    pub base_mat: Handle<StandardMaterial>,
}
#[derive(Component)]
pub struct NpcLodDetail {
    pub idx: usize,
}
#[derive(Component)]
pub struct NpcArmSwing {
    pub idx: usize,
}
#[derive(Component)]
pub struct NpcWindupRing {
    pub idx: usize,
}
#[derive(Component)]
pub struct NpcStunHalo {
    pub idx: usize,
}
#[derive(Component)]
pub struct WildlingNeck {
    pub idx: usize,
}

#[derive(Component)]
pub struct ProjectileVisual;

#[derive(Resource)]
pub struct ActorMaterials {
    pub hero_coat_mat: Handle<StandardMaterial>,
    pub hero_cloak_mat: Handle<StandardMaterial>,
    pub hero_sash_mat: Handle<StandardMaterial>,
    pub hero_trim_mat: Handle<StandardMaterial>,
    pub applied_uniform: u8,
    pub blade_glow: Handle<StandardMaterial>,
    pub weapon_cube: Handle<Mesh>,
    pub weapon_cyl: Handle<Mesh>,
    pub steel_mat: Handle<StandardMaterial>,
    pub brass_mat: Handle<StandardMaterial>,
    pub boss_fire_edge: Handle<StandardMaterial>,
    pub boss_jade_edge: Handle<StandardMaterial>,
    /// Per-boss-archetype `[coat, cloak, sash, trim]` PBR materials (`0=Fortress, 1=Palace, 2=Captain`).
    pub boss_palettes: [[Handle<StandardMaterial>; 4]; 3],
    pub telegraph_fill: Handle<StandardMaterial>,
    pub telegraph_ring: Handle<StandardMaterial>,
    pub telegraph_arrow: Handle<StandardMaterial>,
    pub hit_flash: Handle<StandardMaterial>,
    pub chilled: Handle<StandardMaterial>,
    pub burning: Handle<StandardMaterial>,
    pub knife_mesh: Handle<Mesh>,
    pub knife_trail_mesh: Handle<Mesh>,
    pub knife_mat: Handle<StandardMaterial>,
    pub net_mesh: Handle<Mesh>,
    pub net_mat: Handle<StandardMaterial>,
    pub liumai_wave_mesh: Handle<Mesh>,
    pub liumai_wave_mat: Handle<StandardMaterial>,
    pub liumai_core_mat: Handle<StandardMaterial>,
    pub active_projectiles: FxHashMap<u32, Entity>,
    pub lod_counts: [usize; 3],
}

pub fn build_sector_mesh(radius: f32, half_angle_rad: f32, segments: usize) -> Mesh {
    let mut positions = Vec::with_capacity(segments + 2);
    let mut normals = Vec::with_capacity(segments + 2);
    let mut uvs = Vec::with_capacity(segments + 2);
    let mut indices = Vec::with_capacity(segments * 3);
    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 1.0, 0.0]);
    uvs.push([0.5, 0.0]);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = -half_angle_rad + t * half_angle_rad * 2.0;
        positions.push([a.cos() * radius, 0.0, a.sin() * radius]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([t, 1.0]);
    }
    for i in 0..segments as u32 {
        indices.extend_from_slice(&[0, i + 2, i + 1]);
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

pub fn build_ring_mesh(inner_r: f32, outer_r: f32, segments: usize) -> Mesh {
    let mut positions = Vec::with_capacity((segments + 1) * 2);
    let mut normals = Vec::with_capacity((segments + 1) * 2);
    let mut uvs = Vec::with_capacity((segments + 1) * 2);
    let mut indices = Vec::with_capacity(segments * 6);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = t * std::f32::consts::TAU;
        let (c, s) = (a.cos(), a.sin());
        positions.push([c * inner_r, 0.0, s * inner_r]);
        positions.push([c * outer_r, 0.0, s * outer_r]);
        normals.push([0.0, 1.0, 0.0]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([t, 0.0]);
        uvs.push([t, 1.0]);
    }
    for i in 0..segments as u32 {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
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

#[allow(clippy::too_many_lines)]
pub fn spawn_actors(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    graphs: &mut Assets<AnimationGraph>,
    tex: &ProceduralTextures,
    sim: &SimWorld,
) {
    let (rig_graph, rig_node_vec) =
        AnimationGraph::from_clips(tex.rig_humanoid_anims.iter().cloned());
    let rig_nodes: [AnimationNodeIndex; 5] = [
        rig_node_vec[0],
        rig_node_vec[1],
        rig_node_vec[2],
        rig_node_vec[3],
        rig_node_vec[4],
    ];
    commands.insert_resource(HeroRigController {
        graph: graphs.add(rig_graph),
        nodes: rig_nodes,
        linked: false,
        active_clip: RIG_CLIP_IDLE,
        clip_time: 0.0,
    });
    let cube = meshes.add(Cuboid::from_length(1.0));
    let cyl = meshes.add(Cylinder::new(1.0, 1.0));
    let sphere = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let cone = meshes.add(Cone::new(1.0, 1.0));
    let shadow_disc = meshes.add(build_sector_mesh(0.46, std::f32::consts::PI, 14));

    let shadow_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.02, 0.03, 0.04, 0.44),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let skin_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.87, 0.71, 0.57),
        perceptual_roughness: 0.76,
        ..default()
    });
    let hair_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.10, 0.12),
        perceptual_roughness: 0.68,
        ..default()
    });
    let bamboo_hat_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.61, 0.34),
        perceptual_roughness: 0.78,
        ..default()
    });
    let dark_hat_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.13, 0.14, 0.18),
        perceptual_roughness: 0.58,
        ..default()
    });
    let hero_robe =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.84, 0.82, 0.76), 0.78, 0.0);
    let hero_mantle =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.11, 0.24, 0.32), 0.76, 0.0);
    let hero_sash =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.66, 0.14, 0.10), 0.72, 0.0);
    let brass_mat = tex
        .brass
        .to_material(materials, Color::srgb(0.86, 0.70, 0.36), 0.32, 0.85);
    let hero_trim_mat = tex
        .brass
        .to_material(materials, Color::srgb(0.86, 0.70, 0.36), 0.32, 0.85);
    let steel_mat =
        tex.bare_steel
            .to_material(materials, Color::srgb(0.88, 0.92, 0.96), 0.22, 0.92);
    let iron_armor =
        tex.bare_steel
            .to_material(materials, Color::srgb(0.24, 0.25, 0.28), 0.40, 0.82);
    let antler_mat = tex
        .aged_wood
        .to_material(materials, Color::srgb(0.38, 0.28, 0.19), 0.82, 0.0);

    let blade_glow = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.65, 3.25, 2.75, 1.0),
        unlit: true,
        ..default()
    });
    let guard_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(2.2, 1.72, 0.44, 0.28),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let orb_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(3.8, 2.85, 0.62, 1.0),
        unlit: true,
        ..default()
    });
    let telegraph_fill = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.28, 1.35, 1.18, 0.16),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let telegraph_ring = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.58, 2.65, 2.25, 0.62),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let telegraph_arrow = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(1.1, 3.1, 2.7, 0.85),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });

    // --- Hero Wanderer (*Xingzhe* 行者) — sculpted robes + Blender curved `gourd_douli.glb` ---
    commands
        .spawn((
            PlayerRoot,
            Transform::from_xyz(m(sim.player.x_mm), 0.04, m(sim.player.z_mm))
                .with_rotation(sim_yaw_quat(sim.player.yaw_u16)),
            Visibility::Visible,
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(shadow_disc.clone()),
                MeshMaterial3d(shadow_mat.clone()),
                Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::splat(1.26)),
            ));
            // M8 GPU-skinned 15-bone Blender Northern Song hero rig (`+Z` glTF rotated onto `+X` forward)
            p.spawn((
                PlayerSkinnedRig,
                WorldAssetRoot(tex.glb_rig_humanoid_song.clone()),
                Transform::from_xyz(0.0, 0.0, 0.0)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::splat(1.03)),
                Visibility::Visible,
            ));
            for side in [-1.0f32, 1.0] {
                p.spawn((
                    PlayerLeg { side },
                    Mesh3d(cyl.clone()),
                    MeshMaterial3d(hair_mat.clone()),
                    Transform::from_xyz(0.0, 0.34, side * 0.14)
                        .with_scale(Vec3::new(0.095, 0.64, 0.095)),
                ));
            }
            p.spawn((PlayerTorso, Transform::IDENTITY, Visibility::Visible))
                .with_children(|t| {
                    // Sculpted PBR-textured *Xingzhe* wandering swordsman coat (default uniform)
                    t.spawn((
                        PlayerDefaultCoat,
                        WorldAssetRoot(tex.glb_song_hero_coat.clone()),
                        Transform::from_xyz(0.0, 0.34, 0.0),
                        Visibility::Visible,
                    ));
                    // Modular alternate sect uniform robe mesh (明火法袍 / 飞鱼官服 / 栖霞青衫)
                    t.spawn((
                        PlayerUniformCoatMesh,
                        Mesh3d(tex.mesh_song_robe.clone()),
                        MeshMaterial3d(hero_robe.clone()),
                        Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::new(1.06, 1.01, 1.08)),
                        Visibility::Hidden,
                    ));
                    // Broad sculpted shoulder pauldrons & gilded gorget for MingFlame / SixDoors uniforms
                    t.spawn((
                        PlayerUniformPauldron,
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(hero_trim_mat.clone()),
                        Transform::from_xyz(0.0, 1.27, 0.0).with_scale(Vec3::new(0.24, 0.13, 0.39)),
                        Visibility::Hidden,
                    ));
                    t.spawn((
                        PlayerUniformPauldron,
                        Mesh3d(cyl.clone()),
                        MeshMaterial3d(hero_sash.clone()),
                        Transform::from_xyz(0.0, 0.87, 0.0)
                            .with_scale(Vec3::new(0.245, 0.125, 0.285)),
                        Visibility::Hidden,
                    ));
                    // 3-segment articulated indigo-linen hero cloak panels rippling with travelling cloth wave
                    for seg in 0..3usize {
                        let w_z = 0.42 + seg as f32 * 0.05;
                        t.spawn((
                            PlayerCloak { segment: seg },
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(hero_mantle.clone()),
                            Transform::from_xyz(
                                -0.22 - seg as f32 * 0.09,
                                1.12 - seg as f32 * 0.28,
                                0.0,
                            )
                            .with_rotation(Quat::from_rotation_z(-0.22 - seg as f32 * 0.11))
                            .with_scale(Vec3::new(0.045, 0.34, w_z)),
                        ));
                    }
                    // Sculpted head facing +X + curved Blender-baked woven bamboo *douli* hat
                    t.spawn((
                        PlayerStaticHead,
                        Mesh3d(tex.mesh_song_head.clone()),
                        MeshMaterial3d(skin_mat.clone()),
                        Transform::from_xyz(0.0, 1.33, 0.0),
                    ));
                    t.spawn((
                        PlayerDefaultDouli,
                        WorldAssetRoot(tex.glb_gourd_douli.clone()),
                        Transform::from_xyz(0.0, 1.64, 0.0).with_scale(Vec3::splat(1.04)),
                        Visibility::Visible,
                    ));
                    // High Song scholar/sect dark crest crown with gilded hairpin (SixDoors / QixiaJade)
                    t.spawn((
                        PlayerCrestCrown,
                        Transform::from_xyz(0.0, 1.66, 0.0),
                        Visibility::Hidden,
                    ))
                    .with_children(|cr| {
                        cr.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(dark_hat_mat.clone()),
                            Transform::from_scale(Vec3::new(0.15, 0.19, 0.15)),
                        ));
                        cr.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(brass_mat.clone()),
                            Transform::from_xyz(-0.02, 0.04, 0.0)
                                .with_scale(Vec3::new(0.04, 0.04, 0.44)),
                        ));
                    });
                    // Twin flowing crimson hat cord ribbons
                    for rz in [-0.07f32, 0.09] {
                        t.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(hero_sash.clone()),
                            Transform::from_xyz(-0.35, 1.48, rz)
                                .with_rotation(Quat::from_rotation_z(-0.56))
                                .with_scale(Vec3::new(0.05, 0.56, 0.07)),
                        ));
                    }
                    // Weapon arm wielding Jianghu Dao with brass handguard & HDR elemental aura edge
                    t.spawn((
                        PlayerWeaponPivot,
                        Transform::from_xyz(0.10, 1.12, 0.31),
                        Visibility::Visible,
                    ))
                    .with_children(|w| {
                        w.spawn((
                            Mesh3d(cone.clone()),
                            MeshMaterial3d(hero_robe.clone()),
                            Transform::from_xyz(0.16, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(-1.57))
                                .with_scale(Vec3::new(0.12, 0.44, 0.12)),
                        ));
                        w.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(brass_mat.clone()),
                            Transform::from_xyz(0.37, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(1.57))
                                .with_scale(Vec3::new(0.11, 0.04, 0.11)),
                        ));
                        w.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(steel_mat.clone()),
                            Transform::from_xyz(0.92, 0.05, 0.0)
                                .with_rotation(Quat::from_rotation_z(0.04))
                                .with_scale(Vec3::new(1.14, 0.10, 0.032)),
                        ));
                        w.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(blade_glow.clone()),
                            bevy::light::NotShadowCaster,
                            Transform::from_xyz(0.96, 0.10, 0.0)
                                .with_rotation(Quat::from_rotation_z(0.04))
                                .with_scale(Vec3::new(1.22, 0.062, 0.056)),
                        ));
                        // Outer elemental shimmer edge wrapping the Jianghu Dao (TLBB blazing-weapon readability)
                        w.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(telegraph_ring.clone()),
                            bevy::light::NotShadowCaster,
                            Transform::from_xyz(0.98, 0.07, 0.0)
                                .with_rotation(Quat::from_rotation_z(0.04))
                                .with_scale(Vec3::new(1.30, 0.145, 0.095)),
                        ));
                    });
                });
            p.spawn((
                PlayerGuardBubble,
                Mesh3d(sphere.clone()),
                MeshMaterial3d(guard_mat),
                Transform::from_xyz(0.0, 1.05, 0.0).with_scale(Vec3::splat(1.38)),
                Visibility::Hidden,
            ));
            let armor_ring_mat = materials.add(StandardMaterial {
                base_color: Color::linear_rgba(2.8, 1.95, 0.36, 0.82),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                cull_mode: None,
                ..default()
            });
            let armor_ring_mesh = meshes.add(build_ring_mesh(0.68, 0.80, 32));
            p.spawn((
                PlayerSuperArmorHalo,
                Mesh3d(armor_ring_mesh),
                MeshMaterial3d(armor_ring_mat),
                bevy::light::NotShadowCaster,
                Transform::from_xyz(0.0, 0.96, 0.0),
                Visibility::Hidden,
            ));
            for idx in 0..3 {
                p.spawn((
                    PlayerEmpowerOrb { index: idx },
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(orb_mat.clone()),
                    Transform::from_xyz(0.8, 1.35, 0.0).with_scale(Vec3::splat(0.13)),
                    Visibility::Hidden,
                ));
            }
        });

    // --- Live Ground Joystick Focus Aim Telegraph ---
    let sector_mesh = meshes.add(build_sector_mesh(1.0, 0.62, 22));
    let ring_mesh = meshes.add(build_ring_mesh(0.88, 1.0, 36));
    commands
        .spawn((
            FocusTelegraphRoot,
            Transform::from_xyz(m(sim.player.x_mm), 0.11, m(sim.player.z_mm)),
            Visibility::Visible,
        ))
        .with_children(|t| {
            t.spawn((
                FocusTelegraphFill,
                Mesh3d(sector_mesh),
                MeshMaterial3d(telegraph_fill.clone()),
                Transform::from_xyz(0.0, 0.01, 0.0),
            ));
            t.spawn((
                FocusTelegraphChargeRing,
                Mesh3d(ring_mesh.clone()),
                MeshMaterial3d(telegraph_ring.clone()),
                Transform::from_xyz(0.0, 0.025, 0.0),
            ));
            t.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(telegraph_arrow.clone()),
                Transform::from_xyz(1.45, 0.03, 0.0).with_scale(Vec3::new(1.2, 0.025, 0.14)),
            ));
        });

    // --- 18 Desaturated Authentic Song Mineral-Dyed Linen PBR Materials (AgX-Punchy tuned) ---
    let palette_rgbs: [[f32; 3]; 18] = [
        [0.42, 0.46, 0.49], // 0: slate hemp
        [0.52, 0.44, 0.34], // 1: warm tea linen
        [0.29, 0.42, 0.40], // 2: river teal
        [0.44, 0.35, 0.28], // 3: chestnut brown
        [0.64, 0.60, 0.52], // 4: unbleached subai
        [0.34, 0.41, 0.31], // 5: willow moss
        [0.54, 0.34, 0.22], // 6: merchant russet
        [0.60, 0.47, 0.26], // 7: merchant ochre
        [0.74, 0.76, 0.72], // 8: scholar celadon-white
        [0.26, 0.37, 0.52], // 9: scholar indigo
        [0.43, 0.54, 0.49], // 10: scholar bamboo-jade
        [0.20, 0.14, 0.15], // 11: Blackwind bandit charcoal-crimson
        [0.44, 0.12, 0.11], // 12: Bandit Captain lamellar crimson
        [0.14, 0.23, 0.40], // 13: Six Doors constable imperial navy
        [0.66, 0.45, 0.18], // 14: Shrine monk saffron-ochre kasaya
        [0.62, 0.42, 0.24], // 15: sika deer chestnut fallback
        [0.38, 0.40, 0.42], // 16: mountain wolf slate fallback
        [0.28, 0.21, 0.16], // 17: wild boar hide fallback
    ];
    let palette_mats: Vec<Handle<StandardMaterial>> = palette_rgbs
        .iter()
        .map(|c| {
            tex.linen_fabric
                .to_material(materials, Color::srgb(c[0], c[1], c[2]), 0.86, 0.0)
        })
        .collect();
    let bandit_trim =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.68, 0.17, 0.12), 0.72, 0.0);
    let constable_trim = brass_mat.clone();
    let hit_flash = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::new(16.0, 14.2, 11.0, 1.0),
        unlit: true,
        ..default()
    });
    let chilled = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.88, 1.0),
        emissive: LinearRgba::new(0.45, 1.45, 2.2, 1.0),
        perceptual_roughness: 0.28,
        ..default()
    });
    let burning = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.44, 0.16),
        emissive: LinearRgba::new(3.2, 1.1, 0.2, 1.0),
        perceptual_roughness: 0.55,
        ..default()
    });
    let windup_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.22, 0.14, 0.78),
        emissive: LinearRgba::new(5.5, 0.9, 0.4, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let stun_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.82, 0.70, 1.0, 0.92),
        emissive: LinearRgba::new(4.8, 3.8, 9.2, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });

    let dense_crowd = sim.agents.tier0_count > 300;
    for i in 0..sim.agents.tier0_count {
        let pal = (sim.agents.palette_idx[i] as usize).min(palette_mats.len() - 1);
        let body_mat = palette_mats[pal].clone();
        let fac = Faction::from_u8(sim.agents.faction[i]);
        let is_boss = sim.agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss);
        let is_wildling = fac.is_wildling();
        let scale = if is_boss {
            1.28
        } else {
            0.94 + ((sim.agents.seed_id[i] & 0xF) as f32 * 0.008)
        };
        let has_hat = sim.agents.has_hat[i] != 0;

        commands
            .spawn((
                NpcRoot {
                    idx: i,
                    is_wildling,
                    base_scale: scale,
                },
                Transform::from_xyz(m(sim.agents.rel_x_mm[i]), 0.04, m(sim.agents.rel_z_mm[i]))
                    .with_rotation(sim_yaw_quat(sim.agents.yaw_u16[i]))
                    .with_scale(Vec3::splat(scale)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                if is_wildling {
                    p.spawn((
                        Mesh3d(shadow_disc.clone()),
                        MeshMaterial3d(shadow_mat.clone()),
                        Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::new(1.38, 1.0, 0.94)),
                    ));
                    match fac {
                        Faction::WildlingDeer => {
                            p.spawn((
                                WorldAssetRoot(tex.glb_sika_deer.clone()),
                                Transform::from_scale(Vec3::splat(1.06)),
                            ));
                        }
                        Faction::WildlingWolf => {
                            p.spawn((
                                WorldAssetRoot(tex.glb_mountain_wolf.clone()),
                                Transform::from_scale(Vec3::splat(1.08)),
                            ));
                            p.spawn((
                                NpcWindupRing { idx: i },
                                Mesh3d(ring_mesh.clone()),
                                MeshMaterial3d(windup_mat.clone()),
                                Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(0.95)),
                                Visibility::Hidden,
                            ));
                        }
                        _ => {
                            p.spawn((
                                WorldAssetRoot(tex.glb_wild_boar.clone()),
                                Transform::from_scale(Vec3::splat(1.05)),
                            ));
                        }
                    }
                    return;
                }

                // Named Tier-0 bosses share the GPU-skinned 15-bone skeletal rig + bone-socketed
                // warblade/halberd; dense 1,600-citizen crowds retain the fast single-primitive mesh.
                let is_combatant =
                    matches!(fac, Faction::BlackwindBandit | Faction::SixDoorsConstable);
                let use_skinned_boss = is_boss && !dense_crowd;
                if use_skinned_boss {
                    let hx = sim.agents.home_x_mm[i];
                    let hz = sim.agents.home_z_mm[i];
                    let style = if hx > 46_000 && hz < -42_000 {
                        0u8 // Fortress Warlord (`伏牛堡主·镇山虎`)
                    } else if hx < -44_000 && hz < -42_000 {
                        1u8 // Palace Sentinel (`玄宫镇陵·玄甲煞`)
                    } else {
                        2u8 // Bandit Captain (`黑风哨长·独眼狼` / `黑风铁面头目`)
                    };
                    p.spawn((
                        BossSkinnedRig {
                            idx: i,
                            style,
                            active_clip: RIG_CLIP_IDLE,
                            clip_time: 0.0,
                        },
                        WorldAssetRoot(tex.glb_rig_humanoid_song.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.0)
                            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::splat(1.03)),
                        Visibility::Visible,
                    ));
                } else {
                    p.spawn((
                        NpcVisualBody {
                            idx: i,
                            base_mat: body_mat.clone(),
                        },
                        Mesh3d(tex.mesh_song_robe.clone()),
                        MeshMaterial3d(body_mat),
                        Transform::IDENTITY,
                    ));
                    if !dense_crowd || i < 200 {
                        if fac == Faction::Monk {
                            p.spawn((
                                Mesh3d(sphere.clone()),
                                MeshMaterial3d(bandit_trim.clone()),
                                Transform::from_xyz(0.0, 1.24, 0.0)
                                    .with_scale(Vec3::new(0.21, 0.12, 0.28)),
                            ));
                        } else if is_boss {
                            p.spawn((
                                Mesh3d(sphere.clone()),
                                MeshMaterial3d(iron_armor.clone()),
                                Transform::from_xyz(0.0, 1.30, 0.0)
                                    .with_scale(Vec3::new(0.27, 0.18, 0.38)),
                            ));
                            p.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(bandit_trim.clone()),
                                Transform::from_xyz(-0.26, 0.86, 0.0)
                                    .with_rotation(Quat::from_rotation_z(-0.22))
                                    .with_scale(Vec3::new(0.06, 0.92, 0.46)),
                            ));
                        }
                    }

                    // Sculpted instanced head facing +X & authentic Northern Song headgear
                    p.spawn((
                        Mesh3d(tex.mesh_song_head.clone()),
                        MeshMaterial3d(skin_mat.clone()),
                        Transform::from_xyz(0.0, 1.32, 0.0),
                    ));
                }
                match fac {
                    Faction::SixDoorsConstable => {
                        p.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(dark_hat_mat.clone()),
                            Transform::from_xyz(0.0, 1.66, 0.0)
                                .with_scale(Vec3::new(0.20, 0.18, 0.20)),
                        ));
                        // Iconic Song dynasty twin stiff horizontal official hat wings (*zhanjiao futou*)
                        p.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(dark_hat_mat.clone()),
                            Transform::from_xyz(-0.04, 1.65, 0.0)
                                .with_scale(Vec3::new(0.07, 0.055, 0.82)),
                        ));
                    }
                    Faction::BlackwindBandit if is_boss => {
                        p.spawn((
                            Mesh3d(cone.clone()),
                            MeshMaterial3d(bandit_trim.clone()),
                            Transform::from_xyz(0.0, 1.72, 0.0)
                                .with_scale(Vec3::new(0.50, 0.28, 0.50)),
                        ));
                        p.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(iron_armor.clone()),
                            Transform::from_xyz(0.15, 1.50, 0.0)
                                .with_scale(Vec3::new(0.09, 0.20, 0.24)),
                        ));
                    }
                    Faction::BlackwindBandit => {
                        p.spawn((
                            Mesh3d(cone.clone()),
                            MeshMaterial3d(dark_hat_mat.clone()),
                            Transform::from_xyz(0.0, 1.71, 0.0)
                                .with_scale(Vec3::new(0.46, 0.24, 0.46)),
                        ));
                    }
                    Faction::Monk => {} // cleanly shaved serene head
                    _ if has_hat => {
                        p.spawn((
                            Mesh3d(cone.clone()),
                            MeshMaterial3d(bamboo_hat_mat.clone()),
                            Transform::from_xyz(0.0, 1.70, 0.0)
                                .with_scale(Vec3::new(0.46, 0.24, 0.46)),
                        ));
                    }
                    _ if !dense_crowd || i < 200 => {
                        // Sculpted dark topknot hair bun (*faji*) for bare-headed Song civilians & scholars
                        p.spawn((
                            Mesh3d(sphere.clone()),
                            MeshMaterial3d(hair_mat.clone()),
                            Transform::from_xyz(-0.02, 1.67, 0.0).with_scale(Vec3::splat(0.085)),
                        ));
                        if fac == Faction::Scholar {
                            p.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(dark_hat_mat.clone()),
                                Transform::from_xyz(0.0, 1.69, 0.0)
                                    .with_scale(Vec3::new(0.22, 0.16, 0.22)),
                            ));
                        }
                    }
                    _ => {}
                }

                if !dense_crowd || i < 180 {
                    p.spawn((
                        NpcLodDetail { idx: i },
                        Mesh3d(shadow_disc.clone()),
                        MeshMaterial3d(shadow_mat.clone()),
                        Transform::from_xyz(0.0, 0.04, 0.0),
                    ));
                    if is_combatant {
                        let sash_m = if fac == Faction::SixDoorsConstable {
                            constable_trim.clone()
                        } else {
                            bandit_trim.clone()
                        };
                        if !use_skinned_boss {
                            p.spawn((
                                NpcLodDetail { idx: i },
                                Mesh3d(cyl.clone()),
                                MeshMaterial3d(sash_m),
                                Transform::from_xyz(0.0, 0.88, 0.0)
                                    .with_scale(Vec3::new(0.22, 0.12, 0.27)),
                            ));
                            p.spawn((
                                NpcArmSwing { idx: i },
                                Transform::from_xyz(0.08, 1.06, 0.28),
                                Visibility::Visible,
                            ))
                            .with_children(|arm| {
                                let blade_w = if is_boss { 0.16 } else { 0.085 };
                                let blade_l = if is_boss { 1.16 } else { 0.92 };
                                arm.spawn((
                                    Mesh3d(cube.clone()),
                                    MeshMaterial3d(steel_mat.clone()),
                                    Transform::from_xyz(blade_l * 0.6, 0.0, 0.0)
                                        .with_scale(Vec3::new(blade_l, blade_w, 0.036)),
                                ));
                            });
                        }
                        p.spawn((
                            NpcWindupRing { idx: i },
                            Mesh3d(ring_mesh.clone()),
                            MeshMaterial3d(windup_mat.clone()),
                            Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(1.05)),
                            Visibility::Hidden,
                        ));
                        p.spawn((
                            NpcStunHalo { idx: i },
                            Mesh3d(ring_mesh.clone()),
                            MeshMaterial3d(stun_mat.clone()),
                            Transform::from_xyz(0.0, 2.04, 0.0).with_scale(Vec3::splat(0.48)),
                            Visibility::Hidden,
                        ));
                    } else if fac == Faction::Monk {
                        p.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(antler_mat.clone()),
                            Transform::from_xyz(0.10, 0.98, 0.28)
                                .with_scale(Vec3::new(0.032, 1.92, 0.032)),
                        ));
                    } else if sim.is_porter(i) {
                        // Woven timber cargo frame & amber grain sack carried along supply loop
                        p.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(antler_mat.clone()),
                            Transform::from_xyz(-0.28, 1.14, 0.0)
                                .with_scale(Vec3::new(0.28, 0.54, 0.42)),
                        ));
                        p.spawn((
                            Mesh3d(sphere.clone()),
                            MeshMaterial3d(bamboo_hat_mat.clone()),
                            Transform::from_xyz(-0.30, 1.46, 0.0)
                                .with_scale(Vec3::new(0.20, 0.16, 0.24)),
                        ));
                    }
                }
            });
    }

    let knife_mesh = meshes.add(Cuboid::new(0.76, 0.06, 0.12));
    let knife_trail_mesh = meshes.add(Cuboid::new(1.55, 0.04, 0.09));
    let knife_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.96, 1.0),
        emissive: LinearRgba::new(4.8, 6.2, 8.2, 1.0),
        unlit: true,
        ..default()
    });
    let net_mesh = meshes.add(build_ring_mesh(0.18, 1.15, 10));
    let net_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.94, 0.74, 0.30, 0.86),
        emissive: LinearRgba::new(4.4, 3.2, 1.1, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });

    // Bespoke GPU-skinned boss armor palettes: [coat, cloak, sash, trim]
    let boss_palettes: [[Handle<StandardMaterial>; 4]; 3] = [
        [
            // 0: Fortress Warlord (`伏牛堡主·镇山虎`) — charred bronze-iron + crimson war cloak + gold trim
            tex.bare_steel
                .to_material(materials, Color::srgb(0.24, 0.18, 0.14), 0.44, 0.72),
            tex.linen_fabric
                .to_material(materials, Color::srgb(0.58, 0.10, 0.08), 0.78, 0.0),
            tex.linen_fabric
                .to_material(materials, Color::srgb(0.82, 0.34, 0.10), 0.62, 0.08),
            tex.brass
                .to_material(materials, Color::srgb(0.94, 0.74, 0.28), 0.26, 0.90),
        ],
        [
            // 1: Palace Sentinel (`玄宫镇陵·玄甲煞`) — obsidian tomb plate + shadow teal cloak + jade trim
            tex.bare_steel
                .to_material(materials, Color::srgb(0.11, 0.14, 0.16), 0.38, 0.80),
            tex.linen_fabric
                .to_material(materials, Color::srgb(0.08, 0.26, 0.25), 0.76, 0.0),
            tex.linen_fabric
                .to_material(materials, Color::srgb(0.62, 0.12, 0.18), 0.60, 0.06),
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.26, 0.88, 0.74),
                emissive: LinearRgba::new(0.16, 0.72, 0.58, 1.0),
                perceptual_roughness: 0.30,
                metallic: 0.55,
                ..default()
            }),
        ],
        [
            // 2: Bandit Captain (`黑风哨长·独眼狼` / `黑风铁面头目`) — scorched charcoal + blood mantle + iron trim
            tex.linen_fabric
                .to_material(materials, Color::srgb(0.20, 0.17, 0.16), 0.82, 0.0),
            tex.linen_fabric
                .to_material(materials, Color::srgb(0.46, 0.10, 0.10), 0.80, 0.0),
            tex.linen_fabric
                .to_material(materials, Color::srgb(0.68, 0.18, 0.14), 0.68, 0.0),
            tex.bare_steel
                .to_material(materials, Color::srgb(0.56, 0.58, 0.62), 0.34, 0.84),
        ],
    ];
    let boss_fire_edge = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(3.4, 1.15, 0.22, 1.0),
        unlit: true,
        ..default()
    });
    let boss_jade_edge = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.38, 2.85, 2.35, 1.0),
        unlit: true,
        ..default()
    });

    let liumai_wave_mesh = meshes.add(build_sector_mesh(1.38, 0.72, 16));
    let liumai_wave_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.18, 0.88, 1.0, 0.92),
        emissive: LinearRgba::new(0.85, 4.6, 6.8, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let liumai_core_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.92, 0.98, 1.0, 0.96),
        emissive: LinearRgba::new(5.8, 6.4, 7.6, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });

    commands.insert_resource(ActorMaterials {
        hero_coat_mat: hero_robe,
        hero_cloak_mat: hero_mantle,
        hero_sash_mat: hero_sash,
        hero_trim_mat,
        applied_uniform: u8::MAX,
        blade_glow,
        weapon_cube: cube,
        weapon_cyl: cyl,
        steel_mat,
        brass_mat,
        boss_fire_edge,
        boss_jade_edge,
        boss_palettes,
        telegraph_fill,
        telegraph_ring,
        telegraph_arrow,
        hit_flash,
        chilled,
        burning,
        knife_mesh,
        knife_trail_mesh,
        knife_mat,
        net_mesh,
        net_mat,
        liumai_wave_mesh,
        liumai_wave_mat,
        liumai_core_mat,
        active_projectiles: FxHashMap::default(),
        lod_counts: [sim.agents.tier0_count, 0, 0],
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_player_and_telegraph(
    sim: Res<crate::SimRes>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    actor_res: Res<ActorMaterials>,
    mut player_q: Query<&mut Transform, With<PlayerRoot>>,
    mut torso_q: Query<&mut Transform, (With<PlayerTorso>, Without<PlayerRoot>)>,
    mut cloak_q: Query<(&PlayerCloak, &mut Transform), (Without<PlayerRoot>, Without<PlayerTorso>)>,
    mut wep_q: Query<
        &mut Transform,
        (
            With<PlayerWeaponPivot>,
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
        ),
    >,
    mut legs_q: Query<
        (&PlayerLeg, &mut Transform),
        (
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
            Without<PlayerWeaponPivot>,
        ),
    >,
    mut guard_q: Query<&mut Visibility, (With<PlayerGuardBubble>, Without<PlayerEmpowerOrb>)>,
    mut orbs_q: Query<
        (&PlayerEmpowerOrb, &mut Transform, &mut Visibility),
        (
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
            Without<PlayerWeaponPivot>,
            Without<PlayerLeg>,
            Without<PlayerGuardBubble>,
        ),
    >,
    mut tele_root_q: Query<
        &mut Transform,
        (
            With<FocusTelegraphRoot>,
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
            Without<PlayerWeaponPivot>,
            Without<PlayerLeg>,
            Without<PlayerEmpowerOrb>,
        ),
    >,
    mut tele_fill_q: Query<
        &mut Transform,
        (
            With<FocusTelegraphFill>,
            Without<FocusTelegraphRoot>,
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
            Without<PlayerWeaponPivot>,
            Without<PlayerLeg>,
            Without<PlayerEmpowerOrb>,
        ),
    >,
    mut tele_ring_q: Query<
        &mut Transform,
        (
            With<FocusTelegraphChargeRing>,
            Without<FocusTelegraphFill>,
            Without<FocusTelegraphRoot>,
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
            Without<PlayerWeaponPivot>,
            Without<PlayerLeg>,
            Without<PlayerEmpowerOrb>,
        ),
    >,
) {
    let sim = &sim.0;
    let t = sim.tick as f32 / 60.0;
    let p = &sim.player;
    let px = m(p.x_mm);
    let pz = m(p.z_mm);
    let phase = (f32::from(p.anim_phase) / 65_536.0) * std::f32::consts::TAU;
    let active_skill = sim.deck.active_skill();
    let charge = sim.deck.charge_ratio();
    let stage = sim.deck.charge_stage();

    let c = active_skill.color_rgb;
    let h = active_skill.hdr_rgb;
    let boost = (0.72 + charge * 0.78 + if stage >= 2 { 0.45 } else { 0.0 }).min(2.1);
    if let Some(mut bm) = mats.get_mut(&actor_res.blade_glow) {
        bm.base_color = Color::linear_rgba(h[0] * boost, h[1] * boost, h[2] * boost, 1.0);
    }
    if let Some(mut fm) = mats.get_mut(&actor_res.telegraph_fill) {
        let a = if sim.deck.charging {
            0.20 + charge * 0.24
        } else {
            0.09
        };
        fm.base_color = Color::linear_rgba(c[0] * 1.4, c[1] * 1.4, c[2] * 1.4, a);
    }
    if let Some(mut rm) = mats.get_mut(&actor_res.telegraph_ring) {
        let a = if sim.deck.charging {
            0.52 + charge * 0.36
        } else {
            0.22
        };
        let rf = 0.55 + charge * 0.72;
        rm.base_color = Color::linear_rgba(h[0] * rf, h[1] * rf, h[2] * rf, a);
    }
    if let Some(mut am) = mats.get_mut(&actor_res.telegraph_arrow) {
        am.base_color = Color::srgba(c[0], c[1], c[2], 0.85);
        am.emissive = LinearRgba::new(h[0] * 0.75, h[1] * 0.75, h[2] * 0.75, 1.0);
    }

    if let Ok(mut ptf) = player_q.single_mut() {
        let interact_u = if p.interact_anim_ticks > 0 {
            let u = 1.0 - (f32::from(p.interact_anim_ticks) / 22.0).clamp(0.0, 1.0);
            (u * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        let on_stair_slope = p.elevation_mm > 150
            && (p.elevation_mm % 3_450) > 220
            && (p.elevation_mm % 3_450) < 3_250;
        let bob = match p.anim_state {
            ANIM_RUN => phase.sin().abs() * if on_stair_slope { 0.16 } else { 0.12 },
            ANIM_WALK => phase.sin().abs() * if on_stair_slope { 0.09 } else { 0.06 },
            _ => (t * 2.6).sin() * 0.025,
        };
        let crouch = if sim.deck.charging {
            -0.10 * charge
        } else {
            -0.16 * interact_u
        };
        let ult_lift = if p.ultimate_iframe_ticks > 0 {
            let u = 1.0 - (f32::from(p.ultimate_iframe_ticks) / 42.0).clamp(0.0, 1.0);
            (u * std::f32::consts::PI).sin() * 1.18
        } else {
            0.0
        };
        let base_y = m(p
            .elevation_mm
            .max(sim.scene.ground_height_mm(p.x_mm, p.z_mm)));
        ptf.translation = Vec3::new(
            px,
            base_y + if p.is_indoors { 0.06 } else { 0.03 } + bob + crouch + ult_lift,
            pz,
        );
        ptf.rotation = sim_yaw_quat(p.yaw_u16);
    }
    if let Ok(mut ttf) = torso_q.single_mut() {
        let pitch_lean = if p.anim_state == ANIM_DASH {
            -0.44
        } else if sim.deck.charging {
            -0.17 * charge
        } else if p.anim_state == ANIM_RUN {
            -0.14
        } else {
            0.0
        };
        let yaw_twist = if p.action_ticks > 0 && p.action_total > 0 {
            let prog = 1.0 - (f32::from(p.action_ticks) / f32::from(p.action_total));
            match p.last_delivery {
                DeliveryKind::Whirlwind => prog * std::f32::consts::TAU * 1.5,
                _ => -1.15 + prog * 2.55,
            }
        } else if sim.deck.charging {
            -0.55 - charge * 0.58
        } else {
            0.0
        };
        ttf.rotation = Quat::from_euler(EulerRot::YXZ, yaw_twist, 0.0, pitch_lean);
    }
    let moving = matches!(p.anim_state, ANIM_RUN | ANIM_DASH);
    for (cl, mut ctf) in &mut cloak_q {
        let s = cl.segment as f32;
        let freq = if moving { 14.5 } else { 4.2 };
        let wave = (t * freq - s * 1.15).sin();
        let base_tilt = match p.anim_state {
            ANIM_DASH => -0.82 - s * 0.18,
            ANIM_RUN => -0.44 - s * 0.15,
            _ => -0.18 - s * 0.09 - charge * 0.24,
        };
        let amp = if moving {
            0.16 + s * 0.07
        } else {
            0.06 + s * 0.04
        };
        let tilt = base_tilt + wave * amp;
        ctf.translation.x = -0.22 - s * (0.09 + (-base_tilt) * 0.17) + wave * s * 0.028;
        ctf.translation.y = 1.12 - s * (0.28 - (-base_tilt) * 0.055);
        ctf.rotation = Quat::from_rotation_z(tilt);
    }
    if let Ok(mut wtf) = wep_q.single_mut() {
        wtf.rotation = if p.ultimate_iframe_ticks > 0 {
            Quat::from_euler(EulerRot::YXZ, 0.25, 0.0, 1.28)
        } else if p.action_ticks > 0 && p.action_total > 0 {
            let prog = 1.0 - (f32::from(p.action_ticks) / f32::from(p.action_total));
            Quat::from_rotation_y(-1.2 + prog * 2.8)
        } else if sim.deck.charging {
            Quat::from_rotation_y(-1.05 - charge * 0.52)
        } else if p.anim_state == ANIM_GUARD {
            Quat::from_euler(EulerRot::YXZ, 0.85, 0.0, 0.55)
        } else {
            Quat::from_rotation_y((t * 2.4).sin() * 0.08)
        };
    }
    for (leg, mut ltf) in &mut legs_q {
        ltf.translation.x = if matches!(p.anim_state, ANIM_RUN | ANIM_WALK) {
            phase.sin() * leg.side * 0.24
        } else {
            0.0
        };
    }
    if let Ok(mut gvis) = guard_q.single_mut() {
        *gvis = if p.guard_ticks > 0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (orb, mut otf, mut ovis) in &mut orbs_q {
        if sim.deck.empowered {
            *ovis = Visibility::Visible;
            let a = t * 5.2 + orb.index as f32 * (std::f32::consts::TAU / 3.0);
            otf.translation = Vec3::new(
                a.cos() * 0.88,
                1.32 + (a * 2.0).sin() * 0.14,
                a.sin() * 0.88,
            );
        } else {
            *ovis = Visibility::Hidden;
        }
    }
    if let Ok(mut tr) = tele_root_q.single_mut() {
        let base_y = m(p
            .elevation_mm
            .max(sim.scene.ground_height_mm(p.x_mm, p.z_mm)));
        tr.translation = Vec3::new(px, base_y + if p.is_indoors { 0.12 } else { 0.09 }, pz);
        tr.rotation = sim_yaw_quat(p.yaw_u16);
    }
    let rad_scale = m(active_skill.range_mm).min(6.4)
        * (0.62 + charge * 0.46 + if sim.deck.empowered { 0.20 } else { 0.0 });
    if let Ok(mut tf) = tele_fill_q.single_mut() {
        let s = if active_skill.arc_half_u16 > 24_000 {
            rad_scale * 0.72
        } else {
            rad_scale
        };
        tf.scale = Vec3::new(
            s,
            1.0,
            s * if active_skill.arc_half_u16 > 24_000 {
                1.0
            } else {
                0.92
            },
        );
    }
    if let Ok(mut rr) = tele_ring_q.single_mut() {
        let pulse = if stage >= 2 {
            1.0 + (t * 22.0).sin() * 0.07
        } else {
            1.0
        };
        rr.scale = Vec3::splat(if sim.deck.charging {
            (0.85 + charge * 1.15) * pulse
        } else if sim.deck.empowered {
            1.14 + (t * 7.5).sin() * 0.06
        } else {
            0.84
        });
        rr.rotation = Quat::from_rotation_y(t * if sim.deck.charging { 4.8 } else { 1.8 });
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_hero_uniform_and_aura(
    sim_res: Res<crate::SimRes>,
    rig_ctrl: Res<HeroRigController>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut actor_res: ResMut<ActorMaterials>,
    mut def_coat_q: Query<
        &mut Visibility,
        (
            With<PlayerDefaultCoat>,
            Without<PlayerUniformCoatMesh>,
            Without<PlayerUniformPauldron>,
            Without<PlayerDefaultDouli>,
            Without<PlayerCrestCrown>,
            Without<PlayerSuperArmorHalo>,
        ),
    >,
    mut alt_coat_q: Query<
        &mut Visibility,
        (
            With<PlayerUniformCoatMesh>,
            Without<PlayerDefaultCoat>,
            Without<PlayerUniformPauldron>,
            Without<PlayerDefaultDouli>,
            Without<PlayerCrestCrown>,
            Without<PlayerSuperArmorHalo>,
        ),
    >,
    mut pauldron_q: Query<
        &mut Visibility,
        (
            With<PlayerUniformPauldron>,
            Without<PlayerDefaultCoat>,
            Without<PlayerUniformCoatMesh>,
            Without<PlayerDefaultDouli>,
            Without<PlayerCrestCrown>,
            Without<PlayerSuperArmorHalo>,
        ),
    >,
    mut douli_q: Query<
        &mut Visibility,
        (
            With<PlayerDefaultDouli>,
            Without<PlayerDefaultCoat>,
            Without<PlayerUniformCoatMesh>,
            Without<PlayerUniformPauldron>,
            Without<PlayerCrestCrown>,
            Without<PlayerSuperArmorHalo>,
        ),
    >,
    mut crown_q: Query<
        &mut Visibility,
        (
            With<PlayerCrestCrown>,
            Without<PlayerDefaultCoat>,
            Without<PlayerUniformCoatMesh>,
            Without<PlayerUniformPauldron>,
            Without<PlayerDefaultDouli>,
            Without<PlayerSuperArmorHalo>,
        ),
    >,
    mut armor_q: Query<(&mut Transform, &mut Visibility), With<PlayerSuperArmorHalo>>,
) {
    let sim = &sim_res.0;
    let u = sim.hero_build.uniform;
    if actor_res.applied_uniform != u as u8 {
        actor_res.applied_uniform = u as u8;
        let (coat, cloak, sash, trim) = u.palette();
        if let Some(mut m) = mats.get_mut(&actor_res.hero_coat_mat) {
            m.base_color = Color::srgb(coat[0], coat[1], coat[2]);
        }
        if let Some(mut m) = mats.get_mut(&actor_res.hero_cloak_mat) {
            m.base_color = Color::srgb(cloak[0], cloak[1], cloak[2]);
        }
        if let Some(mut m) = mats.get_mut(&actor_res.hero_sash_mat) {
            m.base_color = Color::srgb(sash[0], sash[1], sash[2]);
        }
        if let Some(mut m) = mats.get_mut(&actor_res.hero_trim_mat) {
            m.base_color = Color::srgb(trim[0], trim[1], trim[2]);
        }
        let is_default = u == jianghu_core::HeroUniformId::XingzheCloth;
        for mut v in &mut def_coat_q {
            *v = if is_default && !rig_ctrl.linked {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
        for mut v in &mut alt_coat_q {
            *v = if !is_default && !rig_ctrl.linked {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
        for mut v in &mut pauldron_q {
            *v = if u.shows_pauldrons() {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
        for mut v in &mut douli_q {
            *v = if u.uses_crest_crown() {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
        }
        for mut v in &mut crown_q {
            *v = if u.uses_crest_crown() {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
    let t = sim.tick as f32 / 60.0;
    for (mut tf, mut vis) in &mut armor_q {
        if sim.player.super_armor_ticks > 0 {
            *vis = Visibility::Visible;
            let pulse = 1.0 + (t * 14.0).sin() * 0.08;
            tf.scale = Vec3::splat(pulse);
            tf.rotation = Quat::from_rotation_y(t * 4.5);
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

/// Binds the instantiated `rig_humanoid_song.glb` `AnimationPlayer` to `HeroRigController`,
/// maps its 6 exported material slots onto our tiled PBR modular sect uniform handles, hides legacy
/// rigid hero body segments once bound, sockets the sculpted Qi *jian* onto `forearm_r`
/// (with `HeroBladeHilt`/`HeroBladeTip` markers for the live sword ribbon), and drives clip blends.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_hero_skinned_animation(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    actor_res: Res<ActorMaterials>,
    mut rig_ctrl: ResMut<HeroRigController>,
    mats: Res<Assets<StandardMaterial>>,
    children_q: Query<&Children>,
    name_q: Query<&Name>,
    socketed_q: Query<(), With<WeaponSocketBound>>,
    mut rig_root_q: Query<(Entity, &mut Transform), With<PlayerSkinnedRig>>,
    mut anim_q: Query<(
        Entity,
        &mut AnimationPlayer,
        Option<&mut AnimationTransitions>,
    )>,
    mut mat_q: Query<&mut MeshMaterial3d<StandardMaterial>, Without<HeroRigMatBound>>,
    mut legacy_vis_q: Query<
        &mut Visibility,
        Or<(
            With<PlayerLeg>,
            With<PlayerCloak>,
            With<PlayerDefaultCoat>,
            With<PlayerUniformCoatMesh>,
            With<PlayerStaticHead>,
            With<PlayerWeaponPivot>,
        )>,
    >,
) {
    let Ok((rig_root, mut rig_tf)) = rig_root_q.single_mut() else {
        return;
    };
    let p = &sim_res.0.player;
    let t = sim_res.0.tick as f32 / 60.0;
    let interact_bow = if p.interact_anim_ticks > 0 {
        let u = 1.0 - (f32::from(p.interact_anim_ticks) / 22.0).clamp(0.0, 1.0);
        (u * std::f32::consts::PI).sin() * 0.28
    } else {
        0.0
    };
    let on_stair_slope =
        p.elevation_mm > 150 && (p.elevation_mm % 3_450) > 220 && (p.elevation_mm % 3_450) < 3_250;
    let airborne = p.vel_y_mm.abs() > 180;
    let extra_spin =
        if p.action_ticks > 0 && p.action_total > 0 && p.last_delivery == DeliveryKind::Whirlwind {
            let prog = 1.0 - (f32::from(p.action_ticks) / f32::from(p.action_total));
            prog * std::f32::consts::TAU * 1.5
        } else if airborne && p.air_jumps_used >= 1 && p.vel_y_mm > 450 {
            // Mid-air `轻功` `云龙三折` / `梯云纵` acrobatic spiral flip!
            t * 12.6
        } else {
            0.0
        };
    let forward_pitch = interact_bow
        + if airborne {
            if p.vel_y_mm > 0 { -0.18 } else { 0.24 }
        } else if p.on_rooftop {
            0.18
        } else if on_stair_slope {
            0.14
        } else {
            0.0
        };
    rig_tf.rotation = Quat::from_euler(
        EulerRot::YXZ,
        std::f32::consts::FRAC_PI_2 + extra_spin,
        forward_pitch,
        0.0,
    );
    let breathe = 1.0 + (t * 2.4).sin() * 0.014;
    rig_tf.scale = Vec3::new(1.0, breathe, 1.0);

    let speed_sq = i64::from(p.vel_x_mm).pow(2) + i64::from(p.vel_z_mm).pow(2);
    let (target_clip, speed, blend_s, looping) = if p.ultimate_iframe_ticks > 0 {
        (RIG_CLIP_ULT, 1.10f32, 0.08f32, false)
    } else if p.dash_ticks > 0 || airborne {
        (
            RIG_CLIP_DASH,
            if airborne { 1.15 } else { 1.45 },
            0.05,
            false,
        )
    } else if p.action_ticks > 0 {
        (RIG_CLIP_SLASH, 1.75, 0.05, true)
    } else if speed_sq > 280 * 280 {
        (
            RIG_CLIP_RUN,
            if p.on_rooftop { 1.62 } else { 1.32 },
            0.09,
            true,
        )
    } else {
        (RIG_CLIP_IDLE, 0.92, 0.14, true)
    };
    let clip_changed = rig_ctrl.active_clip != target_clip;
    if clip_changed {
        rig_ctrl.active_clip = target_clip;
        rig_ctrl.clip_time = 0.0;
    } else {
        rig_ctrl.clip_time += dt_step.seconds * speed;
    }

    let mut stack = vec![rig_root];
    let mut found_player = false;
    while let Some(ent) = stack.pop() {
        if let Ok(name) = name_q.get(ent)
            && name.as_str() == "forearm_r"
            && !socketed_q.contains(ent)
        {
            commands
                .entity(ent)
                .insert(WeaponSocketBound)
                .with_children(|hand| {
                    hand.spawn((
                        Transform::from_xyz(0.0, 0.28, 0.0).with_rotation(Quat::from_euler(
                            EulerRot::XYZ,
                            0.72,
                            0.0,
                            -0.10,
                        )),
                        Visibility::Visible,
                    ))
                    .with_children(|sw| {
                        sw.spawn((
                            HeroBladeHilt,
                            Transform::from_xyz(0.0, 0.08, 0.0),
                            Visibility::Visible,
                        ));
                        sw.spawn((
                            HeroBladeTip,
                            Transform::from_xyz(0.0, 1.38, 0.0),
                            Visibility::Visible,
                        ));
                        sw.spawn((
                            Mesh3d(actor_res.weapon_cyl.clone()),
                            MeshMaterial3d(actor_res.brass_mat.clone()),
                            Transform::from_xyz(0.0, 0.04, 0.0)
                                .with_scale(Vec3::new(0.11, 0.045, 0.11)),
                        ));
                        sw.spawn((
                            Mesh3d(actor_res.weapon_cube.clone()),
                            MeshMaterial3d(actor_res.steel_mat.clone()),
                            Transform::from_xyz(0.0, 0.68, 0.0)
                                .with_scale(Vec3::new(0.095, 1.24, 0.032)),
                        ));
                        sw.spawn((
                            Mesh3d(actor_res.weapon_cube.clone()),
                            MeshMaterial3d(actor_res.blade_glow.clone()),
                            bevy::light::NotShadowCaster,
                            Transform::from_xyz(0.0, 0.72, 0.0)
                                .with_scale(Vec3::new(0.062, 1.32, 0.058)),
                        ));
                        sw.spawn((
                            Mesh3d(actor_res.weapon_cube.clone()),
                            MeshMaterial3d(actor_res.telegraph_ring.clone()),
                            bevy::light::NotShadowCaster,
                            Transform::from_xyz(0.0, 0.73, 0.0)
                                .with_scale(Vec3::new(0.135, 1.36, 0.090)),
                        ));
                    });
                });
        }
        if let Ok(mut mat_h) = mat_q.get_mut(ent)
            && let Some(m) = mats.get(&mat_h.0)
        {
            let lin = m.base_color.to_linear();
            if m.metallic > 0.5 {
                mat_h.0 = actor_res.hero_trim_mat.clone();
            } else if lin.red < 0.18 && lin.green < 0.18 && lin.blue < 0.18 {
                // Keep dark riding boots material exported in GLB
            } else if lin.blue > lin.red * 1.4 {
                mat_h.0 = actor_res.hero_cloak_mat.clone();
            } else if lin.red > lin.green * 2.2 {
                mat_h.0 = actor_res.hero_sash_mat.clone();
            } else if lin.red > lin.blue * 1.36 {
                // Keep sculpted warm matte skin material exported in GLB
            } else {
                mat_h.0 = actor_res.hero_coat_mat.clone();
            }
            commands.entity(ent).insert(HeroRigMatBound);
        }
        if let Ok((pe, mut player, maybe_tr)) = anim_q.get_mut(ent) {
            found_player = true;
            let node = rig_ctrl.nodes[target_clip];
            match maybe_tr {
                None => {
                    let mut tr = AnimationTransitions::new();
                    let active = tr.play(&mut player, node, std::time::Duration::ZERO);
                    if looping {
                        active.repeat();
                    }
                    active.seek_to(rig_ctrl.clip_time);
                    commands
                        .entity(pe)
                        .insert((AnimationGraphHandle(rig_ctrl.graph.clone()), tr));
                }
                Some(mut tr) => {
                    if clip_changed || !player.is_playing_animation(node) {
                        let active = tr.play(
                            &mut player,
                            node,
                            std::time::Duration::from_secs_f32(blend_s),
                        );
                        if looping {
                            active.repeat();
                        }
                    }
                    if let Some(active) = player.animation_mut(node) {
                        active.set_speed(speed);
                        if dt_step.seconds > 0.0 {
                            active.seek_to(rig_ctrl.clip_time);
                        }
                    }
                }
            }
        }
        if let Ok(kids) = children_q.get(ent) {
            stack.extend(kids.iter());
        }
    }

    if found_player && !rig_ctrl.linked {
        rig_ctrl.linked = true;
        for mut v in &mut legacy_vis_q {
            *v = Visibility::Hidden;
        }
    }
}

/// Shares the 15-bone GPU-skinned `rig_humanoid_song.glb` `AnimationGraph` across named Tier-0
/// raid bosses (`镇山虎`, `玄甲煞`, `独眼狼`, `黑风铁面头目`), remapping each archetype's PBR armor
/// palette and socketing a bespoke warblade / tomb halberd straight onto `forearm_r`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_boss_skinned_animations(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    actor_res: Res<ActorMaterials>,
    rig_ctrl: Res<HeroRigController>,
    mats: Res<Assets<StandardMaterial>>,
    children_q: Query<&Children>,
    name_q: Query<&Name>,
    socketed_q: Query<(), With<WeaponSocketBound>>,
    mut boss_q: Query<(Entity, &mut BossSkinnedRig)>,
    mut anim_q: Query<(
        Entity,
        &mut AnimationPlayer,
        Option<&mut AnimationTransitions>,
    )>,
    mut mat_q: Query<&mut MeshMaterial3d<StandardMaterial>, Without<HeroRigMatBound>>,
) {
    let sim = &sim_res.0;
    for (root_ent, mut boss) in &mut boss_q {
        let idx = boss.idx;
        if idx >= sim.agents.tier0_count {
            continue;
        }
        let alive = sim.agents.ai_state[idx] != AI_DEAD;
        let casting_tg = sim
            .boss_telegraphs
            .iter()
            .any(|t| t.caster_idx == idx as u32);
        let (target_clip, speed, blend_s, looping) = if !alive {
            (RIG_CLIP_IDLE, 0.0f32, 0.12f32, false)
        } else if casting_tg {
            (RIG_CLIP_ULT, 0.95, 0.10, true)
        } else if sim.agents.anim_state[idx] == ANIM_ATTACK {
            (RIG_CLIP_SLASH, 1.55, 0.08, true)
        } else if sim.agents.anim_state[idx] == ANIM_RUN {
            (RIG_CLIP_RUN, 1.18, 0.10, true)
        } else {
            (RIG_CLIP_IDLE, 0.85, 0.14, true)
        };
        let clip_changed = boss.active_clip != target_clip;
        if clip_changed {
            boss.active_clip = target_clip;
            boss.clip_time = 0.0;
        } else if speed > 0.0 {
            boss.clip_time += dt_step.seconds * speed;
        }

        let pal = &actor_res.boss_palettes[(boss.style as usize).min(2)];
        let style = boss.style;
        let mut stack = vec![root_ent];
        while let Some(ent) = stack.pop() {
            if let Ok(name) = name_q.get(ent)
                && name.as_str() == "forearm_r"
                && !socketed_q.contains(ent)
            {
                commands
                    .entity(ent)
                    .insert(WeaponSocketBound)
                    .with_children(|hand| {
                        hand.spawn((
                            Transform::from_xyz(0.0, 0.28, 0.0).with_rotation(Quat::from_euler(
                                EulerRot::XYZ,
                                0.78,
                                0.0,
                                -0.08,
                            )),
                            Visibility::Visible,
                        ))
                        .with_children(|w| {
                            if style == 1 {
                                // Palace Sentinel (`玄甲煞`): long cursed jade-crescent tomb halberd (`方天戟`)
                                w.spawn((
                                    Mesh3d(actor_res.weapon_cyl.clone()),
                                    MeshMaterial3d(actor_res.steel_mat.clone()),
                                    Transform::from_xyz(0.0, 0.72, 0.0)
                                        .with_scale(Vec3::new(0.048, 2.05, 0.048)),
                                ));
                                w.spawn((
                                    Mesh3d(actor_res.weapon_cube.clone()),
                                    MeshMaterial3d(actor_res.boss_jade_edge.clone()),
                                    bevy::light::NotShadowCaster,
                                    Transform::from_xyz(0.0, 1.58, 0.0)
                                        .with_scale(Vec3::new(0.11, 0.56, 0.045)),
                                ));
                                w.spawn((
                                    Mesh3d(actor_res.weapon_cube.clone()),
                                    MeshMaterial3d(actor_res.boss_jade_edge.clone()),
                                    bevy::light::NotShadowCaster,
                                    Transform::from_xyz(0.16, 1.38, 0.0)
                                        .with_rotation(Quat::from_rotation_z(-0.34))
                                        .with_scale(Vec3::new(0.32, 0.16, 0.036)),
                                ));
                            } else {
                                // Fortress Warlord (`镇山虎`) / Captain: heavy gilded warblade (`大刀`)
                                let edge_mat = if style == 0 {
                                    actor_res.boss_fire_edge.clone()
                                } else {
                                    actor_res.steel_mat.clone()
                                };
                                w.spawn((
                                    Mesh3d(actor_res.weapon_cyl.clone()),
                                    MeshMaterial3d(actor_res.brass_mat.clone()),
                                    Transform::from_xyz(0.0, 0.06, 0.0)
                                        .with_scale(Vec3::new(0.13, 0.055, 0.13)),
                                ));
                                w.spawn((
                                    Mesh3d(actor_res.weapon_cube.clone()),
                                    MeshMaterial3d(actor_res.steel_mat.clone()),
                                    Transform::from_xyz(0.0, 0.74, 0.0)
                                        .with_scale(Vec3::new(0.17, 1.36, 0.045)),
                                ));
                                w.spawn((
                                    Mesh3d(actor_res.weapon_cube.clone()),
                                    MeshMaterial3d(edge_mat),
                                    bevy::light::NotShadowCaster,
                                    Transform::from_xyz(0.075, 0.78, 0.0)
                                        .with_scale(Vec3::new(0.055, 1.40, 0.058)),
                                ));
                            }
                        });
                    });
            }
            if let Ok(mut mat_h) = mat_q.get_mut(ent)
                && let Some(m) = mats.get(&mat_h.0)
            {
                let lin = m.base_color.to_linear();
                if m.metallic > 0.5 {
                    mat_h.0 = pal[3].clone();
                } else if lin.red < 0.18 && lin.green < 0.18 && lin.blue < 0.18 {
                    // Keep dark boots
                } else if lin.blue > lin.red * 1.4 {
                    mat_h.0 = pal[1].clone();
                } else if lin.red > lin.green * 2.2 {
                    mat_h.0 = pal[2].clone();
                } else if lin.red > lin.blue * 1.36 {
                    // Keep skin
                } else {
                    mat_h.0 = pal[0].clone();
                }
                commands.entity(ent).insert(HeroRigMatBound);
            }
            if let Ok((pe, mut player, maybe_tr)) = anim_q.get_mut(ent) {
                let node = rig_ctrl.nodes[target_clip];
                match maybe_tr {
                    None => {
                        let mut tr = AnimationTransitions::new();
                        let active = tr.play(&mut player, node, std::time::Duration::ZERO);
                        if looping {
                            active.repeat();
                        }
                        active.seek_to(boss.clip_time);
                        commands
                            .entity(pe)
                            .insert((AnimationGraphHandle(rig_ctrl.graph.clone()), tr));
                    }
                    Some(mut tr) => {
                        if clip_changed || !player.is_playing_animation(node) {
                            let active = tr.play(
                                &mut player,
                                node,
                                std::time::Duration::from_secs_f32(blend_s),
                            );
                            if looping {
                                active.repeat();
                            }
                        }
                        if let Some(active) = player.animation_mut(node) {
                            active.set_speed(speed);
                            if dt_step.seconds > 0.0 {
                                active.seek_to(boss.clip_time);
                            }
                        }
                    }
                }
            }
            if let Ok(kids) = children_q.get(ent) {
                stack.extend(kids.iter());
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_npcs_and_projectiles(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    mut actor_res: ResMut<ActorMaterials>,
    cam_q: Query<(&GlobalTransform, &Projection), With<Camera3d>>,
    mut npc_q: Query<
        (&NpcRoot, &mut Transform),
        (
            Without<NpcArmSwing>,
            Without<WildlingNeck>,
            Without<ProjectileVisual>,
        ),
    >,
    mut npc_body_q: Query<(&NpcVisualBody, &mut MeshMaterial3d<StandardMaterial>)>,
    mut npc_lod_q: Query<
        (&NpcLodDetail, &mut Visibility),
        (Without<NpcWindupRing>, Without<NpcStunHalo>),
    >,
    mut npc_arm_q: Query<
        (&NpcArmSwing, &mut Transform),
        (
            Without<NpcRoot>,
            Without<WildlingNeck>,
            Without<ProjectileVisual>,
        ),
    >,
    mut npc_neck_q: Query<
        (&WildlingNeck, &mut Transform),
        (
            Without<NpcRoot>,
            Without<NpcArmSwing>,
            Without<ProjectileVisual>,
        ),
    >,
    mut npc_wind_q: Query<
        (&NpcWindupRing, &mut Visibility),
        (Without<NpcLodDetail>, Without<NpcStunHalo>),
    >,
    mut npc_stun_q: Query<
        (&NpcStunHalo, &mut Visibility),
        (Without<NpcLodDetail>, Without<NpcWindupRing>),
    >,
    mut proj_q: Query<
        &mut Transform,
        (
            With<ProjectileVisual>,
            Without<NpcRoot>,
            Without<NpcArmSwing>,
            Without<WildlingNeck>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    let (px, pz) = (m(sim.player.x_mm), m(sim.player.z_mm));
    let zoom = cam_q
        .iter()
        .next()
        .map(|(_, proj)| match proj {
            Projection::Orthographic(o) => o.scale,
            _ => 1.0,
        })
        .unwrap_or(1.0);

    let mut lod_counts = [0usize; 3];
    for (tag, mut tf) in &mut npc_q {
        let i = tag.idx;
        let (nx, nz) = (m(sim.agents.rel_x_mm[i]), m(sim.agents.rel_z_mm[i]));
        let eff_dist = ((nx - px).powi(2) + (nz - pz).powi(2)).sqrt() * zoom.max(0.9);
        let lod = if eff_dist < 30.0 {
            0
        } else if eff_dist < 68.0 {
            1
        } else {
            2
        };
        lod_counts[lod] += 1;

        let phase_n = (f32::from(sim.agents.anim_phase[i]) / 65_536.0) * std::f32::consts::TAU;
        let ground_y = m(sim
            .scene
            .terrain_height_at(sim.agents.rel_x_mm[i], sim.agents.rel_z_mm[i], 20_000)
            .0);
        if sim.agents.ai_state[i] == AI_DEAD || sim.agents.anim_state[i] == ANIM_DEAD {
            tf.translation = Vec3::new(nx, ground_y + 0.24, nz);
            tf.rotation = sim_yaw_quat(sim.agents.yaw_u16[i]) * Quat::from_rotation_x(1.48);
        } else {
            let bob = match sim.agents.anim_state[i] {
                ANIM_RUN if lod < 2 => {
                    phase_n.sin().abs() * if tag.is_wildling { 0.16 } else { 0.11 }
                }
                ANIM_WALK if lod == 0 => phase_n.sin().abs() * 0.055,
                _ => 0.0,
            };
            let sway = if !tag.is_wildling && lod < 2 && sim.agents.anim_state[i] == ANIM_WALK {
                phase_n.cos() * 0.045
            } else {
                0.0
            };
            tf.translation = Vec3::new(nx, ground_y + 0.04 + bob, nz);
            if tag.is_wildling {
                let graze_pitch = if sim.agents.anim_state[i] == ANIM_RUN {
                    phase_n.sin() * 0.09
                } else {
                    ((t * 1.15 + i as f32 * 0.93).sin().max(0.0)) * -0.18
                };
                tf.rotation =
                    sim_yaw_quat(sim.agents.yaw_u16[i]) * Quat::from_rotation_z(graze_pitch);
            } else {
                let stride_twist =
                    if matches!(sim.agents.anim_state[i], ANIM_WALK | ANIM_RUN) && lod == 0 {
                        phase_n.sin() * 0.085
                    } else {
                        0.0
                    };
                tf.rotation = sim_yaw_quat(sim.agents.yaw_u16[i])
                    * Quat::from_euler(EulerRot::YXZ, stride_twist, 0.0, sway);
            }
        }
        tf.scale = Vec3::splat(tag.base_scale);
    }
    actor_res.lod_counts = lod_counts;

    for (neck, mut tf) in &mut npc_neck_q {
        let i = neck.idx;
        let graze = if sim.agents.anim_state[i] == ANIM_RUN {
            0.12
        } else {
            ((t * 1.4 + i as f32 * 0.9).sin().max(0.0)) * -0.92
        };
        tf.rotation = Quat::from_rotation_z(graze);
    }
    for (body, mut mat_h) in &mut npc_body_q {
        let i = body.idx;
        let dead = sim.agents.ai_state[i] == AI_DEAD || sim.agents.anim_state[i] == ANIM_DEAD;
        let desired = if dead {
            &body.base_mat
        } else if sim.agents.hit_flash[i] > 0 {
            &actor_res.hit_flash
        } else if sim.agents.burn_ticks[i] > 0 && (sim.tick / 6).is_multiple_of(2) {
            &actor_res.burning
        } else if sim.agents.chill_ticks[i] > 0 {
            &actor_res.chilled
        } else {
            &body.base_mat
        };
        if mat_h.0 != *desired {
            mat_h.0 = desired.clone();
        }
    }
    let detail_cutoff_sq = (36.0 / zoom.max(0.8)).powi(2);
    for (det, mut vis) in &mut npc_lod_q {
        let i = det.idx;
        let d2 =
            (m(sim.agents.rel_x_mm[i]) - px).powi(2) + (m(sim.agents.rel_z_mm[i]) - pz).powi(2);
        *vis = if sim.agents.ai_state[i] != AI_DEAD && d2 <= detail_cutoff_sq {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (arm, mut tf) in &mut npc_arm_q {
        let w = sim.agents.attack_windup[arm.idx];
        tf.rotation = if w > 0 {
            Quat::from_rotation_y(-1.0 + (1.0 - f32::from(w) / 16.0) * 2.1)
        } else {
            Quat::IDENTITY
        };
    }
    for (ring, mut vis) in &mut npc_wind_q {
        let i = ring.idx;
        *vis = if sim.agents.ai_state[i] != AI_DEAD && sim.agents.attack_windup[i] > 0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (halo, mut vis) in &mut npc_stun_q {
        let i = halo.idx;
        *vis = if sim.agents.ai_state[i] != AI_DEAD && sim.agents.stun_ticks[i] > 0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    let mut alive_ids = Vec::with_capacity(sim.projectiles.len());
    for proj in &sim.projectiles {
        alive_ids.push(proj.id);
        let pos = Vec3::new(m(proj.x_mm), m(proj.y_mm), m(proj.z_mm));
        let rot = sim_yaw_quat(proj.yaw_u16);
        if let Some(&ent) = actor_res.active_projectiles.get(&proj.id) {
            if let Ok(mut tf) = proj_q.get_mut(ent) {
                tf.translation = pos;
                tf.rotation = if proj.kind == ProjectileKind::SnareNet {
                    let spread = 1.0 + (26.0 - f32::from(proj.ttl_ticks)) * 0.085;
                    tf.scale = Vec3::new(spread, 1.0, spread);
                    Quat::from_rotation_y(t * 9.0)
                } else {
                    rot
                };
            }
        } else {
            let ent = match proj.kind {
                ProjectileKind::ThrowingKnife => commands
                    .spawn((
                        ProjectileVisual,
                        Mesh3d(actor_res.knife_mesh.clone()),
                        MeshMaterial3d(actor_res.knife_mat.clone()),
                        Transform::from_translation(pos).with_rotation(rot),
                    ))
                    .with_children(|c| {
                        c.spawn((
                            Mesh3d(actor_res.knife_trail_mesh.clone()),
                            MeshMaterial3d(actor_res.knife_mat.clone()),
                            Transform::from_xyz(-0.92, 0.0, 0.0),
                        ));
                    })
                    .id(),
                ProjectileKind::SnareNet => commands
                    .spawn((
                        ProjectileVisual,
                        Mesh3d(actor_res.net_mesh.clone()),
                        MeshMaterial3d(actor_res.net_mat.clone()),
                        Transform::from_translation(pos).with_rotation(rot),
                    ))
                    .id(),
                ProjectileKind::LiumaiWave => commands
                    .spawn((
                        ProjectileVisual,
                        Transform::from_translation(pos).with_rotation(rot),
                        Visibility::Visible,
                    ))
                    .with_children(|w| {
                        // Crisp tilted meridian crescent energy wave (`六脉神剑 · 游龙剑气`)
                        w.spawn((
                            Mesh3d(actor_res.liumai_wave_mesh.clone()),
                            MeshMaterial3d(actor_res.liumai_wave_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(-0.22, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_x(0.28))
                                .with_scale(Vec3::new(1.18, 1.0, 1.24)),
                        ));
                        w.spawn((
                            Mesh3d(actor_res.liumai_wave_mesh.clone()),
                            MeshMaterial3d(actor_res.liumai_core_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(-0.08, 0.04, 0.0)
                                .with_rotation(Quat::from_rotation_x(-0.22))
                                .with_scale(Vec3::new(0.92, 1.0, 0.88)),
                        ));
                        w.spawn((
                            Mesh3d(actor_res.knife_trail_mesh.clone()),
                            MeshMaterial3d(actor_res.liumai_wave_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(-1.15, 0.0, 0.0)
                                .with_scale(Vec3::new(1.85, 1.4, 2.2)),
                        ));
                    })
                    .id(),
            };
            actor_res.active_projectiles.insert(proj.id, ent);
        }
    }
    actor_res.active_projectiles.retain(|id, ent| {
        if alive_ids.contains(id) {
            true
        } else {
            commands.entity(*ent).try_despawn();
            false
        }
    });
}
