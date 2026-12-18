//! Use measured optical data only on a fitted performer. Every other
//! mesh, including the same source model on a background resident, keeps
//! its original material. The shared source images still get their mips.
use crate::confectionery::performance::Performer;
use bevy::{
    mesh::skinning::SkinnedMesh,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub(crate) type Skin = ExtendedMaterial<StandardMaterial, Tissue>;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub(crate) struct Tissue {
    // RGB weights of the neighbouring probes, followed by step in mm.
    #[uniform(100)]
    profile: Vec4,
}

impl MaterialExtension for Tissue {
    fn fragment_shader() -> ShaderRef {
        "shaders/skin.wesl".into()
    }
}

fn optical(mut base: StandardMaterial) -> Skin {
    // Select the PBR transmission path. Actual transport is per vertex.
    base.diffuse_transmission = 0.1;
    base.thickness = 0.028;
    Skin {
        base,
        extension: Tissue {
            profile: Vec4::new(0.48, 0.25, 0.13, 3.65),
        },
    }
}

#[derive(Component)]
pub(crate) struct Source(Handle<StandardMaterial>);

type Loaded<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Mesh3d,
        &'static MeshMaterial3d<StandardMaterial>,
        &'static ChildOf,
    ),
    (With<SkinnedMesh>, Added<Mesh3d>),
>;

pub(crate) fn attach(
    mut commands: Commands,
    loaded: Loaded,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    cast: Query<&Performer>,
    meshes: Res<Assets<Mesh>>,
    surfaces: (Res<Assets<StandardMaterial>>, ResMut<Assets<Skin>>),
) {
    let (materials, mut skins) = surfaces;
    for (entity, mesh, surface, parent) in &loaded {
        let Ok(name) = names.get(parent.parent()) else {
            continue;
        };
        if !name.ends_with("_27j_BodyMesh")
            || !meshes
                .get(mesh.id())
                .is_some_and(|m| m.contains_attribute(Mesh::ATTRIBUTE_UV_1))
            || !parents.iter_ancestors(entity).any(|e| cast.contains(e))
        {
            continue;
        }
        if let Some(base) = materials.get(surface.id()) {
            let handle = skins.add(optical(base.clone()));
            commands
                .entity(entity)
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert((MeshMaterial3d(handle), Source(surface.0.clone())));
            eprintln!("[hm08] skin transport on {}", name.as_str());
        }
    }
}

// The filter can finish after the actor has been attached. Follow only
// the two original handles so the filtered image also reaches this binding.
pub(crate) fn refresh(
    mut events: MessageReader<AssetEvent<StandardMaterial>>,
    active: Query<(&Source, &MeshMaterial3d<Skin>)>,
    materials: Res<Assets<StandardMaterial>>,
    mut skins: ResMut<Assets<Skin>>,
) {
    for event in events.read() {
        let (AssetEvent::Modified { id } | AssetEvent::LoadedWithDependencies { id }) = event
        else {
            continue;
        };
        for (original, handle) in &active {
            if original.0.id() == *id
                && let Some(base) = materials.get(*id)
                && let Some(mut target) = skins.get_mut(handle.id())
            {
                *target = optical(base.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qinghe_tissue_uses_the_source_maps_without_changing_a_crowd_instance() {
        let mut images = Assets::<Image>::default();
        let mat = StandardMaterial {
            base_color_texture: Some(images.add(Image::default())),
            normal_map_texture: Some(images.add(Image::default())),
            metallic_roughness_texture: Some(images.add(Image::default())),
            ..default()
        };
        let skin = optical(mat.clone());
        assert_eq!(skin.base.base_color_texture, mat.base_color_texture);
        assert_eq!(skin.base.normal_map_texture, mat.normal_map_texture);
        assert_eq!(
            skin.base.metallic_roughness_texture,
            mat.metallic_roughness_texture
        );
        assert_eq!(mat.diffuse_transmission, 0.);
        assert!(skin.base.diffuse_transmission > 0.);
        let weights = skin.extension.profile.truncate();
        assert!(
            1. >= weights.x && weights.x > weights.y && weights.y > weights.z && weights.z > 0.
        );
    }
}
