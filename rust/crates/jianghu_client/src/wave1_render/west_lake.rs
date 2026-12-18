//! One set of local mesh batches per streamed region. All walking faces, curb
//! cuts and the outer edge of the balustrade are derived from the survey.
use super::*;
use jianghu_world::linan as lake;
mod landing;
pub(crate) mod skiff;

pub(super) fn m(mm: i32) -> f32 {
    mm as f32 / 1000.0
}

use crate::joinery::Batch;

fn place(fitting: lake::fittings::Fitting) -> Transform {
    let (x, z) = fitting.centre;
    Transform::from_xyz(m(x), m(fitting.base_mm), m(z))
        .with_rotation(Quat::from_rotation_y(m(fitting.yaw_mrad)))
        .with_scale(Vec3::splat(m(fitting.scale_permille)))
}

pub(super) fn fittings(commands: &mut Commands, tex: &ProceduralTextures) {
    use lake::fittings::{FITTINGS, Fixture::*, TRAY_CENTRE, TRAY_FLOOR, TRAY_HEIGHT};
    let region = WorldRegionId::LinanWestLake;
    for item in FITTINGS {
        let model = match item.fixture {
            Crates => &tex.prop_market_crates,
            NightStall => &tex.glb_m39_night_market_stall,
            Parasols => &tex.glb_m47_parasol_stand,
            Roaster => &tex.glb_m48_tea_roaster,
            Pavilion => &tex.glb_m54_rest_pavilion,
            TeaBooth => &tex.glb_m82_diancha_tea_contest_stall,
            JudgingTable => &tex.glb_m84_diancha_whisk_table,
            Pagoda => &tex.glb_m69_leifeng_pagoda,
            Lion => &tex.glb_m44_stone_lion,
            Lantern => &tex.glb_m44_archway_lantern,
            Incense => &tex.glb_m44_incense_brazier,
        };
        let mut root = commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(region),
            WorldAssetRoot(model.clone()),
            place(item),
        ));
        if item.fixture == TeaBooth {
            root.with_children(|parent| {
                parent.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.76, 0.36),
                        intensity: 20_000.0,
                        range: 15.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.45, 0.35),
                ));
            });
        }
    }
    commands.spawn((
        OverworldGroundSlab,
        RegionEntityScope(region),
        WorldAssetRoot(tex.glb_m39_diancha_tea.clone()),
        Transform::from_xyz(
            m(TRAY_CENTRE.0),
            m(TRAY_FLOOR + TRAY_HEIGHT),
            m(TRAY_CENTRE.1),
        )
        .with_scale(Vec3::splat(1.10)),
    ));
}

fn tea_service() -> ([Batch; 3], Vec3) {
    use lake::fittings::{TABLE_HALF, TRAY_CENTRE, TRAY_FLOOR, TRAY_HEIGHT};
    let mut parts = [Batch::default(), Batch::default(), Batch::default()];
    let [wood, lacquer, trim] = &mut parts;
    crate::joinery::tea_table(
        [wood, lacquer, trim],
        Vec3::Y * m(TRAY_HEIGHT),
        Vec2::new(m(TABLE_HALF.0), m(TABLE_HALF.1)),
    );
    (
        parts,
        Vec3::new(m(TRAY_CENTRE.0), m(TRAY_FLOOR), m(TRAY_CENTRE.1)),
    )
}

#[derive(Default)]
struct Span {
    paving: Batch,
    vault: Batch,
    limestone: Batch,
    lacquer: Batch,
    bronze: Batch,
}

fn span() -> Span {
    let mut s = Span::default();
    let half = m(lake::DECK_HALF);
    let rail = (m(lake::WALK_HALF) + half) * 0.5;
    let sample = |i| {
        let (z, y) = lake::section(i);
        let t = 2.0 * i as f32 / lake::SEGMENTS as f32 - 1.0;
        let y = m(y);
        (m(z - lake::Z), y - 0.69 - 1.01 * t * t, y)
    };
    for i in 0..lake::SEGMENTS {
        let (u, lo, a) = sample(i);
        let (v, hi, b) = sample(i + 1);
        let band = |mesh: &mut Batch, x, w, bottom: f32, top: f32| {
            mesh.course(
                x,
                w,
                (u, a + bottom, a + top),
                (v, b + bottom, b + top),
                false,
            );
        };
        band(&mut s.paving, 0., half * 2., -0.18, 0.);
        s.vault.course(
            0.,
            2. * half - 0.12,
            (u, lo, a - 0.18),
            (v, hi, b - 0.18),
            false,
        );
        for sign in [-1., 1.] {
            let x = sign * rail;
            // Individual voussoirs catch a grazing highlight on the arch ring.
            s.limestone.course(
                sign * (half - 0.044),
                0.154,
                (u + 0.008, lo - 0.028, lo + 0.31),
                (v - 0.008, hi - 0.028, hi + 0.31),
                true,
            );
            band(
                &mut s.limestone,
                sign * (half - 0.034),
                0.188,
                -0.185,
                -0.055,
            );
            band(
                &mut s.limestone,
                x,
                half - m(lake::WALK_HALF),
                -0.014,
                0.115,
            );
            band(&mut s.lacquer, x, 0.084, 0.208, 0.274);
            band(&mut s.lacquer, x, 0.116, 0.695, 0.787);
            band(&mut s.bronze, x, 0.119, 0.71, 0.723);
            for j in [0.25, 0.75] {
                let pos = Vec3::new(x, a + (b - a) * j, u + (v - u) * j);
                s.lacquer.post(
                    pos,
                    &[(0.238, 0.046), (0.33, 0.035), (0.64, 0.035), (0.72, 0.046)],
                );
            }
        }
    }
    for i in (0..=lake::SEGMENTS).step_by(2) {
        let (z, _, y) = sample(i);
        for sign in [-1., 1.] {
            let at = Vec3::new(sign * rail, y, z);
            s.limestone.post(
                at,
                &[
                    (0.04, 0.206),
                    (0.192, 0.206),
                    (0.24, 0.146),
                    (0.28, 0.12),
                    (0.775, 0.12),
                    (0.819, 0.164),
                    (0.864, 0.164),
                    (0.894, 0.10),
                    (0.963, 0.129),
                    (1.021, 0.092),
                    (1.069, 0.018),
                ],
            );
            s.bronze
                .post(at, &[(0.738, 0.123), (0.762, 0.13), (0.78, 0.127)]);
        }
    }

    s
}

pub(super) struct Finishes<'a> {
    pub grass: &'a Handle<StandardMaterial>,
    pub paving: &'a Handle<StandardMaterial>,
    pub limestone: &'a Handle<StandardMaterial>,
    pub stone: &'a Handle<StandardMaterial>,
    pub timber: &'a Handle<StandardMaterial>,
    pub silt: &'a Handle<StandardMaterial>,
}

// A broad, shadowless approximation of skylight reflected off water.
// It belongs to the site, never the camera or a named actor.
#[derive(Component)]
pub(crate) struct WaterFill;

pub(crate) fn update_water_fill(
    sim: Res<crate::SimRes>,
    sun: Query<&DirectionalLight, With<crate::world_render::SunLight>>,
    mut lights: Query<
        &mut DirectionalLight,
        (With<WaterFill>, Without<crate::world_render::SunLight>),
    >,
) {
    let amount = if sim.0.active_region == WorldRegionId::LinanWestLake
        && !sim.0.active_tomb.active_inside
    {
        sun.single()
            .map_or(0., |l| (l.illuminance * 0.132).min(4450.))
    } else {
        0.
    };
    for mut light in &mut lights {
        light.illuminance = amount;
    }
}

#[derive(Component)]
pub(crate) struct Gangway;

pub(crate) fn update_gangway(sim: Res<crate::SimRes>, mut q: Query<&mut Transform, With<Gangway>>) {
    let t = f32::from(sim.0.festivals.west_pier.folded_bps()) * 0.0001;
    // Fold against the pier about the inboard bearing as the skiff casts off.
    let rotation = landing::fold(t);
    for mut tf in &mut q {
        tf.rotation = rotation;
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    f: Finishes,
) {
    skiff::spawn(commands, meshes, materials, f.timber);
    commands.spawn((
        RegionEntityScope(WorldRegionId::LinanWestLake),
        WaterFill,
        DirectionalLight {
            color: Color::srgb(0.94, 0.98, 1.0),
            illuminance: 0.,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-0.67, 0.12, -1.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let mut spawn = |mesh: Mesh, material: &Handle<StandardMaterial>, at: Vec3| {
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(WorldRegionId::LinanWestLake),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(at),
        ));
    };
    let mut slab =
        |r: lake::Rect, top: i32, thickness: i32, tiling: f32, mat: &Handle<StandardMaterial>| {
            let at = Vec3::new(
                m(r.left + r.right) * 0.5,
                m(top) - m(thickness) * 0.5,
                m(r.north + r.south) * 0.5,
            );
            spawn(
                tiled_box_mesh(
                    m(r.right - r.left),
                    m(thickness),
                    m(r.south - r.north),
                    tiling,
                ),
                mat,
                at,
            );
        };
    for s in lake::BANKS.into_iter().chain(lake::LANDINGS) {
        let (tile, mat) = match s.surface {
            lake::Surface::Bank => (3.4, f.grass),
            lake::Surface::Causeway => (2., f.paving),
            lake::Surface::Pier => continue,
            lake::Surface::Terrace | lake::Surface::Forecourt => (2.2, f.stone),
            lake::Surface::Crossing => unreachable!("section mesh"),
        };
        slab(s.rect, s.top, s.thickness, tile, mat);
    }
    for r in lake::CURBS {
        slab(r, lake::CAUSEWAY.top + 180, 340, 2., f.limestone);
    }
    slab(lake::WATER, lake::BED_Y, 120, 10., f.silt);
    let lacquer = materials.add(StandardMaterial {
        base_color: Color::srgb(0.37, 0.103, 0.062),
        perceptual_roughness: 0.39,
        ..default()
    });
    let bronze = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.447, 0.21),
        metallic: 0.74,
        perceptual_roughness: 0.35,
        ..default()
    });
    let s = span();
    for (group, material) in [
        (s.paving, f.paving),
        (s.vault, f.stone),
        (s.limestone, f.limestone),
        (s.lacquer, &lacquer),
        (s.bronze, &bronze),
    ] {
        spawn(
            group.mesh(),
            material,
            Vec3::new(m(lake::X), 0., m(lake::Z)),
        );
    }

    let ([frame, surface, inlay], base) = tea_service();
    for (group, material) in [(frame, f.timber), (surface, &lacquer), (inlay, &bronze)] {
        spawn(group.mesh(), material, base);
    }

    let wet = materials.add(StandardMaterial {
        base_color: Color::srgb(0.255, 0.159, 0.115),
        perceptual_roughness: 0.39,
        ..materials.get(f.timber).cloned().unwrap_or_default()
    });
    let fixed = landing::platform();
    let level = lake::PIER;
    let pier = Vec3::new(
        m(lake::PIER_X),
        m(level.top),
        m((level.rect.north + level.rect.south) / 2),
    );
    for (group, material) in [
        (fixed.boards, f.timber),
        (fixed.wet, &wet),
        (fixed.metal, &bronze),
    ] {
        spawn(group.mesh(), material, pier);
    }

    let arm = landing::ramp();
    let (z0, y0) = lake::PLANK[3];
    for (group, material) in [
        (arm.boards, f.timber),
        (arm.wet, &wet),
        (arm.metal, &bronze),
    ] {
        commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(WorldRegionId::LinanWestLake),
            Gangway,
            Mesh3d(meshes.add(group.mesh())),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(m(lake::PIER_X), m(y0), m(z0)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_every_low_woody_edge_fits_the_walkers_exclusion_radius() {
        use bevy::mesh::VertexAttributeValues;
        use lake::grove::{BANK, Growth};
        for (species, growth) in [
            (TreeKind::Willow, Growth::Willow),
            (TreeKind::PeachBlossom, Growth::Peach),
            (TreeKind::Pine, Growth::Pine),
            (TreeKind::Maple, Growth::Maple),
        ] {
            let (trunk, _) = build_botanical_tree_meshes(species);
            let Some(VertexAttributeValues::Float32x3(vertices)) =
                trunk.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no trunk")
            };
            let indices = trunk.indices().unwrap().iter().collect::<Vec<_>>();
            for tree in BANK.iter().filter(|t| t.growth == growth) {
                let limit = m(tree.radius);
                let p = |i: usize| Vec3::from_array(vertices[i]) * m(tree.scale_permille);
                let mut count = 0;
                for tri in indices.chunks_exact(3) {
                    for i in 0..3 {
                        let (a, b) = (p(tri[i]), p(tri[(i + 1) % 3]));
                        if (0.0..=1.84).contains(&a.y) {
                            assert!(a.xz().length() <= limit, "{growth:?} at {a:?}");
                            count += 1;
                        }
                        for y in [0., 1.84] {
                            if (a.y - y) * (b.y - y) < 0. {
                                let pt = a.lerp(b, (y - a.y) / (b.y - a.y));
                                assert!(pt.xz().length() <= limit, "{growth:?} at {pt:?}");
                            }
                        }
                    }
                }
                assert!(count > 0);
            }
        }
    }

    #[test]
    fn linan_prop_transforms_and_tea_service_match_the_survey() {
        use lake::fittings::{FITTINGS, TABLE_HALF, TRAY_CENTRE, TRAY_FLOOR, TRAY_HEIGHT};
        for f in FITTINGS {
            let t = place(f);
            let (x, z) = f.centre;
            let at = lake::support(x, z).unwrap();
            assert_eq!(t.translation, Vec3::new(m(x), m(at.y_mm), m(z)));
            assert!(t.rotation.is_normalized() && t.scale.min_element() > 0.);
        }
        let (table, base) = tea_service();
        assert_eq!(
            base,
            Vec3::new(m(TRAY_CENTRE.0), m(TRAY_FLOOR), m(TRAY_CENTRE.1))
        );
        let h = m(TRAY_HEIGHT);
        let mut floor = 0;
        let mut top = 0;
        for [x, y, z] in table.iter().flat_map(|part| &part.points) {
            assert!(x.abs() <= m(TABLE_HALF.0) + 1e-5 && z.abs() <= m(TABLE_HALF.1) + 1e-5);
            assert!(*y >= 0.0 && *y <= h + 1e-6);
            floor += usize::from(y.abs() < 1e-6);
            top += usize::from((y - h).abs() < 1e-6);
        }
        assert!(floor >= 4 && top >= 4);
    }

    #[test]
    fn linan_mesh_matches_support_between_knots_and_has_finite_tangents() {
        let s = span();
        for (i, faces) in s.paving.points.chunks_exact(16).enumerate() {
            let z0 = lake::section(i as i32).0;
            assert_eq!(faces[0][0], -m(lake::DECK_HALF));
            assert_eq!(faces[2][0], m(lake::DECK_HALF));
            assert!(s.paving.normals[16 * i][1] > 0.94);
            for j in 0..=10 {
                let z = z0 + j * lake::RUN / 10;
                let y = faces[0][1] + (faces[1][1] - faces[0][1]) * j as f32 * 0.1;
                assert!((y - m(lake::support(lake::X, z).unwrap().y_mm)).abs() < 0.00101);
            }
        }
        assert_eq!(s.paving.points.len(), lake::SEGMENTS as usize * 16);
        for group in [s.paving, s.vault, s.limestone, s.lacquer, s.bronze] {
            assert!(group.normals.iter().flatten().all(|x| x.is_finite()));
            let mesh = group.mesh();
            let Some(bevy::mesh::VertexAttributeValues::Float32x4(tangents)) =
                mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
            else {
                panic!("missing tangents")
            };
            assert!(tangents.iter().flatten().all(|v| v.is_finite()));
        }
    }
}
