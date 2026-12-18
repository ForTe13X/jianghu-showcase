//! A matched pair of pleasure skiffs. The local origin is the keel, bow
//! toward -Z. The west boarding opening is on +X when the skiff is moored.
use super::{Batch, m};
use crate::{
    m76_atmosphere_wildlife::M82LanternBoatVis,
    world_render::{OverworldGroundSlab, RegionEntityScope},
};
use bevy::prelude::*;
use jianghu_world::{WorldRegionId, linan as lake};

#[derive(Default)]
struct Skiff {
    planks: Batch,
    hull: Batch,
    gunwale: Batch,
    brass: Batch,
    framing: Batch,
    awning: Batch,
    trim: Batch,
    header: Batch,
    paper: Batch,
}

fn quad(b: &mut Batch, mut p: [Vec3; 4], out: Vec3) {
    if (p[1] - p[0]).cross(p[2] - p[0]).dot(out) < 0. {
        p.reverse();
    }
    b.face(&p);
}

// Sweep a closed four-sided moulding. Section width follows the local hull.
fn rail(b: &mut Batch, a: Vec3, d: Vec3, width: f32, height: f32) {
    let tangent = (d - a).normalize();
    let across = tangent.cross(Vec3::Y).normalize() * width * 0.5;
    let vertical = tangent.cross(across).normalize() * height * 0.5;
    let offsets = [
        -across - vertical,
        across - vertical,
        across + vertical,
        -across + vertical,
    ];
    for i in 0..4 {
        let (l, r) = (offsets[i], offsets[(i + 1) % 4]);
        quad(b, [a + l, a + r, d + r, d + l], l + r);
    }
    quad(b, offsets.map(|p| a + p), -tangent);
    quad(b, offsets.map(|p| d + p), tangent);
}

fn hull(s: &mut Skiff, passenger: bool) {
    let y = m(lake::SKIFF_FLOOR);
    // The walking surface is flat throughout the canopy. Separate planks
    // sit on a continuous dark deck, with no openings through the hull.
    for pair in lake::HULL.windows(2) {
        let [(z0, w0, lip0), (z1, w1, lip1)] =
            [pair[0], pair[1]].map(|(a, b, c)| (m(a), m(b), m(c)));
        let deck = |u: f32, dy: f32, far: bool| {
            let (z, w) = if far { (z1, w1) } else { (z0, w0) };
            Vec3::new(u * w, y + dy, z)
        };
        quad(
            &mut s.hull,
            [
                deck(-1., -0.016, false),
                deck(1., -0.016, false),
                deck(1., -0.016, true),
                deck(-1., -0.016, true),
            ],
            Vec3::Y,
        );
        for i in 0..10 {
            let a = -1. + 0.20 * i as f32 + 0.002;
            let b = a + 0.196;
            s.planks.timber(Vec3::Z, 41 + i, 0.82, |plank| {
                quad(
                    plank,
                    [
                        deck(a, 0., false),
                        deck(b, 0., false),
                        deck(b, 0., true),
                        deck(a, 0., true),
                    ],
                    Vec3::Y,
                );
            });
        }
        quad(
            &mut s.hull,
            [
                Vec3::new(-0.54 * w0, 0., z0),
                Vec3::new(0.54 * w0, 0., z0),
                Vec3::new(0.54 * w1, 0., z1),
                Vec3::new(-0.54 * w1, 0., z1),
            ],
            Vec3::NEG_Y,
        );
        for sign in [-1., 1.] {
            let outside = Vec3::X * sign;
            let side = |r: f32, h: f32, far: bool| {
                let (z, w) = if far { (z1, w1) } else { (z0, w0) };
                Vec3::new(sign * w * r, h, z)
            };
            for [(a, b), (c, d)] in [
                [(0.54, 0.), (0.83, 0.21)],
                [(0.83, 0.21), (0.96, 0.38)],
                [(0.96, 0.38), (1., y)],
            ] {
                quad(
                    &mut s.hull,
                    [
                        side(a, b, false),
                        side(a, b, true),
                        side(c, d, true),
                        side(c, d, false),
                    ],
                    outside,
                );
            }
            rail(
                &mut s.gunwale,
                side(0.98, y - 0.072, false),
                side(0.98, y - 0.072, true),
                0.044,
                0.098,
            );
            rail(
                &mut s.brass,
                side(1., y - 0.045, false) + outside * 0.018,
                side(1., y - 0.045, true) + outside * 0.018,
                0.025,
                0.019,
            );
            if passenger && sign > 0. && z0 >= -m(lake::OPENING_HALF) && z1 <= m(lake::OPENING_HALF)
            {
                continue;
            }
            let from = side(1., lip0, false);
            let to = side(1., lip1, true);
            let p = [side(1., y, false), from, to, side(1., y, true)];
            quad(&mut s.gunwale, p, outside);
            quad(&mut s.hull, p.map(|q| q - outside * 0.031), -outside);
            rail(
                &mut s.framing,
                from - outside * 0.016,
                to - outside * 0.016,
                0.075,
                0.06,
            );
            rail(
                &mut s.brass,
                from - Vec3::Y * 0.051,
                to - Vec3::Y * 0.051,
                0.014,
                0.012,
            );
        }
    }
    for &(z, w, h) in [lake::HULL.first().unwrap(), lake::HULL.last().unwrap()] {
        let face = Vec3::Z * z.signum() as f32;
        let (z, w, h) = (m(z), m(w), m(h));
        let a = Vec3::new(-w, h, z);
        let b = Vec3::new(w, h, z);
        for [(a, r), (b, t)] in [
            [(0., 0.54), (0.21, 0.83)],
            [(0.21, 0.83), (0.38, 0.96)],
            [(0.38, 0.96), (y, 1.)],
            [(y, 1.), (h, 1.)],
        ] {
            quad(
                &mut s.gunwale,
                [
                    Vec3::new(-w * r, a, z),
                    Vec3::new(w * r, a, z),
                    Vec3::new(w * t, b, z),
                    Vec3::new(-w * t, b, z),
                ],
                face,
            );
        }
        quad(
            &mut s.hull,
            [a, b, Vec3::new(w, y, z), Vec3::new(-w, y, z)],
            -face,
        );
        rail(&mut s.framing, a, b, 0.085, 0.062);
        rail(&mut s.brass, a + face * 0.04, b + face * 0.04, 0.024, 0.020);
    }
}

fn canopy(s: &mut Skiff) {
    let y = m(lake::SKIFF_FLOOR);
    // Timber uprights, sockets, crossheads, and tied paper lanterns.
    for sign in [-1., 1.] {
        for end in [-1., 1.] {
            let p = Vec3::new(sign * 0.785, 0., end * 1.12);
            s.framing.post(
                p,
                &[
                    (y - 0.02, 0.065),
                    (y + 0.19, 0.065),
                    (y + 0.24, 0.045),
                    (2.67, 0.043),
                    (2.76, 0.078),
                    (2.803, 0.078),
                ],
            );
            for h in [y + 0.18, 2.65] {
                s.brass.post(p, &[(h, 0.068), (h + 0.018, 0.068)]);
            }
            let hook = Vec3::new(sign * 0.63, 0., end * 1.35);
            // The cutaway lifts the cloth and its crossbeams. Keep the
            // bracket, diagonal strut, eye and cord with the fixed posts.
            let outward = (hook - p).normalize();
            let cap = Vec3::Y * 2.750;
            rail(
                &mut s.framing,
                p + cap,
                hook + cap + outward * 0.045,
                0.055,
                0.050,
            );
            rail(
                &mut s.framing,
                p + Vec3::Y * 2.562,
                p.lerp(hook, 0.76) + cap,
                0.032,
                0.042,
            );
            s.brass.turn(
                hook,
                &[(2.700, 0.), (2.700, 0.012), (2.714, 0.020), (2.727, 0.020)],
                12,
            );
            s.framing.post(hook, &[(2.45, 0.006), (2.713, 0.006)]);
            s.brass.post(
                hook,
                &[
                    (2.365, 0.064),
                    (2.414, 0.058),
                    (2.445, 0.018),
                    (2.466, 0.016),
                ],
            );
            s.paper.turn(
                hook,
                &[
                    (2.042, 0.061),
                    (2.067, 0.087),
                    (2.093, 0.106),
                    (2.133, 0.120),
                    (2.210, 0.125),
                    (2.280, 0.120),
                    (2.322, 0.108),
                    (2.350, 0.088),
                    (2.374, 0.061),
                ],
                20,
            );
            s.gunwale.post(
                hook,
                &[
                    (1.85, 0.023),
                    (1.956, 0.013),
                    (2.009, 0.012),
                    (2.013, 0.059),
                    (2.052, 0.065),
                ],
            );
            for (h, r) in [
                (2.131, 0.122),
                (2.171, 0.125),
                (2.21, 0.127),
                (2.25, 0.125),
                (2.289, 0.120),
            ] {
                s.gunwale.turn(
                    hook,
                    &[
                        (h - 0.002, r - 0.004),
                        (h, r),
                        (h + 0.004, r),
                        (h + 0.006, r - 0.004),
                    ],
                    20,
                );
            }
        }
        rail(
            &mut s.header,
            Vec3::new(sign * 0.785, 2.80, -1.55),
            Vec3::new(sign * 0.785, 2.80, 1.55),
            0.11,
            0.115,
        );
        rail(
            &mut s.header,
            Vec3::new(-0.91, 2.835, sign * 1.35),
            Vec3::new(0.91, 2.835, sign * 1.35),
            0.09,
            0.095,
        );
        // Low slatted benches leave the middle clear to step aboard.
        for i in 0..3 {
            let z = sign * (1.22 + i as f32 * 0.116);
            rail(
                &mut s.planks,
                Vec3::new(-0.65, y + 0.366, z),
                Vec3::new(0.65, y + 0.366, z),
                0.11,
                0.056,
            );
        }
        for side in [-1., 1.] {
            rail(
                &mut s.framing,
                Vec3::new(side * 0.50, y + 0.17, sign * 1.17),
                Vec3::new(side * 0.50, y + 0.17, sign * 1.505),
                0.076,
                0.345,
            );
        }
    }

    // Twelve curved cloth panels. Side hems and high ribs define the profile
    // even at the ordinary play distance. Keep the underside visible.
    let top = |i: usize, z: f32| {
        let t = i as f32 / 6. - 1.;
        Vec3::new(t * 0.984, 2.815 + 0.385 * (1. - t * t) + 0.019 * z * z, z)
    };
    let stations = [-1.59, -1.41, -0.62, 0., 0.62, 1.41, 1.59];
    for i in 0..12 {
        for pair in stations.windows(2) {
            let [z0, z1] = [pair[0], pair[1]];
            let corners = [top(i, z0), top(i + 1, z0), top(i + 1, z1), top(i, z1)];
            quad(&mut s.awning, corners, Vec3::Y);
            quad(
                &mut s.awning,
                corners.map(|q| q - Vec3::Y * 0.012),
                Vec3::NEG_Y,
            );
            if i == 0 || i == 11 {
                let j = if i == 0 { 0 } else { 12 };
                let a = top(j, z0) - Vec3::Y * 0.052;
                let b = top(j, z1) - Vec3::Y * 0.052;
                rail(&mut s.awning, a, b, 0.049, 0.155);
                rail(
                    &mut s.trim,
                    a - Vec3::Y * 0.067,
                    b - Vec3::Y * 0.067,
                    0.054,
                    0.015,
                );
            }
        }
        for z in stations {
            let band = if z.abs() > 1.4 {
                &mut s.trim
            } else {
                &mut s.awning
            };
            rail(band, top(i, z), top(i + 1, z), 0.045, 0.054);
        }
    }
}

#[derive(Component)]
pub(crate) struct BoatRoof;

type PlayerCamera = (With<Camera3d>, With<IsDefaultUiCamera>);

// Only the west passenger skiff has a cutaway. Its arrival and departure
// can be followed at the normal camera pitch without relying on the nameplate.
pub(crate) fn reveal_passenger(
    sim: Res<crate::SimRes>,
    cameras: Query<&Transform, PlayerCamera>,
    mut roof: Query<&mut Visibility, With<BoatRoof>>,
) {
    let docked_or_aboard = sim.0.festivals.west_pier.engaged();
    let overhead = cameras.iter().any(|cam| cam.forward().y < -0.50);
    for mut panel in &mut roof {
        let target = if docked_or_aboard && overhead {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *panel != target {
            *panel = target;
        }
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    timber: &Handle<StandardMaterial>,
) {
    let mut paint = |col: [f32; 3], rough: f32, metal: f32, glow: f32| {
        let [r, g, b] = col;
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: rough,
            metallic: metal,
            emissive: LinearRgba::new(r * glow, g * glow * 0.64, b * glow * 0.42, 1.),
            ..default()
        })
    };
    let stain = paint([0.215, 0.114, 0.080], 0.68, 0., 0.);
    let red = paint([0.49, 0.135, 0.080], 0.48, 0., 0.);
    let brass = paint([0.80, 0.56, 0.24], 0.39, 0.58, 0.);
    let spar = paint([0.28, 0.128, 0.070], 0.54, 0., 0.);
    let canopy_mat = paint([0.105, 0.225, 0.269], 0.87, 0., 0.);
    let trim = paint([0.645, 0.411, 0.158], 0.65, 0.13, 0.);
    let paper = paint([0.94, 0.58, 0.26], 0.81, 0., 0.68);
    for sim_idx in 0..2usize {
        let mut skiff = Skiff::default();
        hull(&mut skiff, sim_idx == 0);
        canopy(&mut skiff);
        let at = if sim_idx == 0 {
            lake::passenger_skiff(0)
        } else {
            lake::skiff(0)
        };
        commands
            .spawn((
                OverworldGroundSlab,
                RegionEntityScope(WorldRegionId::LinanWestLake),
                M82LanternBoatVis { sim_idx },
                Transform::from_xyz(m(at.0), m(at.1 - lake::SKIFF_FLOOR), m(at.2)),
                Visibility::Inherited,
            ))
            .with_children(|p| {
                for (group, mat) in [
                    (skiff.hull, &stain),
                    (skiff.gunwale, &red),
                    (skiff.brass, &brass),
                    (skiff.framing, &spar),
                    (skiff.planks, timber),
                    (skiff.paper, &paper),
                ] {
                    p.spawn((
                        Mesh3d(meshes.add(group.mesh())),
                        MeshMaterial3d(mat.clone()),
                    ));
                }
                for (panel, mat) in [
                    (skiff.awning, &canopy_mat),
                    (skiff.trim, &trim),
                    (skiff.header, &spar),
                ] {
                    let mut e = p.spawn((
                        Mesh3d(meshes.add(panel.mesh())),
                        MeshMaterial3d(mat.clone()),
                    ));
                    if sim_idx == 0 {
                        e.insert(BoatRoof);
                    }
                }
                p.spawn((
                    PointLight {
                        color: Color::srgb(1., 0.65, 0.30),
                        intensity: 4_200.,
                        range: 4.5,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0., 2.42, 0.),
                ));
            });
    }
}

/// Positions are sampled from the same simulation as the decks. Measure
/// travel across 100 ms so a quantized step at the berth causes no splash.
pub(crate) fn update_wakes(
    water: &mut crate::textures::SongWaterParams,
    sim: &jianghu_sim::SimWorld,
) {
    use jianghu_sim::festivals::WestPier;
    let boats = &sim.festivals.lantern_boats;
    let direction = |i: usize| {
        let tf =
            crate::m76_atmosphere_wildlife::lake_skiff_transform(&boats[i], sim.tick as f32 / 60.);
        let pos = tf.transform_point(Vec3::Y * m(lake::SKIFF_FLOOR));
        let bow = tf.forward();
        Vec4::new(pos.x, pos.z, bow.x, bow.z)
    };
    let metres_per_second = |a: (i32, i32, i32), b: (i32, i32, i32)| {
        Vec2::new((b.0 - a.0) as f32, (b.2 - a.2) as f32).length() * 0.01
    };
    let passenger = match sim.festivals.west_pier {
        WestPier::Sailing { elapsed, .. } => metres_per_second(
            lake::passenger_skiff(lake::lap_progress(elapsed.saturating_sub(6))),
            lake::passenger_skiff(lake::lap_progress(elapsed)),
        ),
        _ => 0.,
    };
    let progress = boats[1].progress_bps;
    let cruise = metres_per_second(
        lake::skiff((progress + 9970) % 10000),
        lake::skiff(progress),
    );
    water.hull_a = direction(0);
    water.hull_b = direction(1);
    water.speed_mps = Vec4::new(passenger, cruise, 0., 1.);
}

#[derive(Component)]
pub(crate) struct BoardingArch {
    pub cut: u8,
}

// Project the height of the player onto the real span of the roof and
// plaque, along the isometric sightline. Keep the masonry, posts and
// lanterns visible while the overhead panels obstruct the view.
fn blocks_gate(gate: Vec3, feet: Vec3, ray: Vec3) -> bool {
    if ray.y < 0.50 || gate.xz().distance_squared(feet.xz()) > 64. {
        return false;
    }
    [0.3, 0.93, 1.55, 1.82].iter().any(|&h| {
        let dy = gate.y + 3.24 - feet.y - h;
        if dy < 0. {
            return false;
        }
        let panel = feet.xz() + ray.xz() * (dy / ray.y) - gate.xz();
        panel.x.abs() < 2.78 && panel.y.abs() < 1.05
    })
}

pub(crate) fn reveal_gate(
    sim: Res<crate::SimRes>,
    cameras: Query<(&Transform, &Projection), PlayerCamera>,
    mut gates: Query<(Entity, &Transform, &mut BoardingArch)>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut panels: Query<&mut Visibility>,
) {
    let p = &sim.0.player;
    let feet = Vec3::new(m(p.x_mm), m(p.elevation_mm), m(p.z_mm));
    for (e, tf, mut arch) in &mut gates {
        let hide = sim.0.active_region == WorldRegionId::LinanWestLake
            && cameras.iter().any(|(cam, projection)| {
                matches!(projection, Projection::Orthographic(_))
                    && blocks_gate(tf.translation, feet, *cam.back())
            });
        let state = if hide {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        let mut cut = 0u8;
        for id in children.iter_descendants(e) {
            let Ok(name) = names.get(id) else { continue };
            if matches!(name.as_str(), "pier_roof" | "pier_gilt_plaque")
                && let Ok(mut v) = panels.get_mut(id)
            {
                if *v != state {
                    *v = state;
                }
                cut = cut.saturating_add(u8::from(*v == Visibility::Hidden));
            }
        }
        arch.cut = cut;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linan_arch_opens_only_on_the_overhead_sightline() {
        let gate = Vec3::new(m(lake::PIER_X), m(lake::PIER.top), m(lake::PIER_GATE_Z));
        let sight = Vec3::new(0.69, 1., 0.69).normalize();
        assert!(blocks_gate(gate, gate - Vec3::Z * 2.34, sight));
        assert!(!blocks_gate(gate, gate - Vec3::Z * 4.25, sight));
        assert!(!blocks_gate(gate, gate + Vec3::Z * 1.72, sight));
        assert!(!blocks_gate(gate, gate - Vec3::Z * 2.34, Vec3::Z));
    }
    #[test]
    fn linan_wash_tracks_the_rendered_heading_and_decays_at_berth() {
        use jianghu_sim::festivals::WestPier;
        let mut world =
            jianghu_sim::SimWorld::new(42, 256, 24, &jianghu_core::ContentRegistry::default());
        let mut w = crate::textures::SongWaterParams::default();
        assert_eq!(w.speed_mps, Vec4::ZERO);
        for elapsed in [0, 360, 720] {
            world.festivals.west_pier = WestPier::Sailing {
                elapsed,
                return_requested: false,
            };
            world.festivals.lantern_boats[0].progress_bps = lake::lap_progress(elapsed);
            update_wakes(&mut w, &world);
            let (x, _, z) = lake::passenger_skiff(lake::lap_progress(elapsed));
            assert!(w.hull_a.xy().distance(Vec2::new(m(x), m(z))) < 0.001);
            assert!((w.hull_a.zw().length() - 1.).abs() < 1e-4);
            assert_eq!(w.speed_mps.x > 2.0, elapsed == 360);
            assert!(w.speed_mps.y > 0.);
        }
    }

    #[test]
    fn linan_four_lanterns_hang_from_permanent_brackets_with_the_roof_removed() {
        let mut s = Skiff::default();
        canopy(&mut s);
        // Intersect a vertical probe above each hanging cord with the
        // underside of a fixed beam, independently of the roof batches.
        for x in [-0.63, 0.63] {
            for z in [-1.35, 1.35] {
                let point = Vec2::new(x, z);
                let bearing = s.framing.facets().any(|[a, b, c]| {
                    if [a, b, c].iter().any(|p| (p.y - 2.725).abs() > 0.0005) {
                        return false;
                    }
                    let [a, b, c] = [a, b, c].map(|p| p.xz());
                    [(a, b), (b, c), (c, a)]
                        .iter()
                        .all(|(p, q)| (*q - *p).perp_dot(point - *p) >= -1e-7)
                });
                assert!(bearing, "no bracket above {x},{z}");
            }
        }
    }

    #[test]
    fn linan_skiffs_fit_the_validated_sweep_and_clear_the_gangway() {
        for passenger in [false, true] {
            let mut s = Skiff::default();
            hull(&mut s, passenger);
            canopy(&mut s);
            let lip = s.gunwale.points.iter().any(|&[x, y, z]| {
                x > 0.9 && z.abs() < m(lake::GANGWAY_HALF) && y > 0.665 && y < 1.
            });
            assert_eq!(lip, !passenger);
            let first_board_count = 40 * (lake::HULL.len() - 1);
            assert!(
                s.planks.points[..first_board_count]
                    .iter()
                    .all(|p| p[1] == m(lake::SKIFF_FLOOR))
            );
            assert!(
                s.planks.normals[..first_board_count]
                    .iter()
                    .all(|p| p[1] > 0.999)
            );
            for b in [
                s.planks, s.hull, s.gunwale, s.brass, s.framing, s.awning, s.trim, s.paper,
                s.header,
            ] {
                for &[x, y, z] in &b.points {
                    assert!(x.hypot(z) < 2.90 && y.is_finite());
                    if x > 0. && z.abs() <= m(lake::GANGWAY_HALF) && passenger {
                        assert!(
                            y <= m(lake::SKIFF_FLOOR) || y > 2.65,
                            "door obstruction {x} {y} {z}"
                        );
                    }
                }
                assert!(b.normals.iter().flatten().all(|n| n.is_finite()));
                let mesh = b.mesh();
                let Some(bevy::mesh::VertexAttributeValues::Float32x4(t)) =
                    mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
                else {
                    panic!("no tangents")
                };
                assert!(t.iter().flatten().all(|n| n.is_finite()));
            }
        }
    }
}
