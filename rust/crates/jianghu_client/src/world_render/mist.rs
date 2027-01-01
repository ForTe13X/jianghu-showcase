//! Keep outdoor mist outside buildings, including when looking through a door.
//! Bevy integrates directional scattering even at zero volumetric ambient light.
use super::{SettlementScene, m, roof_elevation};
use bevy::{prelude::*, render::render_resource::Extent3d};

pub(super) fn enclosures(scene: &SettlementScene) -> Vec<(Vec3, Vec3)> {
    let buildings = scene
        .buildings
        .iter()
        .filter(|b| !b.is_background_shell)
        .map(|b| {
            let floor = m(scene.building_base_y_mm(b.id));
            let roof = roof_elevation(
                floor,
                m(b.wall_height_mm),
                scene.building_floors_count(b.id),
            );
            (
                Vec3::new(m(b.min_x), floor, m(b.min_z)),
                Vec3::new(m(b.max_x), roof, m(b.max_z)),
            )
        });
    let rooms = scene
        .macro_interiors
        .iter()
        .flat_map(|site| site.rooms.iter())
        .map(|r| {
            (
                Vec3::new(m(r.min_x_mm), m(r.floor_y_mm), m(r.min_z_mm)),
                Vec3::new(m(r.max_x_mm), m(r.floor_y_mm + r.ceiling_mm), m(r.max_z_mm)),
            )
        });
    buildings.chain(rooms).collect()
}

// Subdivide horizontally only. Five subcells retain each original sample at
// its center and keep the feather outside the walls narrower than a street.
const DIV: usize = 5;

fn refined(base: &Image) -> Image {
    let dims = base.texture_descriptor.size;
    let mut img = base.clone();
    img.resize(Extent3d {
        width: dims.width * DIV as u32,
        depth_or_array_layers: dims.depth_or_array_layers * DIV as u32,
        ..dims
    });
    let src = base.data.as_ref().unwrap();
    let dst = img.data.as_mut().unwrap();
    let w = dims.width as usize;
    let h = dims.height as usize;
    let d = dims.depth_or_array_layers as usize;
    let axis = |v: usize, len: usize| {
        let i = v.saturating_sub(DIV / 2);
        (i / DIV, (i / DIV + 1).min(len - 1), i % DIV)
    };
    for z in 0..d * DIV {
        let (z0, z1, fz) = axis(z, d);
        for y in 0..h {
            for x in 0..w * DIV {
                let (x0, x1, fx) = axis(x, w);
                let row = |slice| {
                    let offset = (slice * h + y) * w;
                    usize::from(src[offset + x0]) * (DIV - fx) + usize::from(src[offset + x1]) * fx
                };
                let numerator = row(z0) * (DIV - fz) + row(z1) * fz;
                dst[(z * h + y) * w * DIV + x] = ((numerator + DIV * DIV / 2) / (DIV * DIV)) as u8;
            }
        }
    }
    img
}

/// Build one R8 mask at scene setup only for volumes that intersect a room.
/// Clear the entire trilinear filter footprint, including samples centered
/// outside a wall that would otherwise bleed back into the interior.
pub(super) fn outside(
    base: &Image,
    center: Vec3,
    size: Vec3,
    rooms: &[(Vec3, Vec3)],
) -> Option<Image> {
    let lo = center - size * 0.5;
    let hi = center + size * 0.5;
    let mut masked = None;
    for &(min, max) in rooms {
        if min.cmpgt(hi).any() || max.cmplt(lo).any() {
            continue;
        }
        let img = masked.get_or_insert_with(|| refined(base));
        let dims = img.texture_descriptor.size;
        let grid = Vec3::new(
            dims.width as f32,
            dims.height as f32,
            dims.depth_or_array_layers as f32,
        );
        let index = |p: Vec3| ((p - lo) / size * grid - 0.5).clamp(Vec3::ZERO, grid - 1.);
        let a = index(min).floor().as_uvec3();
        let b = index(max).ceil().as_uvec3();
        let bytes = img.data.as_mut().unwrap();
        for z in a.z..=b.z {
            for y in a.y..=b.y {
                let row = (z * dims.height + y) * dims.width;
                bytes[(row + a.x) as usize..=(row + b.x) as usize].fill(0);
            }
        }
    }
    masked
}

#[cfg(test)]
mod tests {
    use super::super::{build_radial_fog_density_texture, localized_fog_volume_specs};
    use super::*;

    // Sample at arbitrary world positions, independent of the block clearing loop.
    fn sample(img: &Image, uvw: Vec3) -> f32 {
        let size = img.texture_descriptor.size;
        let grid = Vec3::new(
            size.width as f32,
            size.height as f32,
            size.depth_or_array_layers as f32,
        );
        let p = uvw * grid - 0.5;
        let mut result = 0.;
        for dz in 0..=1 {
            for dy in 0..=1 {
                for dx in 0..=1 {
                    let i = p.floor() + Vec3::new(dx as f32, dy as f32, dz as f32);
                    let w = Vec3::ONE - (i - p).abs();
                    let cell = i.clamp(Vec3::ZERO, grid - 1.).as_uvec3();
                    let k = (cell.z * size.height + cell.y) * size.width + cell.x;
                    result += f32::from(img.data.as_ref().unwrap()[k as usize]) * w.x * w.y * w.z;
                }
            }
        }
        result
    }

    #[test]
    fn filter_support_is_clear_to_both_inn_walls_but_preserves_canal_mist() {
        let scene = SettlementScene::build_qinghe(&mut jianghu_core::RngService::new(42));
        let rooms = enclosures(&scene);
        let (x, y, z, w, h, d, _, _) = localized_fog_volume_specs()[0];
        let center = Vec3::new(x, y, z);
        let size = Vec3::new(w, h, d);
        let base = build_radial_fog_density_texture();
        let masked = outside(&base, center, size, &rooms).unwrap();
        let uvw = |p| (p - center) / size + 0.5;
        let eye = uvw(Vec3::new(-4.06, 1.88, -1.20));
        assert!(sample(&base, eye) > 60.);
        assert_eq!(sample(&masked, eye), 0.);
        let inn = scene.building_containing(-4_000, -4_200).unwrap();
        for i in 0..=100 {
            let t = i as f32 * 0.01;
            let x = m(inn.min_x) + t * m(inn.max_x - inn.min_x);
            let z = m(inn.min_z) + t * m(inn.max_z - inn.min_z);
            for (x, z) in [
                (x, m(inn.max_z)),
                (x, m(inn.min_z)),
                (m(inn.min_x), z),
                (m(inn.max_x), z),
            ] {
                assert_eq!(sample(&masked, uvw(Vec3::new(x, 1.8, z))), 0.);
            }
        }
        let exterior = uvw(center);
        assert!(sample(&base, exterior) > 150.);
        assert!((sample(&base, exterior) - sample(&masked, exterior)).abs() < 0.51);
    }

    #[test]
    fn regional_room_masks_preserve_outdoor_samples_and_skip_unrelated_volumes() {
        let scene = SettlementScene::build_qinghe(&mut jianghu_core::RngService::new(42));
        let rooms = enclosures(&scene);
        let r = &scene.macro_interiors[0].rooms[0];
        let center = Vec3::new(
            m(r.min_x_mm + r.max_x_mm) * 0.5,
            m(r.floor_y_mm) + m(r.ceiling_mm) * 0.5,
            m(r.min_z_mm + r.max_z_mm) * 0.5,
        );
        let base = build_radial_fog_density_texture();
        let size = Vec3::splat(28.);
        assert!(outside(&base, center + Vec3::Y * 1000., size, &rooms).is_none());
        let masked = outside(&base, center, size, &rooms).unwrap();
        assert_eq!(sample(&masked, Vec3::splat(0.5)), 0.);

        // Clip each occupied box to the volume. Check every clipped corner and its center
        // with shader coordinates, including rooms that straddle a volume boundary.
        for (x, y, z, w, h, d, _, _) in localized_fog_volume_specs() {
            let center = Vec3::new(x, y, z);
            let size = Vec3::new(w, h, d);
            let image = outside(&base, center, size, &rooms);
            for &(a, b) in &rooms {
                let low = ((a - center) / size + 0.5).max(Vec3::ZERO);
                let high = ((b - center) / size + 0.5).min(Vec3::ONE);
                if low.cmpgt(high).any() {
                    continue;
                }
                let masked = image.as_ref().expect("room in this volume");
                for x in [low.x, high.x] {
                    for y in [low.y, high.y] {
                        for z in [low.z, high.z] {
                            assert_eq!(sample(masked, Vec3::new(x, y, z)), 0.);
                        }
                    }
                }
                assert_eq!(sample(masked, (low + high) * 0.5), 0.);
            }
        }

        let finer = refined(&base);
        for z in 0..16 {
            for y in 0..16 {
                for x in 0..16 {
                    let p = (Vec3::new(x as f32, y as f32, z as f32) + 0.5) / 16.;
                    assert_eq!(sample(&finer, p), sample(&base, p));
                }
            }
        }
    }
}
