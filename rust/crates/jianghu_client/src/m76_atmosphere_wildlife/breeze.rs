//! Reusable atmospheric geometry. These are scene details and do not
//! introduce actors, simulation changes or new random streams.
use super::*;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
};

#[derive(Default)]
struct Patch {
    positions: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Patch {
    fn point(&mut self, x: f32, y: f32, z: f32, colour: [f32; 4]) {
        self.positions.push([x, y, z]);
        self.colours.push(colour);
    }

    fn finish(self) -> Mesh {
        let uv = self
            .positions
            .iter()
            .map(|p| [p[0] + 0.5, p[2] + 0.5])
            .collect::<Vec<_>>();
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colours);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh.compute_smooth_normals();
        mesh
    }
}

pub(super) fn blade(flower: bool) -> Mesh {
    // From the stem to the tip. A shallow cup, a notch and a curled side.
    let widths = if flower {
        [
            0.036_f32, 0.20, 0.34, 0.46, 0.495, 0.455, 0.37, 0.245, 0.095,
        ]
    } else {
        [0.014, 0.067, 0.359, 0.226, 0.486, 0.222, 0.198, 0.075, 0.01]
    };
    let mut patch = Patch::default();
    for (i, half) in widths.into_iter().enumerate() {
        let t = i as f32 / 8.;
        for j in 0..5 {
            let u = j as f32 * 0.5 - 1.;
            let vein = 1. - u.abs();
            let dip = if flower && i == 8 {
                0.098 * vein * vein
            } else {
                0.
            };
            let bend = 0.44 * (t - 0.35).powi(2) + 0.32 * u * u * half + 0.087 * t * u;
            let colour = if flower {
                [
                    1.,
                    0.51 + t * 0.49,
                    0.58 + vein * 0.11 + t * 0.31,
                    0.93 - 0.19 * u * u,
                ]
            } else {
                [1., 0.64 + 0.36 * vein, 0.43 + 0.48 * vein, 1.]
            };
            patch.point(t - 0.5 - dip, bend, half * u + 0.035 * t * t, colour);
            if i > 0 && j > 0 {
                let k = i as u32 * 5 + j;
                patch
                    .indices
                    .extend_from_slice(&[k - 6, k - 5, k, k - 6, k, k - 1]);
            }
        }
    }
    patch.finish()
}

// Two tapered crests, with short breaks where the water shears. No hard
// circumference or glowing trim. The same pool handles every koi.
pub(super) fn wake() -> Mesh {
    let mut patch = Patch::default();
    let segments = 64;
    for (radius, strength) in [(0.71, 0.38), (0.975, 1.)] {
        let start = patch.positions.len() as u32;
        for i in 0..segments {
            let t = TAU * i as f32 / segments as f32;
            let (s, c) = t.sin_cos();
            let wobble = (t * 3. + 0.26).sin() * 0.017 + (t * 7.).sin() * 0.010;
            let envelope =
                (0.67 + (t * 6. + radius).cos() * 0.27 + (t * 3.).sin() * 0.29).clamp(0., 1.);
            for (dr, opacity) in [(-0.039, 0.), (-0.008, 0.5), (0., 1.), (0.015, 0.)] {
                let r = radius + dr + wobble;
                patch.point(
                    c * r,
                    0.,
                    s * r,
                    [1., 1., 1., opacity * strength * envelope],
                );
            }
        }
        for i in 0..segments {
            let current = start + i * 4;
            let next = start + ((i + 1) % segments) * 4;
            for j in 0..3 {
                let (k, n) = (current + j, next + j);
                patch
                    .indices
                    .extend_from_slice(&[k, n, n + 1, k, n + 1, k + 1]);
            }
        }
    }
    patch.finish()
}

pub(super) const STEPS: usize = 16;
pub(super) fn fade(age: f32, lifetime: f32) -> usize {
    if lifetime <= 0. || age < 0. || age >= lifetime {
        return 0;
    }
    let t = age / lifetime;
    let attack = (t * 12.).min(1.);
    (attack * (1. - t).powi(2) * (STEPS - 1) as f32).round() as usize
}

pub(super) fn ripple_steps(
    materials: &mut Assets<StandardMaterial>,
) -> [Handle<StandardMaterial>; STEPS] {
    std::array::from_fn(|i| {
        materials.add(StandardMaterial {
            base_color: Color::srgba(0.68, 0.85, 0.77, 0.44 * i as f32 / (STEPS - 1) as f32),
            cull_mode: None,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })
    })
}

fn gain(x: f32) -> f32 {
    let v = x.clamp(0., 1.);
    v * v * (3. - 2. * v)
}

/// The observer only chooses a periodic copy of a particle. On a cut or a
/// small pan, the world position stays fixed. The copy switch is outside
/// the visible interval, including the width of the blade.
pub(super) fn locate(offset: Vec3, focus: Vec3, cam: Vec3) -> (Vec3, f32) {
    const FIELD: f32 = 50.;
    let shift = ((focus.xz() - offset.xz()) / FIELD).round() * FIELD;
    let p = Vec3::new(offset.x + shift.x, focus.y + offset.y, offset.z + shift.y);
    let d = (p - focus).xz().abs().max_element();
    let edge = gain((24.7 - d) / 4.);
    let lens = gain((p.distance(cam) - M76_PARTICLE_MIN_CAM_DIST_M) / 2.5);
    (p, edge * lens)
}

pub(super) fn ends(height: f32, period: f32) -> f32 {
    gain(height / 0.68) * gain((period - height) / 0.7)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    #[test]
    fn m76_petals_hold_world_position_through_pans_and_wrap_invisibly() {
        let at = Vec3::new(1848., 1.5, 2200.);
        let camera = at + Vec3::Y * 12.;
        let offset = Vec3::new(5.7, 2., -4.);
        let (a, one) = locate(offset, at, camera);
        let (b, two) = locate(offset, at + Vec3::X * 5., camera + Vec3::X * 1.3);
        assert_eq!((a, one), (b, two));
        assert_eq!(one, 1.);
        for d in [24.99, 25.01, -24.99, -25.01] {
            assert_eq!(locate(offset, a + Vec3::X * d, camera).1, 0.);
        }
        assert_eq!(locate(offset, at, a).1, 0.);
        assert_eq!(ends(11., 11.), 0.);
        assert_eq!(ends(0., 11.), 0.);
    }
    #[test]
    fn m76_petals_curl_and_m78_crests_taper_on_both_sides() {
        for spring in [true, false] {
            let mesh = blade(spring);
            let Some(VertexAttributeValues::Float32x3(points)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("blade positions")
            };
            assert_eq!(points.len(), 45);
            assert!(points[20][1] > points[22][1]);
            let Some(VertexAttributeValues::Float32x3(normals)) =
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            else {
                panic!("normals")
            };
            assert!(normals.iter().all(|v| Vec3::from_array(*v).is_normalized()));
        }
        let mesh = wake();
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("wake colour")
        };
        assert!(
            colors
                .chunks_exact(4)
                .all(|c| c[0][3] == 0. && c[3][3] == 0. && c[1][3] <= c[2][3])
        );
        assert_eq!(fade(0., 1.), 0);
        assert!(fade(0.09, 1.) > fade(0.58, 1.));
        assert_eq!(fade(0.97, 1.), 0);
        assert_eq!(fade(1.5, 1.), 0);
    }
}
