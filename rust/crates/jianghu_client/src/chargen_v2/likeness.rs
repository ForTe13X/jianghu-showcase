//! Bind the existing nine facial joints to the eight resident traits.
//! Expressions stay on the four glTF morphs. The bind is head-local so
//! neither skeleton motion nor the actor's stature can magnify a correction.
use super::{LiveSong72JRigSpawned, ResidentDnaComponent};
use bevy::{prelude::*, render::render_resource::TextureFormat};
use jianghu_core::ResidentDNA;
use std::collections::HashMap;

mod brush;
use brush::{Brush, Finish, SIDE};

const JOINTS: [&str; 9] = [
    "Jaw",
    "EyeL",
    "EyeR",
    "EyelidL",
    "EyelidR",
    "BrowInnerL",
    "BrowInnerR",
    "BrowOuterL",
    "BrowOuterR",
];
const SKIN: &str = "SongCitizen72JBaseMesh.SongSkinPBR";
const HAIR: &str = "SongCitizen72JBaseMesh.SongHairCoiffurePBR";

#[derive(Default, Component)]
pub(crate) struct Face {
    joints: [Option<Entity>; 9],
    rest: [Option<Transform>; 9],
    features: Option<[i8; 8]>,
    skin: Option<Surface>,
    hair: Option<Surface>,
}

impl Face {
    // Reuse the one visit that already binds limbs and fingers.
    pub(super) fn bind(&mut self, id: Entity, name: &str) {
        match name {
            SKIN => self.skin = Some(Surface::new(id)),
            HAIR => self.hair = Some(Surface::new(id)),
            _ => {
                if let Some(i) = JOINTS.iter().position(|n| *n == name) {
                    self.joints[i] = Some(id);
                }
            }
        }
    }

    fn pose(&mut self, features: [i8; 8], local: &mut Query<&mut Transform>) {
        if self.features == Some(features) {
            return;
        }
        let mut ready = true;
        for (i, entity) in self.joints.iter().enumerate() {
            let Some(id) = entity else { continue };
            let Ok(mut joint) = local.get_mut(*id) else {
                ready = false;
                continue;
            };
            let neutral = *self.rest[i].get_or_insert(*joint);
            let pose = shape(i, neutral, features);
            if *joint != pose {
                *joint = pose;
            }
        }
        if ready {
            self.features = Some(features);
        }
    }
}

fn shape(index: usize, mut bind: Transform, features: [i8; 8]) -> Transform {
    let [jaw, nose, brow, eye, cheek, lip, length, chin] =
        features.map(|v| f32::from(v.max(-127)) / 127.);
    if index == 0 {
        // Turn around the lip line, 60 mm forward of the authored hinge.
        let angle = 0.111 * lip - 0.149 * chin;
        let (s, c) = angle.sin_cos();
        bind.scale *= Vec3::new(1. + 0.264 * jaw, 1. + 0.060 * length, 1. + 0.030 * chin);
        bind.rotation = Quat::from_rotation_x(angle) * bind.rotation;
        bind.translation += Vec3::new(
            0.,
            0.060 * s - 0.0087 * length,
            0.060 * (1. - c) + 0.005 * lip - 0.0004 * chin,
        );
    } else {
        // Paired sockets and lids turn together. Brow relief falls away
        // towards the temples. These pivots are siblings under Head.
        let side = if index % 2 == 1 { 1. } else { -1. };
        let socket = index <= 4;
        let outer = index >= 7;
        let pivot = bind.translation;
        let reach = if socket {
            0.0016
        } else if outer {
            0.
        } else {
            0.0049
        };
        let ridge = if socket { 0.0006 } else { 0.0085 };
        let arch = if socket || outer { 0.0055 } else { 0. };
        let depth = if socket { 0.26 * nose } else { 0.09 * brow };
        bind.scale *= Vec3::new(1. + 0.137 * cheek, 1. + 0.063 * length, 1. + depth);
        bind.rotation = Quat::from_rotation_z(0.098 * eye * side) * bind.rotation;
        bind.translation += Vec3::new(
            pivot.x * 0.137 * cheek,
            (pivot.y - 0.055) * 0.063 * length + (pivot.x * side - 0.032) * 0.098 * eye,
            nose * reach + ridge * brow + arch * cheek,
        );
    }
    bind
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Pigment {
    Skin { tone: u8, finish: Finish },
    Hair(u8),
}

impl Pigment {
    fn skin(dna: &ResidentDNA) -> Self {
        Self::Skin {
            tone: dna.skin_tone_idx.min(31),
            finish: Finish::new(dna.wrinkle_depth_u8, dna.facial_hair_id),
        }
    }
    fn hair(dna: &ResidentDNA) -> Self {
        Self::Hair(dna.hair_grey_u8 >> 3)
    }
    fn tint(self) -> [f32; 3] {
        match self {
            Self::Skin { tone, .. } => {
                let value = 1.05 - 0.046 * f32::from(tone >> 2);
                let warmth = (f32::from(tone % 4) - 1.5) * 0.025;
                [
                    value * (1. + warmth),
                    value * (0.97 - 0.24 * warmth),
                    value * (0.96 - warmth),
                ]
            }
            Self::Hair(bin) => {
                let silver = (f32::from(bin) / 31.).powi(2);
                [1. + 29. * silver, 1. + 35. * silver, 1. + 33. * silver]
            }
        }
    }
}

struct Surface {
    entity: Entity,
    original: Option<Handle<StandardMaterial>>,
    applied: Option<Pigment>,
}

impl Surface {
    fn new(entity: Entity) -> Self {
        Self {
            entity,
            original: None,
            applied: None,
        }
    }
}

// At most four levels of weathering and five trims per original face
// sheet. All tones share these images, the normal map and the ORM.
#[derive(Default)]
pub(crate) struct Palette {
    brush: Option<Brush>,
    textures: HashMap<(AssetId<Image>, Finish), Handle<Image>>,
    surfaces: HashMap<(AssetId<StandardMaterial>, Pigment), Handle<StandardMaterial>>,
}

impl Palette {
    fn material(
        &mut self,
        base: &Handle<StandardMaterial>,
        pigment: Pigment,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> Option<Handle<StandardMaterial>> {
        let key = (base.id(), pigment);
        if let Some(cached) = self.surfaces.get(&key) {
            return Some(cached.clone());
        }
        let mut styled = materials.get(base)?.clone();
        let [r, g, b] = pigment.tint();
        let mut c = styled.base_color.to_linear();
        c.red *= r;
        c.green *= g;
        c.blue *= b;
        styled.base_color = c.into();
        if let Pigment::Skin { finish, .. } = pigment
            && finish != Finish::default()
            && let Some(handle) = &mut styled.base_color_texture
        {
            let k = (handle.id(), finish);
            if let Some(texture) = self.textures.get(&k) {
                *handle = texture.clone();
            } else {
                let source = images.get(&*handle)?;
                let size = source.texture_descriptor.size;
                // Other texture dimensions or encodings still receive the tone.
                if size.width == SIDE as u32
                    && size.height == SIDE as u32
                    && size.depth_or_array_layers == 1
                    && source.texture_descriptor.format == TextureFormat::Rgba8UnormSrgb
                    && source
                        .data
                        .as_ref()
                        .is_some_and(|d| d.len() >= 4 * SIDE * SIDE)
                {
                    let mut copy = source.clone();
                    let pixels = copy.data.as_mut()?;
                    pixels.truncate(4 * SIDE * SIDE);
                    self.brush
                        .get_or_insert_with(Brush::default)
                        .apply(pixels, finish);
                    copy.texture_descriptor.mip_level_count = 1;
                    crate::actors::fabric::levels(&mut copy);
                    *handle = images.add(copy);
                    self.textures.insert(k, handle.clone());
                }
            }
        }
        let result = materials.add(styled);
        self.surfaces.insert(key, result.clone());
        Some(result)
    }
}

pub(crate) fn apply(
    mut actors: Query<(&ResidentDnaComponent, &mut Face), With<LiveSong72JRigSpawned>>,
    mut local: Query<&mut Transform>,
    mut prims: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut palette: Local<Palette>,
) {
    for (who, mut actor) in &mut actors {
        let dna = &who.dna;
        let skin = Pigment::skin(dna);
        let hair = Pigment::hair(dna);
        if actor.features == Some(dna.face_pca)
            && actor.skin.as_ref().is_none_or(|s| s.applied == Some(skin))
            && actor.hair.as_ref().is_none_or(|s| s.applied == Some(hair))
        {
            continue;
        }
        let face = &mut *actor;
        face.pose(dna.face_pca, &mut local);
        for (surface, pigment) in [(&mut face.skin, skin), (&mut face.hair, hair)] {
            let Some(slot) = surface else { continue };
            if slot.applied == Some(pigment) {
                continue;
            }
            let Ok(mut material) = prims.get_mut(slot.entity) else {
                continue;
            };
            let original = slot.original.get_or_insert_with(|| material.0.clone());
            if let Some(handle) = palette.material(original, pigment, &mut materials, &mut images) {
                material.0 = handle;
                slot.applied = Some(pigment);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension};

    #[test]
    fn nine_head_local_pivots_express_all_eight_axes_without_bias() {
        let pivots = [
            [0, 5, 24],
            [32, 63, 68],
            [-32, 63, 68],
            [32, 73, 82],
            [-32, 73, 82],
            [18, 89, 88],
            [-18, 89, 88],
            [46, 91, 80],
            [-46, 91, 80],
        ]
        .map(|p| Transform::from_translation(Vec3::from_array(p.map(|x| x as f32 * 0.001))));
        for (i, t) in pivots.iter().enumerate() {
            assert_eq!(shape(i, *t, [0; 8]), *t);
        }
        for axis in 0..8 {
            let mut feature = [0; 8];
            feature[axis] = 127;
            assert!(
                pivots
                    .iter()
                    .enumerate()
                    .any(|(i, p)| shape(i, *p, feature) != *p)
            );
        }
        for combination in 0..256 {
            let feature = std::array::from_fn(|i| {
                if combination & (1 << i) == 0 {
                    -128
                } else {
                    127
                }
            });
            let result: [Transform; 9] = std::array::from_fn(|i| shape(i, pivots[i], feature));
            for (i, tf) in result.iter().enumerate() {
                assert!(tf.rotation.is_normalized() && tf.scale.min_element() > 0.7);
                assert!(tf.translation.distance(pivots[i].translation) < 0.03);
            }
            let mirror = Vec3::new(-1., 1., 1.);
            for i in [1, 3, 5, 7] {
                let a = result[i].transform_point(Vec3::X * 0.012);
                let b = result[i + 1].transform_point(-Vec3::X * 0.012);
                assert!((a * mirror).abs_diff_eq(b, 1e-6));
            }
        }
    }

    #[test]
    fn residents_reuse_finishes_and_recover_the_same_bind_after_a_change() {
        let mut world = World::new();
        let mut images = Assets::<Image>::default();
        let pixels = vec![173; 4 * SIDE * SIDE];
        let tex = images.add(Image::new(
            Extent3d {
                width: SIDE as u32,
                height: SIDE as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels.clone(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::all(),
        ));
        let mut materials = Assets::<StandardMaterial>::default();
        let base = materials.add(StandardMaterial {
            base_color_texture: Some(tex.clone()),
            ..default()
        });
        let hair = materials.add(StandardMaterial {
            base_color: Color::linear_rgb(0.015, 0.014, 0.017),
            ..default()
        });
        let bind = Transform::from_xyz(0., 0.005, 0.024);
        let mut dna =
            super::super::derive_dna_for_road_traveler(42, 0, jianghu_sim::RoadRole::VillageElder);
        dna.face_pca = [88; 8];
        dna.facial_hair_id = 14;
        dna.wrinkle_depth_u8 = 188;
        dna.skin_tone_idx = 9;
        let actors = [9, 9, 20].map(|tone| {
            let jaw = world.spawn(bind).id();
            let skin = world.spawn(MeshMaterial3d(base.clone())).id();
            let hair = world.spawn(MeshMaterial3d(hair.clone())).id();
            let mut face = Face::default();
            face.bind(jaw, "Jaw");
            face.bind(skin, SKIN);
            face.bind(hair, HAIR);
            let mut resident = dna;
            resident.skin_tone_idx = tone;
            let root = world
                .spawn((
                    LiveSong72JRigSpawned,
                    ResidentDnaComponent::from_dna(resident, Vec3::ONE),
                    face,
                ))
                .id();
            (root, jaw, skin, hair)
        });
        world.insert_resource(images);
        world.insert_resource(materials);
        let mut schedule = Schedule::default();
        schedule.add_systems(apply);
        schedule.run(&mut world);
        let (root, jaw, skin, _) = actors[0];
        let get = |w: &World, id| {
            w.get::<MeshMaterial3d<StandardMaterial>>(id)
                .unwrap()
                .0
                .clone()
        };
        let result = get(&world, skin);
        assert_ne!(result, base);
        assert_eq!(result, get(&world, actors[1].2));
        assert_ne!(result, get(&world, actors[2].2));
        assert_ne!(get(&world, actors[0].3), hair);
        let materials = world.resource::<Assets<StandardMaterial>>();
        let read = |id| {
            materials
                .get(id)
                .unwrap()
                .base_color_texture
                .as_ref()
                .unwrap()
                .clone()
        };
        let dyed = read(result.id());
        assert_eq!(dyed, read(get(&world, actors[2].2).id()));
        let images = world.resource::<Assets<Image>>();
        assert_eq!(images.len(), 2);
        assert_eq!(images.get(&tex).unwrap().data.as_ref().unwrap(), &pixels);
        let alternate = images.get(&dyed).unwrap();
        assert_eq!(alternate.texture_descriptor.mip_level_count, 9);
        let data = &alternate.data.as_ref().unwrap()[..pixels.len()];
        assert_ne!(data, pixels);
        for row in data.chunks_exact(4 * SIDE) {
            assert!(row[..30 * 4].iter().all(|v| *v == 173));
            assert!(row.chunks_exact(4).all(|p| p[3] == 173));
        }
        let first = *world.get::<Transform>(jaw).unwrap();
        assert_ne!(first, bind);
        let revise = |w: &mut World, pca, hair| {
            let mut comp = w.get_mut::<ResidentDnaComponent>(root).unwrap();
            comp.dna.face_pca = pca;
            comp.dna.facial_hair_id = hair;
        };
        revise(&mut world, [0; 8], 3);
        schedule.run(&mut world);
        assert_eq!(*world.get::<Transform>(jaw).unwrap(), bind);
        assert_ne!(get(&world, skin), result);
        revise(&mut world, dna.face_pca, 14);
        schedule.run(&mut world);
        assert_eq!(*world.get::<Transform>(jaw).unwrap(), first);
        assert_eq!(get(&world, skin), result);
        assert_eq!(world.resource::<Assets<Image>>().len(), 3);
    }
}
