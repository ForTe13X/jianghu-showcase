//! M37 GPU-Instanced 3-Tier Northern Song Crowd Renderer (`CrowdVatMaterial` + `ShaderBuffer`)
//!
//! Adapted directly from `bevy-survival-lab/crates/bevy_client/src/assembly_view/crowd.rs` (`P4.2`):
//! - Synthesizes a sculpted articulated Northern Song citizen mesh (layered wide-sleeve robe,
//!   waist sash, trousers/boots, head & topknot/cap, 4-channel anatomical tint weights) plus a
//!   `64`-frame multi-clip (`Idle`, `Walk`, `Run`, `Stroll/Talk`) Vertex Animation Texture
//!   (`vat_pos_tex` + octahedron-encoded `vat_nrm_tex`) purely in-memory at startup (<2 ms).
//! - Streams live Tier-1 District Song citizens (`tier0_count..tier1_end`, up to `4,096` visible
//!   animated NPCs) straight from `SimWorld::agents` SoA arrays into `<= 8` GPU-instanced
//!   `ShaderBuffer` batches (`512` instances/batch, `64 B/instance`) with full PBR shading,
//!   depth/normal prepass, and directional shadow casting!

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

use bevy::{
    asset::RenderAssetUsages,
    camera::{
        primitives::Aabb,
        visibility::{NoAutoAabb, RenderLayers},
    },
    core_pipeline::{
        core_3d::{Opaque3d, Opaque3dBatchSetKey, Opaque3dBinKey},
        prepass::{Opaque3dPrepass, OpaqueNoLightmap3dBatchSetKey, OpaqueNoLightmap3dBinKey},
    },
    ecs::{
        query::ROQueryItem,
        system::{
            SystemParamItem,
            lifetimeless::{Read, SRes},
        },
    },
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    pbr::{
        LightEntity, PreparedMaterial, RenderMaterialInstances, RenderMeshInstanceFlags,
        RenderMeshInstances, SetMaterialBindGroup, SetMeshBindGroup, SetMeshViewBindGroup,
        SetMeshViewBindingArrayBindGroup, SetPrepassViewBindGroup, SetPrepassViewEmptyBindGroup,
        Shadow, ShadowBatchSetKey, ShadowBinKey, SpecializedMaterialPipelineCache,
        SpecializedPrepassMaterialPipelineCache, SpecializedShadowMaterialPipelineCache,
        queue_material_meshes, queue_prepass_material_meshes, queue_shadows,
    },
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        erased_render_asset::ErasedRenderAssets,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        mesh::{RenderMesh, RenderMeshBufferInfo, allocator::MeshAllocator},
        render_asset::RenderAssets,
        render_phase::{
            AddRenderCommand, BinnedRenderPhaseType, DrawFunctions, PhaseItem, RenderCommand,
            RenderCommandResult, SetItemPipeline, TrackedRenderPass, ViewBinnedRenderPhases,
        },
        render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
        storage::ShaderBuffer,
        view::{ExtractedView, RenderShadowMapVisibleEntities, RenderVisibleEntities},
    },
    shader::ShaderRef,
};
use jianghu_sim::agents::{AI_DEAD, ANIM_IDLE, ANIM_RUN};
use jianghu_world::{
    CONTINENT_CHUNK_M, CONTINENT_PLAYABLE_HALF_MM, EXPANSION_MACRO_DESCRIPTORS,
    GEO_OASIS_WATER_Y_M, HERO_HUB_HALF_M, SettlementScene, StampKind, TreeKind, WorldRegionId,
    build_all_macro_civic_annexes, continent_chunk_structure_aabbs_mm, linan,
    nearest_regional_stamp, river_center_z, river_half_width, sample_continent_ground_height_m,
    sample_imperial_road, sample_song_macro_geology, sample_spur_road,
};
use rustc_hash::FxHashMap;

use crate::{SimRes, world_render::CameraMode};

pub const CROWD_VAT_BATCH_CAPACITY: usize = 512;
pub const MAX_GPU_VAT_CITIZENS: usize = 4_096;
/// Perspective `[F10]` near-camera exclusion radius (`m`) matching `actors.rs` (`0.15–0.90 m`
/// lens clearance + safety margin so VAT NPCs never fill `> 52%` of the frame).
pub const VAT_NEAR_CAM_CULL_M: f32 = 0.96;
/// Distance (`m`) at which perspective `[F10]` near-camera gentle height ramp finishes (`1.0`).
pub const VAT_NEAR_CAM_FADE_END_M: f32 = 1.48;
/// Radius (`m`) around the focus point where Tier-1 VAT citizens stay at full scale (`LOD 1`).
pub const VAT_TIER1_FULL_RADIUS_M: f32 = 135.0;
/// Radius (`m`) at which Tier-1 VAT citizens smoothly finish transitioning into Tier-2 regional crowd.
pub const VAT_TIER2_CULL_RADIUS_M: f32 = 185.0;
/// Smooth fade margin (`m`) approaching the outer arena extent to prevent hard boundary pop-out.
pub const VAT_ARENA_EDGE_FADE_M: f32 = 14.0;
/// Half-extent (`m`) of the dynamic VAT crowd window centered on `(focus_x, focus_z)` (`N5`).
pub const VAT_MOVING_ARENA_HALF_M: f32 = 246.0;
/// Toroidal lattice period (`mm`, `720 m` = `±360 m` > `185 m` cull radius) projecting Tier-1
/// crowd life seamlessly across kilometer-scale continent rides with zero boundary pops (`N5`).
pub const VAT_TOROIDAL_LATTICE_PERIOD_MM: i32 = 720_000;
/// Minimum radial tree-trunk clearance (`mm`) for VAT citizens (`>= 1.05 m` for weeping willows).
pub const VAT_WILLOW_TRUNK_CLEAR_MM: i32 = 1_050;
pub const VAT_TREE_TRUNK_BASE_CLEAR_MM: i32 = 780;
/// Maximum walkable overland slope tangent for Tier-1 VAT crowds (`tan(14°) ~= 0.2493`, `ODY-V3`).
pub const VAT_MAX_TERRAIN_SLOPE_TAN: f32 = 0.249_328;
/// Maximum distance (`m`) from imperial/spur post-roads or regional stamps for overland Tier-1 VAT crowds (`ODY-V3`).
pub const VAT_MAX_WILDERNESS_ROAD_DIST_M: f32 = 32.0;
/// Extra safety expansion (`mm`) on streamed chunk structure AABBs covering full `WaysideTeaShed`
/// (`6.8 × 5.4 m`) and `RuralFarmhouse` stone foundation plinths (`ODY-V3`).
const VAT_CHUNK_STRUCT_MARGIN_MM: i32 = 1_350;

/// Wave-15 (`W15-4`): Bit 31 in `CrowdInstance.flags_lod[0]` enabling GPU TAA motion vectors in
/// `crowd_vat.wesl::decode_vat_motion_deltas` (`100%` of live Tier-1 VAT instances).
pub const VAT_FLAG_MOTION_VECTORS_BIT: u32 = 0x8000_0000;
/// Speed hysteresis band (`m/s`) for entering `Walk` from `Idle`/`Talk` (`W15-4`).
pub const VAT_WALK_ENTER_MPS: f32 = 0.30;
/// Speed hysteresis band (`m/s`) for exiting `Walk` back to `Idle`/`Talk` (`W15-4`).
pub const VAT_WALK_EXIT_MPS: f32 = 0.16;
/// Speed hysteresis band (`m/s`) for entering `Run` from `Walk`/`Idle` (`W15-4`).
pub const VAT_RUN_ENTER_MPS: f32 = 2.95;
/// Speed hysteresis band (`m/s`) for exiting `Run` back to `Walk` (`W15-4`).
pub const VAT_RUN_EXIT_MPS: f32 = 2.35;
/// Smooth dual-clip crossfade duration (`s`) eliminating 1-frame clip switches (`W15-4`).
pub const VAT_CROSSFADE_DURATION_S: f32 = 0.24;
/// Exponential yaw smoothing time constant (`s`) for organic citizen turns (`W15-4`).
pub const VAT_YAW_SMOOTH_TAU_S: f32 = 0.12;
/// Exponential terrain slope pitch smoothing time constant (`s`) (`W15-4`).
pub const VAT_SLOPE_SMOOTH_TAU_S: f32 = 0.14;
/// Natural full-cycle walk stride (`m`) at `height_scale = 1.0` matching repaired HM08 `Walk_Natural`.
pub const VAT_WALK_STRIDE_M: f32 = 1.40;
/// Natural full-cycle run stride (`m`) at `height_scale = 1.0` matching repaired HM08 `Run_Strut_Fluid`.
pub const VAT_RUN_STRIDE_M: f32 = 2.45;

fn cached_macro_civic_annex_boxes_mm() -> &'static [[i32; 4]] {
    static CACHE: OnceLock<Vec<[i32; 4]>> = OnceLock::new();
    CACHE.get_or_init(|| {
        build_all_macro_civic_annexes()
            .into_iter()
            .map(|annex| {
                let (x0, x1, z0, z1) = annex.footprint_box_mm();
                [x0 - 500, x1 + 500, z0 - 500, z1 + 500]
            })
            .collect()
    })
}

#[inline]
fn is_inside_macro_city_developed_plaza(x_m: f32, z_m: f32) -> bool {
    EXPANSION_MACRO_DESCRIPTORS.iter().any(|desc| {
        let ax_m = desc.anchor_mm.0 as f32 * 0.001;
        let az_m = desc.anchor_mm.1 as f32 * 0.001;
        let hx_m = desc.bounds_half_mm.0 as f32 * 0.001;
        let hz_m = desc.bounds_half_mm.1 as f32 * 0.001;
        let (cap_x, cap_z) = if desc.world_region == Some(WorldRegionId::LinanWestLake) {
            (hx_m.min(62.0), hz_m.min(62.0))
        } else {
            (hx_m.min(52.0), hz_m.min(44.0))
        };
        (x_m - ax_m).abs() <= cap_x && (z_m - az_m).abs() <= cap_z
    })
}
const VAT_CLIP_FRAMES: usize = 16;
const VAT_CLIP_COUNT: usize = 4; // 0 = Idle, 1 = Walk, 2 = Run, 3 = Talk/Gesture
const VAT_TOTAL_FRAMES: usize = VAT_CLIP_FRAMES * VAT_CLIP_COUNT; // 64 frames

/// Exact 64-byte GPU instance struct matching `assets/shaders/crowd_vat.wesl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CrowdInstance {
    pub world_pos: [f32; 3],
    pub yaw: f32,
    pub clip_frame_a: f32,
    pub clip_frame_b: f32,
    pub clip_blend: f32,
    pub height_scale: f32,
    pub palette_packed: [u32; 4],
    pub flags_lod: [u32; 4],
}

impl CrowdInstance {
    #[inline]
    pub fn to_bytes(self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[0..4].copy_from_slice(&self.world_pos[0].to_le_bytes());
        out[4..8].copy_from_slice(&self.world_pos[1].to_le_bytes());
        out[8..12].copy_from_slice(&self.world_pos[2].to_le_bytes());
        out[12..16].copy_from_slice(&self.yaw.to_le_bytes());
        out[16..20].copy_from_slice(&self.clip_frame_a.to_le_bytes());
        out[20..24].copy_from_slice(&self.clip_frame_b.to_le_bytes());
        out[24..28].copy_from_slice(&self.clip_blend.to_le_bytes());
        out[28..32].copy_from_slice(&self.height_scale.to_le_bytes());
        for (i, w) in self.palette_packed.iter().enumerate() {
            let off = 32 + i * 4;
            out[off..off + 4].copy_from_slice(&w.to_le_bytes());
        }
        for (i, w) in self.flags_lod.iter().enumerate() {
            let off = 48 + i * 4;
            out[off..off + 4].copy_from_slice(&w.to_le_bytes());
        }
        out
    }
}

fn pack_instances_bytes(instances: &[CrowdInstance]) -> Vec<u8> {
    if instances.is_empty() {
        // Storage buffer must hold >= 1 element for valid WGSL array binding.
        return CrowdInstance::default().to_bytes().to_vec();
    }
    let mut bytes = Vec::with_capacity(instances.len() * 64);
    for inst in instances {
        bytes.extend_from_slice(&inst.to_bytes());
    }
    bytes
}

#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct VatParams {
    pub bbox_min: Vec4,
    pub bbox_max: Vec4,
    pub tex_info: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct CrowdVatMaterial {
    #[uniform(0)]
    pub vat_params: VatParams,
    #[texture(1)]
    #[sampler(3)]
    pub vat_pos_tex: Handle<Image>,
    #[texture(2)]
    pub vat_nrm_tex: Handle<Image>,
    #[storage(4, read_only)]
    pub instances: Handle<ShaderBuffer>,
}

impl Material for CrowdVatMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/crowd_vat.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/crowd_vat.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "shaders/crowd_vat.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "shaders/crowd_vat.wesl".into()
    }

    fn opaque_render_method(&self) -> bevy::material::OpaqueRendererMethod {
        bevy::material::OpaqueRendererMethod::Forward
    }

    fn specialize(
        _pipeline: &bevy::pbr::MaterialPipeline,
        descriptor: &mut bevy::render::render_resource::RenderPipelineDescriptor,
        _layout: &bevy::mesh::MeshVertexBufferLayoutRef,
        key: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        // Wave-11 (`V2`): Explicitly enforce backface culling across BOTH `Opaque3d` and
        // `DepthPrepass`/`NormalPrepass` (`PrepassPipeline::specialize` defaults to `cull_mode: None`),
        // preventing Solidify inner-lining backfaces in `song_citizen_hm08_vat.bin` from punching
        // sky/belt zebra stripes through the depth prepass!
        descriptor.primitive.cull_mode = if key
            .mesh_key
            .contains(bevy::pbr::MeshPipelineKey::INVERT_CULLING)
        {
            Some(bevy::render::render_resource::Face::Front)
        } else {
            Some(bevy::render::render_resource::Face::Back)
        };
        Ok(())
    }
}

#[derive(Component, ExtractComponent, Clone, Copy, Debug, Default)]
#[extract_app(RenderApp)]
pub struct CrowdBatch {
    pub instance_count: u32,
}

pub struct DrawCrowdBatchInstances;

impl<P: PhaseItem> RenderCommand<P> for DrawCrowdBatchInstances {
    type Param = (
        SRes<RenderAssets<RenderMesh>>,
        SRes<RenderMeshInstances>,
        SRes<MeshAllocator>,
    );
    type ViewQuery = ();
    type ItemQuery = Read<CrowdBatch>;

    #[inline]
    fn render<'w>(
        item: &P,
        _view: ROQueryItem<'w, '_, Self::ViewQuery>,
        batch: Option<ROQueryItem<'w, '_, Self::ItemQuery>>,
        (meshes, mesh_instances, mesh_allocator): SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let Some(batch) = batch else {
            return RenderCommandResult::Skip;
        };
        if batch.instance_count == 0 {
            return RenderCommandResult::Success;
        }
        let meshes = meshes.into_inner();
        let mesh_instances = mesh_instances.into_inner();
        let mesh_allocator = mesh_allocator.into_inner();
        let Some(mesh_asset_id) = mesh_instances.mesh_asset_id(item.main_entity()) else {
            return RenderCommandResult::Skip;
        };
        let Some(gpu_mesh) = meshes.get(mesh_asset_id) else {
            return RenderCommandResult::Skip;
        };
        let Some(vertex_buffer_slice) = mesh_allocator.mesh_vertex_slice(&mesh_asset_id) else {
            return RenderCommandResult::Skip;
        };
        pass.set_vertex_buffer(0, vertex_buffer_slice.buffer.slice(..));
        match gpu_mesh.buffer_info {
            RenderMeshBufferInfo::Indexed {
                index_format,
                count,
            } => {
                let Some(index_buffer_slice) = mesh_allocator.mesh_index_slice(&mesh_asset_id)
                else {
                    return RenderCommandResult::Skip;
                };
                pass.set_index_buffer(index_buffer_slice.buffer.slice(..), index_format);
                pass.draw_indexed(
                    index_buffer_slice.range.start..(index_buffer_slice.range.start + count),
                    vertex_buffer_slice.range.start as i32,
                    0..batch.instance_count,
                );
            }
            RenderMeshBufferInfo::NonIndexed => {
                pass.draw(vertex_buffer_slice.range.clone(), 0..batch.instance_count);
            }
        }
        RenderCommandResult::Success
    }
}

pub type DrawCrowdBatch = (
    SetItemPipeline,
    SetMeshViewBindGroup<0>,
    SetMeshViewBindingArrayBindGroup<1>,
    SetMeshBindGroup<2>,
    SetMaterialBindGroup<3>,
    DrawCrowdBatchInstances,
);

pub type DrawCrowdBatchPrepass = (
    SetItemPipeline,
    SetPrepassViewBindGroup<0>,
    SetPrepassViewEmptyBindGroup<1>,
    SetMeshBindGroup<2>,
    SetMaterialBindGroup<3>,
    DrawCrowdBatchInstances,
);

#[allow(clippy::too_many_arguments)]
fn queue_crowd_batches_opaque(
    opaque_draw_functions: Res<DrawFunctions<Opaque3d>>,
    render_materials: Res<ErasedRenderAssets<PreparedMaterial>>,
    render_mesh_instances: Res<RenderMeshInstances>,
    render_material_instances: Res<RenderMaterialInstances>,
    mesh_allocator: Res<MeshAllocator>,
    mut opaque_render_phases: ResMut<ViewBinnedRenderPhases<Opaque3d>>,
    views: Query<(&ExtractedView, &RenderVisibleEntities)>,
    specialized_material_pipeline_cache: Res<SpecializedMaterialPipelineCache>,
    crowd_batches: Query<&CrowdBatch>,
) {
    let draw_function = opaque_draw_functions.read().id::<DrawCrowdBatch>();
    for (view, visible_entities) in &views {
        let Some(opaque_phase) = opaque_render_phases.get_mut(&view.retained_view_entity) else {
            continue;
        };
        let Some(pipeline_cache) =
            specialized_material_pipeline_cache.get(&view.retained_view_entity)
        else {
            continue;
        };
        let Some(visible_meshes) = visible_entities.get::<Mesh3d>() else {
            continue;
        };
        for (render_entity, main_entity) in
            visible_meshes.entities_cpu_culling.iter().copied().chain(
                visible_meshes
                    .entities_gpu_culling
                    .iter()
                    .map(|(&main_entity, &render_entity)| (render_entity, main_entity)),
            )
        {
            if !crowd_batches.contains(render_entity) {
                continue;
            }
            let Some(&pipeline_id) = pipeline_cache.get(&main_entity) else {
                continue;
            };
            let Some(material_instance) = render_material_instances.instances.get(&main_entity)
            else {
                continue;
            };
            let Some(mesh_instance) = render_mesh_instances.render_mesh_queue_data(main_entity)
            else {
                continue;
            };
            let Some(material) = render_materials.get(material_instance.asset_id) else {
                continue;
            };
            let Some(mesh_slabs) = mesh_allocator.mesh_slabs(&mesh_instance.mesh_asset_id()) else {
                continue;
            };
            opaque_phase.remove(main_entity);
            opaque_phase.add(
                Opaque3dBatchSetKey {
                    pipeline: pipeline_id,
                    draw_function,
                    material_bind_group_index: Some(material.binding.group.0),
                    slabs: mesh_slabs,
                    lightmap_slab: mesh_instance
                        .shared
                        .lightmap_slab_index()
                        .map(|index| *index),
                },
                Opaque3dBinKey {
                    asset_id: mesh_instance.mesh_asset_id().into(),
                },
                (render_entity, main_entity),
                mesh_instance.current_uniform_index,
                BinnedRenderPhaseType::UnbatchableMesh,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn queue_crowd_batches_prepass(
    prepass_draw_functions: Res<DrawFunctions<Opaque3dPrepass>>,
    render_materials: Res<ErasedRenderAssets<PreparedMaterial>>,
    render_mesh_instances: Res<RenderMeshInstances>,
    render_material_instances: Res<RenderMaterialInstances>,
    mesh_allocator: Res<MeshAllocator>,
    mut opaque_prepass_phases: ResMut<ViewBinnedRenderPhases<Opaque3dPrepass>>,
    views: Query<(&ExtractedView, &RenderVisibleEntities)>,
    specialized_cache: Res<SpecializedPrepassMaterialPipelineCache>,
    crowd_batches: Query<&CrowdBatch>,
) {
    let draw_function = prepass_draw_functions.read().id::<DrawCrowdBatchPrepass>();
    for (view, visible_entities) in &views {
        let Some(prepass_phase) = opaque_prepass_phases.get_mut(&view.retained_view_entity) else {
            continue;
        };
        let Some(pipeline_cache) = specialized_cache.get(&view.retained_view_entity) else {
            continue;
        };
        let Some(visible_meshes) = visible_entities.get::<Mesh3d>() else {
            continue;
        };
        for (render_entity, main_entity) in
            visible_meshes.entities_cpu_culling.iter().copied().chain(
                visible_meshes
                    .entities_gpu_culling
                    .iter()
                    .map(|(&main_entity, &render_entity)| (render_entity, main_entity)),
            )
        {
            if !crowd_batches.contains(render_entity) {
                continue;
            }
            let Some(&(_, pipeline_id, _)) = pipeline_cache.get(&main_entity) else {
                continue;
            };
            let Some(material_instance) = render_material_instances.instances.get(&main_entity)
            else {
                continue;
            };
            let Some(mesh_instance) = render_mesh_instances.render_mesh_queue_data(main_entity)
            else {
                continue;
            };
            let Some(material) = render_materials.get(material_instance.asset_id) else {
                continue;
            };
            let Some(mesh_slabs) = mesh_allocator.mesh_slabs(&mesh_instance.mesh_asset_id()) else {
                continue;
            };
            prepass_phase.remove(main_entity);
            prepass_phase.add(
                OpaqueNoLightmap3dBatchSetKey {
                    draw_function,
                    pipeline: pipeline_id,
                    material_bind_group_index: Some(material.binding.group.0),
                    slabs: mesh_slabs,
                },
                OpaqueNoLightmap3dBinKey {
                    asset_id: mesh_instance.mesh_asset_id().into(),
                },
                (render_entity, main_entity),
                mesh_instance.current_uniform_index,
                BinnedRenderPhaseType::UnbatchableMesh,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn queue_crowd_batches_shadows(
    shadow_draw_functions: Res<DrawFunctions<Shadow>>,
    render_materials: Res<ErasedRenderAssets<PreparedMaterial>>,
    render_material_instances: Res<RenderMaterialInstances>,
    render_mesh_instances: Res<RenderMeshInstances>,
    mesh_allocator: Res<MeshAllocator>,
    mut shadow_phases: ResMut<ViewBinnedRenderPhases<Shadow>>,
    view_lights: Query<(&LightEntity, &ExtractedView, &RenderLayers)>,
    shadow_visible_query: Query<&RenderShadowMapVisibleEntities>,
    specialized_shadow_cache: Res<SpecializedShadowMaterialPipelineCache>,
    crowd_batches: Query<&CrowdBatch>,
) {
    let draw_function = shadow_draw_functions.read().id::<DrawCrowdBatchPrepass>();
    for (light_entity, view_light, light_layers) in &view_lights {
        let Some(shadow_phase) = shadow_phases.get_mut(&view_light.retained_view_entity) else {
            continue;
        };
        let Some(pipeline_cache) = specialized_shadow_cache.get(&view_light.retained_view_entity)
        else {
            continue;
        };
        let source_light_entity = match *light_entity {
            LightEntity::Directional { light_entity, .. }
            | LightEntity::Point { light_entity, .. }
            | LightEntity::Spot { light_entity } => light_entity,
        };
        let visible_entities = shadow_visible_query
            .get(source_light_entity)
            .ok()
            .and_then(|s| s.subviews.get(&view_light.retained_view_entity))
            .map(|(_, v)| v);
        let Some(visible_meshes) = visible_entities.and_then(|v| v.get::<Mesh3d>()) else {
            continue;
        };
        for (render_entity, main_entity) in
            visible_meshes.entities_cpu_culling.iter().copied().chain(
                visible_meshes
                    .entities_gpu_culling
                    .iter()
                    .map(|(&main_entity, &render_entity)| (render_entity, main_entity)),
            )
        {
            if !crowd_batches.contains(render_entity) {
                continue;
            }
            let Some(&(pipeline_id, _, is_depth_only_opaque)) = pipeline_cache.get(&main_entity)
            else {
                continue;
            };
            if is_depth_only_opaque {
                continue;
            }
            let Some(mesh_instance) = render_mesh_instances.render_mesh_queue_data(main_entity)
            else {
                continue;
            };
            if !mesh_instance
                .flags()
                .contains(RenderMeshInstanceFlags::SHADOW_CASTER)
            {
                continue;
            }
            let mesh_layers = mesh_instance.render_layers.as_ref().unwrap_or_default();
            if !light_layers.intersects(mesh_layers) {
                continue;
            }
            let Some(material_instance) = render_material_instances.instances.get(&main_entity)
            else {
                continue;
            };
            let Some(material) = render_materials.get(material_instance.asset_id) else {
                continue;
            };
            let Some(mesh_slabs) = mesh_allocator.mesh_slabs(&mesh_instance.mesh_asset_id()) else {
                continue;
            };
            shadow_phase.remove(main_entity);
            shadow_phase.add(
                ShadowBatchSetKey {
                    pipeline: pipeline_id,
                    draw_function,
                    material_bind_group_index: Some(material.binding.group.0),
                    slabs: mesh_slabs,
                },
                ShadowBinKey {
                    asset_id: mesh_instance.mesh_asset_id().into(),
                },
                (render_entity, main_entity),
                mesh_instance.current_uniform_index,
                BinnedRenderPhaseType::UnbatchableMesh,
            );
        }
    }
}

#[inline]
fn encode_octa_normal(n: Vec3) -> [f32; 2] {
    let n = n.normalize_or(Vec3::Y);
    let denom = n.x.abs() + n.y.abs() + n.z.abs();
    let mut ox = n.x / denom.max(1e-6);
    let mut oy = n.y / denom.max(1e-6);
    if n.z < 0.0 {
        let tx = (1.0 - oy.abs()) * if ox >= 0.0 { 1.0 } else { -1.0 };
        let ty = (1.0 - ox.abs()) * if oy >= 0.0 { 1.0 } else { -1.0 };
        ox = tx;
        oy = ty;
    }
    [ox, oy]
}

#[derive(Clone, Copy)]
enum SongLimbPart {
    Torso,
    Head,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

struct ProtoVert {
    pos: Vec3,
    nrm: Vec3,
    uv: [f32; 2],
    color: [f32; 4], // [skin, primary_robe, sash/trousers, cap/boots]
    part: SongLimbPart,
}

fn append_box_part(
    verts: &mut Vec<ProtoVert>,
    indices: &mut Vec<u32>,
    center: Vec3,
    half: Vec3,
    color: [f32; 4],
    part: SongLimbPart,
) {
    let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
        (
            [0.0, 0.0, 1.0],
            [
                [-1.0, -1.0, 1.0],
                [1.0, -1.0, 1.0],
                [1.0, 1.0, 1.0],
                [-1.0, 1.0, 1.0],
            ],
        ),
        (
            [0.0, 0.0, -1.0],
            [
                [1.0, -1.0, -1.0],
                [-1.0, -1.0, -1.0],
                [-1.0, 1.0, -1.0],
                [1.0, 1.0, -1.0],
            ],
        ),
        (
            [1.0, 0.0, 0.0],
            [
                [1.0, -1.0, 1.0],
                [1.0, -1.0, -1.0],
                [1.0, 1.0, -1.0],
                [1.0, 1.0, 1.0],
            ],
        ),
        (
            [-1.0, 0.0, 0.0],
            [
                [-1.0, -1.0, -1.0],
                [-1.0, -1.0, 1.0],
                [-1.0, 1.0, 1.0],
                [-1.0, 1.0, -1.0],
            ],
        ),
        (
            [0.0, 1.0, 0.0],
            [
                [-1.0, 1.0, 1.0],
                [1.0, 1.0, 1.0],
                [1.0, 1.0, -1.0],
                [-1.0, 1.0, -1.0],
            ],
        ),
        (
            [0.0, -1.0, 0.0],
            [
                [-1.0, -1.0, -1.0],
                [1.0, -1.0, -1.0],
                [1.0, -1.0, 1.0],
                [-1.0, -1.0, 1.0],
            ],
        ),
    ];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    for (n, corners) in faces {
        let base = verts.len() as u32;
        for (ci, c) in corners.iter().enumerate() {
            verts.push(ProtoVert {
                pos: center + Vec3::new(c[0] * half.x, c[1] * half.y, c[2] * half.z),
                nrm: Vec3::from_array(n),
                uv: uvs[ci],
                color,
                part,
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// Synthesizes a clean articulated Northern Song citizen mesh (`216` vertices) and bakes its
/// `64`-frame (`4` clips × `16` frames) procedural Vertex Animation Position + Octahedral Normal
/// textures directly in memory (zero external asset bloat, sub-2 ms startup).
fn bake_song_citizen_vat_assets() -> (Mesh, Image, Image, VatParams) {
    let mut verts = Vec::with_capacity(240);
    let mut indices = Vec::with_capacity(360);

    // Sculpted layered Northern Song citizen silhouette (`1.72 m` tall):
    // 1. Boots + lower legs (`LeftLeg` / `RightLeg`)
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(-0.10, 0.08, 0.02),
        Vec3::new(0.065, 0.08, 0.11),
        [0.0, 0.0, 0.0, 1.0],
        SongLimbPart::LeftLeg,
    );
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.10, 0.08, 0.02),
        Vec3::new(0.065, 0.08, 0.11),
        [0.0, 0.0, 0.0, 1.0],
        SongLimbPart::RightLeg,
    );
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(-0.10, 0.42, 0.0),
        Vec3::new(0.085, 0.28, 0.095),
        [0.0, 0.65, 0.35, 0.0],
        SongLimbPart::LeftLeg,
    );
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.10, 0.42, 0.0),
        Vec3::new(0.085, 0.28, 0.095),
        [0.0, 0.65, 0.35, 0.0],
        SongLimbPart::RightLeg,
    );
    // 2. Layered Song robe torso, sash & collar (`Torso`)
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.0, 0.80, 0.0),
        Vec3::new(0.21, 0.17, 0.14),
        [0.0, 0.90, 0.10, 0.0],
        SongLimbPart::Torso,
    );
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.0, 0.95, 0.0),
        Vec3::new(0.22, 0.06, 0.145),
        [0.0, 0.0, 1.0, 0.0],
        SongLimbPart::Torso,
    );
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.0, 1.21, 0.0),
        Vec3::new(0.22, 0.21, 0.135),
        [0.0, 1.0, 0.0, 0.0],
        SongLimbPart::Torso,
    );
    // 3. Flowing Song sleeves + hands (`LeftArm` / `RightArm`)
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(-0.29, 1.13, 0.0),
        Vec3::new(0.078, 0.23, 0.088),
        [0.0, 1.0, 0.0, 0.0],
        SongLimbPart::LeftArm,
    );
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.29, 1.13, 0.0),
        Vec3::new(0.078, 0.23, 0.088),
        [0.0, 1.0, 0.0, 0.0],
        SongLimbPart::RightArm,
    );
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(-0.29, 0.86, 0.02),
        Vec3::new(0.055, 0.06, 0.055),
        [1.0, 0.0, 0.0, 0.0],
        SongLimbPart::LeftArm,
    );
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.29, 0.86, 0.02),
        Vec3::new(0.055, 0.06, 0.055),
        [1.0, 0.0, 0.0, 0.0],
        SongLimbPart::RightArm,
    );
    // 4. Head + Song scholar cap / hair bun (`Head`)
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.0, 1.54, 0.0),
        Vec3::new(0.115, 0.125, 0.118),
        [1.0, 0.0, 0.0, 0.0],
        SongLimbPart::Head,
    );
    append_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.0, 1.67, -0.01),
        Vec3::new(0.125, 0.055, 0.125),
        [0.0, 0.0, 0.45, 0.55],
        SongLimbPart::Head,
    );

    let vcount = verts.len();
    let mut frame_pos = vec![Vec3::ZERO; vcount * VAT_TOTAL_FRAMES];
    let mut frame_nrm = vec![Vec3::Y; vcount * VAT_TOTAL_FRAMES];
    let mut bbox_min = Vec3::splat(f32::MAX);
    let mut bbox_max = Vec3::splat(f32::MIN);

    for clip in 0..VAT_CLIP_COUNT {
        for f in 0..VAT_CLIP_FRAMES {
            let phase = (f as f32 / VAT_CLIP_FRAMES as f32) * TAU;
            let row = clip * VAT_CLIP_FRAMES + f;
            let (arm_swing, leg_swing, bob, torso_lean, head_yaw) = match clip {
                0 => (
                    0.06 * phase.sin(),
                    0.0,
                    0.012 * phase.sin(),
                    0.0,
                    0.14 * (phase * 0.5).sin(),
                ), // Idle
                1 => (
                    0.48 * phase.sin(),
                    0.52 * phase.sin(),
                    0.036 * (phase * 2.0).sin().abs(),
                    0.05,
                    0.04 * phase.cos(),
                ), // Walk
                2 => (
                    0.92 * phase.sin(),
                    0.88 * phase.sin(),
                    0.065 * (phase * 2.0).sin().abs(),
                    0.14,
                    0.0,
                ), // Run
                _ => (
                    0.34 * phase.sin() + 0.25,
                    0.04 * phase.sin(),
                    0.018 * phase.sin(),
                    0.03,
                    0.26 * phase.sin(),
                ), // Talk/Gesture
            };

            for (vi, v) in verts.iter().enumerate() {
                let (mut p, mut n) = (v.pos, v.nrm);
                match v.part {
                    SongLimbPart::LeftArm => {
                        let pivot = Vec3::new(-0.28, 1.36, 0.0);
                        let rot = Quat::from_rotation_x(-arm_swing);
                        p = pivot + rot * (p - pivot);
                        n = (rot * n).normalize();
                    }
                    SongLimbPart::RightArm => {
                        let pivot = Vec3::new(0.28, 1.36, 0.0);
                        let rot = Quat::from_rotation_x(arm_swing);
                        p = pivot + rot * (p - pivot);
                        n = (rot * n).normalize();
                    }
                    SongLimbPart::LeftLeg => {
                        let pivot = Vec3::new(-0.10, 0.72, 0.0);
                        let rot = Quat::from_rotation_x(leg_swing);
                        p = pivot + rot * (p - pivot);
                        n = (rot * n).normalize();
                    }
                    SongLimbPart::RightLeg => {
                        let pivot = Vec3::new(0.10, 0.72, 0.0);
                        let rot = Quat::from_rotation_x(-leg_swing);
                        p = pivot + rot * (p - pivot);
                        n = (rot * n).normalize();
                    }
                    SongLimbPart::Head => {
                        let pivot = Vec3::new(0.0, 1.44, 0.0);
                        let rot = Quat::from_rotation_y(head_yaw);
                        p = pivot + rot * (p - pivot);
                        n = (rot * n).normalize();
                    }
                    SongLimbPart::Torso => {}
                }
                if torso_lean != 0.0 {
                    let pivot = Vec3::new(0.0, 0.75, 0.0);
                    let rot = Quat::from_rotation_x(torso_lean);
                    p = pivot + rot * (p - pivot);
                    n = (rot * n).normalize();
                }
                p.y = (p.y + bob).max(0.0);
                bbox_min = bbox_min.min(p);
                bbox_max = bbox_max.max(p);
                frame_pos[row * vcount + vi] = p;
                frame_nrm[row * vcount + vi] = n;
            }
        }
    }

    let extent = (bbox_max - bbox_min).max(Vec3::splat(1e-4));
    let mut pos_bytes = Vec::with_capacity(vcount * VAT_TOTAL_FRAMES * 16);
    let mut nrm_bytes = Vec::with_capacity(vcount * VAT_TOTAL_FRAMES * 16);
    for i in 0..(vcount * VAT_TOTAL_FRAMES) {
        let p = (frame_pos[i] - bbox_min) / extent;
        for c in [p.x, p.y, p.z, 1.0_f32] {
            pos_bytes.extend_from_slice(&c.to_le_bytes());
        }
        let oct = encode_octa_normal(frame_nrm[i]);
        for c in [oct[0], oct[1], 0.0_f32, 1.0_f32] {
            nrm_bytes.extend_from_slice(&c.to_le_bytes());
        }
    }

    let vat_sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        ..default()
    });
    let mut vat_pos_tex = Image::new(
        Extent3d {
            width: vcount as u32,
            height: VAT_TOTAL_FRAMES as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pos_bytes,
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    );
    vat_pos_tex.sampler = vat_sampler.clone();

    let mut vat_nrm_tex = Image::new(
        Extent3d {
            width: vcount as u32,
            height: VAT_TOTAL_FRAMES as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        nrm_bytes,
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    );
    vat_nrm_tex.sampler = vat_sampler;

    let mut positions = Vec::with_capacity(vcount);
    let mut normals = Vec::with_capacity(vcount);
    let mut uvs = Vec::with_capacity(vcount);
    let mut uvs_b = Vec::with_capacity(vcount);
    let mut colors = Vec::with_capacity(vcount);
    for (vi, v) in verts.iter().enumerate() {
        positions.push(v.pos.to_array());
        normals.push(v.nrm.to_array());
        uvs.push(v.uv);
        uvs_b.push([(vi as f32 + 0.5) / vcount as f32, 0.0]);
        colors.push(v.color);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uvs_b);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));

    let vat_params = VatParams {
        bbox_min: bbox_min.extend(0.0),
        bbox_max: bbox_max.extend(0.0),
        tex_info: Vec4::new(
            vcount as f32,
            VAT_TOTAL_FRAMES as f32,
            1.0 / vcount as f32,
            1.0 / VAT_TOTAL_FRAMES as f32,
        ),
    };

    (mesh, vat_pos_tex, vat_nrm_tex, vat_params)
}

#[inline]
const fn pack_rgba8(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16) | (0xffu32 << 24)
}

/// Historical Northern Song civilian/scholar/merchant/constable robe palettes (skin, robe, sash, boots/cap).
const SONG_VAT_PALETTES: [[u32; 4]; 8] = [
    [
        pack_rgba8(216, 178, 148),
        pack_rgba8(74, 96, 118),
        pack_rgba8(54, 44, 36),
        pack_rgba8(34, 32, 30),
    ], // Indigo-slate citizen
    [
        pack_rgba8(210, 172, 142),
        pack_rgba8(146, 128, 96),
        pack_rgba8(78, 60, 44),
        pack_rgba8(42, 36, 30),
    ], // Hemp-ochre farmer/porter
    [
        pack_rgba8(222, 184, 156),
        pack_rgba8(82, 116, 102),
        pack_rgba8(168, 140, 88),
        pack_rgba8(32, 34, 36),
    ], // Celadon-jade scholar
    [
        pack_rgba8(208, 168, 138),
        pack_rgba8(126, 72, 62),
        pack_rgba8(64, 42, 36),
        pack_rgba8(36, 30, 28),
    ], // Cinnabar-rust merchant
    [
        pack_rgba8(218, 180, 150),
        pack_rgba8(172, 166, 152),
        pack_rgba8(72, 86, 102),
        pack_rgba8(38, 36, 36),
    ], // Unbleached linen Taoist/scribe
    [
        pack_rgba8(202, 164, 136),
        pack_rgba8(64, 78, 68),
        pack_rgba8(116, 86, 52),
        pack_rgba8(30, 30, 28),
    ], // Pine-moss woodsman
    [
        pack_rgba8(214, 176, 148),
        pack_rgba8(98, 86, 112),
        pack_rgba8(152, 122, 74),
        pack_rgba8(34, 30, 34),
    ], // Plum-violet silk merchant
    [
        pack_rgba8(206, 168, 140),
        pack_rgba8(142, 96, 56),
        pack_rgba8(58, 46, 36),
        pack_rgba8(36, 32, 28),
    ], // Umber-amber monastic/courier
];

struct VatBatchSlot {
    entity: Entity,
    buffer: Handle<ShaderBuffer>,
}

/// Wave-15 (`W15-4`): Per-citizen Tier-1 VAT animation state supporting hysteresis clip selection,
/// smooth dual-clip crossfading, exponential yaw/slope smoothing, and exact TAA motion deltas.
#[derive(Clone, Copy, Debug)]
pub struct VatAgentAnimState {
    pub clip: u8,
    pub prev_clip: u8,
    pub cycle01: f32,
    pub prev_cycle01: f32,
    pub crossfade_weight: f32,
    pub last_sim_phase_u16: u16,
    pub smooth_yaw: f32,
    pub smooth_slope_pitch: f32,
    pub prev_world_xz: [f32; 2],
    pub initialized: bool,
}

impl Default for VatAgentAnimState {
    fn default() -> Self {
        Self {
            clip: 0,
            prev_clip: 0,
            cycle01: 0.0,
            prev_cycle01: 0.0,
            crossfade_weight: 0.0,
            last_sim_phase_u16: 0,
            smooth_yaw: 0.0,
            smooth_slope_pitch: 0.0,
            prev_world_xz: [0.0, 0.0],
            initialized: false,
        }
    }
}

#[derive(Resource, Default)]
pub struct SongCrowdVatState {
    mesh: Option<Handle<Mesh>>,
    vat_pos_tex: Option<Handle<Image>>,
    vat_nrm_tex: Option<Handle<Image>>,
    vat_params: VatParams,
    batches: Vec<VatBatchSlot>,
    agent_states: Vec<VatAgentAnimState>,
    last_integrated_tick: Option<u64>,
    pub active_arena_center_xz_m: [f32; 2],
    pub visible_vat_citizens: usize,
    pub mv_bit31_enabled_count: usize,
    pub active_gpu_batches: usize,
    pub culled_near_camera: usize,
    pub culled_water_foliage: usize,
    pub culled_tier2_horizon: usize,
}

/// Shortest-arc signed angular difference wrapped strictly into `[-PI, PI]`.
#[inline]
#[must_use]
pub fn shortest_arc_rad(delta: f32) -> f32 {
    if !delta.is_finite() {
        return 0.0;
    }
    let wrapped = delta - TAU * ((delta + PI) / TAU).floor();
    wrapped.clamp(-PI, PI)
}

/// Wave-15 (`W15-4`): Hysteresis-guarded Tier-1 VAT clip selection (`0=Idle, 1=Walk, 2=Run, 3=Talk`).
/// Eliminates single-frame clip chatter when speed hovers near `Walk` (`0.16..0.30 m/s`) or `Run`
/// (`2.35..2.95 m/s`) boundaries.
#[inline]
#[must_use]
pub fn select_vat_clip_with_hysteresis(
    prev_clip: u8,
    speed_mps: f32,
    anim_state: u8,
    agent_idx: usize,
) -> u8 {
    let idle_clip = if (agent_idx & 3) == 0 { 3u8 } else { 0u8 };
    let spd = if speed_mps.is_finite() {
        speed_mps.max(0.0)
    } else {
        0.0
    };
    match prev_clip {
        2 => {
            if spd > VAT_RUN_EXIT_MPS || (anim_state == ANIM_RUN && spd > 1.80) {
                2
            } else if spd <= VAT_WALK_EXIT_MPS && anim_state == ANIM_IDLE {
                idle_clip
            } else {
                1
            }
        }
        1 => {
            if spd >= VAT_RUN_ENTER_MPS || (anim_state == ANIM_RUN && spd >= VAT_RUN_EXIT_MPS) {
                2
            } else if spd <= VAT_WALK_EXIT_MPS {
                idle_clip
            } else {
                1
            }
        }
        _ => {
            if spd >= VAT_RUN_ENTER_MPS || (anim_state == ANIM_RUN && spd >= VAT_RUN_EXIT_MPS) {
                2
            } else if spd >= VAT_WALK_ENTER_MPS
                || (anim_state != ANIM_IDLE && spd > VAT_WALK_EXIT_MPS)
            {
                1
            } else {
                idle_clip
            }
        }
    }
}

/// Wave-15 (`W15-4`): `height_scale`-normalized stride cadence (`cycles_per_sec = speed_mps / (stride_m * height_scale)`),
/// keeping tall and petite Tier-1 VAT citizens velocity-locked to ground travel without foot skating.
#[inline]
#[must_use]
pub fn vat_stride_cycles_per_sec(clip_idx: u8, speed_mps: f32, height_scale: f32) -> f32 {
    let h = if height_scale.is_finite() {
        height_scale.clamp(0.75, 1.35)
    } else {
        1.0
    };
    let spd = if speed_mps.is_finite() {
        speed_mps.max(0.0)
    } else {
        0.0
    };
    match clip_idx {
        0 => 0.26,
        1 => (spd / (VAT_WALK_STRIDE_M * h)).clamp(0.40, 1.65),
        2 => (spd / (VAT_RUN_STRIDE_M * h)).clamp(0.70, 2.05),
        _ => 0.36,
    }
}

/// Wave-15 (`W15-4`): Exponentially smooths citizen facing yaw along shortest arc, returning
/// `(new_yaw, delta_yaw_rad)` for smooth turns and accurate TAA rotational motion vectors.
#[inline]
#[must_use]
pub fn smooth_vat_yaw(prev_yaw: f32, target_yaw: f32, dt_sec: f32) -> (f32, f32) {
    let dt = if dt_sec.is_finite() {
        dt_sec.clamp(0.0, 0.25)
    } else {
        0.0
    };
    if dt <= 0.0 {
        return (prev_yaw, 0.0);
    }
    let diff = shortest_arc_rad(target_yaw - prev_yaw);
    let alpha = 1.0 - (-dt / VAT_YAW_SMOOTH_TAU_S).exp();
    let step = diff * alpha;
    let next = shortest_arc_rad(prev_yaw + step);
    (next, step)
}

/// Wave-15 (`W15-4`): Samples terrain height (`m`) at `(x_mm, z_mm)` inside core hub or overland continent.
#[inline]
fn sample_vat_ground_height_m(
    scene: &SettlementScene,
    hub_half_mm: i32,
    x_mm: i32,
    z_mm: i32,
) -> f32 {
    if x_mm.abs() <= hub_half_mm && z_mm.abs() <= hub_half_mm {
        scene.terrain_height_at(x_mm, z_mm, 30_000).0 as f32 * 0.001
    } else {
        scene.ground_height_mm(x_mm, z_mm) as f32 * 0.001
    }
}

/// Wave-15 (`W15-4`): Computes forward terrain slope pitch (`rad`, positive uphill) along the citizen's
/// facing direction `(sin(yaw), cos(yaw))` over a `0.90 m` stride footprint.
#[inline]
#[must_use]
pub fn sample_vat_terrain_slope_pitch_rad(
    scene: &SettlementScene,
    hub_half_mm: i32,
    x_mm: i32,
    z_mm: i32,
    yaw_rad: f32,
) -> f32 {
    let probe_mm = 450.0_f32;
    let dx_mm = (yaw_rad.sin() * probe_mm).round() as i32;
    let dz_mm = (yaw_rad.cos() * probe_mm).round() as i32;
    let h_ahead = sample_vat_ground_height_m(scene, hub_half_mm, x_mm + dx_mm, z_mm + dz_mm);
    let h_behind = sample_vat_ground_height_m(scene, hub_half_mm, x_mm - dx_mm, z_mm - dz_mm);
    ((h_ahead - h_behind) / 0.90).atan().clamp(-0.45, 0.45)
}

/// Wave-15 (`W15-4`): Packs `CrowdInstance.flags_lod` (`[u32; 4]`) matching `crowd_vat.wesl`:
/// - `flags_lod[0]`: bit-31 `VAT_FLAG_MOTION_VECTORS_BIT` (`0x8000_0000`) + faction/LOD/fade
/// - `flags_lod[1]`: outgoing dual-clip 8.8 frame (`0..15`), crossfade weight u8 (`16..23`), slope pitch i8 (`24..31`)
/// - `flags_lod[2]`: world-space root translation delta `(dx_u16, dz_u16)` (`32768` = exact `0.0 m`)
/// - `flags_lod[3]`: `(phase_delta_u16, delta_yaw_u16)` (`32768` = exact `0.0 rad`)
#[allow(clippy::too_many_arguments)]
#[inline]
#[must_use]
pub fn pack_vat_flags_lod(
    faction: u8,
    lod_tier: u32,
    fade_u8: u32,
    prev_clip_frame: f32,
    crossfade_weight: f32,
    slope_pitch_rad: f32,
    delta_world_xz_m: [f32; 2],
    phase_delta_frames: f32,
    delta_yaw_rad: f32,
) -> [u32; 4] {
    let f0 = VAT_FLAG_MOTION_VECTORS_BIT
        | u32::from(faction)
        | ((lod_tier & 0xff) << 8)
        | ((fade_u8 & 0xff) << 16);

    let prev_f_q16 = if prev_clip_frame.is_finite() {
        (prev_clip_frame.max(0.0) * 256.0)
            .round()
            .clamp(0.0, 65_535.0) as u32
    } else {
        0
    };
    let xfade_u8 = if crossfade_weight.is_finite() {
        (crossfade_weight.clamp(0.0, 1.0) * 255.0).round() as u32
    } else {
        0
    };
    let slope_i8 = if slope_pitch_rad.is_finite() {
        ((slope_pitch_rad.clamp(-0.50, 0.50) / 0.50) * 127.0)
            .round()
            .clamp(-127.0, 127.0) as i8
    } else {
        0
    };
    let f1 = prev_f_q16 | ((xfade_u8 & 0xff) << 16) | (u32::from(slope_i8 as u8) << 24);

    let quant_half_m = |d: f32| -> u32 {
        let v = if d.is_finite() {
            d.clamp(-0.50, 0.50)
        } else {
            0.0
        };
        (((v / 0.50) * 32_767.0).round() as i32 + 32_768).clamp(0, 65_535) as u32
    };
    let f2 = quant_half_m(delta_world_xz_m[0]) | (quant_half_m(delta_world_xz_m[1]) << 16);

    let phase_u16 = if phase_delta_frames.is_finite() {
        ((phase_delta_frames.clamp(0.0, 2.0) / 2.0) * 65_535.0).round() as u32
    } else {
        0
    };
    let dyaw = shortest_arc_rad(delta_yaw_rad);
    let yaw_u16 = (((dyaw / PI) * 32_767.0).round() as i32 + 32_768).clamp(0, 65_535) as u32;
    let f3 = (phase_u16 & 0xffff) | ((yaw_u16 & 0xffff) << 16);

    [f0, f1, f2, f3]
}

/// Steps a single Tier-1 VAT citizen's animation state (hysteresis clip switch, smooth dual-clip
/// crossfade, `height_scale`-normalized cadence, smoothed yaw, slope pitch, and TAA motion deltas)
/// and returns `(clip_frame_a, clip_frame_b, clip_blend, smooth_yaw, flags_lod)`.
#[allow(clippy::too_many_arguments)]
pub fn step_vat_agent_anim_state(
    st: &mut VatAgentAnimState,
    agent_idx: usize,
    faction: u8,
    lod_tier: u32,
    fade_u8: u32,
    world_xz: [f32; 2],
    target_yaw: f32,
    target_slope_pitch: f32,
    speed_mps: f32,
    anim_state: u8,
    cur_sim_phase: u16,
    base_height_scale: f32,
    frames_per_clip: usize,
    dt_sec: f32,
) -> (f32, f32, f32, f32, [u32; 4]) {
    let fpc_f = frames_per_clip.max(1) as f32;
    let dt = if dt_sec.is_finite() {
        dt_sec.clamp(0.0, 0.25)
    } else {
        0.0
    };

    let (delta_yaw, delta_xz) = if !st.initialized {
        st.clip = select_vat_clip_with_hysteresis(st.clip, speed_mps, anim_state, agent_idx);
        st.prev_clip = st.clip;
        st.crossfade_weight = 0.0;
        st.smooth_yaw = shortest_arc_rad(target_yaw);
        st.smooth_slope_pitch = target_slope_pitch.clamp(-0.45, 0.45);
        st.prev_world_xz = world_xz;
        st.last_sim_phase_u16 = cur_sim_phase;
        st.initialized = true;
        (0.0_f32, [0.0_f32, 0.0_f32])
    } else {
        let (next_yaw, d_yaw) = smooth_vat_yaw(st.smooth_yaw, target_yaw, dt);
        st.smooth_yaw = next_yaw;
        if dt > 0.0 {
            let slope_alpha = 1.0 - (-dt / VAT_SLOPE_SMOOTH_TAU_S).exp();
            st.smooth_slope_pitch +=
                (target_slope_pitch.clamp(-0.45, 0.45) - st.smooth_slope_pitch) * slope_alpha;
        }
        let raw_dx = world_xz[0] - st.prev_world_xz[0];
        let raw_dz = world_xz[1] - st.prev_world_xz[1];
        // Ignore large toroidal lattice wrap jumps (> 2 m) so wrapped citizens don't streak TAA.
        let d_xz = if dt > 0.0 && raw_dx.hypot(raw_dz) <= 2.0 {
            [raw_dx, raw_dz]
        } else {
            [0.0, 0.0]
        };
        st.prev_world_xz = world_xz;
        (d_yaw, d_xz)
    };

    let target_clip = select_vat_clip_with_hysteresis(st.clip, speed_mps, anim_state, agent_idx);
    if target_clip != st.clip {
        st.prev_clip = st.clip;
        st.prev_cycle01 = st.cycle01;
        st.clip = target_clip;
        st.crossfade_weight = 1.0;
    } else if dt > 0.0 && st.crossfade_weight > 0.0 {
        st.crossfade_weight = (st.crossfade_weight - dt / VAT_CROSSFADE_DURATION_S).max(0.0);
    }

    let cur_rate = vat_stride_cycles_per_sec(st.clip, speed_mps, base_height_scale);
    let prev_cycle = st.cycle01;
    // Drive locomotion cadence directly from `height_scale`-normalized `cur_rate` so tall/petite
    // citizens step without skating while keeping monotonic forward phase advance (`N5` + `W15-4`).
    let next_cycle01 = step_monotonic_vat_phase_cycle(
        prev_cycle,
        cur_sim_phase,
        cur_sim_phase,
        dt,
        cur_rate,
        false,
    );
    st.cycle01 = next_cycle01;
    st.last_sim_phase_u16 = cur_sim_phase;

    if dt > 0.0 && st.crossfade_weight > 0.0 {
        let out_rate = vat_stride_cycles_per_sec(st.prev_clip, speed_mps, base_height_scale);
        st.prev_cycle01 = (st.prev_cycle01 + dt * out_rate).rem_euclid(1.0);
    }

    let cycle_delta = if dt > 0.0 {
        (next_cycle01 - prev_cycle).rem_euclid(1.0)
    } else {
        0.0
    };
    let phase_delta_frames = (cycle_delta * fpc_f).clamp(0.0, 2.0);

    let f_in_clip = (next_cycle01 * fpc_f).rem_euclid(fpc_f);
    let f0 = f_in_clip.floor();
    let f1 = (f0 + 1.0) % fpc_f;
    let base_row = (usize::from(st.clip) * frames_per_clip.max(1)) as f32;

    let prev_f_in_clip = (st.prev_cycle01 * fpc_f).rem_euclid(fpc_f);
    let prev_clip_frame =
        (usize::from(st.prev_clip) * frames_per_clip.max(1)) as f32 + prev_f_in_clip;

    let flags_lod = pack_vat_flags_lod(
        faction,
        lod_tier,
        fade_u8,
        prev_clip_frame,
        st.crossfade_weight,
        st.smooth_slope_pitch,
        delta_xz,
        phase_delta_frames,
        delta_yaw,
    );

    (
        base_row + f0,
        base_row + f1,
        f_in_clip - f0,
        st.smooth_yaw,
        flags_lod,
    )
}

/// Evaluates arena-edge clearance (`m`) inside the moving `(focus_x_m, focus_z_m) ± 246 m` VAT
/// window, bounded only by the outer playable continent border (`±11.8 km`, `N5`).
#[inline]
#[must_use]
pub fn vat_moving_arena_edge_clearance_m(
    x_m: f32,
    z_m: f32,
    focus_x_m: f32,
    focus_z_m: f32,
    continent_half_m: f32,
) -> f32 {
    let local_clear = (VAT_MOVING_ARENA_HALF_M - (x_m - focus_x_m).abs())
        .min(VAT_MOVING_ARENA_HALF_M - (z_m - focus_z_m).abs());
    let world_clear = (continent_half_m - x_m.abs()).min(continent_half_m - z_m.abs());
    local_clear.min(world_clear)
}

/// Projects a Tier-1 agent coordinate `(raw_x_mm, raw_z_mm)` onto the toroidal `720 m` lattice
/// centered on `(focus_x_mm, focus_z_mm)`. Because the `±360 m` wrap seam lies strictly outside
/// `VAT_TIER2_CULL_RADIUS_M` (`185 m`), every visible citizen (`< 185 m`) preserves continuous
/// motion across `(0, 0)`, the `248 m` hub seam, countryside villages, and outer cities (`N5`).
#[inline]
#[must_use]
pub fn wrap_tier1_agent_to_moving_arena_mm(
    raw_x_mm: i32,
    raw_z_mm: i32,
    focus_x_mm: i32,
    focus_z_mm: i32,
) -> (i32, i32) {
    let half = VAT_TOROIDAL_LATTICE_PERIOD_MM / 2;
    let wx = focus_x_mm.saturating_add(
        raw_x_mm
            .saturating_sub(focus_x_mm)
            .saturating_add(half)
            .rem_euclid(VAT_TOROIDAL_LATTICE_PERIOD_MM)
            - half,
    );
    let wz = focus_z_mm.saturating_add(
        raw_z_mm
            .saturating_sub(focus_z_mm)
            .saturating_add(half)
            .rem_euclid(VAT_TOROIDAL_LATTICE_PERIOD_MM)
            - half,
    );
    (wx, wz)
}

/// Advances a VAT citizen's normalized clip cycle `[0.0, 1.0)` monotonically without multiplying
/// wall-clock `t_sec` by changing `cycles_per_sec` (eliminating speed-change leg strobing, `N5`).
#[inline]
#[must_use]
pub fn step_monotonic_vat_phase_cycle(
    prev_cycle01: f32,
    prev_sim_phase_u16: u16,
    cur_sim_phase_u16: u16,
    dt_sec: f32,
    cycles_per_sec: f32,
    is_locomotion_clip: bool,
) -> f32 {
    let dt = if dt_sec.is_finite() {
        dt_sec.clamp(0.0, 0.25)
    } else {
        0.0
    };
    let rate = if cycles_per_sec.is_finite() {
        cycles_per_sec.clamp(0.0, 4.0)
    } else {
        0.0
    };
    let sim_delta_u16 = cur_sim_phase_u16.wrapping_sub(prev_sim_phase_u16);
    let delta_cycles = if is_locomotion_clip && sim_delta_u16 > 0 && sim_delta_u16 < 16_384 {
        f32::from(sim_delta_u16) / 65_536.0
    } else {
        dt * rate
    };
    (prev_cycle01 + delta_cycles).rem_euclid(1.0)
}

#[inline]
fn smoothstep01(edge0: f32, edge1: f32, x: f32) -> f32 {
    if (edge1 - edge0).abs() < 1e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Perspective `[F10]` near-camera cull/fade guard for GPU-VAT crowd instances (`VIS-10`).
///
/// Measures exact 3D distance from `cam_pos` to the citizen's vertical spine segment
/// (`y + 0.15 m .. y + 1.72 m`) so head, shoulders, and torso within `VAT_NEAR_CAM_CULL_M`
/// (`0.96 m`, covering `0.15–0.90 m`) are culled cleanly before reaching the GPU instance buffer.
/// Isometric ortho cameras are unaffected (`Some(1.0)`).
pub fn vat_near_camera_scale_factor(
    world_pos: Vec3,
    cam_pos: Option<Vec3>,
    is_perspective: bool,
) -> Option<f32> {
    if !is_perspective {
        return Some(1.0);
    }
    let Some(eye) = cam_pos else {
        return Some(1.0);
    };
    let spine_y = eye.y.clamp(world_pos.y + 0.15, world_pos.y + 1.72);
    let closest = Vec3::new(world_pos.x, spine_y, world_pos.z);
    let dist = eye.distance(closest);
    if dist < VAT_NEAR_CAM_CULL_M {
        return None;
    }
    if dist >= VAT_NEAR_CAM_FADE_END_M {
        return Some(1.0);
    }
    // Keep scale > 0.1 so `crowd_vat.wesl`'s `select(1.0, height_scale, height_scale > 0.1)`
    // smoothly tapers entering citizens without snapping.
    let fade = smoothstep01(VAT_NEAR_CAM_CULL_M, VAT_NEAR_CAM_FADE_END_M, dist);
    Some(0.28 + 0.72 * fade)
}

/// Smooth Tier-1 <-> Tier-2 horizon and arena-edge transition curve (`VIS-11`).
///
/// Returns `None` once smoothly faded into Tier-2 abstract crowds, or `Some((scale_mult, lod_tier,
/// fade_u8))` where `scale_mult` stays strictly in `[0.22, 1.0]` (`> 0.1` shader guard) so
/// citizens smoothly taper at distance rather than hard-popping in or out.
pub fn vat_tier1_to_tier2_transition(
    dist_from_focus_m: f32,
    arena_edge_clearance_m: f32,
) -> Option<(f32, u32, u32)> {
    if arena_edge_clearance_m <= 0.0 || dist_from_focus_m >= VAT_TIER2_CULL_RADIUS_M {
        return None;
    }
    let radial = 1.0
        - smoothstep01(
            VAT_TIER1_FULL_RADIUS_M,
            VAT_TIER2_CULL_RADIUS_M,
            dist_from_focus_m,
        );
    let edge = smoothstep01(0.0, VAT_ARENA_EDGE_FADE_M, arena_edge_clearance_m);
    let vis = radial.min(edge);
    if vis <= 0.02 {
        return None;
    }
    let scale_mult = 0.22 + 0.78 * vis;
    let lod_tier = if vis < 0.85 { 2 } else { 1 };
    let fade_u8 = (vis * 255.0).round().clamp(1.0, 255.0) as u32;
    Some((scale_mult, lod_tier, fade_u8))
}

/// Shoreline, canal, pond, creek, ocean-harbor, willow/tree-trunk, rock, and background-shell
/// exclusion filter (`VIS-11`) keeping macro VAT crowds dry and clear of trunks.
pub fn vat_citizen_blocked_by_water_or_foliage(
    scene: &SettlementScene,
    x_mm: i32,
    z_mm: i32,
) -> bool {
    // 1. Qinghe Grand Canal + shoreline bank buffer (exempt bridges & timber mooring piers)
    if x_mm.abs() <= SettlementScene::CANAL_HALF_LENGTH_MM
        && z_mm > scene.canal_min_z - 900
        && z_mm < scene.canal_max_z + 900
    {
        let on_bridge = scene
            .bridges
            .iter()
            .any(|b| x_mm >= b.min_x + 400 && x_mm <= b.max_x - 400);
        let on_pier = scene.piers.iter().any(|p| {
            x_mm >= p.min_x + 350
                && x_mm <= p.max_x - 350
                && z_mm >= p.min_z - 150
                && z_mm <= p.max_z + 150
        });
        if !on_bridge && !on_pier {
            return true;
        }
    }

    // 2. Qixia Scholar Lotus Pond + 0.9 m shoreline bank (exempt stepping causeway & gazebo)
    let pond = &scene.pond;
    if x_mm >= pond.min_x - 900
        && x_mm <= pond.max_x + 900
        && z_mm >= pond.min_z - 900
        && z_mm <= pond.max_z + 900
    {
        let on_causeway = (18_300..=20_700).contains(&x_mm);
        let gdx = i64::from(x_mm - 19_500);
        let gdz = i64::from(z_mm - 34_000);
        let on_gazebo = gdx * gdx + gdz * gdz <= 2_900i64 * 2_900i64;
        if !on_causeway && !on_gazebo {
            return true;
        }
    }

    // 3. Open-world woodland creeks (`翠溪生态河谷`, exempt stone arch highway bridge)
    for ck in &scene.woodland_creeks {
        if x_mm >= ck.min_x - 850
            && x_mm <= ck.max_x + 850
            && z_mm >= ck.min_z - 850
            && z_mm <= ck.max_z + 850
        {
            let on_creek_bridge = x_mm >= ck.bridge_min_x + 350 && x_mm <= ck.bridge_max_x - 350;
            if !on_creek_bridge {
                return true;
            }
        }
    }

    // 4. Quanzhou Maritime Port deep-water harbor bay (exempt twin deep-water timber jetties)
    let on_quanzhou_jetty = ((36_500..=43_500).contains(&x_mm)
        || (64_500..=71_500).contains(&x_mm))
        && z_mm >= -193_500;
    if (-20_000..=128_000).contains(&x_mm)
        && (-280_000..=-167_200).contains(&z_mm)
        && !on_quanzhou_jetty
    {
        return true;
    }

    // 5. Qilian Wilds canyon river & crescent desert oasis water basin
    if scene.geo_field.contains_mm(x_mm, z_mm) {
        let x_m = x_mm as f32 * 0.001;
        let z_m = z_mm as f32 * 0.001;
        if (z_m - river_center_z(x_m)).abs() < river_half_width(x_m) + 1.0 {
            return true;
        }
        if scene
            .geo_field
            .sample_height_mm(x_mm, z_mm)
            .is_some_and(|h| (h as f32 * 0.001) <= GEO_OASIS_WATER_Y_M + 0.12)
        {
            return true;
        }
    }

    // 6. Lin'an West Lake shoreline / water exclusion (uses exact surveyed `linan::walkable`)
    if scene.region_at(x_mm, z_mm) == WorldRegionId::LinanWestLake
        && !linan::walkable(x_mm, z_mm, 420)
    {
        return true;
    }

    // 7. Tree trunks (especially weeping willows lining canals & lakes) so VAT citizens never clip trunks
    for tree in &scene.trees {
        let dx = x_mm - tree.x_mm;
        if dx.abs() > 1_450 {
            continue;
        }
        let dz = z_mm - tree.z_mm;
        if dz.abs() > 1_450 {
            continue;
        }
        let scaled_r = (VAT_TREE_TRUNK_BASE_CLEAR_MM * tree.scale_bps / 10_000).clamp(720, 1_350);
        let clear_r = if tree.kind == TreeKind::Willow {
            scaled_r.max(VAT_WILLOW_TRUNK_CLEAR_MM)
        } else {
            scaled_r
        };
        if i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz)
            < i64::from(clear_r) * i64::from(clear_r)
        {
            return true;
        }
    }

    // 8. Solid landscape boulders / Taihu rocks
    for rk in &scene.rocks {
        let dx = x_mm - rk.x_mm;
        if dx.abs() > 1_150 {
            continue;
        }
        let dz = z_mm - rk.z_mm;
        if dz.abs() > 1_150 {
            continue;
        }
        let r_mm = (780 * rk.scale_bps / 10_000).clamp(680, 1_100);
        if i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz)
            < i64::from(r_mm) * i64::from(r_mm)
        {
            return true;
        }
    }

    // 9. ALL core-hub buildings (both background shells AND walkable cutaway interiors, `ODY-V3`)
    for b in &scene.buildings {
        if x_mm >= b.min_x - 350
            && x_mm <= b.max_x + 350
            && z_mm >= b.min_z - 350
            && z_mm <= b.max_z + 350
        {
            return true;
        }
    }

    // 10. Ground-floor masonry/courtyard walls (`height >= 0.9 m`, e.g. Qixia & Suzhou garden walls, `ODY-V3`)
    for w in &scene.walls {
        if w.floor_level != 0 || w.height_mm < 900 {
            continue;
        }
        if x_mm >= w.min_x - 400
            && x_mm <= w.max_x + 400
            && z_mm >= w.min_z - 400
            && z_mm <= w.max_z + 400
        {
            return true;
        }
    }

    // 11. All 18 outer macro-city M102 cutaway interior footprints (`ODY-V3`)
    for mi in &scene.macro_interiors {
        if x_mm >= mi.footprint_min_x_mm - 550
            && x_mm <= mi.footprint_max_x_mm + 550
            && z_mm >= mi.footprint_min_z_mm - 550
            && z_mm <= mi.footprint_max_z_mm + 550
        {
            return true;
        }
    }

    // 12. All 54 outer macro-city `MacroCivicAnnex` pavilions (`ODY-V3`)
    for &[ax0, ax1, az0, az1] in cached_macro_civic_annex_boxes_mm() {
        if x_mm >= ax0 && x_mm <= ax1 && z_mm >= az0 && z_mm <= az1 {
            return true;
        }
    }

    // 13. Jingdezhen freestanding kilns, Superintendent Hall & porcelain drying racks (`ODY-V3`)
    for &(rx0, rx1, rz0, rz1) in crate::wave5a_render::JINGDEZHEN_VAT_EXCLUSION_BOXES_MM {
        if x_mm >= rx0 && x_mm <= rx1 && z_mm >= rz0 && z_mm <= rz1 {
            return true;
        }
    }

    false
}

/// Explicit local macro-city harbor/river/canal water-plane AABBs `(min_x_mm, max_x_mm, min_z_mm, max_z_mm)`
/// inside flattened outer macro pads where `sample_song_macro_geology.is_water` is `false` (`V6b`).
const MACRO_CITY_WATER_EXCLUSION_BOXES_MM: &[(i32, i32, i32, i32)] = &[
    // R15 Chengdu Jinjiang River (`(-3200, 1650 + 35)`, `192 × 24.5 m`)
    (-3_298_000, -3_102_000, 1_671_000, 1_699_000),
    // R16 Dunhuang Crescent Oasis (`(-4800 + 22, -2100 + 4)`, `23.5 × 17.5 m`)
    (-4_791_000, -4_765_000, -2_106_000, -2_086_000),
    // R17 Luoyang Yi River (`(-1450, -1600)`, `68 × 8.8 m`)
    (-1_486_000, -1_414_000, -1_606_000, -1_594_000),
    // R18 Yangzhou Grand Canal (`(2100, 650)`, `18.6 × 78 m`)
    (2_089_000, 2_111_000, 609_000, 691_000),
    // R20 Guangzhou Pearl River Harbor (`(1600, 4600 + 25)`, `78 × 42 m`)
    (1_559_000, 1_641_000, 4_602_000, 4_648_000),
    // R24 Baidi Three Gorges Yangtze (`(-1850, 2650 + 44)`, `154 × 66 m`)
    (-1_930_000, -1_770_000, 2_659_000, 2_729_000),
    // R25 Jingdezhen Chang River (`(3600, 2400 + 50)`, `148 × 52 m`)
    (3_522_000, 3_678_000, 2_422_000, 2_480_000),
    // R26 Wuchang Yangtze-Han Confluence (`(-400, 1750 + 46.5)`, `156 × 62 m`)
    (-482_000, -318_000, 1_765_000, 1_832_000),
    // R28 Bianhe Canal Lock (`(1450, -1600 - 39)`, `156 × 56 m`)
    (1_369_000, 1_531_000, -1_669_000, -1_609_000),
    // R29 Cangzhou Yuhe Canal (`(1550, -3750 - 40)`, `156 × 56 m`)
    (1_469_000, 1_631_000, -3_820_000, -3_760_000),
];

#[inline]
fn is_inside_macro_city_water_mm(x_mm: i32, z_mm: i32) -> bool {
    let linan_water = jianghu_world::linan::WATER;
    if x_mm >= linan_water.left - 2_000
        && x_mm <= linan_water.right + 2_000
        && z_mm >= linan_water.north - 2_000
        && z_mm <= linan_water.south + 2_000
    {
        return true;
    }
    MACRO_CITY_WATER_EXCLUSION_BOXES_MM
        .iter()
        .any(|&(min_x, max_x, min_z, max_z)| {
            x_mm >= min_x && x_mm <= max_x && z_mm >= min_z && z_mm <= max_z
        })
}

/// Overland continent river/lake & macro-city harbor water exclusion beyond the `±248 m` core hub
/// (exempting dry imperial highway bridges).
#[inline]
#[must_use]
pub fn vat_citizen_blocked_by_continent_water(seed: u64, x_mm: i32, z_mm: i32) -> bool {
    let hub_half_mm = HERO_HUB_HALF_M * 1_000;
    if x_mm.abs() <= hub_half_mm && z_mm.abs() <= hub_half_mm {
        return false;
    }
    if is_inside_macro_city_water_mm(x_mm, z_mm) {
        return true;
    }
    let x_m = x_mm as f32 * 0.001;
    let z_m = z_mm as f32 * 0.001;
    let (road_dist_m, _) = sample_imperial_road(x_m, z_m);
    road_dist_m > 5.5
        && sample_song_macro_geology(seed, x_m.round() as i32, z_m.round() as i32).is_water
}

type ChunkStructureAabbCache = FxHashMap<(i32, i32), Vec<[i32; 4]>>;

fn check_chunk_structure_plinth_block(
    seed: u64,
    x_mm: i32,
    z_mm: i32,
    mut cache: Option<&mut ChunkStructureAabbCache>,
) -> bool {
    let chunk_mm = CONTINENT_CHUNK_M * 1_000;
    let cx = x_mm.div_euclid(chunk_mm);
    let cz = z_mm.div_euclid(chunk_mm);
    let rem_x = x_mm.rem_euclid(chunk_mm);
    let rem_z = z_mm.rem_euclid(chunk_mm);
    let dx_lo = if rem_x < 5_000 { -1 } else { 0 };
    let dx_hi = if rem_x > chunk_mm - 5_000 { 1 } else { 0 };
    let dz_lo = if rem_z < 5_000 { -1 } else { 0 };
    let dz_hi = if rem_z > chunk_mm - 5_000 { 1 } else { 0 };

    for ncz in (cz + dz_lo)..=(cz + dz_hi) {
        for ncx in (cx + dx_lo)..=(cx + dx_hi) {
            let hit = if let Some(ref mut map) = cache {
                let boxes = map
                    .entry((ncx, ncz))
                    .or_insert_with(|| continent_chunk_structure_aabbs_mm(seed, ncx, ncz));
                boxes.iter().any(|&[x0, x1, z0, z1]| {
                    x_mm >= x0 - VAT_CHUNK_STRUCT_MARGIN_MM
                        && x_mm <= x1 + VAT_CHUNK_STRUCT_MARGIN_MM
                        && z_mm >= z0 - VAT_CHUNK_STRUCT_MARGIN_MM
                        && z_mm <= z1 + VAT_CHUNK_STRUCT_MARGIN_MM
                })
            } else {
                continent_chunk_structure_aabbs_mm(seed, ncx, ncz)
                    .iter()
                    .any(|&[x0, x1, z0, z1]| {
                        x_mm >= x0 - VAT_CHUNK_STRUCT_MARGIN_MM
                            && x_mm <= x1 + VAT_CHUNK_STRUCT_MARGIN_MM
                            && z_mm >= z0 - VAT_CHUNK_STRUCT_MARGIN_MM
                            && z_mm <= z1 + VAT_CHUNK_STRUCT_MARGIN_MM
                    })
            };
            if hit {
                return true;
            }
        }
    }
    false
}

/// Overland Tier-1 VAT exclusion outside the `±248 m` hero hub (`ODY-V3`):
/// - Rejects steep terrain slopes `> 14°` (`tan(14°) = 0.2493`, eliminating Yangtze cliff-climbers!)
/// - Rejects unbuilt wilderness spots `> 32 m` from imperial/spur roads, regional stamps, and macro-city plazas
/// - Rejects streamed countryside structure plinths (`WaysideTeaShed`, `RuralFarmhouse`, watchtowers, paifangs)
#[allow(dead_code)]
#[must_use]
pub fn vat_citizen_blocked_by_continent_terrain_or_structures(
    seed: u64,
    x_mm: i32,
    z_mm: i32,
) -> bool {
    vat_citizen_blocked_by_continent_terrain_or_structures_inner(seed, x_mm, z_mm, None)
}

fn vat_citizen_blocked_by_continent_terrain_or_structures_inner(
    seed: u64,
    x_mm: i32,
    z_mm: i32,
    chunk_cache: Option<&mut ChunkStructureAabbCache>,
) -> bool {
    let hub_half_mm = HERO_HUB_HALF_M * 1_000;
    if x_mm.abs() <= hub_half_mm && z_mm.abs() <= hub_half_mm {
        return false;
    }

    let x_m = x_mm as f32 * 0.001;
    let z_m = z_mm as f32 * 0.001;

    // Exclude the uninhabited far Yangtze south hillside directly across from Wuchang Yellow Crane
    // (`odyssey_16`/`odyssey_18`) so distant VAT sprites never swarm the opposite river bluff.
    if (-520_000..=-280_000).contains(&x_mm) && (1_830_000..=1_940_000).contains(&z_mm) {
        return true;
    }

    let in_macro_plaza = is_inside_macro_city_developed_plaza(x_m, z_m);

    if !in_macro_plaza {
        let (road_d, _) = sample_imperial_road(x_m, z_m);
        let spur_d = sample_spur_road(x_m, z_m).map_or(f32::INFINITY, |s| s.dist_m);
        let (stamp, stamp_d) = nearest_regional_stamp(x_m, z_m);
        // `MacroExpansionRegion` plazas are already bounded by `is_inside_macro_city_developed_plaza`;
        // do NOT let their wide `140 m` terrain-blend halo admit VAT crowds onto far hillsides across rivers!
        let near_rural_stamp = stamp.kind != StampKind::MacroExpansionRegion
            && stamp_d <= stamp.plateau_radius_m + 10.0;
        if road_d.min(spur_d) > VAT_MAX_WILDERNESS_ROAD_DIST_M && !near_rural_stamp {
            return true;
        }
    }

    // Reject slopes > 14° so VAT citizens never stand or stride on sheer Yangtze bluffs or cliffs
    let hl = sample_continent_ground_height_m(seed, x_m - 1.5, z_m);
    let hr = sample_continent_ground_height_m(seed, x_m + 1.5, z_m);
    let hd = sample_continent_ground_height_m(seed, x_m, z_m - 1.5);
    let hu = sample_continent_ground_height_m(seed, x_m, z_m + 1.5);
    let slope_tan = ((hr - hl) / 3.0).hypot((hu - hd) / 3.0);
    if slope_tan > VAT_MAX_TERRAIN_SLOPE_TAN {
        return true;
    }

    if !in_macro_plaza && check_chunk_structure_plinth_block(seed, x_mm, z_mm, chunk_cache) {
        return true;
    }

    false
}

/// Wave-25 Pass-3 (`P3-3`): Collects active or near-focus boss arena centers `(x_mm, z_mm, y_mm)`
/// across ALL 3 boss arrays (`wuxia_gauntlet`, `mountain_trials`, `outer_bosses_crypts`) so
/// Tier-1 GPU VAT crowds never spawn inside active Shaolin Abbot, Liu Guyan, or Legend boss duels!
#[must_use]
pub fn collect_active_boss_vat_exclusion_centers(
    sim: &jianghu_sim::SimWorld,
    focus_x_mm: i32,
    focus_z_mm: i32,
) -> Vec<(i32, i32, i32)> {
    const NEAR_FOCUS_MM: i32 = 32_000;
    let mut centers = Vec::new();
    for b in &sim.wuxia_gauntlet.bosses {
        if b.hp > 0
            && (b.engaged
                || ((b.x_mm - focus_x_mm).abs() <= NEAR_FOCUS_MM
                    && (b.z_mm - focus_z_mm).abs() <= NEAR_FOCUS_MM))
        {
            centers.push((b.x_mm, b.z_mm, b.elevation_mm));
        }
    }
    for b in &sim.mountain_trials.bosses {
        if b.hp > 0
            && (b.sparring_active
                || b.attack_cd_ticks > 0
                || ((b.x_mm - focus_x_mm).abs() <= NEAR_FOCUS_MM
                    && (b.z_mm - focus_z_mm).abs() <= NEAR_FOCUS_MM))
        {
            centers.push((b.x_mm, b.z_mm, b.elevation_mm));
        }
    }
    for b in &sim.outer_bosses_crypts.bosses {
        if !b.defeated
            && b.hp > 0
            && (b.engaged
                || ((b.x_mm - focus_x_mm).abs() <= NEAR_FOCUS_MM
                    && (b.z_mm - focus_z_mm).abs() <= NEAR_FOCUS_MM))
        {
            centers.push((b.x_mm, b.z_mm, b.elev_mm));
        }
    }
    centers
}

/// Wave-25 Pass-3 (`P3-3`): Returns `true` when a Tier-1 GPU VAT citizen falls within `12.5 m`
/// horizontally (and `<= 10.0 m` vertically) of any active/nearby boss duel center.
#[inline]
#[must_use]
pub fn vat_citizen_blocked_by_active_boss_arena(
    x_mm: i32,
    z_mm: i32,
    y_mm: i32,
    duel_centers: &[(i32, i32, i32)],
) -> bool {
    const BOSS_VAT_EXCLUSION_MM: i64 = 12_500;
    const BOSS_VAT_EXCLUSION_SQ: i64 = BOSS_VAT_EXCLUSION_MM * BOSS_VAT_EXCLUSION_MM;
    for &(bx, bz, by) in duel_centers {
        if (y_mm - by).abs() > 10_000 {
            continue;
        }
        let dx = i64::from(x_mm - bx);
        let dz = i64::from(z_mm - bz);
        if dx * dx + dz * dz < BOSS_VAT_EXCLUSION_SQ {
            return true;
        }
    }
    false
}

fn compute_batch_aabb(list: &[CrowdInstance]) -> Aabb {
    let mut min_v = Vec3::splat(f32::MAX);
    let mut max_v = Vec3::splat(f32::MIN);
    for inst in list {
        let p = Vec3::from_array(inst.world_pos);
        min_v = min_v.min(p - Vec3::new(0.8, 0.2, 0.8));
        max_v = max_v.max(p + Vec3::new(0.8, 2.2, 0.8));
    }
    Aabb::from_min_max(min_v, max_v)
}

/// Wave-11 (`V2`): Reclassifies clothed inner-body & upper-arm `SKIN` vertices baked inside
/// `song_citizen_hm08_vat.bin` onto matching Song garment channels (robe, trousers, or boots) while
/// preserving head (`y >= 1.40`) and outer hands (`0.68 <= y < 0.86 && |x| >= 0.22`), eliminating
/// pink/tan skin poke-through on robes, trousers, and sleeve cuffs across distant crowds.
#[inline]
#[must_use]
pub fn sanitize_hm08_vat_garment_mask(pos: [f32; 3], raw_mask: [f32; 4]) -> [f32; 4] {
    let is_exposed_head = pos[1] >= 1.40;
    let is_exposed_hand = (0.68..0.86).contains(&pos[1]) && pos[0].abs() >= 0.22;
    if raw_mask[0] > 0.5 && !is_exposed_head && !is_exposed_hand {
        if pos[1] >= 0.86 {
            [0.0, 1.0, 0.0, 0.0] // primary Song robe & sleeves
        } else if pos[1] >= 0.14 {
            [0.0, 0.0, 1.0, 0.0] // sash / trousers
        } else {
            [0.0, 0.0, 0.0, 1.0] // boots
        }
    } else {
        raw_mask
    }
}

/// M38: Loads the Blender-baked anatomical MakeHuman HM08 Northern Song citizen GPU-VAT binary
/// (`song_citizen_hm08_vat.bin`, magic `JHVAT001`, `1,953` verts / `2,129` tris / `64` real C²
/// foot-pinned armature frames) so all `1,300-4,096` GPU-instanced citizens render with true human
/// HM08 anatomy & flowing Song robes! Falls back gracefully to procedural mesh if absent.
fn try_load_hm08_vat_binary(
    repo_root: &std::path::Path,
) -> Option<(Mesh, Image, Image, VatParams)> {
    let candidates = [
        repo_root.join("rust/assets/models/m38_chars/song_citizen_hm08_vat.bin"),
        std::path::PathBuf::from("assets/models/m38_chars/song_citizen_hm08_vat.bin"),
        std::path::PathBuf::from("rust/assets/models/m38_chars/song_citizen_hm08_vat.bin"),
    ];
    let bytes = candidates.iter().find_map(|p| std::fs::read(p).ok())?;
    if bytes.len() < 44 || &bytes[0..8] != b"JHVAT001" {
        return None;
    }
    let mut off = 8usize;
    let read_u32 = |b: &[u8], o: &mut usize| -> u32 {
        let v = u32::from_le_bytes(b[*o..*o + 4].try_into().unwrap());
        *o += 4;
        v
    };
    let read_f32 = |b: &[u8], o: &mut usize| -> f32 {
        let v = f32::from_le_bytes(b[*o..*o + 4].try_into().unwrap());
        *o += 4;
        v
    };
    let vcount = read_u32(&bytes, &mut off) as usize;
    let icount = read_u32(&bytes, &mut off) as usize;
    let total_frames = read_u32(&bytes, &mut off) as usize;
    if vcount == 0
        || icount == 0
        || total_frames == 0
        || !total_frames.is_multiple_of(VAT_CLIP_COUNT)
    {
        return None;
    }
    let bbox_min = Vec3::new(
        read_f32(&bytes, &mut off),
        read_f32(&bytes, &mut off),
        read_f32(&bytes, &mut off),
    );
    let bbox_max = Vec3::new(
        read_f32(&bytes, &mut off),
        read_f32(&bytes, &mut off),
        read_f32(&bytes, &mut off),
    );
    let expected = 44 + vcount * (12 + 12 + 4) + icount * 4 + total_frames * vcount * (6 + 2);
    if bytes.len() < expected {
        return None;
    }

    let mut positions = Vec::with_capacity(vcount);
    for _ in 0..vcount {
        positions.push([
            read_f32(&bytes, &mut off),
            read_f32(&bytes, &mut off),
            read_f32(&bytes, &mut off),
        ]);
    }
    let mut normals = Vec::with_capacity(vcount);
    for _ in 0..vcount {
        normals.push([
            read_f32(&bytes, &mut off),
            read_f32(&bytes, &mut off),
            read_f32(&bytes, &mut off),
        ]);
    }
    let mut colors = Vec::with_capacity(vcount);
    for pos in &positions {
        let raw = [
            bytes[off] as f32 / 255.0,
            bytes[off + 1] as f32 / 255.0,
            bytes[off + 2] as f32 / 255.0,
            bytes[off + 3] as f32 / 255.0,
        ];
        colors.push(sanitize_hm08_vat_garment_mask(*pos, raw));
        off += 4;
    }
    let mut indices = Vec::with_capacity(icount);
    for _ in 0..icount {
        indices.push(read_u32(&bytes, &mut off));
    }

    let mut pos_bytes = Vec::with_capacity(vcount * total_frames * 16);
    let mut nrm_bytes = Vec::with_capacity(vcount * total_frames * 16);
    for _ in 0..total_frames {
        for _ in 0..vcount {
            let qx = u16::from_le_bytes([bytes[off], bytes[off + 1]]) as f32 / 65_535.0;
            let qy = u16::from_le_bytes([bytes[off + 2], bytes[off + 3]]) as f32 / 65_535.0;
            let qz = u16::from_le_bytes([bytes[off + 4], bytes[off + 5]]) as f32 / 65_535.0;
            off += 6;
            for c in [qx, qy, qz, 1.0_f32] {
                pos_bytes.extend_from_slice(&c.to_le_bytes());
            }
        }
        for _ in 0..vcount {
            let ox = (bytes[off] as f32 / 255.0) * 2.0 - 1.0;
            let oy = (bytes[off + 1] as f32 / 255.0) * 2.0 - 1.0;
            off += 2;
            for c in [ox, oy, 0.0_f32, 1.0_f32] {
                nrm_bytes.extend_from_slice(&c.to_le_bytes());
            }
        }
    }

    let vat_sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        ..default()
    });
    let mut vat_pos_tex = Image::new(
        Extent3d {
            width: vcount as u32,
            height: total_frames as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pos_bytes,
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    );
    vat_pos_tex.sampler = vat_sampler.clone();

    let mut vat_nrm_tex = Image::new(
        Extent3d {
            width: vcount as u32,
            height: total_frames as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        nrm_bytes,
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    );
    vat_nrm_tex.sampler = vat_sampler;

    let uvs: Vec<[f32; 2]> = vec![[0.5, 0.5]; vcount];
    let uvs_b: Vec<[f32; 2]> = (0..vcount)
        .map(|vi| [(vi as f32 + 0.5) / vcount as f32, 0.0])
        .collect();

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uvs_b);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));

    let vat_params = VatParams {
        bbox_min: bbox_min.extend(0.0),
        bbox_max: bbox_max.extend(0.0),
        tex_info: Vec4::new(
            vcount as f32,
            total_frames as f32,
            1.0 / vcount as f32,
            1.0 / total_frames as f32,
        ),
    };
    println!(
        "[jianghu_crowd_vat] loaded HM08 Song anatomical VAT binary ({vcount} verts, {} tris, {total_frames} C2 frames)",
        icount / 3
    );
    Some((mesh, vat_pos_tex, vat_nrm_tex, vat_params))
}

type VatCameraQuery<'w, 's> = Query<
    'w,
    's,
    (&'static GlobalTransform, &'static Projection),
    (With<Camera3d>, With<IsDefaultUiCamera>),
>;

#[allow(clippy::too_many_arguments)]
pub fn sync_song_crowd_vat(
    mut commands: Commands,
    cfg: Res<crate::LaunchConfig>,
    sim_res: Res<SimRes>,
    cam_mode: Option<Res<CameraMode>>,
    cam_q: VatCameraQuery,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut vat_materials: ResMut<Assets<CrowdVatMaterial>>,
    mut state: ResMut<SongCrowdVatState>,
    mut loco_telemetry: Option<ResMut<crate::loco_sota::LocoTelemetryBus>>,
    mut batch_q: Query<(&mut CrowdBatch, &mut Aabb, &mut Visibility)>,
) {
    if state.mesh.is_none() {
        let (mesh, pos_img, nrm_img, params) =
            try_load_hm08_vat_binary(&cfg.repo_root).unwrap_or_else(bake_song_citizen_vat_assets);
        state.mesh = Some(meshes.add(mesh));
        state.vat_pos_tex = Some(images.add(pos_img));
        state.vat_nrm_tex = Some(images.add(nrm_img));
        state.vat_params = params;
    }

    let sim = &sim_res.0;
    let in_tomb = crate::tomb_render::is_subterranean_active(sim);
    let (cam_pos, proj_is_perspective) = cam_q
        .single()
        .map(|(tf, proj)| {
            (
                Some(tf.translation()),
                matches!(proj, Projection::Perspective(_)),
            )
        })
        .unwrap_or((None, false));
    let is_perspective =
        proj_is_perspective || cam_mode.as_deref().is_some_and(|mode| mode.is_archviz());
    let focus_x = cam_pos
        .map(|p| p.x)
        .unwrap_or_else(|| sim.player.x_mm as f32 * 0.001);
    let focus_z = cam_pos
        .map(|p| p.z)
        .unwrap_or_else(|| sim.player.z_mm as f32 * 0.001);
    state.active_arena_center_xz_m = [focus_x, focus_z];
    let focus_x_mm = (focus_x * 1_000.0).round() as i32;
    let focus_z_mm = (focus_z * 1_000.0).round() as i32;

    let mut culled_near_camera = 0usize;
    let mut culled_water_foliage = 0usize;
    let mut culled_tier2_horizon = 0usize;
    let mut instances = Vec::new();
    if !in_tomb {
        let agents = &sim.agents;
        let continent_half_m = CONTINENT_PLAYABLE_HALF_MM as f32 * 0.001 - 2.0;
        let hub_half_mm = HERO_HUB_HALF_M * 1_000;

        // Render ALL live Tier-1 District Song agents (`tier0_count..tier1_end`, up to `4,096`)
        // via GPU-instanced VAT batches while Tier-0 (`0..tier0_count`) stays full articulated ECS!
        let start = agents.tier0_count;
        let end = agents.tier1_end.min(agents.rel_x_mm.len());

        if state.agent_states.len() < end {
            let old_len = state.agent_states.len();
            state.agent_states.resize(end, VatAgentAnimState::default());
            for idx in old_len..end {
                let init_u16 = agents.anim_phase.get(idx).copied().unwrap_or(0);
                let st = &mut state.agent_states[idx];
                st.cycle01 =
                    (f32::from(init_u16) / 65_536.0 + (idx as f32) * 0.045625).rem_euclid(1.0);
                st.prev_cycle01 = st.cycle01;
                st.last_sim_phase_u16 = init_u16;
            }
        }
        let dt_sec = match state.last_integrated_tick {
            Some(prev) if sim.tick >= prev => (sim.tick.saturating_sub(prev).min(12) as f32) / 60.0,
            _ => 0.0,
        };
        state.last_integrated_tick = Some(sim.tick);

        // Wave-25 Pass-3 (`P3-3`): Exclude Tier-1 GPU VAT crowd instances from active/nearby boss
        // duel circles (`12.5 m` horizontal, `10.0 m` vertical) across ALL 3 boss arrays
        // (`wuxia_gauntlet`, `mountain_trials`, `outer_bosses_crypts`) so low-poly VAT monks &
        // civilians never crowd inside Shaolin Abbot (`17.0-17.8s`) or Liu Guyan (`15.3-15.7s`) duels!
        let boss_duel_centers =
            collect_active_boss_vat_exclusion_centers(sim, focus_x_mm, focus_z_mm);

        instances.reserve((end.saturating_sub(start)).min(MAX_GPU_VAT_CITIZENS));
        let mut chunk_struct_cache: FxHashMap<(i32, i32), Vec<[i32; 4]>> = FxHashMap::default();
        let frames_per_clip = (state.vat_params.tex_info.y as usize / VAT_CLIP_COUNT).max(1);
        for i in start..end {
            if instances.len() >= MAX_GPU_VAT_CITIZENS {
                break;
            }
            if agents.ai_state[i] == AI_DEAD {
                continue;
            }
            let (x_mm, z_mm) = wrap_tier1_agent_to_moving_arena_mm(
                agents.rel_x_mm[i],
                agents.rel_z_mm[i],
                focus_x_mm,
                focus_z_mm,
            );
            let x = x_mm as f32 * 0.001;
            let z = z_mm as f32 * 0.001;
            let arena_edge_clearance =
                vat_moving_arena_edge_clearance_m(x, z, focus_x, focus_z, continent_half_m);
            let dist_from_focus = (x - focus_x).hypot(z - focus_z);
            let Some((tier_scale, lod_tier, fade_u8)) =
                vat_tier1_to_tier2_transition(dist_from_focus, arena_edge_clearance)
            else {
                culled_tier2_horizon += 1;
                continue;
            };
            // Enforce shoreline, building, wall, macro-interior, annex, rack, steep-slope, wilderness & plinth exclusions (`ODY-V3`).
            if vat_citizen_blocked_by_water_or_foliage(&sim.scene, x_mm, z_mm)
                || vat_citizen_blocked_by_continent_water(sim.rng.root_seed(), x_mm, z_mm)
                || vat_citizen_blocked_by_continent_terrain_or_structures_inner(
                    sim.rng.root_seed(),
                    x_mm,
                    z_mm,
                    Some(&mut chunk_struct_cache),
                )
            {
                culled_water_foliage += 1;
                continue;
            }
            let y = sample_vat_ground_height_m(&sim.scene, hub_half_mm, x_mm, z_mm);
            if !boss_duel_centers.is_empty()
                && vat_citizen_blocked_by_active_boss_arena(
                    x_mm,
                    z_mm,
                    (y * 1_000.0) as i32,
                    &boss_duel_centers,
                )
            {
                culled_water_foliage += 1;
                continue;
            }
            let world_pos = Vec3::new(x, y, z);
            let Some(near_cam_scale) =
                vat_near_camera_scale_factor(world_pos, cam_pos, is_perspective)
            else {
                culled_near_camera += 1;
                continue;
            };
            let target_yaw = -(f32::from(agents.yaw_u16[i]) / 65_536.0) * TAU;
            let speed_sq =
                i64::from(agents.vel_x_mm[i]).pow(2) + i64::from(agents.vel_z_mm[i]).pow(2);
            let speed_mps = (speed_sq as f32).sqrt() * 0.001;
            let cur_sim_phase = agents.anim_phase.get(i).copied().unwrap_or(0);
            let base_h_scale = 0.92 + ((i * 37) % 17) as f32 * 0.01;
            let h_scale = (base_h_scale * tier_scale * near_cam_scale).max(0.18);
            let pal = SONG_VAT_PALETTES
                [(agents.palette_idx[i] as usize + (i % 8)) % SONG_VAT_PALETTES.len()];
            let slope_yaw = if state.agent_states[i].initialized {
                state.agent_states[i].smooth_yaw
            } else {
                target_yaw
            };
            let target_slope_pitch =
                sample_vat_terrain_slope_pitch_rad(&sim.scene, hub_half_mm, x_mm, z_mm, slope_yaw);
            let (clip_frame_a, clip_frame_b, clip_blend, smooth_yaw, flags_lod) =
                step_vat_agent_anim_state(
                    &mut state.agent_states[i],
                    i,
                    agents.faction[i],
                    lod_tier,
                    fade_u8,
                    [x, z],
                    target_yaw,
                    target_slope_pitch,
                    speed_mps,
                    agents.anim_state[i],
                    cur_sim_phase,
                    base_h_scale,
                    frames_per_clip,
                    dt_sec,
                );
            instances.push(CrowdInstance {
                world_pos: [x, y, z],
                yaw: smooth_yaw,
                clip_frame_a,
                clip_frame_b,
                clip_blend,
                height_scale: h_scale,
                palette_packed: pal,
                flags_lod,
            });
        }
    }

    let chunks: Vec<&[CrowdInstance]> = instances.chunks(CROWD_VAT_BATCH_CAPACITY).collect();
    state.visible_vat_citizens = instances.len();
    state.mv_bit31_enabled_count = instances
        .iter()
        .filter(|inst| (inst.flags_lod[0] & VAT_FLAG_MOTION_VECTORS_BIT) != 0)
        .count();
    if let Some(bus) = loco_telemetry.as_deref_mut() {
        bus.vat_mv_bit31_pct = if state.visible_vat_citizens == 0 {
            100.0
        } else {
            100.0 * (state.mv_bit31_enabled_count as f32) / (state.visible_vat_citizens as f32)
        };
    }
    state.active_gpu_batches = chunks.len();
    state.culled_near_camera = culled_near_camera;
    state.culled_water_foliage = culled_water_foliage;
    state.culled_tier2_horizon = culled_tier2_horizon;

    let Some(mesh_h) = state.mesh.clone() else {
        return;
    };
    let (Some(pos_h), Some(nrm_h)) = (state.vat_pos_tex.clone(), state.vat_nrm_tex.clone()) else {
        return;
    };
    while state.batches.len() < chunks.len() {
        let mut buf = ShaderBuffer::new(
            pack_instances_bytes(&[]),
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        buf.label = "jianghu_crowd_vat_instances".into();
        let buf_h = buffers.add(buf);
        let mat_h = vat_materials.add(CrowdVatMaterial {
            vat_params: state.vat_params,
            vat_pos_tex: pos_h.clone(),
            vat_nrm_tex: nrm_h.clone(),
            instances: buf_h.clone(),
        });
        let entity = commands
            .spawn((
                CrowdBatch { instance_count: 0 },
                Mesh3d(mesh_h.clone()),
                MeshMaterial3d(mat_h),
                NotShadowCaster,
                Transform::IDENTITY,
                Visibility::Hidden,
                Aabb::from_min_max(Vec3::ZERO, Vec3::ZERO),
                NoAutoAabb,
            ))
            .id();
        state.batches.push(VatBatchSlot {
            entity,
            buffer: buf_h,
        });
    }

    for (idx, slot) in state.batches.iter().enumerate() {
        let slice = chunks.get(idx).copied().unwrap_or(&[]);
        if let Some(mut buf) = buffers.get_mut(&slot.buffer) {
            let bytes = pack_instances_bytes(slice);
            buf.clear();
            buf.extend_from_slice(&bytes);
        }
        let vis = if slice.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        let aabb = if slice.is_empty() {
            Aabb::from_min_max(Vec3::ZERO, Vec3::ZERO)
        } else {
            compute_batch_aabb(slice)
        };
        if let Ok((mut batch, mut bounds, mut visibility)) = batch_q.get_mut(slot.entity) {
            batch.instance_count = slice.len() as u32;
            *bounds = aabb;
            visibility.set_if_neq(vis);
        }
    }
}

#[derive(Default)]
pub struct SongCrowdVatPlugin;

impl Plugin for SongCrowdVatPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<Assets<ShaderBuffer>>() {
            app.init_asset::<ShaderBuffer>();
        }
        app.init_resource::<SongCrowdVatState>().add_plugins((
            MaterialPlugin::<CrowdVatMaterial>::default(),
            ExtractComponentPlugin::<CrowdBatch>::default(),
        ));

        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .add_render_command::<Opaque3d, DrawCrowdBatch>()
                .add_render_command::<Opaque3dPrepass, DrawCrowdBatchPrepass>()
                .add_render_command::<Shadow, DrawCrowdBatchPrepass>()
                .add_systems(
                    Render,
                    (
                        queue_crowd_batches_opaque.after(queue_material_meshes),
                        queue_crowd_batches_prepass.after(queue_prepass_material_meshes),
                        queue_crowd_batches_shadows.after(queue_shadows),
                    )
                        .in_set(RenderSystems::QueueMeshes),
                );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::RngService;

    #[test]
    fn vis10_perspective_near_camera_guard_culls_close_vat_npcs_and_preserves_isometric() {
        let npc_pos = Vec3::new(0.0, 0.0, 0.0);
        // Eye-level [F10] camera within 0.15..0.90 m of head/torso MUST cull the VAT instance
        for d in [0.15_f32, 0.45, 0.90] {
            let eye = Vec3::new(d, 1.58, 0.0);
            assert!(
                vat_near_camera_scale_factor(npc_pos, Some(eye), true).is_none(),
                "VAT citizen at {d} m from [F10] perspective lens must be culled"
            );
            // Isometric ortho mode must NEVER cull citizens
            assert_eq!(
                vat_near_camera_scale_factor(npc_pos, Some(eye), false),
                Some(1.0)
            );
        }
        // Smooth taper between 0.96 m and 1.48 m, full scale beyond 1.48 m
        let mid = vat_near_camera_scale_factor(npc_pos, Some(Vec3::new(1.22, 1.50, 0.0)), true)
            .expect("mid-band citizen should fade smoothly rather than cull");
        assert!(
            mid > 0.28 && mid < 1.0,
            "expected smooth fade in (0.28, 1.0), got {mid}"
        );
        let far = vat_near_camera_scale_factor(npc_pos, Some(Vec3::new(3.2, 1.6, 0.0)), true);
        assert_eq!(far, Some(1.0));
    }

    #[test]
    fn vis11_water_shoreline_and_willow_trunk_exclusions_keep_vat_crowd_dry_and_unclipped() {
        let mut rng = RngService::new(0x5096_2026);
        let scene = SettlementScene::build_qinghe(&mut rng);

        // Open Qinghe canal water blocked, Hongqiao bridge & west timber bridge clear
        assert!(vat_citizen_blocked_by_water_or_foliage(
            &scene, 18_000, 15_700
        ));
        assert!(!vat_citizen_blocked_by_water_or_foliage(
            &scene, -4_400, 15_700
        ));
        assert!(!vat_citizen_blocked_by_water_or_foliage(
            &scene, -34_000, 15_700
        ));

        // Scholar lotus pond blocked, causeway & octagonal gazebo clear
        assert!(vat_citizen_blocked_by_water_or_foliage(
            &scene, 14_500, 32_000
        ));
        assert!(!vat_citizen_blocked_by_water_or_foliage(
            &scene, 19_500, 34_000
        ));

        // Woodland creek blocked, stone arch highway bridge clear
        assert!(vat_citizen_blocked_by_water_or_foliage(
            &scene, -14_000, 95_000
        ));
        assert!(!vat_citizen_blocked_by_water_or_foliage(&scene, 0, 95_000));

        // Quanzhou harbor water blocked, timber cargo jetty clear
        assert!(vat_citizen_blocked_by_water_or_foliage(
            &scene, 54_000, -180_000
        ));
        assert!(!vat_citizen_blocked_by_water_or_foliage(
            &scene, 40_000, -180_000
        ));

        // Willow trunk exclusion: standing directly on a weeping willow trunk MUST be blocked
        let willow = scene
            .trees
            .iter()
            .find(|t| t.kind == TreeKind::Willow)
            .expect("Qinghe scene must contain weeping willows");
        assert!(vat_citizen_blocked_by_water_or_foliage(
            &scene,
            willow.x_mm,
            willow.z_mm
        ));
        assert!(vat_citizen_blocked_by_water_or_foliage(
            &scene,
            willow.x_mm + 600,
            willow.z_mm
        ));
        // Clean open Qinghe Main Street plaza is walkable for VAT crowds
        assert!(!vat_citizen_blocked_by_water_or_foliage(
            &scene, -4_000, 6_000
        ));
    }

    #[test]
    fn vis11_tier1_to_tier2_transition_is_continuous_monotonic_without_hard_pop() {
        let mut prev_scale = f32::INFINITY;
        for step in 0..=10 {
            let d = VAT_TIER1_FULL_RADIUS_M
                + (VAT_TIER2_CULL_RADIUS_M - VAT_TIER1_FULL_RADIUS_M) * (step as f32 / 10.0);
            let res = vat_tier1_to_tier2_transition(d, 40.0);
            if step == 10 {
                assert!(
                    res.is_none(),
                    "horizon boundary must transition cleanly to Tier-2"
                );
            } else {
                let (sc, lod, fade) = res.expect("mid-transition must stay active");
                assert!(
                    sc <= prev_scale + 1e-5,
                    "scale must decay monotonically at d={d}, prev={prev_scale}, cur={sc}"
                );
                assert!(sc > 0.1, "scale must stay above crowd_vat.wesl 0.1 guard");
                if step == 0 {
                    assert_eq!(lod, 1);
                    assert_eq!(fade, 255);
                } else if step >= 6 {
                    assert_eq!(lod, 2);
                }
                prev_scale = sc;
            }
        }
        // Arena edge also fades smoothly instead of hard-popping
        assert!(vat_tier1_to_tier2_transition(20.0, 0.0).is_none());
        let (edge_mid, _, _) =
            vat_tier1_to_tier2_transition(20.0, VAT_ARENA_EDGE_FADE_M * 0.5).unwrap();
        assert!(edge_mid > 0.3 && edge_mid < 0.9);
    }

    #[test]
    fn n5_monotonic_vat_phase_eliminates_speed_change_jumps_and_moving_arena_follows_continent() {
        // 1. Changing locomotion speed at large elapsed time (e.g. t = 240s) MUST NOT jump phase!
        //    (Under legacy `t_sec * cycles_per_sec`, Δrate = 1.10 Hz @ 240s jumped 264 cycles!)
        let mut cycle = 0.37f32;
        let dt = 1.0 / 60.0;
        for step in 0..180u32 {
            let rate = match step {
                0..=59 => 0.55,   // slow stroll
                60..=119 => 1.65, // sudden brisk sprint
                _ => 0.45,        // decelerate back to slow walk
            };
            let next = step_monotonic_vat_phase_cycle(cycle, 100, 100, dt, rate, true);
            let fwd_delta = (next - cycle).rem_euclid(1.0);
            assert!(
                fwd_delta > 0.0 && fwd_delta <= (dt * rate) + 1e-5,
                "VAT phase jumped discontinuously at step {step}: prev={cycle:.4}, next={next:.4}, delta={fwd_delta:.4}"
            );
            cycle = next;
        }
        // Paused frame (dt = 0, sim anim_phase unchanged) advances by exact 0.0
        assert_eq!(
            step_monotonic_vat_phase_cycle(cycle, 100, 100, 0.0, 1.45, true),
            cycle
        );
        // Sim-driven `agents.anim_phase` increment integrates directly without double-counting dt
        let sim_stepped = step_monotonic_vat_phase_cycle(0.25, 1_000, 2_638, dt, 1.45, true);
        assert!((sim_stepped - (0.25 + 1_638.0 / 65_536.0)).abs() < 1e-5);

        // 2. Moving continent arena window follows `(focus_x, focus_z)` smoothly past ±246 m
        //    (e.g. Cuiping Tea Shed at z=312 m and Wuchang Yellow Crane at (-400, +1750 m))!
        let continent_half_m = CONTINENT_PLAYABLE_HALF_MM as f32 * 0.001 - 2.0;

        // Every visible citizen (< 185 m from focus) preserves exact coordinates across z = 248 m seam
        for focus_z_mm in [0, 158_000, 248_000, 312_000, 468_000] {
            let raw_x = 18_000;
            let raw_z = focus_z_mm + 45_000; // 45 m ahead of rider (< 185 m)
            if raw_z <= 560_000 {
                assert_eq!(
                    wrap_tier1_agent_to_moving_arena_mm(raw_x, raw_z, 12_000, focus_z_mm),
                    (raw_x, raw_z),
                    "visible citizen within 185 m must never jump across hub seam at focus_z={focus_z_mm}"
                );
            }
        }

        // At Wuchang Yellow Crane (-400 m, +1750 m), moving arena keeps background crowd alive!
        let wuchang_focus = (-400_000, 1_750_000);
        let (wx_mm, wz_mm) = wrap_tier1_agent_to_moving_arena_mm(
            120_000,
            -210_000,
            wuchang_focus.0,
            wuchang_focus.1,
        );
        let wx = wx_mm as f32 * 0.001;
        let wz = wz_mm as f32 * 0.001;
        let dist = (wx - (-400.0)).hypot(wz - 1_750.0);
        let clear = vat_moving_arena_edge_clearance_m(wx, wz, -400.0, 1_750.0, continent_half_m);
        assert!(
            (wx - (-400.0)).abs() <= 360.0 && (wz - 1_750.0).abs() <= 360.0,
            "toroidal wrap must project Tier-1 citizen around Wuchang focus: ({wx}, {wz})"
        );
        if dist < 130.0 {
            assert!(
                clear > VAT_ARENA_EDGE_FADE_M,
                "moving arena must grant full clearance inside Wuchang, got {clear}"
            );
            assert!(vat_tier1_to_tier2_transition(dist, clear).is_some());
        }

        // Beyond ±11.8 km continent outer border is still cleanly culled
        let oob_clear = vat_moving_arena_edge_clearance_m(
            continent_half_m + 5.0,
            0.0,
            continent_half_m,
            0.0,
            continent_half_m,
        );
        assert!(oob_clear < 0.0);
        assert!(vat_tier1_to_tier2_transition(5.0, oob_clear).is_none());
    }

    #[test]
    fn v6b_macro_city_water_planes_block_vat_crowd_spawns_while_quays_stay_walkable() {
        // Wuchang Yangtze water south of seawall (`z in [1765.5, 1827.5]`) must block 100% of VAT spawns
        for &(x_mm, z_mm) in &[
            (-400_000, 1_772_000),
            (-450_000, 1_795_000),
            (-350_000, 1_820_000),
            // Jingdezhen Chang River, Baidi Yangtze Gorge, and Lin'an West Lake water planes
            (3_600_000, 2_450_000),
            (-1_850_000, 2_690_000),
            (
                jianghu_world::linan::WATER.left + 12_000,
                jianghu_world::linan::WATER.north + 12_000,
            ),
        ] {
            assert!(
                vat_citizen_blocked_by_continent_water(42, x_mm, z_mm),
                "macro-city water coordinate ({x_mm}, {z_mm}) must block VAT crowd spawns"
            );
        }

        // Dry Wuchang Yellow Crane courtyard north of seawall (`z = 1744 m`) remains cleanly walkable!
        assert!(
            !vat_citizen_blocked_by_continent_water(42, -400_000, 1_744_000),
            "Wuchang dry plaza terrace must remain open for VAT crowds"
        );
    }

    #[test]
    fn ody_v3_vat_crowds_exclude_buildings_walls_interiors_annexes_racks_teasheds_steep_slopes_and_wilderness()
     {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);

        // 1. Non-shell walkable cutaway building interior (`清河酒楼`, `安居坊民居甲`, `清河瓦舍`) MUST block Tier-1 VAT crowds
        let winehouse = scene
            .buildings
            .iter()
            .find(|b| !b.is_background_shell && b.name_zh.contains("酒楼"))
            .expect("walkable cutaway winehouse");
        assert!(
            vat_citizen_blocked_by_water_or_foliage(
                &scene,
                (winehouse.min_x + winehouse.max_x) / 2,
                (winehouse.min_z + winehouse.max_z) / 2,
            ),
            "walkable cutaway building interior must block Tier-1 VAT spawns"
        );

        // 2. Ground-floor garden/courtyard walls (`height_mm >= 900`) MUST block VAT crowds
        let garden_wall = scene
            .walls
            .iter()
            .find(|w| w.floor_level == 0 && w.height_mm >= 1_500 && w.is_garden_wall)
            .expect("garden courtyard wall");
        assert!(
            vat_citizen_blocked_by_water_or_foliage(
                &scene,
                (garden_wall.min_x + garden_wall.max_x) / 2,
                (garden_wall.min_z + garden_wall.max_z) / 2,
            ),
            "courtyard wall must block Tier-1 VAT spawns"
        );

        // 3. All 18 outer macro-city M102 cutaway interiors MUST block VAT crowds
        assert_eq!(scene.macro_interiors.len(), 18);
        for mi in &scene.macro_interiors {
            let cx = (mi.footprint_min_x_mm + mi.footprint_max_x_mm) / 2;
            let cz = (mi.footprint_min_z_mm + mi.footprint_max_z_mm) / 2;
            assert!(
                vat_citizen_blocked_by_water_or_foliage(&scene, cx, cz),
                "outer macro interior {:?} center ({cx}, {cz}) must block VAT crowds",
                mi.region
            );
        }

        // 4. All 54 outer `MacroCivicAnnex`es MUST block VAT crowds
        let annexes = build_all_macro_civic_annexes();
        assert_eq!(annexes.len(), 54);
        for annex in &annexes {
            assert!(
                vat_citizen_blocked_by_water_or_foliage(
                    &scene,
                    annex.center_x_mm,
                    annex.center_z_mm
                ),
                "MacroCivicAnnex `{}` must block VAT crowds",
                annex.name_zh
            );
        }

        // 5. Jingdezhen celadon drying racks MUST block VAT crowds
        for &(rx, rz, _) in crate::wave5a_render::JINGDEZHEN_DRYING_RACK_OFFSETS {
            let wx = ((3_600.0 + rx) * 1_000.0).round() as i32;
            let wz = ((2_400.0 + rz) * 1_000.0).round() as i32;
            assert!(
                vat_citizen_blocked_by_water_or_foliage(&scene, wx, wz),
                "Jingdezhen drying rack at ({wx}, {wz}) must block VAT crowds"
            );
        }

        // 6. `WaysideTeaShed` raised plinth at Cuiping (`12, 312 m`) MUST block VAT crowds
        assert!(
            vat_citizen_blocked_by_continent_terrain_or_structures(42, 12_000, 312_000),
            "Cuiping WaysideTeaShed center must block VAT crowds"
        );
        assert!(
            vat_citizen_blocked_by_continent_terrain_or_structures(42, 14_800, 314_200),
            "Cuiping WaysideTeaShed outer stone plinth edge must block VAT crowds"
        );

        // 7. Distant unbuilt hillside / wilderness `> 32 m` off road (e.g. far Yangtze hillside across from Wuchang) MUST block
        assert!(
            vat_citizen_blocked_by_continent_terrain_or_structures(42, -400_000, 1_890_000),
            "far Yangtze hillside across from Wuchang must block Tier-1 VAT crowds"
        );
        assert!(
            vat_citizen_blocked_by_continent_terrain_or_structures(42, -335_000, 1_865_000),
            "far Yangtze east bluff across from Wuchang (odyssey_18) must block Tier-1 VAT crowds"
        );
        // Unbuilt outer meadow fringe of Jingdezhen (`+70 m` off plaza) MUST block
        assert!(
            vat_citizen_blocked_by_continent_terrain_or_structures(42, 3_670_000, 2_390_000),
            "Jingdezhen unbuilt outer hillside meadow must block Tier-1 VAT crowds"
        );

        // 8. Steep roadside hillside (`slope > 14°`) MUST block VAT crowds even within 32 m of a highway
        let mut checked_steep_slope = false;
        'slope_scan: for iz in (-3_600i32..=4_400i32).step_by(40) {
            if iz.abs() < 300 {
                continue;
            }
            let wz = iz as f32;
            let road_x = jianghu_world::north_south_imperial_road_x(wz);
            for off in [-24.0_f32, -16.0, 16.0, 24.0] {
                let wx = road_x + off;
                let hl = sample_continent_ground_height_m(42, wx - 1.5, wz);
                let hr = sample_continent_ground_height_m(42, wx + 1.5, wz);
                let hd = sample_continent_ground_height_m(42, wx, wz - 1.5);
                let hu = sample_continent_ground_height_m(42, wx, wz + 1.5);
                if ((hr - hl) / 3.0).hypot((hu - hd) / 3.0) > VAT_MAX_TERRAIN_SLOPE_TAN + 0.03 {
                    assert!(
                        vat_citizen_blocked_by_continent_terrain_or_structures(
                            42,
                            (wx * 1_000.0).round() as i32,
                            (wz * 1_000.0).round() as i32,
                        ),
                        "steep >14° roadside slope at ({wx:.1}, {wz:.1}) must block VAT crowds"
                    );
                    checked_steep_slope = true;
                    break 'slope_scan;
                }
            }
        }
        if !checked_steep_slope {
            'ew_scan: for ix in (-4_400i32..=3_600i32).step_by(40) {
                if ix.abs() < 300 {
                    continue;
                }
                let wx = ix as f32;
                let road_z = jianghu_world::east_west_imperial_road_z(wx);
                for off in [-24.0_f32, -16.0, 16.0, 24.0] {
                    let wz = road_z + off;
                    let hl = sample_continent_ground_height_m(42, wx - 1.5, wz);
                    let hr = sample_continent_ground_height_m(42, wx + 1.5, wz);
                    let hd = sample_continent_ground_height_m(42, wx, wz - 1.5);
                    let hu = sample_continent_ground_height_m(42, wx, wz + 1.5);
                    if ((hr - hl) / 3.0).hypot((hu - hd) / 3.0) > VAT_MAX_TERRAIN_SLOPE_TAN + 0.03 {
                        assert!(
                            vat_citizen_blocked_by_continent_terrain_or_structures(
                                42,
                                (wx * 1_000.0).round() as i32,
                                (wz * 1_000.0).round() as i32,
                            ),
                            "steep >14° E-W roadside slope at ({wx:.1}, {wz:.1}) must block VAT crowds"
                        );
                        checked_steep_slope = true;
                        break 'ew_scan;
                    }
                }
            }
        }
        assert!(
            checked_steep_slope,
            "slope test scan must find and verify a real >14° continent slope"
        );

        // 9. Dry developed Wuchang plaza courtyard (`(-400, 1744)`) & flat imperial highway stay open!
        assert!(
            !vat_citizen_blocked_by_continent_terrain_or_structures(42, -400_000, 1_744_000),
            "Wuchang flat plaza courtyard must stay open for Tier-1 VAT crowds"
        );
        let road_z = 520.0_f32;
        let road_x = jianghu_world::north_south_imperial_road_x(road_z);
        assert!(
            !vat_citizen_blocked_by_continent_terrain_or_structures(
                42,
                (road_x * 1_000.0).round() as i32,
                (road_z * 1_000.0).round() as i32,
            ),
            "flat overland imperial post-road must stay open for Tier-1 VAT crowds"
        );
    }

    #[test]
    fn w11_vat_sanitizes_inner_body_skin_and_uses_nearest_sampler() {
        // Head (`y >= 1.40`) and outer hands (`0.68..0.86, |x| >= 0.22`) remain skin;
        // clothed torso, upper sleeves, legs, and boots reclassify to cloth/boots.
        assert_eq!(
            sanitize_hm08_vat_garment_mask([0.0, 1.56, 0.05], [1.0, 0.0, 0.0, 0.0]),
            [1.0, 0.0, 0.0, 0.0]
        );
        assert_eq!(
            sanitize_hm08_vat_garment_mask([0.30, 0.78, 0.02], [1.0, 0.0, 0.0, 0.0]),
            [1.0, 0.0, 0.0, 0.0]
        );
        assert_eq!(
            sanitize_hm08_vat_garment_mask([0.30, 1.15, 0.02], [1.0, 0.0, 0.0, 0.0]),
            [0.0, 1.0, 0.0, 0.0]
        );
        assert_eq!(
            sanitize_hm08_vat_garment_mask([0.08, 1.10, 0.04], [1.0, 0.0, 0.0, 0.0]),
            [0.0, 1.0, 0.0, 0.0]
        );
        assert_eq!(
            sanitize_hm08_vat_garment_mask([0.10, 0.45, 0.02], [1.0, 0.0, 0.0, 0.0]),
            [0.0, 0.0, 1.0, 0.0]
        );
        assert_eq!(
            sanitize_hm08_vat_garment_mask([0.10, 0.06, 0.02], [1.0, 0.0, 0.0, 0.0]),
            [0.0, 0.0, 0.0, 1.0]
        );

        let (_mesh, pos_img, nrm_img, _params) = bake_song_citizen_vat_assets();
        for img in [&pos_img, &nrm_img] {
            let ImageSampler::Descriptor(desc) = &img.sampler else {
                panic!("VAT texture must use explicit nearest sampler descriptor");
            };
            assert_eq!(desc.mag_filter, ImageFilterMode::Nearest);
            assert_eq!(desc.min_filter, ImageFilterMode::Nearest);
        }
    }

    #[test]
    fn w15_vat_bit31_taa_motion_vectors_100_percent_and_paused_zero_deltas() {
        let mut st = VatAgentAnimState::default();
        let dt = 1.0 / 60.0;
        let mut total_emitted = 0usize;
        let mut bit31_set = 0usize;

        // First frame initializes cleanly with bit-31 enabled and zero motion delta
        let (_, _, _, yaw0, fl0) = step_vat_agent_anim_state(
            &mut st,
            5,
            2,
            1,
            255,
            [10.0, 20.0],
            0.25,
            0.0,
            1.45,
            1,
            0,
            1.0,
            32,
            dt,
        );
        total_emitted += 1;
        if (fl0[0] & VAT_FLAG_MOTION_VECTORS_BIT) != 0 {
            bit31_set += 1;
        }
        assert!((yaw0 - 0.25).abs() < 1e-5);
        assert_eq!(
            fl0[2],
            32_768 | (32_768 << 16),
            "init frame root delta must be exact 0"
        );

        // Stepping forward while turning produces non-zero phase_delta, delta_yaw, and root delta_xz
        for step in 1..=60u32 {
            let x = 10.0 + (step as f32) * 1.45 * dt;
            let z = 20.0 + (step as f32) * 0.40 * dt;
            let (_, _, _, _, fl) = step_vat_agent_anim_state(
                &mut st,
                5,
                2,
                1,
                255,
                [x, z],
                1.10,
                0.15,
                1.50,
                1,
                0,
                1.0,
                32,
                dt,
            );
            total_emitted += 1;
            if (fl[0] & VAT_FLAG_MOTION_VECTORS_BIT) != 0 {
                bit31_set += 1;
            }
            let phase_u16 = fl[3] & 0xffff;
            let phase_delta = (phase_u16 as f32 / 65_535.0) * 2.0;
            assert!(
                phase_delta > 0.20 && phase_delta < 1.50,
                "moving VAT citizen must emit positive frame phase_delta (got {phase_delta})"
            );
            if step <= 10 {
                let yaw_u16 = (fl[3] >> 16) & 0xffff;
                assert!(
                    yaw_u16 > 32_768,
                    "positive turn must emit positive quantized delta_yaw (got {yaw_u16})"
                );
            }
            let dx_u16 = fl[2] & 0xffff;
            assert!(
                dx_u16 > 32_768,
                "forward +X translation must encode positive dx_u16 (got {dx_u16})"
            );
        }

        // Paused frame (`dt == 0.0`) keeps bit-31 set AND encodes exact zero phase/yaw/root deltas
        let paused_xz = st.prev_world_xz;
        let (_, _, _, _, fl_paused) = step_vat_agent_anim_state(
            &mut st, 5, 2, 1, 255, paused_xz, 1.10, 0.15, 1.50, 1, 0, 1.0, 32, 0.0,
        );
        total_emitted += 1;
        if (fl_paused[0] & VAT_FLAG_MOTION_VECTORS_BIT) != 0 {
            bit31_set += 1;
        }
        assert_eq!(
            fl_paused[3] & 0xffff,
            0,
            "paused phase_delta must be exact 0"
        );
        assert_eq!(
            (fl_paused[3] >> 16) & 0xffff,
            32_768,
            "paused delta_yaw must decode to exact 0.0 rad"
        );
        assert_eq!(
            fl_paused[2],
            32_768 | (32_768 << 16),
            "paused root delta_xz must decode to exact 0.0 m"
        );
        assert_eq!(
            bit31_set, total_emitted,
            "100% of Tier-1 VAT instances must pack bit-31 TAA motion-vector flag"
        );
    }

    #[test]
    fn w15_vat_speed_hysteresis_eliminates_clip_chatter_and_crossfade_decays_smoothly() {
        // Walk enter >= 0.30, exit <= 0.16: speed oscillating in (0.17..0.29) never chatters!
        let mut clip = 0u8; // Idle
        for &spd in &[0.05, 0.20, 0.28, 0.18, 0.29] {
            clip = select_vat_clip_with_hysteresis(clip, spd, ANIM_IDLE, 1);
            assert_eq!(
                clip, 0,
                "must stay Idle below 0.30 m/s enter threshold (spd={spd})"
            );
        }
        clip = select_vat_clip_with_hysteresis(clip, 0.32, ANIM_IDLE, 1);
        assert_eq!(clip, 1, "must enter Walk at >= 0.30 m/s");
        for &spd in &[0.28, 0.20, 0.17, 0.25, 0.18] {
            clip = select_vat_clip_with_hysteresis(clip, spd, ANIM_IDLE, 1);
            assert_eq!(
                clip, 1,
                "must stay Walk above 0.16 m/s exit threshold (spd={spd})"
            );
        }
        clip = select_vat_clip_with_hysteresis(clip, 0.15, ANIM_IDLE, 1);
        assert_eq!(clip, 0, "must exit Walk back to Idle at <= 0.16 m/s");

        // Run enter >= 2.95, exit <= 2.35: speed oscillating in (2.40..2.90) never chatters!
        clip = 1;
        for &spd in &[2.45, 2.75, 2.90, 2.60] {
            clip = select_vat_clip_with_hysteresis(clip, spd, 1, 1);
            assert_eq!(
                clip, 1,
                "must stay Walk below 2.95 m/s Run enter (spd={spd})"
            );
        }
        clip = select_vat_clip_with_hysteresis(clip, 3.00, 1, 1);
        assert_eq!(clip, 2, "must enter Run at >= 2.95 m/s");
        for &spd in &[2.85, 2.50, 2.38, 2.70] {
            clip = select_vat_clip_with_hysteresis(clip, spd, 1, 1);
            assert_eq!(clip, 2, "must stay Run above 2.35 m/s Run exit (spd={spd})");
        }
        clip = select_vat_clip_with_hysteresis(clip, 2.30, 1, 1);
        assert_eq!(clip, 1, "must drop back to Walk at <= 2.35 m/s");

        // Dual-clip crossfade smoothly decays from 1.0 -> 0.0 over ~0.24 s (zero 1-frame pop!)
        let mut st = VatAgentAnimState::default();
        let dt = 1.0 / 60.0;
        // Start idle
        let _ = step_vat_agent_anim_state(
            &mut st,
            1,
            0,
            1,
            255,
            [0.0, 0.0],
            0.0,
            0.0,
            0.0,
            ANIM_IDLE,
            0,
            1.0,
            32,
            dt,
        );
        assert_eq!(st.clip, 0);
        // Accelerate into Walk -> crossfade starts at 1.0 (outgoing Idle blended smoothly into Walk)
        let (_, _, _, _, fl_switch) = step_vat_agent_anim_state(
            &mut st,
            1,
            0,
            1,
            255,
            [0.02, 0.0],
            0.0,
            0.0,
            1.40,
            1,
            0,
            1.0,
            32,
            dt,
        );
        assert_eq!(st.clip, 1);
        assert_eq!(st.prev_clip, 0);
        let mut prev_w = (fl_switch[1] >> 16) & 0xff;
        assert_eq!(
            prev_w, 255,
            "clip switch must start smooth crossfade at weight 1.0"
        );
        for step in 0..20 {
            let (_, _, _, _, fl) = step_vat_agent_anim_state(
                &mut st,
                1,
                0,
                1,
                255,
                [0.02 + (step as f32) * 0.02, 0.0],
                0.0,
                0.0,
                1.40,
                1,
                0,
                1.0,
                32,
                dt,
            );
            let w = (fl[1] >> 16) & 0xff;
            assert!(w <= prev_w, "crossfade weight must decay monotonically");
            prev_w = w;
        }
        assert_eq!(prev_w, 0, "crossfade must finish cleanly after 0.24 s");
    }

    #[test]
    fn w15_vat_height_scale_cadence_smoothed_yaw_and_slope_pitch_packing() {
        // 1. `height_scale`-normalized cadence: tall citizen steps slower than petite citizen at same speed
        let speed = 1.45_f32;
        let short_rate = vat_stride_cycles_per_sec(1, speed, 0.92);
        let tall_rate = vat_stride_cycles_per_sec(1, speed, 1.08);
        assert!(
            short_rate > tall_rate * 1.15,
            "petite (0.92) citizen must step faster than tall (1.08) citizen at equal speed: {short_rate} vs {tall_rate}"
        );
        assert!((short_rate - speed / (VAT_WALK_STRIDE_M * 0.92)).abs() < 1e-4);
        assert!((tall_rate - speed / (VAT_WALK_STRIDE_M * 1.08)).abs() < 1e-4);

        // 2. Exponential yaw smoothing takes shortest arc across +/- PI wrap without 1-frame snap
        let (yaw_step1, dyaw1) = smooth_vat_yaw(PI - 0.05, -PI + 0.05, 1.0 / 60.0);
        assert!(
            dyaw1 > 0.0 && dyaw1 < 0.03,
            "shortest-arc smoothing across PI must move smoothly by small positive step, got {dyaw1}"
        );
        assert!(yaw_step1.abs() > PI - 0.06);

        // 3. Slope pitch encoding round-trips cleanly across uphill (+0.25 rad) & downhill (-0.25 rad)
        for &slope in &[-0.35_f32, -0.18, 0.0, 0.18, 0.35] {
            let fl = pack_vat_flags_lod(1, 1, 255, 12.5, 0.5, slope, [0.0, 0.0], 0.5, 0.0);
            let raw_u8 = ((fl[1] >> 24) & 0xff) as u8;
            let decoded = (f32::from(raw_u8 as i8) / 127.0) * 0.50;
            assert!(
                (decoded - slope).abs() < 0.006,
                "slope pitch round-trip drift too large: expected {slope}, got {decoded}"
            );
        }
    }

    #[test]
    fn w15_hm08_vat_binary_loads_128_grounded_seamless_frames() {
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
            .expect("workspace root");
        let (mesh, pos_img, nrm_img, params) = try_load_hm08_vat_binary(repo_root)
            .expect("re-baked song_citizen_hm08_vat.bin must load");
        assert_eq!(params.tex_info.y as usize, 128);
        assert!(params.tex_info.x as usize >= 1_000);
        assert_eq!(pos_img.texture_descriptor.size.height, 128);
        assert_eq!(nrm_img.texture_descriptor.size.height, 128);
        assert!(mesh.count_vertices() >= 1_000);
        assert!(
            params.bbox_min.y >= -0.025 && params.bbox_min.y <= 0.005,
            "VAT mesh must stay grounded near y=0, got bbox_min.y={}",
            params.bbox_min.y
        );
    }

    #[test]
    fn w25p3_vat_crowd_excludes_shaolin_and_longmen_boss_arenas() {
        let mut sim =
            jianghu_sim::SimWorld::new(25_303, 512, 64, &jianghu_core::ContentRegistry::default());
        let liu_idx = jianghu_sim::wuxia_boss_gauntlet::WuxiaLegendBossId::LiuGuyun.index();
        sim.wuxia_gauntlet.bosses[liu_idx].engaged = true;
        let liu = (
            sim.wuxia_gauntlet.bosses[liu_idx].x_mm,
            sim.wuxia_gauntlet.bosses[liu_idx].z_mm,
            sim.wuxia_gauntlet.bosses[liu_idx].elevation_mm,
        );
        let abbot_idx = jianghu_sim::mountain_trials::MountainBossKind::ShaolinVajraAbbot.index();
        sim.mountain_trials.bosses[abbot_idx].sparring_active = true;
        let abbot = (
            sim.mountain_trials.bosses[abbot_idx].x_mm,
            sim.mountain_trials.bosses[abbot_idx].z_mm,
            sim.mountain_trials.bosses[abbot_idx].elevation_mm,
        );
        let centers = collect_active_boss_vat_exclusion_centers(&sim, abbot.0, abbot.1);
        assert!(vat_citizen_blocked_by_active_boss_arena(
            abbot.0 + 1_800,
            abbot.1 - 1_200,
            abbot.2,
            &centers
        ));
        assert!(vat_citizen_blocked_by_active_boss_arena(
            liu.0 + 2_200,
            liu.1 + 1_500,
            liu.2,
            &centers
        ));
        assert!(!vat_citizen_blocked_by_active_boss_arena(
            abbot.0 + 14_000,
            abbot.1,
            abbot.2,
            &centers
        ));
    }
}
