//! Bind-space fitting for the hero's two linen gaiters. The exported
//! wraps sit almost entirely inside the breeches. Fit both to a common
//! calf section. Reuse their material, draw calls and shin bindings.
use super::soft;
use bevy::{
    mesh::{Indices, VertexAttributeValues},
    prelude::*,
};

const HEM: f32 = 0.168;
const LENGTH: f32 = 0.25009;
const SIDES: usize = 24;

fn section(y: f32) -> (Vec2, Vec2) {
    let t = ((y - HEM) / LENGTH).clamp(0., 1.);
    let f = soft(t);
    (
        Vec2::new(0.196 - 0.024 * t, -0.109 - 0.017 * f),
        Vec2::new(0.0645 + 0.0165 * f, 0.0685 + 0.016 * f),
    )
}

fn tuck([x, y, z]: [f32; 3]) -> [f32; 3] {
    if !(0.115..0.502).contains(&y) || x == 0. {
        return [x, y, z];
    }
    let (centre, r) = section(y);
    let delta = Vec2::new(x.abs(), z) - centre;
    let radius = (delta / (r - Vec2::splat(0.012))).length();
    let free = soft(((y - 0.424) / 0.078).max((0.169 - y) / 0.054));
    let folded = centre + delta * (1. + (1. / radius.max(1.) - 1.) * (1. - free));
    [folded.x * x.signum(), y, folded.y]
}

pub(super) fn fit_trousers(mesh: &mut Mesh) -> bool {
    let Ok(VertexAttributeValues::Float32x3(v)) = mesh.try_attribute_mut(Mesh::ATTRIBUTE_POSITION)
    else {
        return false;
    };
    if v.len() != 4511 {
        return false;
    }
    for p in v {
        *p = tuck(*p);
    }
    // Preserve the authored tangent frames on split UV and hem vertices.
    // Packing the loose trouser ends into the wrap can collapse small faces.
    true
}

pub(super) fn wind(mesh: &mut Mesh) -> bool {
    let Some(VertexAttributeValues::Uint16x4(palette)) =
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
    else {
        return false;
    };
    let Some(&joint) = palette.first() else {
        return false;
    };
    if !palette.iter().all(|j| *j == joint) {
        return false;
    }
    let Some(VertexAttributeValues::Float32x4(weights)) =
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
    else {
        return false;
    };
    if !weights.iter().all(|w| w[0] == 1.) {
        return false;
    }
    let Some(VertexAttributeValues::Float32x3(v)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        return false;
    };
    if v.len() != 170 {
        return false;
    }
    let side = v[0][0].signum();
    *mesh = wind_mesh(side, joint);
    true
}

fn wind_mesh(side: f32, joint: [u16; 4]) -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut uv = Vec::new();
    let mut normals = Vec::new();
    let mut tangents = Vec::new();
    let mut indices = Vec::new();
    // Height, radial offset and tint. Turn both hems back over the
    // tucked trousers. There are no free-floating cylindrical edges.
    let mut rings: Vec<(f32, f32, f32)> = vec![
        (0., -0.021, 0.17),
        (0., 0.001, 0.36),
        (0.016, 0.003, 0.58),
        (0.054, 0.002, 0.52),
        (0.063, 0., 0.30),
    ];
    for layer in 0..7 {
        let t = 0.065 + layer as f32 * 0.124;
        rings.extend([
            (t, 0., 0.53),
            (t + 0.023, 0.001, 0.92),
            (t + 0.093, 0.002, 0.82),
            (t + 0.111, 0.0028, 1.06),
            (t + 0.120, -0.0002, 0.48),
        ]);
    }
    rings.extend([
        (0.934, 0., 0.33),
        (0.946, 0.003, 0.58),
        (0.986, 0.003, 0.52),
        (1., 0.001, 0.34),
        (1., -0.021, 0.15),
    ]);
    let last = rings.len() - 1;
    for (row, &(t, dr, dye)) in rings.iter().enumerate() {
        // A geometric normal across the turned hems can cancel between
        // almost coplanar faces. Use the continuous cloth frame, with a
        // bounded slope for each overlap and a distinct UV for each row.
        let (a, b, _) = rings[row.saturating_sub(1)];
        let (x, z, _) = rings[(row + 1).min(last)];
        let slope = ((b - z) / ((x - a) * LENGTH).max(0.004)).clamp(-0.24, 0.24);
        let v = 0.04 + 0.8 * t + 0.08 * row as f32 / last as f32;
        for k in 0..=SIDES {
            let u = k as f32 / SIDES as f32;
            let (s, c) = (u * std::f32::consts::TAU).sin_cos();
            let twist = (t * 5.).min((1. - t) * 5.).min(1.) * 0.011 * side * c;
            let y = HEM + LENGTH * t + twist;
            let (centre, r) = section(y);
            let q = centre + (r + Vec2::splat(dr)) * Vec2::new(c, s);
            positions.push([q.x * side, y, q.y]);
            let tangent = Vec3::new(-side * r.x * s, 0., r.y * c).normalize();
            let n = Vec3::new(side * c / r.x, 0., s / r.y).normalize();
            normals.push((n + Vec3::Y * slope).normalize().to_array());
            tangents.push(tangent.extend(-side).to_array());
            uv.push([u, v]);
            colors.push([0.52 * dye, 0.64 * dye, 0.71 * dye, 1.]);
            if row > 0 && k < SIDES {
                let i = ((row - 1) * (SIDES + 1) + k) as u32;
                let j = i + SIDES as u32 + 1;
                if side > 0. {
                    indices.extend([i, j, i + 1, i + 1, j, j + 1]);
                } else {
                    indices.extend([i, i + 1, j, i + 1, j + 1, j]);
                }
            }
        }
    }
    let count = positions.len();
    let mut mesh = Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(vec![joint; count]),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, vec![[1., 0., 0., 0.]; count]);
    mesh.insert_indices(Indices::U32(indices));
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linan_wraps_tuck_the_fabric_and_retain_mirrored_skin_weights() {
        for side in [-1., 1.] {
            let joint = [if side < 0. { 6 } else { 2 }, 0, 0, 0];
            let mesh = wind_mesh(side, joint);
            let Some(VertexAttributeValues::Uint16x4(j)) =
                mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
            else {
                panic!()
            };
            assert_eq!(j.len(), mesh.count_vertices());
            assert!(j.iter().all(|q| q == &joint));
            let Some(VertexAttributeValues::Float32x4(t)) = mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
            else {
                panic!()
            };
            assert!(t.iter().flatten().all(|q| q.is_finite()));
            let Some(VertexAttributeValues::Float32x3(n)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            else {
                panic!()
            };
            assert!(side * n[(SIDES + 1) * 8][0] > 0.5);
            for (&normal, &tangent) in n.iter().zip(t) {
                let n = Vec3::from_array(normal);
                let t = Vec4::from_array(tangent);
                assert!(n.is_normalized() && t.truncate().is_normalized());
                assert!(n.dot(t.truncate()).abs() < 1e-5);
                assert!(n.cross(t.truncate()).y * t.w > 0.95);
            }
            for y in [HEM, 0.23, 0.33, HEM + LENGTH] {
                let [x, _, z] = tuck([side * 0.285, y, -0.172]);
                let (c, r) = section(y);
                assert!(((Vec2::new(x.abs(), z) - c) / r).length() < 0.88);
            }
            assert_eq!(tuck([side * 0.22, 0.580, 0.]), [side * 0.22, 0.580, 0.]);
        }
    }
}
