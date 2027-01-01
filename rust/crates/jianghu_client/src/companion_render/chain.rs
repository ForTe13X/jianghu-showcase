//! The constable carries the two ends of a single chain. Each ring is
//! rigid. As the hands separate, the links follow a shallower arc.
//! Solve from the current pose only so a paused or skipped frame cannot
//! transfer energy to the next strike.
use super::CompanionProp;
use crate::{actors::presence::Presence, joinery::Batch};
use bevy::prelude::*;
use jianghu_sim::CompanionId;
use std::f32::consts::{PI, TAU};

pub(crate) const LINKS: usize = 16;
pub(crate) const EYE: f32 = -0.123;
pub(crate) const TIP: f32 = 0.455;
const RADIUS: f32 = 0.031;
const WIRE: f32 = 0.007;
// The neighbouring loop passes through the opening, not along the
// outside diameter. Leave one millimetre for the faceted inner edge.
const PITCH: f32 = (RADIUS - WIRE) * 2. - 0.001;

#[derive(Component)]
pub(crate) struct Rig {
    pub grips: [Entity; 2],
    pub links: [Entity; LINKS],
}

#[derive(Component)]
pub(crate) struct Fitting;

pub(super) struct Kit {
    grips: [Handle<Mesh>; 2],
    link: Handle<Mesh>,
    metal: Handle<StandardMaterial>,
    wrap: Handle<Mesh>,
    hide: Handle<StandardMaterial>,
}

impl Kit {
    pub(super) fn new(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        tex: &crate::textures::ProceduralTextures,
    ) -> Self {
        Self {
            grips: [false, true].map(|hook| meshes.add(hilt(hook).mesh())),
            link: meshes.add(link().mesh()),
            metal: materials.add(StandardMaterial {
                normal_map_texture: Some(tex.bare_steel.normal.clone()),
                metallic_roughness_texture: Some(tex.bare_steel.arm.clone()),
                occlusion_texture: Some(tex.bare_steel.arm.clone()),
                metallic: 0.87,
                perceptual_roughness: 0.56,
                ..default()
            }),
            wrap: meshes.add(binding().mesh()),
            hide: tex.leather.to_material(materials, Color::WHITE, 0.95, 0.0),
        }
    }

    pub(super) fn attach(&self, commands: &mut Commands, actor: Entity, chest: Entity) {
        let joint = commands
            .spawn((
                ChildOf(chest),
                CompanionProp::Chain(actor),
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id();
        let mut piece = |mesh: Handle<Mesh>| {
            commands
                .spawn((
                    ChildOf(joint),
                    Fitting,
                    Mesh3d(mesh),
                    MeshMaterial3d(self.metal.clone()),
                    Transform::IDENTITY,
                ))
                .id()
        };
        let grips = self.grips.clone().map(&mut piece);
        let links = std::array::from_fn(|_| piece(self.link.clone()));
        for grip in grips {
            commands.spawn((
                ChildOf(grip),
                Mesh3d(self.wrap.clone()),
                MeshMaterial3d(self.hide.clone()),
                Transform::IDENTITY,
            ));
        }
        commands.entity(joint).insert(Rig { grips, links });
    }
}

// Centre and tilt of the leather section between Zhan's thenar pad and
// curled digits, mirrored in each wrist frame at 0.87 rad flexion.
fn grasp(hand: Transform, side: usize) -> Transform {
    let s = if side == 0 { 1. } else { -1. };
    let at = Vec3::new(s * 0.04284, 0.08465, 0.);
    let axis = Vec3::new(-s * 0.256, 0.363, 1.).normalize();
    let x = axis.cross(Vec3::Y).normalize();
    let rotation = Quat::from_mat3(&Mat3::from_cols(x, axis, x.cross(axis)));
    Transform::from_translation(hand.transform_point(at))
        .with_rotation((hand.rotation * rotation).normalize())
}

struct Arc {
    start: Vec3,
    along: Vec3,
    drop: Vec3,
    half: f32,
    radius: f32,
}

impl Arc {
    fn between(start: Vec3, end: Vec3) -> Option<Self> {
        let chord = end - start;
        let len = chord.length();
        let along = chord.try_normalize()?;
        let loose = Vec3::new(0., -1., 0.22);
        let plane = along.cross(loose);
        let drop = if plane.length_squared() > 1e-8 {
            plane.normalize().cross(along)
        } else {
            along.any_orthonormal_vector()
        };
        let n = (LINKS - 1) as f32;
        // Each of n equal chords subtends 2 half/n. Solve for a total
        // arc whose endpoints coincide with both swivels. The flat
        // limit is also used if a clip pulls farther than the tether.
        let (mut lo, mut hi) = (0., PI);
        if len < n * PITCH {
            for _ in 0..17 {
                let a = 0.5 * (lo + hi);
                if PITCH * a.sin() > len * (a / n).sin() {
                    lo = a;
                } else {
                    hi = a;
                }
            }
        }
        let half = lo;
        let radius = if half > 0. {
            PITCH / (2. * (half / n).sin())
        } else {
            len / n
        };
        Some(Self {
            start,
            along,
            drop,
            half,
            radius,
        })
    }

    fn pose(&self, index: usize) -> Transform {
        let t = index as f32 / (LINKS - 1) as f32;
        let plane = self.along.cross(self.drop);
        let angle = (1. - 2. * t) * self.half;
        let (s, c) = angle.sin_cos();
        let tangent = c * self.along + s * self.drop;
        let normal = if index.is_multiple_of(2) {
            plane
        } else {
            plane.cross(tangent)
        };
        let rotation =
            Quat::from_mat3(&Mat3::from_cols(tangent, normal, tangent.cross(normal))).normalize();
        let offset = if self.half == 0. {
            self.along * index as f32
        } else {
            // Half-angle form avoids subtracting almost equal cosines
            // when the hands pull the chain tight.
            let (sn, cs) = ((1. - t) * self.half).sin_cos();
            (self.along * cs + self.drop * sn) * (2. * (t * self.half).sin())
        };
        Transform::from_translation(self.start + offset * self.radius).with_rotation(rotation)
    }
}

pub(crate) fn draw(
    actors: Query<&Presence>,
    joints: Query<&Transform, Without<Fitting>>,
    mut roots: Query<(&CompanionProp, &ChildOf, &Rig, &mut Visibility), Without<Fitting>>,
    mut parts: Query<(&mut Transform, &mut Visibility), With<Fitting>>,
) {
    for (role, parent, rig, mut visible) in &mut roots {
        let CompanionProp::Chain(player) = *role else {
            continue;
        };
        let Some((hands, show)) = actors.get(player).ok().and_then(|actor| {
            actor.paired_hands(CompanionId::ZhanButou, parent.parent(), |id| {
                joints.get(id).ok().copied()
            })
        }) else {
            *visible = Visibility::Hidden;
            continue;
        };
        let grips = [0, 1].map(|i| grasp(hands[i], i));
        let [left, right] = grips.map(|g| g.transform_point(EYE * Vec3::Y));
        let Some(arc) = Arc::between(left, right) else {
            *visible = Visibility::Hidden;
            continue;
        };
        let mut place = |id, tf: Transform, scale: f32| {
            let Ok((mut pose, mut vis)) = parts.get_mut(id) else {
                return false;
            };
            *vis = if scale > 0.001 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if scale > 0.001 {
                *pose = tf.with_scale(Vec3::splat(scale.min(1.)));
            }
            true
        };
        let held = rig
            .grips
            .iter()
            .zip(grips)
            .all(|(&id, g)| place(id, g, show * 3.));
        // The technique appears at both fists first. Link centres and
        // pitch stay fixed as the last two links close in the middle.
        let complete = held
            && rig.links.iter().enumerate().all(|(i, &id)| {
                let inward = i.min(LINKS - 1 - i);
                place(id, arc.pose(i), show * (LINKS / 2) as f32 - inward as f32)
            });
        *visible = if complete {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

fn link() -> Batch {
    let mut mesh = Batch::default();
    let profile: [_; 9] = std::array::from_fn(|i| {
        let (s, c) = (TAU * (i % 8) as f32 / 8.).sin_cos();
        (WIRE * s, RADIUS + WIRE * c)
    });
    mesh.turn(Vec3::ZERO, &profile, 20);
    mesh.glaze(0, |p, _| {
        let wear = (p.y / WIRE).abs();
        Vec3::new(0.18, 0.21, 0.24) * (1. + wear * 0.8)
    });
    mesh
}

// A closed diamond section with a raised central ridge. Each row is
// centre X, centre Y, half-width in the blade plane and thickness to
// the ridge. The return of the hook has its own curved cutting edge.
fn bevel(mesh: &mut Batch, path: &[[f32; 4]]) {
    let first = mesh.points.len();
    let point = |i: usize| Vec3::new(path[i][0], path[i][1], 0.);
    let row = |i: usize| {
        let p = point(i);
        let axis = (point((i + 1).min(path.len() - 1)) - point(i.saturating_sub(1))).normalize();
        let w = axis.cross(Vec3::Z) * path[i][2];
        let h = Vec3::Z * path[i][3];
        [p + w, p + h, p - w, p - h]
    };
    let mut a = row(0);
    mesh.face(&a);
    for i in 1..path.len() {
        let b = row(i);
        for j in 0..4 {
            let k = (j + 1) % 4;
            mesh.face(&[a[j], b[j], b[k], a[k]]);
        }
        a = b;
    }
    a.reverse();
    mesh.face(&a);
    mesh.glaze(first, |p, _| {
        let steel = Vec3::new(0.68, 0.73, 0.77);
        steel * (1.0 - 44. * p.z.abs()).max(0.38)
    });
}

fn binding() -> Batch {
    let mut mesh = Batch::default();
    let tint = Vec3::new(0.56, 0.19, 0.092);
    mesh.turn(
        Vec3::ZERO,
        &[(-0.083, 0.), (-0.083, 0.0116), (0.089, 0.0116), (0.089, 0.)],
        16,
    );
    mesh.glaze(0, |_, _| tint);
    // The ridges stay inside the contact radius in the closed palm.
    let first = mesh.points.len();
    for i in -6..=6 {
        let y = i as f32 * 0.0115;
        mesh.turn(
            Vec3::ZERO,
            &[(y - 0.002, 0.0114), (y, 0.0122), (y + 0.002, 0.0114)],
            16,
        );
    }
    mesh.glaze(first, |_, _| Vec3::new(0.85, 0.33, 0.146));
    mesh
}

fn hilt(hook: bool) -> Batch {
    let mut mesh = Batch::default();
    let brass = Vec3::new(0.68, 0.38, 0.115);
    let mut section = |profile: &[(f32, f32)], color: Vec3| {
        let begin = mesh.points.len();
        mesh.turn(Vec3::ZERO, profile, 16);
        mesh.glaze(begin, |_, _| color);
    };
    section(
        &[
            (EYE - 0.013, 0.),
            (EYE, 0.016),
            (-0.111, 0.012),
            (-0.091, 0.014),
            (-0.087, 0.021),
            (-0.078, 0.021),
            (-0.074, 0.010),
            (-0.074, 0.),
        ],
        brass,
    );
    section(
        &[
            (0.078, 0.),
            (0.078, 0.011),
            (0.082, 0.020),
            (0.092, 0.021),
            (0.096, 0.015),
            (0.109, 0.015),
            (0.114, 0.018),
            (0.125, 0.014),
            (0.132, 0.),
        ],
        brass,
    );
    if hook {
        section(
            &[
                (0.104, 0.),
                (0.104, 0.014),
                (0.134, 0.021),
                (0.14, 0.022),
                (0.148, 0.015),
                (0.194, 0.018),
                (0.235, 0.011),
                (0.235, 0.),
            ],
            Vec3::new(0.12, 0.145, 0.18),
        );
        section(
            &[
                (0.20, 0.015),
                (0.204, 0.028),
                (0.222, 0.028),
                (0.225, 0.012),
            ],
            brass,
        );
        bevel(
            &mut mesh,
            &[
                [0., 0.218, 0.013, 0.009],
                [0., 0.248, 0.040, 0.012],
                [0., 0.281, 0.029, 0.012],
                [0., 0.328, 0.032, 0.009],
                [0., 0.383, 0.023, 0.006],
                [0., TIP, 0.001, 0.0007],
            ],
        );
        bevel(
            &mut mesh,
            &[
                [0.008, 0.177, 0.013, 0.012],
                [-0.027, 0.204, 0.017, 0.013],
                [-0.057, 0.233, 0.018, 0.011],
                [-0.100, 0.246, 0.014, 0.010],
                [-0.136, 0.231, 0.012, 0.009],
                [-0.155, 0.197, 0.010, 0.007],
                [-0.152, 0.166, 0.008, 0.006],
                [-0.127, 0.13, 0.001, 0.0007],
            ],
        );
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_pitch_and_interlocking_planes_even_as_the_swivels_turn() {
        assert!(Arc::between(Vec3::ZERO, Vec3::ZERO).is_none());
        for (offset, direction) in [
            (Vec3::new(-0.2, 0.27, 0.3), Vec3::new(0.6, -0.1, -0.3)),
            (Vec3::ZERO, Vec3::Y),
            (Vec3::Z, Vec3::new(0., -1., 0.22)),
        ] {
            for mm in [115, 260, 450, 603, 699, 705, 712] {
                let end = offset + direction.normalize() * (mm as f32 * 0.001);
                let arc = Arc::between(offset, end).unwrap();
                let pitch = PITCH.max(offset.distance(end) / (LINKS - 1) as f32);
                let mut previous = arc.pose(0);
                assert!(previous.translation.distance(offset) < 1e-5);
                for i in 1..LINKS {
                    let tf = arc.pose(i);
                    assert!(tf.rotation.is_normalized());
                    assert!(
                        (tf.translation.distance(previous.translation) - pitch).abs() < 1e-5,
                        "{direction:?} {mm} {i}: {} vs {pitch}",
                        tf.translation.distance(previous.translation)
                    );
                    let normal = tf.rotation * Vec3::Y;
                    let prior = previous.rotation * Vec3::Y;
                    assert!(normal.dot(prior).abs() < 1e-5);
                    previous = tf;
                }
                assert!(previous.translation.distance(end) < 1e-5);
            }
        }
    }

    #[test]
    fn hand_hardware_is_closed_at_the_tips_and_the_links_share_one_gauge() {
        for mesh in [hilt(false), hilt(true), link(), binding()] {
            assert!(
                mesh.normals
                    .iter()
                    .all(|n| Vec3::from_array(*n).is_normalized())
            );
            assert!(
                mesh.facets()
                    .all(|[a, b, c]| (b - a).cross(c - a).length_squared() > 1e-16)
            );
        }
        let radius = binding()
            .points
            .iter()
            .map(|p| p[0].hypot(p[2]))
            .fold(0., f32::max);
        assert!((radius - 0.0122).abs() < 1e-6);
        let chain = link();
        for p in chain.points {
            let radius = Vec2::new(p[0], p[2]).length();
            assert!(((radius - RADIUS).hypot(p[1]) - WIRE).abs() < 1e-6);
        }
        for (hook, height) in [(false, 0.132), (true, TIP)] {
            let grip = hilt(hook);
            assert_eq!(grip.points.iter().map(|p| p[1]).fold(0., f32::max), height);
            assert!(grip.points.iter().all(|p| p[1].abs() > 0.072));
        }
    }
}
