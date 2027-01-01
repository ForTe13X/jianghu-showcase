//! Su's seven-string companion technique. The courtyard instrument and
//! the one he calls into his hands share their actual mesh and materials.
//! The trestle stays behind at the courtyard.
use super::{CompanionProp, ProceduralTextures};
use bevy::{gltf::GltfMaterialName, prelude::*};
use jianghu_sim::CompanionId;

const PARTS: [&str; 4] = ["GuqinLacquer", "SilkStrings", "JadeHui", "SilkTassel"];
pub(crate) const STRING_TOP: f32 = 0.8599;
pub(crate) const CONTACTS: [Vec3; 2] = [
    // Su's fitted left thumb and right middle fingertip at performance
    // flexion. The two stations share the same silk string.
    Vec3::new(0.079_691, 0.103_487, 0.050_012),
    Vec3::new(-0.077_141, 0.154_445, -0.007_958),
];

type Piece = (Mesh3d, MeshMaterial3d<StandardMaterial>);

fn pieces(scene: &WorldAsset) -> Option<[Piece; 4]> {
    let mut found: [Option<Piece>; 4] = std::array::from_fn(|_| None);
    let mut query = scene.world.try_query::<(
        &GltfMaterialName,
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
    )>()?;
    for (name, mesh, surface) in query.iter(&scene.world) {
        if let Some(k) = PARTS.iter().position(|&key| key == name.0)
            && found[k].replace((mesh.clone(), surface.clone())).is_some()
        {
            return None;
        }
    }
    let [a, b, c, d] = found;
    Some([a?, b?, c?, d?])
}

fn mount(hands: [Transform; 2], amount: f32) -> Option<Transform> {
    let [left, right] = [0, 1].map(|k| hands[k].transform_point(CONTACTS[k]));
    let x = (left - right).try_normalize()?;
    let z = x.cross(Vec3::Y).try_normalize()?;
    let axes = Mat3::from_cols(x, z.cross(x), z);
    // Play nearer the right bridge. Unfold around the string plane
    // so an offset GLB origin cannot lift the board through either hand.
    let centre = (left + right) * 0.5 + x * 0.115;
    let rotation = Quat::from_mat3(&axes).normalize();
    Some(Transform {
        translation: centre - (rotation * Vec3::Y) * (STRING_TOP * amount),
        rotation,
        scale: Vec3::splat(amount),
    })
}

type Instruments<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static CompanionProp,
        &'static ChildOf,
        Option<&'static Children>,
        &'static mut Transform,
        &'static mut Visibility,
    ),
>;

pub(crate) fn play(
    mut commands: Commands,
    tex: Option<Res<ProceduralTextures>>,
    scenes: Res<Assets<WorldAsset>>,
    actors: Query<&crate::actors::presence::Presence>,
    joints: Query<&Transform, Without<CompanionProp>>,
    mut props: Instruments,
) {
    for (prop, role, parent, children, mut pose, mut visible) in &mut props {
        let CompanionProp::Guqin(player) = *role else {
            continue;
        };
        if children.is_none()
            && let Some(loaded) = tex
                .as_deref()
                .and_then(|t| scenes.get(&t.glb_m89_guqin_zither_prop))
            && let Some(parts) = pieces(loaded)
        {
            for part in parts {
                commands.spawn((part, ChildOf(prop)));
            }
        }
        let fit = actors
            .get(player)
            .ok()
            .and_then(|actor| {
                actor.paired_hands(CompanionId::SuShusheng, parent.parent(), |id| {
                    joints.get(id).ok().copied()
                })
            })
            .and_then(|(hands, amount)| mount(hands, amount));
        if let Some(fit) = fit {
            *pose = fit;
            *visible = Visibility::Inherited;
        } else {
            *visible = Visibility::Hidden;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::gltf::gltf;

    fn bytes(path: &str) -> Vec<u8> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/models");
        std::fs::read(dir.join(path)).unwrap()
    }

    fn read(path: &str) -> gltf::Gltf {
        gltf::Gltf::from_slice(&bytes(path)).unwrap()
    }

    #[test]
    fn thumb_and_middle_finger_land_on_the_shipped_string() {
        let instrument = read("m89_companion_relics/m89_guqin_zither_prop.glb");
        let surface = |k| {
            instrument
                .meshes()
                .next()
                .unwrap()
                .primitives()
                .find(|p| p.material().name() == Some(PARTS[k]))
                .unwrap()
        };
        for k in 0..PARTS.len() {
            assert!(surface(k).indices().is_some());
        }
        let strings = surface(1);
        let points = strings
            .reader(|_| instrument.blob.as_deref())
            .read_positions()
            .unwrap();
        let mut ends = [f32::INFINITY, f32::NEG_INFINITY];
        for [x, y, z] in points {
            if z.abs() < 0.0001 && (y - STRING_TOP).abs() < 1e-5 {
                ends = [ends[0].min(x), ends[1].max(x)];
            }
        }
        assert!(ends[0] < -0.5 && ends[1] > 0.48);

        let su = read("m38_chars/song_scholar_su_27j_fit.glb");
        // The fitted mesh patches a sparse subset of the base character's
        // skin. Its external buffer addresses the complete source GLB,
        // including the header, while the fitted vertices are embedded.
        let source = bytes("m38_chars/song_scholar_su_27j.glb");
        let buffer = |b: gltf::Buffer<'_>| match b.source() {
            gltf::buffer::Source::Bin => su.blob.as_deref(),
            gltf::buffer::Source::Uri("song_scholar_su_27j.glb") => Some(source.as_slice()),
            _ => panic!("unexpected scholar buffer"),
        };
        let skin = su.skins().next().unwrap();
        let ibm: Vec<_> = skin
            .reader(buffer)
            .read_inverse_bind_matrices()
            .unwrap()
            .map(|m| Mat4::from_cols_array_2d(&m))
            .collect();
        let body = su
            .meshes()
            .find(|m| m.name().unwrap().ends_with("_BodyMesh"))
            .unwrap()
            .primitives()
            .next()
            .unwrap();
        let data = body.reader(buffer);
        let flex = [-0.23, 0.40];
        for (side, key) in ["L_Hand", "R_Hand"].into_iter().enumerate() {
            let i = [10250, 3298][side];
            let wrist = skin.joints().position(|j| j.name() == Some(key)).unwrap();
            let v = Vec3::from(data.read_positions().unwrap().nth(i).unwrap());
            let joints = data.read_joints(0).unwrap().into_u16().nth(i).unwrap();
            let weights = data.read_weights(0).unwrap().into_f32().nth(i).unwrap();
            assert_eq!(usize::from(joints[0]), wrist + [2, 1][side]);
            assert_eq!(weights, [1., 0., 0., 0.]);
            let point = ibm[wrist].transform_point3(v);
            let pivot = (ibm[wrist] * ibm[wrist + 1].inverse()).transform_point3(Vec3::ZERO);
            let finger = pivot + Quat::from_rotation_z(flex[side]) * (point - pivot);
            let mut tip = Vec3::ZERO;
            for (id, w) in joints.into_iter().zip(weights) {
                tip += if usize::from(id) == wrist + 1 {
                    finger * w
                } else {
                    point * w
                };
            }
            assert!(tip.distance(CONTACTS[side]) < 0.00001, "{key} {tip}");
        }
        // An oblique string with the left hand above the right exposes
        // accidental use of a world-horizontal prop or swapped handedness.
        let hands = [
            Transform::from_xyz(0.27, -0.05, 0.26),
            Transform::from_xyz(-0.21, -0.09, 0.32),
        ];
        let board = mount(hands, 1.).unwrap().compute_affine().inverse();
        for k in 0..2 {
            let local = board.transform_point3(hands[k].transform_point(CONTACTS[k]));
            assert!((ends[0]..ends[1]).contains(&local.x));
            assert!(local.z.abs() < 1e-6 && (local.y - STRING_TOP).abs() < 1e-6);
        }
    }
}
