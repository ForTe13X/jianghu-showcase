//! The Long Street plan supplies transforms, facing and support sizes for
//! all of the market furnishings. Other districts can reuse the same art.
use super::{OverworldGroundSlab, ProceduralTextures, m};
use crate::joinery::Batch;
use bevy::prelude::*;
use jianghu_world::qinghe as shop;
use jianghu_world::qinghe::layout::{ARCH, Furnishing::*, PITCHES, Pitch};
use std::f32::consts::PI;

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    timber: &Handle<StandardMaterial>,
) {
    commands.spawn((
        OverworldGroundSlab,
        WorldAssetRoot(tex.glb_m47_lantern_arch.clone()),
        Transform::from_xyz(m(ARCH.0), 0., m(ARCH.1)).with_rotation(Quat::from_rotation_y(PI)),
    ));
    let mut supports = Batch::default();
    let mut red = Batch::default();
    let mut metal = Batch::default();
    tea_plaque(&mut supports, &mut red, &mut metal);
    for &site in PITCHES {
        let (x, z) = site.feet.centre;
        let pos = Vec3::new(m(x), 0., m(z));
        let span = site.span_bps as f32 / 10_000.;
        let root = Transform::from_translation(pos)
            .with_rotation(Quat::from_rotation_y(
                f32::from(site.quarter_turns) * std::f32::consts::FRAC_PI_2,
            ))
            .with_scale(Vec3::new(span, 1., span));
        let model = match site.piece {
            Feast | Tea => {
                let (w, d) = site.feet.half;
                let top = pos + Vec3::Y * m(shop::TABLE_TOP);
                crate::joinery::tea_table(
                    [&mut supports, &mut red, &mut metal],
                    top,
                    Vec2::new(m(w), m(d)),
                );
                let tray = if site.piece == Feast {
                    &tex.glb_m39_banquet_feast
                } else {
                    &tex.glb_m39_diancha_tea
                };
                commands.spawn((
                    OverworldGroundSlab,
                    WorldAssetRoot(tray.clone()),
                    Transform::from_translation(top).with_scale(Vec3::splat(1.25)),
                ));
                if site.piece == Feast {
                    commands.spawn((
                        OverworldGroundSlab,
                        WorldAssetRoot(tex.glb_m39_lacquer_foodbox.clone()),
                        Transform::from_translation(top + Vec3::new(0.723, -0.007, 0.19)),
                    ));
                }
                continue;
            }
            Breakfast => &tex.glb_m39_night_market_stall,
            GateLamp => &tex.glb_m44_archway_lantern,
            Lion => &tex.glb_m44_stone_lion,
            Cub => &tex.glb_stone_guardian_lion,
            Silks => &tex.glb_m47_pibo_crest,
            Cosmetics => &tex.glb_m47_rouge_atelier,
            HerbChest => &tex.glb_m48_herb_cabinet,
            Loom => &tex.glb_m48_silk_loom,
            Censer => &tex.glb_m44_incense_brazier,
            Parasols => &tex.glb_m47_parasol_stand,
            Banner => &tex.glb_m47_silk_banner,
            Dye => &tex.glb_m48_dye_vats,
            Roaster => &tex.glb_m48_tea_roaster,
            Wok => &tex.glb_m90_bronze_wok_ladle_stand,
            Tureen => &tex.glb_m90_celadon_banquet_tureen,
            Produce => &tex.glb_m44_produce_cart,
            KilnRack => &tex.glb_m48_dragon_kiln_rack,
            Judges => &tex.glb_m92_imperial_banquet_judge_dais,
            SpiceChest => &tex.glb_m92_heirloom_spice_treasure_chest,
            Zither => &tex.glb_m89_guqin_zither_prop,
            Stand => &tex.glb_m89_iron_chain_hook_weapon,
            Lathe => &tex.glb_m48_jade_lathe,
        };
        commands.spawn((OverworldGroundSlab, WorldAssetRoot(model.clone()), root));
        // Some originals start at serving height. Give them the trestles
        // they were modelled for. These supports share one draw call.
        let height = match site.piece {
            Zither => 0.74,
            Tureen => 0.64,
            Wok => 0.38,
            Stand => 0.07,
            _ => 0.,
        };
        if height > 0. {
            trestle(&mut supports, site, pos, height);
        }
        if matches!(site.piece, Wok | Judges) {
            let cooking = site.piece == Wok;
            commands.spawn((
                PointLight {
                    color: if cooking {
                        Color::srgb(1.0, 0.62, 0.24)
                    } else {
                        Color::srgb(1.0, 0.90, 0.76)
                    },
                    intensity: if cooking { 18_000. } else { 6500. },
                    range: 7.5,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(
                    pos + if cooking {
                        Vec3::new(-0.15, 0.92, 0.)
                    } else {
                        Vec3::new(0.9, 2.3, -0.9)
                    },
                ),
            ));
        }
    }
    for (b, mat) in [
        (
            metal,
            tex.brass
                .to_material(materials, Color::srgb(0.85, 0.59, 0.32), 0.54, 0.68),
        ),
        (
            red,
            tex.aged_wood
                .to_material(materials, Color::srgb(0.55, 0.24, 0.11), 0.65, 0.),
        ),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            Mesh3d(meshes.add(b.mesh())),
            MeshMaterial3d(mat),
        ));
    }
    commands.spawn((
        OverworldGroundSlab,
        Mesh3d(meshes.add(supports.mesh())),
        MeshMaterial3d(timber.clone()),
    ));
}

// The board and its beam rest on the existing pair of front posts.
// Two projecting brackets put the gold face outside the cloth valance.
fn tea_plaque(wood: &mut Batch, red: &mut Batch, brass: &mut Batch) {
    use shop::layout::{
        PLAQUE_BOTTOM, PLAQUE_TOP, TEA_ARM_BOTTOM, TEA_BEAM_Z, TEA_BRACE_TOP, TEA_SIGN as board,
        tea_brackets,
    };
    let x = m(board.centre.0);
    let z = m(board.centre.1);
    let (hw, hd) = (m(board.half.0), m(board.half.1));
    let base = m(PLAQUE_BOTTOM);
    let height = m(PLAQUE_TOP - PLAQUE_BOTTOM);
    let y = base + 0.5 * height;
    let arms = tea_brackets();
    let base_y = m(TEA_ARM_BOTTOM);
    wood.block(
        Vec3::new(x, y, z - 0.011),
        Vec3::new(2. * hw, height, hd * 2. - 0.022),
    );
    for (d, arm) in [-1., 1.].into_iter().zip(arms) {
        let at = m(arm.centre.0);
        wood.course(
            at,
            2. * m(arm.half.0),
            (m(TEA_BEAM_Z) + 0.046, base_y, base_y + 0.032),
            (z - hd, base_y, base_y + 0.032),
            true,
        );
        wood.course(
            at,
            0.068,
            (z - 0.23, base_y, base_y + 0.032),
            (z - hd, 2.72, m(TEA_BRACE_TOP)),
            true,
        );
        red.block(
            Vec3::new(x + d * (hw - 0.021), y, z + hd - 0.011),
            Vec3::new(0.042, height, 0.022),
        );
        red.block(
            Vec3::new(x, y + d * (height - 0.042) * 0.5, z + hd - 0.011),
            Vec3::new(2. * hw - 0.084, 0.042, 0.022),
        );
        brass.block(
            Vec3::new(x, y + d * (height - 0.079) * 0.5, z + hd - 0.006),
            Vec3::new(2. * hw - 0.084, 0.005, 0.015),
        );
    }
}

fn trestle(batch: &mut Batch, p: Pitch, pos: Vec3, h: f32) {
    let (w, d) = (m(p.feet.half.0), m(p.feet.half.1));
    batch.block(
        pos + Vec3::Y * (h - 0.032),
        Vec3::new(2. * w, 0.064, 2. * d),
    );
    if h <= 0.1 {
        return;
    }
    let x = w - 0.078;
    let z = d - 0.065;
    for dx in [-x, x] {
        for dz in [-z, z] {
            batch.post(
                pos + Vec3::new(dx, 0., dz),
                &[
                    (0., 0.051),
                    (0.034, 0.051),
                    (0.046, 0.041),
                    (h - 0.110, 0.041),
                    (h - 0.064, 0.05),
                ],
            );
        }
        batch.block(
            pos + Vec3::new(dx, 0.122, 0.),
            Vec3::new(0.056, 0.038, z * 2.),
        );
    }
    for dz in [-z, z] {
        batch.block(
            pos + Vec3::new(0., h - 0.112, dz),
            Vec3::new(x * 2., 0.098, 0.04),
        );
    }
}
