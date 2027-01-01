use super::*;
use crate::textures::{SongWeatheredFacadeExt, SongWeatheredFacadeParams};
use bevy::pbr::ExtendedMaterial;

fn positions(mesh: &Mesh) -> &[[f32; 3]] {
    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap()
}

#[test]
fn framed_panels_share_meshes_without_sharing_the_wrong_openings() {
    let mut assets = WallAssets::default();
    let mut meshes = Assets::default();
    let section = Vec3::new(3.86, 1.05, super::super::INTERIOR_WALL_LINER_THICKNESS_M);
    let window = Lattice::new(4., true);
    let plain = Lattice::new(4., false);
    let pair = assets.interior(&mut meshes, section, 2.2, window);
    assert_eq!(pair, assets.interior(&mut meshes, section, 2.2, window));
    assert_eq!(meshes.len(), 2);
    let closed = assets.interior(&mut meshes, section, 2.2, plain);
    assert_ne!(closed.0, pair.0);
    assert_eq!(closed.1, pair.1);
    assert!(
        positions(meshes.get(&closed.0).unwrap()).len()
            > positions(meshes.get(&pair.0).unwrap()).len()
    );
    for (handle, half_depth) in [(&pair.0, 0.014), (&pair.1, 0.008)] {
        let depth = positions(meshes.get(handle).unwrap())
            .iter()
            .map(|p| p[2].abs())
            .fold(0_f32, f32::max);
        assert!((depth - half_depth).abs() < 1e-6);
    }
    assert_ne!(pair.0, assets.interior(&mut meshes, section, 2.3, window).0);
    let short = Vec3::new(0.2, 0.5, 0.18);
    let small = assets.interior(&mut meshes, short, 0.6, Lattice::new(0.2, false));
    assert_eq!(small.0, assets.panel(&mut meshes, 0.2, 0.5, 0.18, 1.8));
}

#[test]
fn qinghe_posts_clear_every_lattice_on_both_wall_axes() {
    let scene =
        jianghu_world::SettlementScene::build_qinghe(&mut jianghu_core::RngService::new(42));
    let mut axes = [0; 2];
    for w in scene
        .walls
        .iter()
        .filter(|w| w.has_lattice_window && !w.is_partition)
    {
        let x = super::super::m(w.max_x - w.min_x);
        let z = super::super::m(w.max_z - w.min_z);
        let length = x.max(z);
        let pattern = Lattice::new(length, true);
        let n = if length < 3.4 {
            0
        } else {
            ((length / 3.4).floor() as u32).clamp(1, 3)
        };
        assert_eq!(pattern.offsets().count(), n as usize);
        if n == 0 {
            continue;
        }
        let side = if x >= z { 0 } else { 2 };
        axes[side / 2] += n;
        let mut section = Vec3::new(0.028, 1.05, 0.028);
        section[side] = length - 0.14;
        let wood = framing(section, super::super::m(w.height_mm) - 1.17, pattern);
        assert!(wood.contains_attribute(Mesh::ATTRIBUTE_TANGENT));
        for member in positions(&wood).chunks_exact(24) {
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = -lo;
            for &p in member {
                let v = Vec3::from_array(p) + Vec3::Y * 0.525;
                lo = lo.min(v);
                hi = hi.max(v);
            }
            assert!(hi.cmpgt(lo).all());
            assert!(hi[side].max(-lo[side]) <= section[side] * 0.5 + 1e-5);
            for center in pattern.offsets() {
                assert!(
                    hi.y <= 1.12 + 1e-5
                        || lo.y >= 2.44 - 1e-5
                        || hi[side] <= center - 0.76
                        || lo[side] >= center + 0.76
                );
            }
        }
    }
    assert!(axes.into_iter().all(|count| count > 0));
}

fn material() -> SongWeatheredFacadeMaterial {
    ExtendedMaterial {
        base: default(),
        extension: SongWeatheredFacadeExt {
            facade_cfg: SongWeatheredFacadeParams {
                weather_params: Vec4::new(0., 0.75, 0.85, 0.9),
                aging_params: Vec4::ONE,
                gi_bounce_params: Vec4::ZERO,
            },
        },
    }
}

#[test]
fn a_panel_reuses_its_exact_section_and_uv_scale_only_in_this_settlement() {
    let mut parts = WallAssets::default();
    let mut meshes = Assets::<Mesh>::default();
    let panel = parts.panel(&mut meshes, 4., 2., 0.028, 2.2);
    assert_eq!(panel, parts.panel(&mut meshes, 4., 2., 0.028, 2.2));
    for [x, y, z, tile] in [
        [4., 2., 0.028, 1.8],
        [0.028, 2., 4., 2.2],
        [4., 2.001, 0.028, 2.2],
        [4., 2., 0.027, 2.2],
        [4.001, 2., 0.028, 2.2],
    ] {
        assert_ne!(panel, parts.panel(&mut meshes, x, y, z, tile));
    }
    assert_eq!(meshes.len(), 6);
    let mut next = WallAssets::default();
    assert_ne!(panel, next.panel(&mut meshes, 4., 2., 0.028, 2.2));
}

#[test]
fn identical_district_finishes_share_one_update_slot_without_rounding_the_tint() {
    let mut scene =
        jianghu_world::SettlementScene::build_qinghe(&mut jianghu_core::RngService::new(42));
    let b = scene.buildings.first_mut().unwrap();
    b.district_zh = "清河";
    let mut parts = WallAssets::default();
    let mut materials = Assets::<SongWeatheredFacadeMaterial>::default();
    let mut handles = vec![];
    let mut finish = |b: &BuildingDef| {
        parts.facade(Finish::of(Some(b)), &mut handles, || {
            materials.add(material())
        })
    };
    let ordinary = finish(b);
    assert_eq!(ordinary, finish(b));
    let original = b.plaster_tint[0];
    b.plaster_tint[0] = original.next_up();
    assert_ne!(ordinary, finish(b));
    b.plaster_tint[0] = original;
    b.district_zh = "姑苏桃花坞";
    let suzhou = finish(b);
    assert_ne!(ordinary, suzhou);
    b.district_zh = "听风悬城";
    let fortress = finish(b);
    assert_ne!(ordinary, fortress);
    assert_ne!(suzhou, fortress);
    assert_eq!(fortress, finish(b));
    assert_eq!(handles.len(), 4);
    assert_eq!(materials.len(), 4);
}

#[test]
fn held_weather_and_bounce_emit_no_material_change_and_resync_after_replacement() {
    type Facades = Assets<SongWeatheredFacadeMaterial>;
    type Events = Messages<AssetEvent<SongWeatheredFacadeMaterial>>;
    let mut app = App::new();
    app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
        .init_asset::<SongWeatheredFacadeMaterial>();
    app.finish();
    app.cleanup();
    let h = app.world_mut().resource_mut::<Facades>().add(material());
    let targets = WeatheredFacadeHandles(vec![h.clone()]);
    let bounce = Vec4::new(0.13, 0.08, 0.04, 1.);
    let update = |app: &mut App, wetness, bounce| {
        app.world_mut().resource_mut::<Events>().clear();
        let mut assets = app.world_mut().resource_mut::<Facades>();
        targets.set_wetness(&mut assets, wetness);
        targets.set_bounce(&mut assets, bounce);
        app.update();
        app.world_mut()
            .resource_mut::<Events>()
            .drain()
            .filter(|e| matches!(e,AssetEvent::Modified{id} if *id==h.id()))
            .count()
    };
    app.update();
    assert!(update(&mut app, 0.42, bounce) > 0);
    assert_eq!(update(&mut app, 0.42, bounce), 0);
    assert_eq!(update(&mut app, 0.86, bounce), 1);
    assert_eq!(update(&mut app, 0.86, Vec4::ONE), 1);
    assert_eq!(update(&mut app, 0.86, Vec4::ONE), 0);
    app.world_mut()
        .resource_mut::<Facades>()
        .insert(h.id(), material())
        .unwrap();
    app.update();
    assert!(update(&mut app, 0.86, Vec4::ONE) > 0);
    let cfg = &app
        .world()
        .resource::<Facades>()
        .get(&h)
        .unwrap()
        .extension
        .facade_cfg;
    assert_eq!(cfg.gi_bounce_params, Vec4::ONE);
    assert_eq!(cfg.weather_params, Vec4::new(0.86, 0.75, 0.85, 0.9));
    assert_eq!(cfg.aging_params, Vec4::ONE);
    app.world_mut().resource_mut::<Facades>().remove(h.id());
    assert_eq!(update(&mut app, 0., Vec4::ZERO), 0);
}
