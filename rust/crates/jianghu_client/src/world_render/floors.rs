//! A floor's material can change with rain. Its pattern and scale stay put.
use super::{m, offset_plane, tiled_plane};
use bevy::prelude::*;
use jianghu_world::{FloorStyle, FloorZone};

fn repeat_mm(style: FloorStyle) -> i32 {
    use FloorStyle::*;
    match style {
        ImperialParquet => 1350,
        QuarryHallStone => 1550,
        JadeMarbleDais => 1650,
        OakParlorPlank => 1700,
        ClaySettsLane | FortressAshlar | CeladonParlorTile => 1750,
        BridgeStone | BridgeTimber | ForgeBrick => 1800,
        ConstableSlate | WarmPinePlank => 1850,
        RiverApron => 1900,
        CourtyardStone => 1950,
        GravelGarden => 2000,
        MossyPlazaFlagstone => 2100,
        FlagstoneStreet => 2150,
        FarmlandSoil => 2800,
        DirtTrail => 3000,
        WoodlandFloor => 3600,
        ManicuredLawn => 4200,
    }
}

pub(super) fn surface(meshes: &mut Assets<Mesh>, floor: &FloorZone) -> Handle<Mesh> {
    let dx = floor.max_x - floor.min_x;
    let dz = floor.max_z - floor.min_z;
    let (w, d) = (m(dx), m(dz));
    let pitch = repeat_mm(floor.style);
    if !matches!(
        floor.style,
        FloorStyle::WarmPinePlank | FloorStyle::OakParlorPlank | FloorStyle::ImperialParquet
    ) {
        let tile = pitch as f32 / 1000.;
        return tiled_plane(meshes, w, d, (w / tile).max(1.), (d / tile).max(1.));
    }

    // Stair cutouts split a deck into several rectangles. Anchor their
    // boards to one grid and cut through the pattern on narrow returns.
    // Reduce the origin in integer millimetres before converting to UVs.
    let origin = IVec2::new(floor.min_x.rem_euclid(pitch), floor.min_z.rem_euclid(pitch));
    let extent = IVec2::new(dx, dz);
    offset_plane(
        meshes,
        w,
        d,
        origin.as_vec2() / pitch as f32,
        extent.as_vec2() / pitch as f32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn uvs(mesh: &Mesh) -> &[[f32; 2]] {
        let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("floor missing texture coordinates")
        };
        assert!(mesh.contains_attribute(Mesh::ATTRIBUTE_TANGENT));
        uv
    }

    #[test]
    fn narrow_boards_keep_their_scale_at_a_shared_edge_across_zero() {
        let mut meshes = Assets::default();
        let mut f = FloorZone {
            building_id: Some(0),
            floor_level: 1,
            min_x: -2200,
            max_x: 150,
            min_z: -75,
            max_z: 75,
            y_mm: 3500,
            style: FloorStyle::WarmPinePlank,
        };
        let left = surface(&mut meshes, &f);
        f.min_x = 150;
        f.max_x = 620;
        let right = surface(&mut meshes, &f);
        let a = uvs(meshes.get(&left).unwrap());
        let b = uvs(meshes.get(&right).unwrap());
        assert!((a[1][0] - b[0][0] - 2.).abs() < 1e-6);
        assert!((b[1][0] - b[0][0] - 470. / 1850.).abs() < 1e-6);
        assert!((a[2][1] - b[0][1] - 150. / 1850.).abs() < 1e-6);
        f.style = FloorStyle::BridgeTimber;
        let deck = surface(&mut meshes, &f);
        assert_eq!(
            uvs(meshes.get(&deck).unwrap()),
            &[[0., 0.], [1., 0.], [0., 1.], [1., 1.]]
        );
    }

    #[test]
    fn qinghe_floor_uvs_follow_the_same_board_courses_around_stairs() {
        let scene =
            jianghu_world::SettlementScene::build_qinghe(&mut jianghu_core::RngService::new(42));
        let mut meshes = Assets::default();
        let mut split = false;
        for f in &scene.floors {
            let pitch = match f.style {
                FloorStyle::WarmPinePlank => 1850.,
                FloorStyle::OakParlorPlank => 1700.,
                FloorStyle::ImperialParquet => 1350.,
                _ => continue,
            };
            let handle = surface(&mut meshes, f);
            let mesh = meshes.get(&handle).unwrap();
            let points = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let uv = uvs(mesh);
            assert_eq!(points.len(), 4);
            let center = Vec2::new((f.min_x + f.max_x) as f32, (f.min_z + f.max_z) as f32) * 0.5;
            for (p, coord) in points.iter().zip(uv) {
                let world = center + Vec2::new(p[0], p[2]) * 1000.;
                let cycles = world / pitch - Vec2::from_array(*coord);
                assert!((cycles - cycles.round()).abs().max_element() < 0.0001);
            }
            if f.floor_level > 0 {
                split |= scene.floors.iter().any(|other| {
                    other.style == f.style
                        && other.building_id == f.building_id
                        && other.floor_level == f.floor_level
                        && (other.min_x == f.max_x || other.min_z == f.max_z)
                });
            }
        }
        assert!(split, "exercise a real split storey");
    }
}
