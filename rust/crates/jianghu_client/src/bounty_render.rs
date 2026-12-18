//! M95 — 3D Visual Renderer for the Dynamic Imperial Bounty, Merchant Guild & Maritime
//! Commission Board (`御榜悬赏 · 行商海舶委任榜`).
//!
//! Spawns the 2 Blender 5.3 sculpted Song Yamen & Merchant Guild hero GLBs
//! (`m95_imperial_bounty_notice_board.glb` roofed proclamation board with 4 wax-sealed scrolls +
//! `m95_guild_commission_scale_desk.glb` rosewood ledger desk with brass balance scale & tallies)
//! flush on verified open sunlit plazas at Qinghe East Canal Promenade & Bianjing Imperial Boulevard,
//! plus a subtle golden wax-seal confirmation ring synchronized with `SimWorld::bounty_board`!

use crate::{
    SimRes,
    actors::{build_ring_mesh, m},
    textures::ProceduralTextures,
};
use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_world::SettlementScene;

#[derive(Component)]
pub struct BountySealHaloVis;

/// Spawns M95 sculpted Imperial Bounty Notice Boards & Merchant Guild Scale Desks flush on terrain.
pub fn spawn_m95_bounty_plazas(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
) {
    let sites: [(f32, f32, f32, f32, f32, f32); 2] = [
        // (board_x, board_z, board_yaw, desk_x, desk_z, desk_yaw)
        // Qinghe. The street, stalls and readers all fit ahead of the board.
        {
            use jianghu_world::qinghe::{BOARD, SCALES};
            let facing = std::f32::consts::PI;
            (
                m(BOARD.centre.0),
                m(BOARD.centre.1),
                facing,
                m(SCALES.centre.0),
                m(SCALES.centre.1),
                facing,
            )
        },
        // 2. Bianjing Imperial Boulevard South Commission Outpost (clear of left market parasol, framing Fanlou!)
        (109.2, 110.0, 0.12, 111.7, 110.2, -0.18),
    ];

    for &(bx, bz, byaw, dx, dz, dyaw) in &sites {
        let by = m(scene
            .terrain_height_at((bx * 1000.0) as i32, (bz * 1000.0) as i32, 30_000)
            .0);
        commands.spawn((
            WorldAssetRoot(tex.glb_m95_imperial_bounty_notice_board.clone()),
            Transform::from_xyz(bx, by, bz).with_rotation(Quat::from_rotation_y(byaw)),
            Visibility::Visible,
        ));
        let dy = m(scene
            .terrain_height_at((dx * 1000.0) as i32, (dz * 1000.0) as i32, 30_000)
            .0);
        commands.spawn((
            WorldAssetRoot(tex.glb_m95_guild_commission_scale_desk.clone()),
            Transform::from_xyz(dx, dy, dz).with_rotation(Quat::from_rotation_y(dyaw)),
            Visibility::Visible,
        ));
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.90, 0.74),
                intensity: 7_500.0,
                range: 9.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz((bx + dx) * 0.5, by + 2.5, (bz + dz) * 0.5 + 1.0),
        ));
    }

    // Subtle animated gilded wax-seal ring on contract accept/progress/claim!
    let ring_m = meshes.add(build_ring_mesh(0.82, 0.98, 32));
    let halo_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.96, 0.78, 0.30, 0.68),
        emissive: LinearRgba::new(2.0, 1.55, 0.38, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        BountySealHaloVis,
        Mesh3d(ring_m),
        MeshMaterial3d(halo_mat),
        NotShadowCaster,
        Transform::from_xyz(18.0, 0.14, 8.0),
        Visibility::Hidden,
    ));
}

/// Animates the golden imperial wax-seal halo around the hero when sealing or claiming a commission.
pub fn sync_m95_bounty_seal_halo(
    sim_res: Res<SimRes>,
    mut halo_q: Query<(&mut Transform, &mut Visibility), With<BountySealHaloVis>>,
) {
    let sim = &sim_res.0;
    let bb = &sim.bounty_board;
    for (mut tf, mut vis) in &mut halo_q {
        if bb.visual_seal_flash_ticks == 0 || sim.active_tomb.active_inside {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let wx = m(sim.player.x_mm);
        let wz = m(sim.player.z_mm);
        let wy = m(sim.player.elevation_mm);
        let prog = 1.0 - (f32::from(bb.visual_seal_flash_ticks) / 120.0).clamp(0.0, 1.0);
        let radius = 1.15 + (prog * std::f32::consts::TAU).sin().abs() * 0.45;
        tf.translation = Vec3::new(wx, wy + 0.12 + prog * 0.18, wz);
        tf.scale = Vec3::new(radius, 1.0, radius);
        tf.rotation = Quat::from_rotation_y(prog * std::f32::consts::TAU * 1.25);
    }
}
