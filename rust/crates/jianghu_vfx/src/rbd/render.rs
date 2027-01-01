//! Shared upload, material layout and motion history for both Bevy clients.
use super::{Source, playback};
use crate::in_view;
use bevy::{
    asset::RenderAssetUsages,
    camera::{
        primitives::Aabb,
        visibility::{NoAutoAabb, VisibleEntities},
    },
    ecs::query::QueryFilter,
    gltf::GltfAssetLabel,
    image::ImageSampler,
    material::OpaqueRendererMethod,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey, MeshPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, Face, RenderPipelineDescriptor, ShaderType,
        SpecializedMeshPipelineError, TextureDimension, TextureFormat,
    },
    shader::ShaderRef,
};
use std::{io, path::Path};

pub fn vat_image(width: u32, height: u32, bytes: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// One mesh and texture pair per prop kind. Only the uniform varies per instance.
pub struct RbdVatArchetype {
    pub mesh: Handle<Mesh>,
    pub bounds: Aabb,
    pub source: Option<Source>,
    pos_tex: Handle<Image>,
    rot_tex: Handle<Image>,
    pieces: u32,
    frames: u32,
    uv_width: u32,
}

pub struct Surface {
    pub exterior: Vec4,
    pub interior: Vec4,
    pub metallic: f32,
    pub wet_wine: bool,
}

impl RbdVatArchetype {
    pub fn load(
        root: &Path,
        stem: &str,
        server: &AssetServer,
        images: &mut Assets<Image>,
    ) -> io::Result<Self> {
        let clip = super::load(root, stem)?;
        info!(
            "RBD {stem} {:?} {} pieces x {} frames",
            clip.source, clip.pieces, clip.frames
        );
        let mesh = server.load(
            GltfAssetLabel::Primitive {
                mesh: 0,
                primitive: 0,
            }
            .from_asset(clip.glb_rel_path),
        );
        Ok(Self {
            mesh,
            bounds: Aabb::from_min_max(clip.min, clip.max),
            source: Some(clip.source),
            pieces: clip.pieces,
            frames: clip.frames,
            uv_width: clip.uv_width,
            pos_tex: images.add(vat_image(clip.pieces, clip.frames + 1, clip.positions)),
            rot_tex: images.add(vat_image(clip.pieces, clip.frames, clip.rotations)),
        })
    }

    /// Procedural meshes index the compact image width directly.
    pub fn procedural(
        mesh: Handle<Mesh>,
        bounds: Aabb,
        pos: Image,
        rot: Image,
        images: &mut Assets<Image>,
    ) -> Self {
        assert_eq!(pos.width(), rot.width());
        assert_eq!(pos.height(), rot.height() + 1);
        Self {
            mesh,
            bounds,
            source: None,
            pieces: rot.width(),
            frames: rot.height(),
            uv_width: rot.width(),
            pos_tex: images.add(pos),
            rot_tex: images.add(rot),
        }
    }

    pub fn upload_bytes(&self) -> u64 {
        u64::from(self.pieces) * (2 * u64::from(self.frames) + 1) * 16
    }

    pub fn frames(&self) -> u32 {
        self.frames
    }

    /// Keep the swept bounds on every instance. Mesh bounds only describe the unbroken prop.
    pub fn instance(&self, material: Handle<RbdVatMaterial>) -> impl Bundle {
        (
            Mesh3d(self.mesh.clone()),
            MeshMaterial3d(material),
            self.bounds,
            NoAutoAabb,
        )
    }

    pub fn material(&self, elapsed: u64, surface: Surface) -> RbdVatMaterial {
        let (frame, progress) = playback(elapsed, self.frames);
        RbdVatMaterial {
            vat: RbdVatParams {
                playback: Vec4::new(frame, self.pieces as f32, self.frames as f32, frame),
                exterior_pbr: surface.exterior,
                interior_pbr: surface.interior,
                cfg: Vec4::new(
                    self.uv_width as f32,
                    if surface.wet_wine { progress } else { 0.0 },
                    surface.metallic,
                    if self.source.is_some() { 1.0 } else { 0.0 },
                ),
            },
            vat_pos_tex: self.pos_tex.clone(),
            vat_rot_tex: self.rot_tex.clone(),
            wet_wine: surface.wet_wine,
            last_visible: None,
        }
    }
}

#[derive(ShaderType, Clone, Copy, Debug)]
struct RbdVatParams {
    playback: Vec4,
    exterior_pbr: Vec4,
    interior_pbr: Vec4,
    cfg: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct RbdVatMaterial {
    #[uniform(0)]
    vat: RbdVatParams,
    // Both lookups use textureLoad. Rgba32Float filtering is an optional GPU feature.
    #[texture(1, filterable = false)]
    vat_pos_tex: Handle<Image>,
    #[texture(2, filterable = false)]
    vat_rot_tex: Handle<Image>,
    wet_wine: bool,
    // CPU bookkeeping only. This value is copied into playback.w on the next seek.
    last_visible: Option<f32>,
}

impl RbdVatMaterial {
    pub fn frame_pair(&self) -> [u32; 2] {
        [self.vat.playback.x as u32, self.vat.playback.w as u32]
    }

    pub fn wine_progress(&self) -> f32 {
        self.vat.cfg.y
    }

    /// Seek absolutely, never integrating time in the renderer. A rewind starts a new history.
    pub fn seek(&mut self, elapsed: u64) {
        let (frame, progress) = playback(elapsed, self.vat.playback.z as u32);
        self.vat.playback.x = frame;
        self.vat.playback.w = self
            .last_visible
            .filter(|&old| old <= frame)
            .unwrap_or(frame);
        self.vat.cfg.y = if self.wet_wine { progress } else { 0.0 };
    }
}

/// Run in Last after the capture camera and visibility are final. An inactive camera
/// (backpressure or sparse recording) cannot advance motion history. A culled prop
/// starts fresh on re-entry. Updating this CPU field alone needs no GPU upload.
pub fn remember_visible<F: QueryFilter + 'static>(
    cameras: Query<(&Camera, &VisibleEntities), F>,
    props: Query<(Entity, &MeshMaterial3d<RbdVatMaterial>)>,
    mut materials: ResMut<Assets<RbdVatMaterial>>,
) {
    if !cameras.iter().any(|(camera, _)| camera.is_active) {
        return;
    }
    for (entity, handle) in &props {
        if let Some(mat) = materials.get_mut_untracked(&handle.0) {
            mat.last_visible = cameras
                .iter()
                .any(|(camera, visible)| in_view(camera, visible, entity))
                .then_some(mat.vat.playback.x);
        }
    }
}

impl Material for RbdVatMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/rbd_vat.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn opaque_render_method(&self) -> OpaqueRendererMethod {
        OpaqueRendererMethod::Forward
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = if key.mesh_key.contains(MeshPipelineKey::INVERT_CULLING) {
            Some(Face::Front)
        } else {
            Some(Face::Back)
        };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::any::TypeId;

    fn clip() -> RbdVatArchetype {
        RbdVatArchetype {
            mesh: default(),
            bounds: Aabb::from_min_max(Vec3::ZERO, Vec3::ONE),
            source: Some(Source::HoudiniF32),
            pos_tex: default(),
            rot_tex: default(),
            pieces: 32,
            frames: 63,
            uv_width: 64,
        }
    }

    fn finish(wet_wine: bool) -> Surface {
        Surface {
            exterior: Vec4::ONE,
            interior: Vec4::ONE,
            metallic: 0.04,
            wet_wine,
        }
    }

    #[test]
    fn one_float_pack_serves_independent_instances_and_wetness() {
        let arch = clip();
        let mut jar = arch.material(31, finish(true));
        let mut dry = arch.material(31, finish(false));
        assert_eq!(jar.frame_pair(), [31, 31]);
        assert_eq!(jar.wine_progress(), 0.5);
        assert_eq!(jar.vat.playback, Vec4::new(31., 32., 63., 31.));
        assert_eq!(jar.vat.cfg.x, 64.);
        assert_eq!(jar.vat.cfg.w, 1.);
        dry.seek(62);
        assert_eq!(dry.wine_progress(), 0.);
        assert_eq!(jar.frame_pair(), [31, 31]);
        jar.last_visible = Some(31.);
        jar.seek(61);
        assert_eq!(jar.frame_pair(), [61, 31]);
        jar.seek(2);
        assert_eq!(jar.frame_pair(), [2, 2]);
    }

    #[test]
    fn only_a_visible_active_camera_step_advances_motion_history() {
        #[derive(Component)]
        struct Play;
        let mut app = App::new();
        app.init_resource::<Assets<RbdVatMaterial>>()
            .add_systems(Last, remember_visible::<With<Play>>);
        let camera = app.world_mut().spawn((Camera::default(), Play)).id();
        let id = app
            .world_mut()
            .resource_mut::<Assets<RbdVatMaterial>>()
            .add(clip().material(0, finish(true)));
        let instance = app.world_mut().spawn(clip().instance(id.clone())).id();
        let visibility = |app: &mut App, camera: Entity, show: bool| {
            let mut visible = app.world_mut().get_mut::<VisibleEntities>(camera).unwrap();
            let meshes = visible.get_mut(TypeId::of::<Mesh3d>());
            meshes.clear();
            if show {
                meshes.push(instance);
            }
        };
        visibility(&mut app, camera, true);
        let second = app.world_mut().spawn(Camera::default()).id();
        visibility(&mut app, second, true);
        let seek = |app: &mut App, tick: u64| {
            let mut assets = app.world_mut().resource_mut::<Assets<RbdVatMaterial>>();
            let mut mat = assets.get_mut(&id).unwrap();
            mat.seek(tick);
            mat.frame_pair()
        };
        app.update();
        assert_eq!(seek(&mut app, 6), [6, 0]);
        app.update();
        assert_eq!(seek(&mut app, 6), [6, 6]);
        app.world_mut().get_mut::<Camera>(camera).unwrap().is_active = false;
        assert_eq!(seek(&mut app, 12), [12, 6]);
        app.update();
        app.world_mut().get_mut::<Camera>(camera).unwrap().is_active = true;
        assert_eq!(seek(&mut app, 20), [20, 6]);
        // The mesh still contributes to a different camera. The playing view lost it.
        app.world_mut()
            .entity_mut(instance)
            .insert(ViewVisibility::VISIBLE);
        visibility(&mut app, camera, false);
        app.update();
        visibility(&mut app, camera, true);
        assert_eq!(seek(&mut app, 29), [29, 29]);
        app.update();
        assert_eq!(seek(&mut app, 62), [62, 29]);
        app.update();
        assert_eq!(seek(&mut app, 700), [62, 62]);
    }
}
