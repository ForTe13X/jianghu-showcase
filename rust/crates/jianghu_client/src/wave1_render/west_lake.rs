//! One set of local mesh batches per streamed region. All walking faces, curb
//! cuts and the outer edge of the balustrade are derived from the survey.
use super::*;
use jianghu_world::linan as lake;
mod landing;
mod masonry;
mod rail;
pub(crate) mod skiff;
#[cfg(test)]
mod survey;
mod wetland;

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
    let rail = m(lake::RAIL_CENTRE);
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
        masonry::crown(&mut s.paving, i, (u, a), (v, b));
        s.limestone
            .open_course(0., half * 2., (u, a - 0.18, a), (v, b - 0.18, b), false);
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
            rail::handrail(&mut s.lacquer, &mut s.bronze, x, (u, a), (v, b));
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
            rail::pier(&mut s.limestone, &mut s.bronze, at);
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
    pub paper: &'a Handle<Image>,
    pub cloth: &'a crate::textures::PbrTriple,
    pub silt: &'a Handle<StandardMaterial>,
}

// The view copy is only useful here. Do not turn on extra passes in
// town or overwrite a preset that already owns this component.
#[derive(Component)]
pub(crate) struct LakeOptics;

fn view(commands: &mut Commands, camera: Entity, visible: bool, existing: bool, ours: bool) {
    use bevy::pbr::{ScreenSpaceTransmission, ScreenSpaceTransmissionQuality};
    if visible && !existing {
        commands.entity(camera).insert((
            LakeOptics,
            ScreenSpaceTransmission {
                steps: 1,
                quality: ScreenSpaceTransmissionQuality::Low,
            },
        ));
    } else if !visible && ours {
        commands
            .entity(camera)
            .remove::<(LakeOptics, ScreenSpaceTransmission)>();
    }
}

// A broad, shadowless approximation of skylight reflected off water.
// It belongs to the site, never the camera or a named actor.
#[derive(Component)]
pub(crate) struct WaterFill;

pub(crate) fn update_water_fill(
    mut commands: Commands,
    camera: Query<
        (
            Entity,
            Has<bevy::pbr::ScreenSpaceTransmission>,
            Has<LakeOptics>,
        ),
        crate::PlayCamera,
    >,
    sim: Res<crate::SimRes>,
    sun: Query<&DirectionalLight, With<crate::world_render::SunLight>>,
    mut lights: Query<
        &mut DirectionalLight,
        (With<WaterFill>, Without<crate::world_render::SunLight>),
    >,
) {
    let visible =
        sim.0.active_region == WorldRegionId::LinanWestLake && !sim.0.active_tomb.active_inside;
    for (id, existing, ours) in &camera {
        view(&mut commands, id, visible, existing, ours);
    }
    let amount = if visible {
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
    let pier_planks = materials.add(planed_timber(materials.get(f.timber), false));
    let deck_planks = materials.add(planed_timber(materials.get(f.timber), true));
    skiff::spawn(commands, meshes, materials, &deck_planks, f.paper, f.cloth);
    commands.spawn((
        RegionEntityScope(WorldRegionId::LinanWestLake),
        WaterFill,
        DirectionalLight {
            color: Color::srgb(0.94, 0.98, 1.0),
            illuminance: 0.,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-0.67, 0.36, -1.0).looking_at(Vec3::ZERO, Vec3::Y),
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
        slab(masonry::interior(s), s.top, s.thickness, tile, mat);
    }
    slab(lake::WATER, lake::BED_Y, 120, 10., f.silt);
    let (sills, footings) = masonry::landings();
    let plinth = materials.add(StandardMaterial {
        base_color: Color::srgb(0.350, 0.405, 0.380),
        perceptual_roughness: 0.60,
        ..materials.get(f.stone).cloned().unwrap_or_default()
    });
    let centre = Vec3::new(m(lake::X), 0., m(lake::Z));
    spawn(sills.mesh(), f.limestone, centre);
    spawn(footings.mesh(), &plinth, centre);
    let lotus = materials.add(StandardMaterial {
        double_sided: true,
        cull_mode: None,
        perceptual_roughness: 0.57,
        ..materials.get(f.grass).cloned().unwrap_or_default()
    });
    spawn(wetland::lotus(), &lotus, centre);
    let lacquer = materials.add(StandardMaterial {
        base_color: Color::srgb(0.37, 0.103, 0.062),
        perceptual_roughness: 0.39,
        ..materials.get(f.timber).cloned().unwrap_or_default()
    });
    let bronze = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.447, 0.21),
        metallic: 0.74,
        perceptual_roughness: 0.35,
        ..materials.get(f.stone).cloned().unwrap_or_default()
    });
    let s = span();
    for (group, material) in [
        (s.paving, f.limestone),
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

    let wet = materials.add(damp_timber(materials.get(f.timber)));
    let fixed = landing::platform();
    let level = lake::PIER;
    let pier = Vec3::new(
        m(lake::PIER_X),
        m(level.top),
        m((level.rect.north + level.rect.south) / 2),
    );
    for (group, material) in [
        (fixed.boards, &pier_planks),
        (fixed.wet, &wet),
        (fixed.metal, &bronze),
    ] {
        spawn(group.mesh(), material, pier);
    }

    let arm = landing::ramp();
    let (z0, y0) = lake::PLANK[3];
    for (group, material) in [
        (arm.boards, &deck_planks),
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

// Wear smooths the contact boards. Retain the long grain and
// occlusion from the scan. The physical reveals and caulking take
// the light here. The rough siding normal belongs on the framing.
fn planed_timber(timber: Option<&StandardMaterial>, aboard: bool) -> StandardMaterial {
    let tone = if aboard {
        Color::srgb(0.55, 0.414, 0.298)
    } else {
        Color::srgb(0.476, 0.331, 0.25)
    };
    StandardMaterial {
        base_color: tone,
        perceptual_roughness: if aboard { 0.71 } else { 0.81 },
        reflectance: 0.32,
        normal_map_texture: None,
        ..timber.cloned().unwrap_or_default()
    }
}

// Moisture deepens the wood along the end grain. Keep the fibre
// structure and the roughness map. Use a broader lobe on the sill so
// that the bronze hinge can still be picked out as the boards pivot.
fn damp_timber(timber: Option<&StandardMaterial>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.255, 0.159, 0.115),
        perceptual_roughness: 0.57,
        reflectance: 0.32,
        ..timber.cloned().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_wet_timber_retains_the_grain_and_the_non_metal_return() {
        let mut materials = Assets::<Image>::default();
        let grain = materials.add(Image::default());
        let wood = StandardMaterial {
            perceptual_roughness: 0.78,
            normal_map_texture: Some(grain),
            ..default()
        };
        let wet = damp_timber(Some(&wood));
        let grain = materials.add(Image::default());
        let source = StandardMaterial {
            base_color_texture: Some(grain.clone()),
            occlusion_texture: Some(grain),
            ..wood.clone()
        };
        let pier = planed_timber(Some(&source), false);
        let deck = planed_timber(Some(&source), true);
        assert!(deck.perceptual_roughness < pier.perceptual_roughness);
        assert!(deck.perceptual_roughness > wet.perceptual_roughness);
        for board in [pier, deck] {
            assert!(board.normal_map_texture.is_none());
            assert_eq!(board.base_color_texture, source.base_color_texture);
            assert_eq!(board.occlusion_texture, source.occlusion_texture);
        }
        assert_eq!(wet.normal_map_texture, wood.normal_map_texture);
        assert_eq!(wet.metallic, 0.);
        assert!(
            wet.perceptual_roughness > 0.5 && wet.perceptual_roughness < wood.perceptual_roughness
        );
        assert!(wet.reflectance < wood.reflectance);
        assert_eq!(damp_timber(None).reflectance, wet.reflectance);
    }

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
    fn linan_water_reads_one_copy_on_site_and_keeps_external_camera_settings() {
        use bevy::pbr::{
            ScreenSpaceTransmission as Transmission, ScreenSpaceTransmissionQuality as Quality,
        };
        let mut world = World::default();
        let lens = world.spawn_empty().id();
        let preset = world
            .spawn(Transmission {
                steps: 2,
                quality: Quality::Low,
            })
            .id();
        for visible in [false, true, true, false, false, true, false] {
            for id in [lens, preset] {
                let existing = world.get::<Transmission>(id).is_some();
                let ours = world.get::<LakeOptics>(id).is_some();
                view(&mut world.commands(), id, visible, existing, ours);
            }
            world.flush();
            assert_eq!(
                world.get::<Transmission>(lens).map(|s| s.steps),
                visible.then_some(1)
            );
            assert_eq!(world.get::<LakeOptics>(lens).is_some(), visible);
            assert_eq!(world.get::<Transmission>(preset).unwrap().steps, 2);
            assert!(world.get::<LakeOptics>(preset).is_none());
        }
    }

    // Intersect actual drawn triangles. A ribbon or top layer
    // floating above the surveyed walk can pass a vertex-count test.
    fn height(batch: &Batch, x: f32, z: f32) -> Option<f32> {
        let pt = Vec2::new(x, z);
        batch
            .facets()
            .filter_map(|[a, b, c]| {
                let u = b - a;
                let v = c - a;
                if u.cross(v).y <= 1e-7 {
                    return None;
                }
                let area = u.xz().perp_dot(v.xz());
                let d = pt - a.xz();
                let s = d.perp_dot(v.xz()) / area;
                let t = u.xz().perp_dot(d) / area;
                (s >= -0.0002 && t >= -0.0002 && s + t <= 1.0002).then_some(a.y + s * u.y + t * v.y)
            })
            .reduce(f32::max)
    }

    #[test]
    fn linan_ashlar_joins_the_street_and_does_not_close_the_landing() {
        let (apron, pier) = masonry::landings();
        let width = m(lake::WALK_HALF);
        for end in [lake::FORECOURT, lake::CAUSEWAY] {
            let r = masonry::interior(end);
            let (a, b) = if end == lake::FORECOURT {
                (r.south, end.rect.south)
            } else {
                (end.rect.north, r.north)
            };
            assert_eq!(b - a, 520);
            for x in [-width, 0., width, -13.7] {
                if x < m(r.left - lake::X) {
                    continue;
                }
                for z in [a, a + 10, (a + b) / 2, b - 10, b] {
                    let world = lake::support(lake::X + (x * 1000.).round() as i32, z).unwrap();
                    let y = height(&apron, x, m(z - lake::Z)).expect("open seam at sill");
                    assert!((y - m(world.y_mm)).abs() < 0.0001);
                }
            }
        }
        for group in [pier, apron] {
            assert!(group.normals.iter().flatten().all(|n| n.is_finite()));
            let mesh = group.mesh();
            let Some(bevy::mesh::VertexAttributeValues::Float32x4(t)) =
                mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
            else {
                panic!("tangents")
            };
            assert!(t.iter().flatten().all(|n| n.is_finite()));
        }
    }

    #[test]
    fn linan_mesh_matches_support_between_knots_and_has_finite_tangents() {
        let s = span();
        assert!(s.paving.normals.iter().all(|n| n[1] > 0.94));
        let limit = m(lake::DECK_HALF);
        let mut area = 0.;
        for [a, b, c] in s.paving.facets() {
            for p in [a, b, c] {
                assert!(p.x.abs() <= limit + 0.00001);
                assert!(p.z >= m(lake::ARCH_NORTH - lake::Z) - 0.00001);
                assert!(p.z <= m(lake::ARCH_SOUTH - lake::Z) + 0.00001);
            }
            area += 0.5 * (b - a).cross(c - a).y;
        }
        let plan = 2. * limit * m(lake::ARCH_SOUTH - lake::ARCH_NORTH);
        assert!(
            (area - plan).abs() < 0.004,
            "uncovered area {}",
            plan - area
        );
        for i in 0..lake::SEGMENTS {
            let z0 = lake::section(i).0;
            for j in 0..=10 {
                let z = z0 + j * lake::RUN / 10;
                let target = m(lake::support(lake::X, z).unwrap().y_mm);
                for x in [-limit, -1.913, 0., 0.68, 1.175, limit] {
                    let y = height(&s.paving, x, m(z - lake::Z)).expect("missing flag");
                    assert!((y - target).abs() < 0.00101, "{x} {z} {y} {target}");
                }
            }
        }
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
