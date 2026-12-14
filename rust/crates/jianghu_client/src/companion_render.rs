//! M89 — 3D Visual Renderer for Expanded Wuxia Menpai & Companion Squad Co-op AI (`侠侣/门徒同行`).
//!
//! Spawns and animates the 3 iconic Northern Song companions (`林晚 · 峨眉青霜剑`, `苏书生 · 栖霞焦尾琴`,
//! `展捕头 · 六扇门铁锁链`) with authentic Song vestments, hand weapons, smooth terrain-grounded
//! gait animation, glowing co-op martial combo resonance rings (`双剑合璧` / `琴音破阵` / `铁锁擒龙`),
//! and the 2 Blender 5.3 sculpted M89 companion relics (`m89_guqin_zither_prop.glb`,
//! `m89_iron_chain_hook_weapon.glb`) placed across Qinghe, Qixia Academy, and Yanyun Pass!

use crate::{
    SimRes,
    actors::{build_ring_mesh, m, sim_yaw_quat},
    textures::ProceduralTextures,
};
use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::{COMPANION_COUNT, CompanionId};
use jianghu_world::{SettlementScene, TOMB_FLOOR_Y_MM};

#[derive(Component)]
pub struct CompanionActorVis {
    pub idx: usize,
}

#[derive(Component)]
pub struct CompanionComboAuraVis {
    pub idx: usize,
}

/// Spawns the 3 named Song companion actors and the 2 sculpted M89 companion relic props at iconic sites.
pub fn spawn_m89_companions_and_relics(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
) {
    // 1. Place the 2 Blender 5.3 sculpted M89 companion relics flush on Song courtyards & citadel plazas!
    let guqin_sites: [(f32, f32, f32); 2] = [
        (-2.2, 11.4, 0.32),  // Qinghe Hongqiao Square Recital Terrace
        (19.8, 31.6, -0.45), // Qixia Academy Lotus Courtyard
    ];
    for &(gx, gz, yaw) in &guqin_sites {
        let gy = m(scene
            .terrain_height_at((gx * 1000.0) as i32, (gz * 1000.0) as i32, 30_000)
            .0);
        commands.spawn((
            WorldAssetRoot(tex.glb_m89_guqin_zither_prop.clone()),
            Transform::from_xyz(gx, gy, gz).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::Visible,
        ));
    }

    let chain_sites: [(f32, f32, f32); 2] = [
        (3.8, 11.8, -0.35),       // Qinghe Six-Doors Constabulary Plaza
        (-647.2, -3_902.5, 0.25), // Yanyun Pass Citadel Vanguard Gate
    ];
    for &(cx, cz, yaw) in &chain_sites {
        let cy = m(scene
            .terrain_height_at((cx * 1000.0) as i32, (cz * 1000.0) as i32, 45_000)
            .0);
        commands.spawn((
            WorldAssetRoot(tex.glb_m89_iron_chain_hook_weapon.clone()),
            Transform::from_xyz(cx, cy, cz).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::Visible,
        ));
    }

    // 2. Spawn the 3 Iconic Northern Song Companions (`林晚`, `苏书生`, `展捕头`)
    let blade_mesh = meshes.add(Cuboid::new(0.055, 0.025, 1.02));
    let shaft_mesh = meshes.add(Cylinder::new(0.024, 1.48));
    let cap_mesh = meshes.add(Cylinder::new(0.145, 0.14));
    let sash_mesh = meshes.add(Torus::new(0.19, 0.036));
    let ring_mesh = meshes.add(build_ring_mesh(0.76, 1.0, 32));

    let skin_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.72, 0.60),
        perceptual_roughness: 0.62,
        ..default()
    });
    let steel_mat =
        tex.bare_steel
            .to_material(materials, Color::srgb(0.82, 0.90, 0.96), 0.22, 0.90);
    let gold_mat = tex
        .brass
        .to_material(materials, Color::srgb(0.90, 0.72, 0.26), 0.28, 0.88);
    let dark_iron_mat =
        tex.bare_steel
            .to_material(materials, Color::srgb(0.24, 0.26, 0.30), 0.38, 0.84);

    let robe_mats = [
        // 0: 林晚 — Emei Celadon-Emerald Brocade (`青霜霓裳`)
        tex.char_song_brocade
            .to_material(materials, Color::srgb(0.20, 0.56, 0.48), 0.58, 0.06),
        // 1: 苏书生 — Qixia Sky-Indigo Scholar Silk (`青衫儒袍`)
        tex.char_song_brocade
            .to_material(materials, Color::srgb(0.24, 0.34, 0.58), 0.62, 0.04),
        // 2: 展捕头 — Six-Doors Crimson-Slate Lamellar Armor (`六扇门山文甲`)
        tex.char_shanwen_armor
            .to_material(materials, Color::srgb(0.56, 0.18, 0.16), 0.42, 0.62),
    ];

    let aura_colors = [
        (
            Color::srgba(0.24, 0.96, 0.82, 0.85),
            LinearRgba::new(0.45, 2.8, 2.3, 1.0),
        ),
        (
            Color::srgba(0.96, 0.82, 0.34, 0.85),
            LinearRgba::new(2.8, 2.2, 0.65, 1.0),
        ),
        (
            Color::srgba(0.98, 0.42, 0.20, 0.85),
            LinearRgba::new(3.0, 1.1, 0.40, 1.0),
        ),
    ];

    for idx in 0..COMPANION_COUNT {
        let id = CompanionId::from_u8(idx as u8);
        let aura_mat = materials.add(StandardMaterial {
            base_color: aura_colors[idx].0,
            emissive: aura_colors[idx].1,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let scale = match id {
            CompanionId::LinWan => Vec3::new(0.96, 0.98, 0.96),
            CompanionId::SuShusheng => Vec3::new(0.98, 1.02, 0.98),
            CompanionId::ZhanButou => Vec3::new(1.08, 1.06, 1.08),
        };
        commands
            .spawn((
                CompanionActorVis { idx },
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(scale),
                Visibility::Visible,
            ))
            .with_children(|p| {
                // Sculpted Song robe body + head + waist girdle
                p.spawn((
                    Mesh3d(tex.mesh_song_robe.clone()),
                    MeshMaterial3d(robe_mats[idx].clone()),
                    Transform::IDENTITY,
                ));
                p.spawn((
                    Mesh3d(tex.mesh_song_head.clone()),
                    MeshMaterial3d(skin_mat.clone()),
                    Transform::from_xyz(0.0, 1.34, 0.0),
                ));
                p.spawn((
                    Mesh3d(sash_mesh.clone()),
                    MeshMaterial3d(gold_mat.clone()),
                    Transform::from_xyz(0.0, 0.92, 0.0),
                ));
                // Signature Headgear & Carried Menpai Weapon / Instrument
                match id {
                    CompanionId::LinWan => {
                        // Jade hairpin crown + Emei QingShuang Jian (`青霜剑`)
                        p.spawn((
                            Mesh3d(cap_mesh.clone()),
                            MeshMaterial3d(gold_mat.clone()),
                            Transform::from_xyz(0.0, 1.56, -0.02)
                                .with_scale(Vec3::new(0.55, 0.42, 0.55)),
                        ));
                        p.spawn((
                            Mesh3d(blade_mesh.clone()),
                            MeshMaterial3d(steel_mat.clone()),
                            Transform::from_xyz(0.38, 1.02, 0.34).with_rotation(Quat::from_euler(
                                EulerRot::YXZ,
                                0.12,
                                -0.35,
                                0.0,
                            )),
                        ));
                    }
                    CompanionId::SuShusheng => {
                        // Song scholar's Futou cap + sculpted M85 Pipa/Zither lute slung cleanly
                        p.spawn((
                            Mesh3d(cap_mesh.clone()),
                            MeshMaterial3d(dark_iron_mat.clone()),
                            Transform::from_xyz(0.0, 1.56, 0.0)
                                .with_scale(Vec3::new(0.95, 0.85, 0.95)),
                        ));
                        p.spawn((
                            WorldAssetRoot(tex.glb_m85_hand_props[5].clone()),
                            Transform::from_xyz(0.32, 0.96, 0.24)
                                .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.45, 0.25, -0.35))
                                .with_scale(Vec3::splat(0.92)),
                        ));
                    }
                    CompanionId::ZhanButou => {
                        // Six-Doors Constable winged helm + forged black-iron hook-halberd
                        p.spawn((
                            Mesh3d(cap_mesh.clone()),
                            MeshMaterial3d(dark_iron_mat.clone()),
                            Transform::from_xyz(0.0, 1.56, 0.0)
                                .with_scale(Vec3::new(1.05, 0.90, 1.05)),
                        ));
                        p.spawn((
                            Mesh3d(shaft_mesh.clone()),
                            MeshMaterial3d(dark_iron_mat.clone()),
                            Transform::from_xyz(0.42, 1.08, 0.22).with_rotation(Quat::from_euler(
                                EulerRot::XYZ,
                                0.22,
                                0.0,
                                -0.14,
                            )),
                        ));
                    }
                }
                // Luminous Co-op Combo Martial Resonance Ring at companion feet
                p.spawn((
                    CompanionComboAuraVis { idx },
                    Mesh3d(ring_mesh.clone()),
                    MeshMaterial3d(aura_mat),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(1.2)),
                    Visibility::Hidden,
                ));
            });
    }
}

/// Synchronizes the 3 companion visual transforms & co-op combo resonance auras with `SimWorld::companion_squad`.
pub fn sync_m89_companions_and_auras(
    sim_res: Res<SimRes>,
    mut actor_q: Query<(&CompanionActorVis, &mut Transform, &mut Visibility)>,
    mut aura_q: Query<
        (&CompanionComboAuraVis, &mut Transform, &mut Visibility),
        Without<CompanionActorVis>,
    >,
) {
    let sim = &sim_res.0;
    let squad = &sim.companion_squad;
    let in_tomb = sim.active_tomb.active_inside;

    for (vis_c, mut tf, mut vis) in &mut actor_q {
        let Some(member) = squad.members.get(vis_c.idx) else {
            continue;
        };
        if !member.recruited {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let wx = m(member.x_mm);
        let wz = m(member.z_mm);
        let ground_y = if in_tomb {
            m(TOMB_FLOOR_Y_MM)
        } else {
            m(sim
                .scene
                .terrain_height_at(member.x_mm, member.z_mm, 45_000)
                .0)
        };
        let speed_sq = i64::from(member.vx_mm) * i64::from(member.vx_mm)
            + i64::from(member.vz_mm) * i64::from(member.vz_mm);
        let bob = if speed_sq > 160_000 {
            let ph = (f32::from(member.stride_phase_u16) / 65_535.0) * std::f32::consts::TAU;
            ph.sin().abs() * 0.048
        } else {
            0.0
        };
        tf.translation = Vec3::new(wx, ground_y + bob, wz);
        tf.rotation = sim_yaw_quat(member.yaw_u16);
    }

    for (aura_c, mut tf, mut vis) in &mut aura_q {
        let Some(member) = squad.members.get(aura_c.idx) else {
            continue;
        };
        if !member.recruited || member.active_combo_ticks == 0 {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let prog = 1.0 - (f32::from(member.active_combo_ticks) / 48.0).clamp(0.0, 1.0);
        let r = 1.15 + prog * 2.45;
        tf.scale = Vec3::new(r, 1.0, r);
        tf.rotation = Quat::from_rotation_y(prog * std::f32::consts::TAU * 1.5);
    }
}
