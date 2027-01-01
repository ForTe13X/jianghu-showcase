use super::*;
use bevy::{
    app::TaskPoolPlugin,
    gltf::{Gltf, GltfLoaderSettings, GltfMesh, GltfNode, GltfPlugin, GltfSkin},
    mesh::{Indices, MeshPlugin},
    world_serialization::WorldSerializationPlugin,
};

#[test]
fn rear_triangle_wins_in_either_winding_and_outside_points_are_unbound() {
    let plane = |z| {
        [
            Vec3::new(-1., 0., z),
            Vec3::new(1., 0., z),
            Vec3::new(0., 1., z),
        ]
    };
    let vertices = [plane(0.11), plane(-0.06)].concat();
    for indices in [[0, 1, 2, 3, 4, 5], [5, 4, 3, 2, 1, 0]] {
        let (tri, mix) = cast(Vec2::new(-0.25, 0.25), &vertices, &indices).unwrap();
        let [a, b, c] = tri.map(|i| vertices[i]);
        let p = a * mix.x + b * mix.y + c * mix.z;
        assert!(p.distance(Vec3::new(-0.25, 0.25, -0.06)) < 1e-6);
        assert!(cast(Vec2::splat(2.), &vertices, &indices).is_none());
    }
    assert!(cast(Vec2::ZERO, &vertices, &[0, 0, 1]).is_none());
}

#[test]
fn no_binding_with_missing_indices_or_uncalibrated_weights() {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, default());
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[-1., 0., -0.1], [1., 0., -0.1], [0., 1., -0.1]],
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(vec![[0; 4]; 3]),
    );
    let usable = |m: &Mesh| bind(m, &[Entity::PLACEHOLDER], &[Mat4::IDENTITY], 0).is_some();
    mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, vec![[1., 0., 0., 0.]; 3]);
    assert!(!usable(&mesh));
    mesh.insert_indices(Indices::U32(vec![0, 1, 2]));
    assert!(usable(&mesh));
    mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, vec![[0.5, 0., 0., 0.]; 3]);
    assert!(!usable(&mesh));
}

fn sample(mut pose: CoatPose, meshes: Res<Assets<Mesh>>) -> Option<Yoke> {
    pose.sample(&meshes, Vec3::ZERO)
}

/// Read the shipped coat through Bevy and pose its real skin at rest.
/// This catches export changes to joint order, inverse binds and topology.
#[test]
fn shipped_stitches_follow_the_sleeve_and_reject_ambiguous_or_lost_bindings() {
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin {
            file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets").into(),
            ..default()
        },
        WorldSerializationPlugin,
        MeshPlugin,
        GltfPlugin::default(),
    ))
    .init_asset::<Image>();
    app.finish();
    app.cleanup();
    let server = app.world().resource::<AssetServer>().clone();
    let model: Handle<Gltf> = server
        .load_builder()
        .with_settings(|s: &mut GltfLoaderSettings| {
            s.load_animations = false;
            s.load_materials = bevy::asset::RenderAssetUsages::empty();
        })
        .load("models/m38_chars/song_hero_xingzhe_27j_fit.glb");
    let start = std::time::Instant::now();
    while !server.is_loaded_with_dependencies(model.id()) {
        assert!(
            !server.load_state(model.id()).is_failed() && start.elapsed().as_secs() < 30,
            "coat did not load {:?}",
            server.get_load_states(model.id())
        );
        app.update();
        std::thread::yield_now();
    }
    let world = app.world_mut();
    let gltf = world.resource::<Assets<Gltf>>().get(&model).unwrap();
    let nodes = world.resource::<Assets<GltfNode>>();
    let coat = gltf
        .nodes
        .iter()
        .filter_map(|n| nodes.get(n))
        .find(|n| n.name.ends_with("_27j_OuterGarment"))
        .unwrap();
    let mesh = world
        .resource::<Assets<GltfMesh>>()
        .get(coat.mesh.as_ref().unwrap())
        .unwrap()
        .primitives[0]
        .mesh
        .clone();
    let skin = world
        .resource::<Assets<GltfSkin>>()
        .get(coat.skin.as_ref().unwrap())
        .unwrap();
    let inverse_bindposes = skin.inverse_bind_matrices.clone();
    let inverse = world
        .resource::<Assets<SkinnedMeshInverseBindposes>>()
        .get(&inverse_bindposes)
        .unwrap();
    let bones: Vec<_> = skin
        .joints
        .iter()
        .zip(inverse.iter())
        .map(|(n, inv)| {
            let name = &nodes.get(n).unwrap().name;
            (super::super::map_hero_bone_joint_name(name), inv.inverse())
        })
        .collect();
    assert_eq!(bones.len(), 27);
    let mut joints = Vec::new();
    let mut sleeve = None;
    for (name, transform) in bones {
        let mut joint = world.spawn(GlobalTransform::from(transform));
        if let Some(name) = name {
            joint.insert(HeroBoneJoint::new(name, Vec3::ZERO, Quat::IDENTITY));
            if name == "upper_arm_l" {
                sleeve = Some((joint.id(), transform));
            }
        }
        joints.push(joint.id());
    }
    let skin = SkinnedMesh {
        joints,
        inverse_bindposes,
    };
    world.spawn((FittedCoat, Mesh3d(mesh.clone()), skin.clone()));
    let rest = world
        .run_system_cached(sample)
        .unwrap()
        .expect("all seven stitches must bind");
    let chest = rest.rotation.inverse();
    for (i, p) in rest.seam.iter().enumerate() {
        let q = chest * (*p - rest.chest);
        let t = i as f32 / 3. - 1.;
        assert!((q.x - 0.165 * t).abs() < 0.0002);
        assert!((q.y - (0.320 - 0.030 * t * t)).abs() < 0.0002);
        assert!((-0.09..-0.05).contains(&q.z));
    }
    let (id, xf) = sleeve.unwrap();
    world.entity_mut(id).insert(GlobalTransform::from(
        Mat4::from_translation(Vec3::Z * 0.10) * xf,
    ));
    let moved = world.run_system_cached(sample).unwrap().unwrap();
    assert!(rest.seam[6].distance(moved.seam[6]) > 0.001);
    assert!(rest.seam[0].distance(moved.seam[0]) < 1e-5);

    let duplicate = world.spawn((FittedCoat, Mesh3d(mesh), skin)).id();
    assert!(world.run_system_cached(sample).unwrap().is_none());
    world.despawn(duplicate);
    assert!(world.run_system_cached(sample).unwrap().is_some());
    world.despawn(id);
    assert!(world.run_system_cached(sample).unwrap().is_none());
}
