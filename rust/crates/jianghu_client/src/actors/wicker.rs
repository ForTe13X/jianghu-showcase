//! One split-bamboo weave for the two broad-brim accents. Both sides of
//! the shallow shell share the same projected reed crossings. At street
//! scale the mips integrate those crossings into the ochre of dry cane.
use super::fabric;
use crate::joinery::Batch;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::f32::consts::PI;

pub(crate) fn brim() -> Mesh {
    let mut body = Batch::default();
    // Underside, rolled binding, top and knotted cap. Keep the former
    // 24 cm footprint so stationary neighbours still have clearance.
    body.turn(
        Vec3::ZERO,
        &[
            (0.051, 0.),
            (0.050, 0.019),
            (0.024, 0.078),
            (0.002, 0.119),
            (-0.037, 0.208),
            (-0.044, 0.231),
            (-0.048, 0.234),
            (-0.046, 0.239),
            (-0.042, 0.24),
            (-0.038, 0.237),
            (-0.037, 0.231),
            (-0.030, 0.209),
            (0.009, 0.120),
            (0.031, 0.079),
            (0.057, 0.021),
            (0.061, 0.019),
            (0.063, 0.013),
            (0.065, 0.),
        ],
        48,
    );
    // A stitched sweatband sits on the hair inside the woven cone.
    // Use the same mesh and reed texture for the turned inner edge.
    let start = body.points.len();
    body.turn(
        Vec3::ZERO,
        &[
            (0.029, 0.067),
            (-0.041, 0.069),
            (-0.043, 0.075),
            (0.026, 0.078),
        ],
        24,
    );
    body.glaze(start, |_, _| Vec3::new(0.33, 0.23, 0.18));
    body.project_xz(2., 0.5);
    body.mesh()
}

pub(crate) fn weave() -> Image {
    const SIDE: u32 = 256;
    let mut bytes = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for j in 0..SIDE {
        for i in 0..SIDE {
            let x = (i as f32 + 0.5) / SIDE as f32 - 0.5;
            let y = (j as f32 + 0.5) / SIDE as f32 - 0.5;
            let angle = y.atan2(x);
            let r = x.hypot(y);
            let warp = angle * 48.;
            let weft = PI * (r * 78. + 0.11 * (6. * angle).cos());
            let crossing = warp.sin() * weft.sin();
            let (tint, value) = if !(0.043..0.46).contains(&r) {
                // Waxed cord around both the crown and rim.
                ([107., 68., 35.], 1. + 0.17 * (warp * 3. + r * 225.).cos())
            } else {
                let ridge = if (warp / 4.).cos() > 0.966 { 0.82 } else { 1. };
                let l =
                    0.93 + crossing * 0.10 - (weft * 2.).cos() * 0.105 - (warp * 2.).cos() * 0.072
                        + (angle * 13.).sin() * 0.032;
                ([201., 154., 95.], ridge * l)
            };
            for c in tint {
                bytes.push((c * value).round() as u8);
            }
            bytes.push(255);
        }
    }
    let mut cane = Image::new(
        Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    cane.sampler = ImageSampler::linear();
    fabric::levels(&mut cane);
    cane
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    #[test]
    fn qinghe_reed_binding_stays_within_the_old_brim_and_filters_at_distance() {
        let hat = brim();
        let Some(VertexAttributeValues::Float32x3(p)) = hat.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("missing positions")
        };
        assert!(
            p.iter()
                .all(|v| v[0].hypot(v[2]) <= 0.24001 && v[1].abs() <= 0.066)
        );
        assert!(hat.indices().unwrap().len() / 3 < 1700);
        let Some(VertexAttributeValues::Float32x4(t)) = hat.attribute(Mesh::ATTRIBUTE_TANGENT)
        else {
            panic!("missing tangents")
        };
        assert!(t.iter().flatten().all(|v| v.is_finite()));
        let cane = weave();
        assert_eq!(cane.texture_descriptor.mip_level_count, 9);
        let bytes = cane.data.unwrap();
        let pixel = bytes.last_chunk::<4>().unwrap();
        assert!(pixel[0] > pixel[1] && pixel[1] > pixel[2]);
        assert_eq!(pixel[3], 255);
    }
}
