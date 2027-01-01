//! Shared GPU layout. Only the two clients decide when and where to draw a plume.
use super::{Catalog, Element};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
        TextureDimension, TextureFormat,
    },
    shader::ShaderRef,
};
use std::io;

#[derive(Clone)]
pub struct PyroAtlas {
    textures: [Handle<Image>; 3],
    grid: f32,
    flow_scale_cell: f32,
    upload_bytes: u64,
}

impl PyroAtlas {
    pub fn load(
        catalog: &io::Result<Catalog>,
        element: Element,
        images: &mut Assets<Image>,
    ) -> Option<Self> {
        let result = catalog
            .as_ref()
            .map_err(ToString::to_string)
            .and_then(|c| c.load(element).map_err(|e| e.to_string()));
        let atlas = result
            .inspect_err(|e| warn!("Using procedural {element:?} plume. {e}"))
            .ok()?;
        let textures = atlas.textures.map(|rgba| {
            let mut image = Image::new(
                Extent3d {
                    width: rgba.width(),
                    height: rgba.height(),
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                rgba.into_raw(),
                TextureFormat::Rgba8Unorm,
                RenderAssetUsages::default(),
            );
            image.sampler = ImageSampler::linear();
            image
        });
        Some(Self::upload(
            images,
            atlas.grid,
            atlas.flow_scale_cell,
            textures,
        ))
    }

    pub fn procedural(
        images: &mut Assets<Image>,
        grid: u32,
        flow_scale_cell: f32,
        (positive, negative, flow): (Image, Image, Image),
    ) -> Self {
        Self::upload(images, grid, flow_scale_cell, [positive, negative, flow])
    }

    fn upload(
        images: &mut Assets<Image>,
        grid: u32,
        flow_scale_cell: f32,
        textures: [Image; 3],
    ) -> Self {
        let width = textures[0].width();
        assert!(grid > 0 && width / grid >= 2 && width.is_multiple_of(grid));
        assert!(flow_scale_cell > 0. && flow_scale_cell <= 1.);
        for image in &textures {
            assert_eq!((image.width(), image.height()), (width, width));
            assert_eq!(image.texture_descriptor.format, TextureFormat::Rgba8Unorm);
            assert_eq!(image.texture_descriptor.mip_level_count, 1);
        }
        Self {
            textures: textures.map(|image| images.add(image)),
            grid: grid as f32,
            flow_scale_cell,
            upload_bytes: u64::from(width) * u64::from(width) * 12,
        }
    }

    pub fn upload_bytes(&self) -> u64 {
        self.upload_bytes
    }

    pub fn frame_count(&self) -> f32 {
        self.grid * self.grid
    }

    pub fn flow_scale_cell(&self) -> f32 {
        self.flow_scale_cell
    }

    /// Check what the mesh is using, including the units and frame sent to the shader.
    pub fn matches(&self, material: &PyroMaterial) -> bool {
        let anim = material.uniform.anim;
        self.textures[0] == material.lm_pos_tex
            && self.textures[1] == material.lm_neg_tex
            && self.textures[2] == material.flow_tex
            && anim.is_finite()
            && anim.y == self.grid
            && anim.z == self.flow_scale_cell
            && (0.0..=self.frame_count() - 1.0).contains(&anim.x)
    }

    pub fn material(&self, frame: f32, seconds: f32, look: PyroLook) -> PyroMaterial {
        let [lm_pos_tex, lm_neg_tex, flow_tex] = self.textures.clone();
        let mut material = PyroMaterial {
            uniform: PyroUniform {
                anim: Vec4::new(0., self.grid, self.flow_scale_cell, seconds),
                look,
            },
            lm_pos_tex,
            lm_neg_tex,
            flow_tex,
        };
        material.seek(frame, seconds);
        material
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct PyroLook {
    pub smoke_tint: Vec4,
    pub emissive_cfg: Vec4,
    pub volume_cfg: Vec4,
    pub local_light_0_pos: Vec4,
    pub local_light_0_col: Vec4,
    pub local_light_1_pos: Vec4,
    pub local_light_1_col: Vec4,
}

#[derive(ShaderType, Clone, Copy, Debug)]
struct PyroUniform {
    // Current frame, grid, displacement scale in cell UVs, simulation seconds.
    anim: Vec4,
    look: PyroLook,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct PyroMaterial {
    #[uniform(0)]
    uniform: PyroUniform,
    #[texture(1)]
    #[sampler(2)]
    lm_pos_tex: Handle<Image>,
    #[texture(3)]
    lm_neg_tex: Handle<Image>,
    #[texture(4)]
    flow_tex: Handle<Image>,
}

impl PyroMaterial {
    /// Presentation may retime a plume and change its lighting. Its texture
    /// layout and velocity units remain tied to the original three handles.
    pub fn seek(&mut self, frame: f32, seconds: f32) {
        let anim = &mut self.uniform.anim;
        anim.x = frame.clamp(0., anim.y * anim.y - 1.);
        anim.w = seconds;
    }
    pub fn look_mut(&mut self) -> &mut PyroLook {
        &mut self.uniform.look
    }
}

impl Material for PyroMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/wuxia_pyro_6way.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_resource::encase::UniformBuffer;
    use std::path::Path;

    fn catalog() -> io::Result<Catalog> {
        Catalog::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/pbr/vfx"))
    }

    #[test]
    fn uploaded_shader_bytes_keep_grid_and_flow_when_retimed_or_relit() {
        let mut images = Assets::default();
        let catalog = catalog();
        for (i, kind) in Element::ALL.into_iter().enumerate() {
            let atlas = PyroAtlas::load(&catalog, kind, &mut images).unwrap();
            let mut mat = atlas.material(-1., 0., PyroLook::default());
            assert_eq!(mat.uniform.anim.x, 0.);
            mat.seek(2.5, 0.5);
            mat.look_mut().smoke_tint = Vec4::ONE;
            mat.look_mut().local_light_1_col = Vec4::splat(0.25);
            let mut bytes = UniformBuffer::new(Vec::new());
            bytes.write(&mat.uniform).unwrap();
            let fields: Vec<_> = bytes
                .into_inner()
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
                .collect();
            assert_eq!(fields.len(), 32);
            assert_eq!(
                &fields[0..4],
                &[2.5, [8., 4., 4., 4.][i], [0.10, 0.14, 0.16, 0.14][i], 0.5]
            );
            assert_eq!(&fields[4..8], &[1.; 4]);
            assert_eq!(&fields[28..32], &[0.25; 4]);
            mat.seek(700., 2.);
            assert_eq!(mat.uniform.anim.x, atlas.frame_count() - 1.);
        }
    }

    #[test]
    fn a_rejected_triplet_does_not_publish_partial_images() {
        let mut images = Assets::default();
        let mut book = catalog().unwrap();
        book.pack.archetypes.get_mut("ink_dust").unwrap()["disk_bytes"] = 0.into();
        let catalog = Ok(book);
        assert!(PyroAtlas::load(&catalog, Element::InkDust, &mut images).is_none());
        assert!(images.is_empty());
        let atlas = PyroAtlas::load(&catalog, Element::WaterMist, &mut images).unwrap();
        assert_eq!(images.len(), 3);
        assert_eq!(atlas.upload_bytes(), 256 * 256 * 12);
        for handle in &atlas.textures {
            let image = images.get(handle).unwrap();
            assert_eq!(image.texture_descriptor.format, TextureFormat::Rgba8Unorm);
            assert_eq!(image.texture_descriptor.mip_level_count, 1);
        }
    }

    #[test]
    fn a_different_triplet_or_velocity_cannot_pass_as_the_bound_effect() {
        let book = catalog();
        let mut images = Assets::default();
        let ink = PyroAtlas::load(&book, Element::InkDust, &mut images).unwrap();
        let frost = PyroAtlas::load(&book, Element::FrostVapor, &mut images).unwrap();
        // Both use the same grid and scale. Handles still identify the source.
        let mut material = ink.material(1.5, 0., PyroLook::default());
        assert!(ink.matches(&material));
        assert!(!frost.matches(&material));
        material.uniform.anim.z = 0.16;
        assert!(!ink.matches(&material));
        material.uniform.anim.z = 0.14;
        material.seek(f32::NAN, 1.);
        assert!(!ink.matches(&material));
    }
}
