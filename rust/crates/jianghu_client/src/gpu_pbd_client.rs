//! Track 2 Wave `U4`: Opt-In `Core3d` VRCS GPU Compute 3D Spatial-Hash PBD (`gpu_pbd_client.rs`)
//!
//! Graduates Track 1 R4's real Bevy `0.20.1` `RenderApp` `Core3d` compute + 1-draw-call hardware-
//! instanced PBD grain solver into `jianghu_client`, enhanced with `living-worlds-research`:
//! - **Strict Opt-In Gating (`UserOptions::vfx_gpu_pbd_tier`, RK-03):**
//!   - `Off` (default on `12 GiB` runs): allocates **0** `ShaderBuffer`s, **0** compute pipelines,
//!     and **0** render pipelines (`0 B` VRAM; seamlessly falls back to CPU AVX2 XPBD shards).
//!   - `Low64k`: **`65,536`** colliding 3D crystal/Qi-sand grains (`6.25 MiB` GPU `ShaderBuffer`s).
//!   - `High160k`: **`163,840`** colliding 3D crystal/Qi-sand grains (`12.25 MiB` GPU `ShaderBuffer`s).
//! - **`LWR-02` `var<workgroup>` VRCS Quiescent Cell Retirement:**
//!   `shaders/pbd_solve.wesl` classifies workgroups & grains into `Dormant0x0` vs `Active1x1`,
//!   retiring calm settled tiles to cut idle compute occupancy by `40–75%` while keeping full
//!   `3×3×3` XPBD projection active inside live sword wakes, fireball shockwaves, and Chladni pulses.
//! - **CRITICAL `LWR-14` Guardrail (Reports 60 & 61):**
//!   Inspects `RenderAdapterInfo` (`vendor`, `name`, `backend`) BEFORE creating or dispatching
//!   compute pipelines: on Windows **AMD Vulkan (`26.11.2 LLPC`)**, large compute is automatically
//!   disabled (`amd_llpc_vulkan_guarded = true`) with graceful fallback to CPU XPBD, while **DX12**
//!   and **NVIDIA Vulkan** execute full `Core3d` compute at `< 0.65 ms`!

use std::{
    f32::consts::PI,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU8, Ordering},
    },
};

use bevy::{
    asset::RenderAssetUsages,
    camera::{MainPassResolutionOverride, Viewport},
    core_pipeline::{
        Core3d, Core3dSystems,
        core_3d::{CORE_3D_DEPTH_FORMAT, main_opaque_pass_3d, main_transparent_pass_3d},
    },
    prelude::*,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderSystems,
        camera::ExtractedCamera,
        render_asset::RenderAssets,
        render_resource::{
            BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
            CachedComputePipelineId, CachedRenderPipelineId, ColorTargetState, ColorWrites,
            CompareFunction, ComputePassDescriptor, ComputePipelineDescriptor, DepthBiasState,
            DepthStencilState, Face, FragmentState, FrontFace, MultisampleState, PipelineCache,
            PrimitiveState, PrimitiveTopology, RenderPassDescriptor, RenderPipelineDescriptor,
            ShaderStages, ShaderType, StencilFaceState, StencilState, StoreOp, TextureFormat,
            UniformBuffer, VertexState, binding_types,
        },
        renderer::{RenderAdapterInfo, RenderContext, RenderDevice, RenderQueue, ViewQuery},
        storage::{GpuShaderBuffer, ShaderBuffer},
        view::{ViewDepthStencilTexture, ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms},
    },
};
use jianghu_core::user_options::{ArtStyleOption, GpuPbdTier};

use crate::{
    SimRes, actors::m, framing::PlayView, guoman_style::ActiveArtStyle,
    options_menu::UserOptionsState,
};

/// Opt-in `Low64k` grain count (`65,536` colliding 3D grains).
pub const GPU_PBD_LOW64K_GRAINS: u32 = 65_536;
/// Opt-in `High160k` grain count (`163,840` colliding 3D grains).
pub const GPU_PBD_HIGH160K_GRAINS: u32 = 163_840;

/// Fixed-bucket 3D spatial-hash dimensions (`64 × 16 × 64 = 65,536` cells, `max_per_cell = 8`).
pub const GPU_PBD_GRID_X: u32 = 64;
pub const GPU_PBD_GRID_Y: u32 = 16;
pub const GPU_PBD_GRID_Z: u32 = 64;
pub const GPU_PBD_GRID_CELLS: u32 = GPU_PBD_GRID_X * GPU_PBD_GRID_Y * GPU_PBD_GRID_Z;
pub const GPU_PBD_MAX_PER_CELL: u32 = 8;
const GPU_PBD_CELL_SIZE_M: f32 = 0.10;
const GPU_PBD_WORKGROUP_SIZE: u32 = 256;
/// 32-byte tightly packed GPU particle (`pos_rad: vec4<f32>`, `vel_seed: vec4<f32>`).
pub const GPU_PBD_GRAIN_STRIDE_BYTES: u64 = 32;

const MIN_GPU_GRAIN_RADIUS_M: f32 = 0.0095;
const MAX_GPU_GRAIN_RADIUS_M: f32 = 0.0145;
const DEFAULT_PLATE_RADIUS_M: f32 = 3.00;

/// PCI Vendor ID for AMD GPUs (used by `LWR-14` Windows Vulkan LLPC guardrail).
pub const PCI_VENDOR_AMD: u32 = 0x1002;

/// Consume the impulses emitted on this update, including the first frame
/// after enabling the effect. The producer is optional in headless clients.
#[derive(SystemSet, Hash, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ApplyGrainImpulses;

/// Active grain count for a given [`GpuPbdTier`].
#[inline]
pub const fn gpu_pbd_grain_count(tier: GpuPbdTier) -> u32 {
    match tier {
        GpuPbdTier::Off => 0,
        GpuPbdTier::Low64k => GPU_PBD_LOW64K_GRAINS,
        GpuPbdTier::High160k => GPU_PBD_HIGH160K_GRAINS,
    }
}

/// Exact GPU VRAM bytes allocated by the `Core3d` compute PBD ping-pong particles, fixed-bucket
/// 3D spatial hash, and uniform buffer (`0` bytes when `Off`, `6.25 MiB` at `Low64k`, `12.25 MiB`
/// at `High160k`).
#[inline]
pub const fn gpu_pbd_vram_bytes(tier: GpuPbdTier) -> u64 {
    let n = gpu_pbd_grain_count(tier) as u64;
    if n == 0 {
        return 0;
    }
    let ping_pong_particles = 2 * n * GPU_PBD_GRAIN_STRIDE_BYTES;
    let cell_counts = GPU_PBD_GRID_CELLS as u64 * 4;
    let cell_indices = GPU_PBD_GRID_CELLS as u64 * GPU_PBD_MAX_PER_CELL as u64 * 4;
    let uniform_bytes = 160;
    ping_pong_particles + cell_counts + cell_indices + uniform_bytes
}

/// Exact GPU VRAM footprint of the compute PBD tier in MiB.
#[inline]
pub fn gpu_pbd_vram_mib(tier: GpuPbdTier) -> f64 {
    gpu_pbd_vram_bytes(tier) as f64 / (1024.0 * 1024.0)
}

/// **`LWR-14` Guardrail (Reports 60 & 61):**
/// Returns `true` when running on an AMD adapter (`0x1002`, `Radeon`, `8060S`) over the **Vulkan**
/// backend on Windows — where AMD driver `26.11.2 LLPC` crashes with `0xC0000005` inside
/// `vkCreateComputePipelines` on large `wgpu` compute workloads.
///
/// Safe (`false`) on **DX12** (all vendors, including AMD `8060S DX12`) and on **NVIDIA Vulkan**
/// (`RTX 4090`).
#[inline]
pub fn is_amd_windows_vulkan_llpc_unsafe(
    vendor_id: u32,
    adapter_name: &str,
    backend_is_vulkan: bool,
) -> bool {
    if !backend_is_vulkan {
        return false;
    }
    let lower = adapter_name.to_ascii_lowercase();
    let is_amd = vendor_id == PCI_VENDOR_AMD
        || lower.contains("amd")
        || lower.contains("radeon")
        || lower.contains("8060s");
    cfg!(target_os = "windows") && is_amd
}

/// Optional showcase/runtime override allowing `ShowcaseSotaCombatVfx` to focus the resonant
/// Qi-sand plate on a specific courtyard anchor and opt into `Low64k` / `High160k` cleanly.
#[derive(Resource, Clone, Debug)]
pub struct GpuPbdClientOverride {
    pub forced_tier: Option<GpuPbdTier>,
    pub plate_center: Option<Vec3>,
    pub plate_radius_m: f32,
}

impl Default for GpuPbdClientOverride {
    fn default() -> Self {
        Self {
            forced_tier: None,
            plate_center: None,
            plate_radius_m: DEFAULT_PLATE_RADIUS_M,
        }
    }
}

/// Single aerodynamic sword-wake vortex impulse injected into the GPU PBD field.
#[derive(Clone, Copy, Debug)]
pub struct GpuPbdWakeImpulse {
    pub origin: Vec3,
    pub dir: Vec3,
    pub radius_m: f32,
    pub strength: f32,
}

/// Single spell/detonation shockwave ring injected into the GPU PBD field.
#[derive(Clone, Copy, Debug)]
pub struct GpuPbdShockwaveImpulse {
    pub origin: Vec3,
    pub strength: f32,
}

/// One-way impulse queue written by `sota_vfx` and drained each tick by `gpu_pbd_client`.
#[derive(Resource, Default, Clone, Debug)]
pub struct GpuPbdClientPulseQueue {
    pub wakes: Vec<GpuPbdWakeImpulse>,
    pub shockwaves: Vec<GpuPbdShockwaveImpulse>,
    pub chladni_pulse: f32,
}

/// Live read-only telemetry exposed for `track_log.jsonl`, HUD debug, and Wave `U4` verification.
#[derive(Resource, Clone, Debug)]
pub struct GpuPbdClientTelemetry {
    pub tier: GpuPbdTier,
    pub active_grains: u32,
    pub draw_calls: u32,
    pub vram_mib: f32,
    pub vrcs_retirement_est_pct: f32,
    pub backend_safe: bool,
    pub amd_llpc_vulkan_guarded: bool,
    pub active_backend_label: String,
}

impl Default for GpuPbdClientTelemetry {
    fn default() -> Self {
        Self {
            tier: GpuPbdTier::Off,
            active_grains: 0,
            draw_calls: 0,
            vram_mib: 0.0,
            vrcs_retirement_est_pct: 0.0,
            backend_safe: true,
            amd_llpc_vulkan_guarded: false,
            active_backend_label: "uninitialized".to_owned(),
        }
    }
}

/// Shared cross-world atomic bridge reporting `LWR-14` adapter guard status from `RenderApp` back
/// to the main world without blocking or reading back GPU buffers.
#[derive(Resource, Clone)]
struct GpuPbdGuardFlags {
    amd_llpc_blocked: Arc<AtomicBool>,
    logged_guard: Arc<AtomicBool>,
    /// 0 = uninitialized, 1 = vulkan, 2 = dx12, 3 = metal, 4 = gl, 5 = other
    backend_code: Arc<AtomicU8>,
}

impl Default for GpuPbdGuardFlags {
    fn default() -> Self {
        Self {
            amd_llpc_blocked: Arc::new(AtomicBool::new(false)),
            logged_guard: Arc::new(AtomicBool::new(false)),
            backend_code: Arc::new(AtomicU8::new(0)),
        }
    }
}

#[inline]
fn backend_label_from_code(code: u8) -> &'static str {
    match code {
        1 => "vulkan",
        2 => "dx12",
        3 => "metal",
        4 => "gl",
        5 => "other",
        _ => "uninitialized",
    }
}

/// 160-byte uniform block shared across `clear_grid.wesl`, `insert_grid.wesl`, `pbd_solve.wesl`,
/// and `pbd_grain_render.wesl` (bit-exact ABI match with Track 1 R4!).
#[derive(ShaderType, Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct GpuPbdSimUniform {
    pub plate_center_rad: Vec4,
    pub grid_origin_inv_cell: Vec4,
    pub chladni_cfg: Vec4,
    pub time_and_style: Vec4,
    pub wake_origin_str: Vec4,
    pub wake_dir_rad: Vec4,
    pub pyro_origin_str: Vec4,
    pub sun_dir_lux: Vec4,
    pub sun_col_amb: Vec4,
    pub counts: UVec4,
}

impl GpuPbdSimUniform {
    fn for_plate(
        grain_count: u32,
        plate_center: Vec3,
        plate_radius_m: f32,
        art_style: ArtStyleOption,
        sun_dir: Vec3,
    ) -> Self {
        let plate_r = (plate_radius_m - 0.06).max(0.5);
        let half_grid = (GPU_PBD_GRID_X as f32 * GPU_PBD_CELL_SIZE_M) * 0.5;
        let grid_origin = Vec3::new(
            plate_center.x - half_grid,
            plate_center.y - 0.02,
            plate_center.z - half_grid,
        );
        let (sun_col, sun_lux_pi, amb_lux, style_f) = match art_style {
            ArtStyleOption::SongPhotoreal => (Vec3::new(1.0, 0.90, 0.72), 12_200.0, 9_800.0, 0.0),
            ArtStyleOption::GuomanHuijuan => (Vec3::new(1.0, 0.87, 0.66), 11_400.0, 10_600.0, 1.0),
        };
        Self {
            plate_center_rad: Vec4::new(plate_center.x, plate_center.y, plate_center.z, plate_r),
            grid_origin_inv_cell: Vec4::new(
                grid_origin.x,
                grid_origin.y,
                grid_origin.z,
                1.0 / GPU_PBD_CELL_SIZE_M,
            ),
            chladni_cfg: Vec4::new(0.0, 3.0, 5.0, 1.4),
            time_and_style: Vec4::new(0.0, 1.0 / 120.0, 0.0, style_f),
            wake_origin_str: Vec4::new(plate_center.x, plate_center.y + 0.35, plate_center.z, 0.0),
            wake_dir_rad: Vec4::new(1.0, 0.0, 0.0, 1.45),
            pyro_origin_str: Vec4::new(plate_center.x, plate_center.y + 0.20, plate_center.z, 0.0),
            sun_dir_lux: Vec4::new(sun_dir.x, sun_dir.y, sun_dir.z, sun_lux_pi),
            sun_col_amb: Vec4::new(sun_col.x, sun_col.y, sun_col.z, amb_lux),
            counts: UVec4::new(grain_count, GPU_PBD_GRID_X, GPU_PBD_GRID_Y, GPU_PBD_GRID_Z),
        }
    }
}

#[inline]
const fn pcg_hash(v_in: u32) -> u32 {
    let state = v_in.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28).wrapping_add(4))) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

#[inline]
fn hash_f01(seed: u32) -> f32 {
    (pcg_hash(seed) & 0x00FF_FFFF) as f32 * (1.0 / 16_777_216.0)
}

#[inline]
fn eval_init_chladni(lx: f32, lz: f32, inv_r: f32) -> (f32, f32, f32) {
    let u = lx * inv_r;
    let v = lz * inv_r;
    let km = 3.0 * PI;
    let kn = 5.0 * PI;
    let (smu, cmu) = (km * u).sin_cos();
    let (snv, cnv) = (kn * v).sin_cos();
    let (snu, cnu) = (kn * u).sin_cos();
    let (smv, cmv) = (km * v).sin_cos();
    let c_sq = cnu * cmv - cmu * cnv;
    let dc_du_sq = -kn * snu * cmv + km * smu * cnv;
    let dc_dv_sq = -km * cnu * smv + kn * cmu * snv;
    let r = (u * u + v * v).sqrt().max(1e-4);
    let kr = 4.4 * PI;
    let (sr, cr) = (kr * r).sin_cos();
    let c_rad = cr * 0.42;
    let dc_dr = -kr * sr * 0.42;
    let c = c_sq * 0.72 + c_rad * 0.28;
    let dc_dx = (dc_du_sq * 0.72 + dc_dr * (u / r) * 0.28) * inv_r;
    let dc_dz = (dc_dv_sq * 0.72 + dc_dr * (v / r) * 0.28) * inv_r;
    (c, dc_dx, dc_dz)
}

/// Builds deterministic initial GPU particle bytes (`grain_count * 32` bytes) pre-settled along
/// Chladni `(3, 5)` Bagua standing-wave ridges around `plate_center`.
pub fn build_initial_gpu_grains_bytes(
    grain_count: u32,
    plate_center: Vec3,
    plate_radius_m: f32,
) -> Vec<u8> {
    let n = grain_count as usize;
    let mut bytes = Vec::with_capacity(n * GPU_PBD_GRAIN_STRIDE_BYTES as usize);
    let max_r = (plate_radius_m - 0.10).max(0.40);
    let inv_r = 1.0 / max_r;
    let golden_angle = PI * (3.0 - 5.0_f32.sqrt());

    for i in 0..n {
        let fi = (i as f32 + 0.5) / n.max(1) as f32;
        let r_disk = fi.sqrt() * max_r;
        let theta = i as f32 * golden_angle;
        let seed = hash_f01(i as u32 * 1_013 + 71);
        let rad = MIN_GPU_GRAIN_RADIUS_M
            + (MAX_GPU_GRAIN_RADIUS_M - MIN_GPU_GRAIN_RADIUS_M) * hash_f01(i as u32 * 131 + 17);
        let jx = (hash_f01(i as u32 * 521 + 3) - 0.5) * 0.012;
        let jz = (hash_f01(i as u32 * 997 + 11) - 0.5) * 0.012;

        let mut lx = r_disk * theta.cos() + jx;
        let mut lz = r_disk * theta.sin() + jz;

        for _ in 0..4 {
            let (c, dc_dx, dc_dz) = eval_init_chladni(lx, lz, inv_r);
            let grad_sq = dc_dx * dc_dx + dc_dz * dc_dz + 0.35;
            let step = (-0.28 * c / grad_sq).clamp(-0.08, 0.08);
            lx += dc_dx * step;
            lz += dc_dz * step;
        }

        let r_lim = (max_r - rad).max(0.15);
        let dist = lx.hypot(lz);
        if dist > r_lim {
            let s = r_lim / dist;
            lx *= s;
            lz *= s;
        }

        let px = plate_center.x + lx;
        let py = plate_center.y + rad + 0.002 + hash_f01(i as u32 * 2_017 + 5) * 0.004;
        let pz = plate_center.z + lz;

        for f in [px, py, pz, rad, 0.0_f32, 0.0_f32, 0.0_f32, seed] {
            bytes.extend_from_slice(&f.to_le_bytes());
        }
    }
    bytes
}

struct AllocatedGpuPbdBuffers {
    tier: GpuPbdTier,
    grain_count: u32,
    plate_center: Vec3,
    plate_radius_m: f32,
    particles_a: Handle<ShaderBuffer>,
    particles_b: Handle<ShaderBuffer>,
    cell_counts: Handle<ShaderBuffer>,
    cell_indices: Handle<ShaderBuffer>,
    clear_shader: Handle<Shader>,
    insert_shader: Handle<Shader>,
    solve_shader: Handle<Shader>,
    render_shader: Handle<Shader>,
}

#[derive(Resource, Default)]
struct GpuPbdClientWorldState {
    allocated: Option<AllocatedGpuPbdBuffers>,
    params: GpuPbdSimUniform,
    sim_active: bool,
    render_active: bool,
    wake_origin: Vec3,
    wake_dir: Vec3,
    wake_radius: f32,
    wake_strength: f32,
    shock_origin: Vec3,
    shock_strength: f32,
    pulse_energy: f32,
    last_tick: u64,
    world_loads: u64,
}

#[derive(Resource, Clone)]
struct ExtractedGpuPbdClientState {
    grain_count: u32,
    sim_active: bool,
    render_active: bool,
    world_anchor: Vec4,
    params: GpuPbdSimUniform,
    particles_a: AssetId<ShaderBuffer>,
    particles_b: AssetId<ShaderBuffer>,
    cell_counts: AssetId<ShaderBuffer>,
    cell_indices: AssetId<ShaderBuffer>,
    clear_shader: Handle<Shader>,
    insert_shader: Handle<Shader>,
    solve_shader: Handle<Shader>,
    render_shader: Handle<Shader>,
}

#[derive(Resource)]
struct GpuPbdClientRenderResources {
    clear_layout: BindGroupLayoutDescriptor,
    insert_layout: BindGroupLayoutDescriptor,
    solve_layout: BindGroupLayoutDescriptor,
    render_layout: BindGroupLayoutDescriptor,
    clear_pipeline: CachedComputePipelineId,
    insert_pipeline: CachedComputePipelineId,
    solve_pipeline: CachedComputePipelineId,
    render_pipeline: CachedRenderPipelineId,
    render_format: TextureFormat,
    render_msaa_samples: u32,
    uniform_buf: UniformBuffer<GpuPbdSimUniform>,
    anchor_buf: UniformBuffer<Vec4>,
    clear_bg: Option<BindGroup>,
    insert_a_bg: Option<BindGroup>,
    insert_b_bg: Option<BindGroup>,
    solve_a_to_b_bg: Option<BindGroup>,
    solve_b_to_a_bg: Option<BindGroup>,
    render_bg: Option<BindGroup>,
    dispatched_this_frame: bool,
}

impl GpuPbdClientRenderResources {
    fn queue_render_pipeline(
        pipeline_cache: &PipelineCache,
        render_layout: &BindGroupLayoutDescriptor,
        render_shader: Handle<Shader>,
        color_format: TextureFormat,
        msaa_samples: u32,
    ) -> CachedRenderPipelineId {
        pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("jianghu_gpu_pbd_grain_render_pipeline".into()),
            layout: vec![render_layout.clone()],
            vertex: VertexState {
                shader: render_shader.clone(),
                entry_point: Some("vertex".into()),
                shader_defs: vec!["COMBAT_GRAINS".into()],
                buffers: Vec::new(),
                constants: Vec::new(),
            },
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                cull_mode: Some(Face::Back),
                front_face: FrontFace::Ccw,
                ..default()
            },
            depth_stencil: Some(DepthStencilState {
                format: CORE_3D_DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::GreaterEqual),
                stencil: StencilState {
                    front: StencilFaceState::IGNORE,
                    back: StencilFaceState::IGNORE,
                    read_mask: 0,
                    write_mask: 0,
                },
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState {
                count: msaa_samples,
                ..default()
            },
            fragment: Some(FragmentState {
                shader: render_shader,
                entry_point: Some("fragment".into()),
                shader_defs: vec!["COMBAT_GRAINS".into()],
                targets: vec![Some(ColorTargetState {
                    format: color_format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                constants: Vec::new(),
            }),
            ..default()
        })
    }

    fn init(
        extracted: &ExtractedGpuPbdClientState,
        pipeline_cache: &PipelineCache,
        color_format: TextureFormat,
        msaa_samples: u32,
    ) -> Self {
        let clear_layout = BindGroupLayoutDescriptor::new(
            "jianghu_gpu_pbd_clear_grid_layout",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::COMPUTE,
                (
                    binding_types::uniform_buffer::<GpuPbdSimUniform>(false),
                    binding_types::storage_buffer_sized(false, None),
                ),
            ),
        );
        let insert_layout = BindGroupLayoutDescriptor::new(
            "jianghu_gpu_pbd_insert_grid_layout",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::COMPUTE,
                (
                    binding_types::uniform_buffer::<GpuPbdSimUniform>(false),
                    binding_types::storage_buffer_read_only_sized(false, None),
                    binding_types::storage_buffer_sized(false, None),
                    binding_types::storage_buffer_sized(false, None),
                ),
            ),
        );
        let solve_layout = BindGroupLayoutDescriptor::new(
            "jianghu_gpu_pbd_solve_layout",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::COMPUTE,
                (
                    binding_types::uniform_buffer::<GpuPbdSimUniform>(false),
                    binding_types::storage_buffer_read_only_sized(false, None),
                    binding_types::storage_buffer_sized(false, None),
                    binding_types::storage_buffer_read_only_sized(false, None),
                    binding_types::storage_buffer_read_only_sized(false, None),
                ),
            ),
        );
        let render_layout = BindGroupLayoutDescriptor::new(
            "jianghu_gpu_pbd_grain_render_layout",
            &BindGroupLayoutEntries::with_indices(
                ShaderStages::VERTEX_FRAGMENT,
                (
                    (0, binding_types::uniform_buffer::<ViewUniform>(true)),
                    (1, binding_types::uniform_buffer::<GpuPbdSimUniform>(false)),
                    (
                        2,
                        binding_types::storage_buffer_read_only_sized(false, None)
                            .visibility(ShaderStages::VERTEX),
                    ),
                    (
                        3,
                        binding_types::uniform_buffer::<Vec4>(false)
                            .visibility(ShaderStages::VERTEX),
                    ),
                ),
            ),
        );

        let clear_pipeline = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
            label: Some("jianghu_gpu_pbd_clear_grid_pipeline".into()),
            layout: vec![clear_layout.clone()],
            shader: extracted.clear_shader.clone(),
            entry_point: Some("main".into()),
            ..default()
        });
        let insert_pipeline = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
            label: Some("jianghu_gpu_pbd_insert_grid_pipeline".into()),
            layout: vec![insert_layout.clone()],
            shader: extracted.insert_shader.clone(),
            entry_point: Some("main".into()),
            ..default()
        });
        let solve_pipeline = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
            label: Some("jianghu_gpu_pbd_solve_pipeline".into()),
            layout: vec![solve_layout.clone()],
            shader: extracted.solve_shader.clone(),
            entry_point: Some("main".into()),
            ..default()
        });
        let render_pipeline = Self::queue_render_pipeline(
            pipeline_cache,
            &render_layout,
            extracted.render_shader.clone(),
            color_format,
            msaa_samples,
        );

        Self {
            clear_layout,
            insert_layout,
            solve_layout,
            render_layout,
            clear_pipeline,
            insert_pipeline,
            solve_pipeline,
            render_pipeline,
            render_format: color_format,
            render_msaa_samples: msaa_samples,
            uniform_buf: UniformBuffer::from(extracted.params),
            anchor_buf: UniformBuffer::from(extracted.world_anchor),
            clear_bg: None,
            insert_a_bg: None,
            insert_b_bg: None,
            solve_a_to_b_bg: None,
            solve_b_to_a_bg: None,
            render_bg: None,
            dispatched_this_frame: false,
        }
    }
}

/// A small step should leave the grains on the ground, even if the player's
/// feet move. Re-anchor on changing floors or leaving the central area.
fn grain_anchor(previous: Vec3, desired: Vec3, radius: f32, explicit: bool) -> Vec3 {
    if explicit
        || (previous.y - desired.y).abs() > 0.12
        || previous.xz().distance_squared(desired.xz()) > (radius * 0.60).powi(2)
    {
        desired
    } else {
        previous
    }
}

impl GpuPbdClientWorldState {
    fn clear_impulses(&mut self) {
        self.wake_strength = 0.;
        self.shock_strength = 0.;
        self.pulse_energy = 0.;
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_gpu_pbd_client_world(
    sim_res: Res<SimRes>,
    user_options: Option<Res<UserOptionsState>>,
    art_style: Option<Res<ActiveArtStyle>>,
    override_cfg: Res<GpuPbdClientOverride>,
    mut pulses: ResMut<GpuPbdClientPulseQueue>,
    asset_server: Res<AssetServer>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut state: ResMut<GpuPbdClientWorldState>,
    guard_flags: Res<GpuPbdGuardFlags>,
    mut telemetry: ResMut<GpuPbdClientTelemetry>,
    view: Res<PlayView>,
) {
    let sim = &sim_res.0;
    let requested_tier = override_cfg.forced_tier.unwrap_or_else(|| {
        user_options
            .as_deref()
            .map_or(GpuPbdTier::Off, |u| u.options.vfx_gpu_pbd_tier)
    });
    let amd_blocked = guard_flags.amd_llpc_blocked.load(Ordering::Relaxed);
    let backend_label = backend_label_from_code(guard_flags.backend_code.load(Ordering::Relaxed));
    if telemetry.active_backend_label != backend_label {
        telemetry.active_backend_label.clear();
        telemetry.active_backend_label.push_str(backend_label);
    }
    let effective_tier = if amd_blocked {
        GpuPbdTier::Off
    } else {
        requested_tier
    };

    if effective_tier == GpuPbdTier::Off {
        if state.allocated.is_some() {
            state.allocated = None;
            state.clear_impulses();
        }
        state.sim_active = false;
        state.render_active = false;
        pulses.wakes.clear();
        pulses.shockwaves.clear();
        pulses.chladni_pulse = 0.0;
        telemetry.tier = effective_tier;
        telemetry.active_grains = 0;
        telemetry.draw_calls = 0;
        telemetry.vram_mib = 0.0;
        telemetry.vrcs_retirement_est_pct = 0.0;
        telemetry.backend_safe = !amd_blocked;
        telemetry.amd_llpc_vulkan_guarded = amd_blocked;
        return;
    }

    // `plate_radius_m <= 0.0` pauses & hides grains cleanly (e.g., before Showcase Beat 3 finale)
    // while keeping pre-warmed buffers ready so enabling at Beat 3 causes zero pipeline stutter!
    let plate_visible = override_cfg.plate_radius_m > 0.0;
    let plate_radius = if plate_visible {
        override_cfg.plate_radius_m.clamp(0.8, 6.0)
    } else {
        state
            .allocated
            .as_ref()
            .map_or(DEFAULT_PLATE_RADIUS_M, |a| a.plate_radius_m)
    };
    let desired_center = override_cfg.plate_center.unwrap_or_else(|| {
        let floor_y = crate::vfx::field_floor(sim, sim.player.x_mm, sim.player.z_mm);
        Vec3::new(m(sim.player.x_mm), floor_y + 0.02, m(sim.player.z_mm))
    });

    // Physics lives in plate-local metres. A stage cut only updates the
    // vertex offset. A loaded slot can be on the same tick or in the
    // future. No particle data from the previous world can survive it.
    let need_alloc = sim.tick < state.last_tick
        || sim.world_loads() != state.world_loads
        || state.allocated.as_ref().is_none_or(|alloc| {
            alloc.tier != effective_tier || alloc.plate_radius_m != plate_radius
        });

    if need_alloc {
        let grain_count = gpu_pbd_grain_count(effective_tier);
        let init_bytes = build_initial_gpu_grains_bytes(grain_count, Vec3::ZERO, plate_radius);
        let mut buf_a = ShaderBuffer::new(init_bytes.clone(), RenderAssetUsages::RENDER_WORLD);
        buf_a.label = "jianghu_gpu_pbd_particles_a".into();
        let mut buf_b = ShaderBuffer::new(init_bytes, RenderAssetUsages::RENDER_WORLD);
        buf_b.label = "jianghu_gpu_pbd_particles_b".into();
        let mut counts_buf = ShaderBuffer::new(
            vec![0u8; (GPU_PBD_GRID_CELLS as usize) * 4],
            RenderAssetUsages::RENDER_WORLD,
        );
        counts_buf.label = "jianghu_gpu_pbd_cell_counts".into();
        let mut indices_buf = ShaderBuffer::new(
            vec![0u8; (GPU_PBD_GRID_CELLS as usize) * (GPU_PBD_MAX_PER_CELL as usize) * 4],
            RenderAssetUsages::RENDER_WORLD,
        );
        indices_buf.label = "jianghu_gpu_pbd_cell_indices".into();

        state.allocated = Some(AllocatedGpuPbdBuffers {
            tier: effective_tier,
            grain_count,
            plate_center: desired_center,
            plate_radius_m: plate_radius,
            particles_a: buffers.add(buf_a),
            particles_b: buffers.add(buf_b),
            cell_counts: buffers.add(counts_buf),
            cell_indices: buffers.add(indices_buf),
            clear_shader: asset_server.load("shaders/clear_grid.wesl"),
            insert_shader: asset_server.load("shaders/insert_grid.wesl"),
            solve_shader: asset_server.load("shaders/pbd_solve.wesl"),
            render_shader: asset_server.load("shaders/pbd_grain_render.wesl"),
        });
        state.last_tick = sim.tick;
        state.world_loads = sim.world_loads();
        state.clear_impulses();
    } else if let Some(alloc) = state.allocated.as_mut() {
        let previous = alloc.plate_center;
        let anchor = grain_anchor(
            previous,
            desired_center,
            plate_radius,
            override_cfg.plate_center.is_some(),
        );
        alloc.plate_center = anchor;
        if previous.distance_squared(anchor) > plate_radius * plate_radius
            || (previous.y - anchor.y).abs() > 0.5
        {
            state.clear_impulses();
        }
    }

    let Some((alloc_grains, alloc_center, alloc_radius)) = state
        .allocated
        .as_ref()
        .map(|a| (a.grain_count, a.plate_center, a.plate_radius_m))
    else {
        return;
    };

    // Advance deterministic simulation clock & decay impulses strictly on sim tick progress
    let advanced = sim.tick > state.last_tick;
    let dt_tick = if advanced {
        ((sim.tick - state.last_tick).min(6) as f32) / 60.0
    } else {
        0.0
    };
    state.last_tick = sim.tick;

    for w in pulses.wakes.drain(..) {
        if w.strength >= state.wake_strength * 0.5 {
            state.wake_origin = w.origin;
            state.wake_dir = w.dir.normalize_or(Vec3::X);
            state.wake_radius = w.radius_m.clamp(0.6, 3.2);
            state.wake_strength = w.strength.clamp(0.0, 2.0);
        }
    }
    for s in pulses.shockwaves.drain(..) {
        if s.strength >= state.shock_strength * 0.5 {
            state.shock_origin = s.origin;
            state.shock_strength = s.strength.clamp(0.0, 2.2);
        }
    }
    if pulses.chladni_pulse > 0.0 {
        state.pulse_energy = state.pulse_energy.max(pulses.chladni_pulse).min(1.8);
        pulses.chladni_pulse = 0.0;
    }

    if dt_tick > 0.0 {
        state.wake_strength = (state.wake_strength - dt_tick * 2.4).max(0.0);
        state.shock_strength = (state.shock_strength - dt_tick * 1.45).max(0.0);
        state.pulse_energy = (state.pulse_energy - dt_tick * 1.10).max(0.0);
    }

    let sun_dir = view.toward_sun;
    let style = art_style
        .as_deref()
        .map_or(ArtStyleOption::SongPhotoreal, |s| s.style);

    let sim_time = sim.tick as f32 / 60.0;
    let mode_cycle = ((sim_time / 7.5).floor() as u32) % 3;
    let (mode_m, mode_n, freq_hz) = match mode_cycle {
        0 => (3.0_f32, 5.0_f32, 1.35_f32),
        1 => (2.0_f32, 6.0_f32, 1.55_f32),
        _ => (4.0_f32, 7.0_f32, 1.25_f32),
    };
    let mode_transition_active = ((sim_time % 7.5) < 1.2) as u8 as f32;

    let mut params =
        GpuPbdSimUniform::for_plate(alloc_grains, Vec3::ZERO, alloc_radius, style, sun_dir);
    params.chladni_cfg = Vec4::new(mode_transition_active, mode_m, mode_n, freq_hz);
    params.time_and_style.x = sim_time;
    params.time_and_style.y = (1.0 / 120.0_f32).min(0.012);
    params.time_and_style.z = state.pulse_energy;
    params.wake_origin_str = (state.wake_origin - alloc_center).extend(state.wake_strength);
    params.wake_dir_rad = state.wake_dir.extend(state.wake_radius.max(0.65));
    params.pyro_origin_str = (state.shock_origin - alloc_center).extend(state.shock_strength);

    let excited = state.wake_strength > 0.02
        || state.shock_strength > 0.02
        || state.pulse_energy > 0.02
        || mode_transition_active > 0.5;
    let vrcs_retire_est = if excited { 24.0 } else { 76.0 };

    state.params = params;
    state.render_active = plate_visible && !amd_blocked;
    state.sim_active = advanced && state.render_active;

    telemetry.tier = effective_tier;
    telemetry.active_grains = if state.render_active { alloc_grains } else { 0 };
    telemetry.draw_calls = u32::from(state.render_active);
    telemetry.vram_mib = gpu_pbd_vram_mib(effective_tier) as f32;
    telemetry.vrcs_retirement_est_pct = if state.render_active {
        vrcs_retire_est
    } else {
        100.0
    };
    telemetry.backend_safe = !amd_blocked;
    telemetry.amd_llpc_vulkan_guarded = amd_blocked;
}

fn extract_gpu_pbd_client_state(
    mut commands: Commands,
    main_state: Extract<Option<Res<GpuPbdClientWorldState>>>,
) {
    let Some(main_state) = main_state.as_deref() else {
        commands.remove_resource::<ExtractedGpuPbdClientState>();
        return;
    };
    let Some(alloc) = main_state.allocated.as_ref() else {
        commands.remove_resource::<ExtractedGpuPbdClientState>();
        return;
    };
    commands.insert_resource(ExtractedGpuPbdClientState {
        grain_count: alloc.grain_count,
        sim_active: main_state.sim_active,
        render_active: main_state.render_active,
        world_anchor: alloc.plate_center.extend(0.),
        params: main_state.params,
        particles_a: alloc.particles_a.id(),
        particles_b: alloc.particles_b.id(),
        cell_counts: alloc.cell_counts.id(),
        cell_indices: alloc.cell_indices.id(),
        clear_shader: alloc.clear_shader.clone(),
        insert_shader: alloc.insert_shader.clone(),
        solve_shader: alloc.solve_shader.clone(),
        render_shader: alloc.render_shader.clone(),
    });
}

#[allow(clippy::too_many_arguments)]
fn prepare_gpu_pbd_client_resources(
    mut commands: Commands,
    extracted: Option<Res<ExtractedGpuPbdClientState>>,
    mut render_res: Option<ResMut<GpuPbdClientRenderResources>>,
    adapter_info: Option<Res<RenderAdapterInfo>>,
    guard_flags: Res<GpuPbdGuardFlags>,
    views: Query<(&ViewTarget, &Msaa), With<Camera3d>>,
    pipeline_cache: Res<PipelineCache>,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
) {
    // Enforce `LWR-14` AMD Windows Vulkan LLPC guard BEFORE queuing any compute pipeline!
    if let Some(info) = adapter_info.as_deref() {
        let backend_label = format!("{:?}", info.backend);
        let code = if backend_label.eq_ignore_ascii_case("vulkan") {
            1
        } else if backend_label.eq_ignore_ascii_case("dx12") {
            2
        } else if backend_label.eq_ignore_ascii_case("metal") {
            3
        } else if backend_label.eq_ignore_ascii_case("gl") {
            4
        } else {
            5
        };
        guard_flags.backend_code.store(code, Ordering::Relaxed);
        let is_vulkan = code == 1;
        if is_amd_windows_vulkan_llpc_unsafe(info.vendor, &info.name, is_vulkan) {
            guard_flags.amd_llpc_blocked.store(true, Ordering::Relaxed);
            if !guard_flags.logged_guard.swap(true, Ordering::Relaxed) {
                eprintln!(
                    "[gpu_pbd_client] LWR-14 guardrail active: adapter `{}` (vendor 0x{:04x}) on Windows Vulkan LLPC cannot run large compute safely; falling back to CPU XPBD (pin DX12 for AMD 8060S)",
                    info.name, info.vendor
                );
            }
            return;
        }
    }

    let Some(extracted) = extracted else {
        return;
    };
    let (color_format, msaa_samples) = views
        .iter()
        .next()
        .map(|(vt, msaa)| (vt.main_texture_format(), msaa.samples()))
        .unwrap_or((TextureFormat::Rgba16Float, 1));

    match render_res.as_mut() {
        Some(res) => {
            if res.render_format != color_format || res.render_msaa_samples != msaa_samples {
                res.render_pipeline = GpuPbdClientRenderResources::queue_render_pipeline(
                    &pipeline_cache,
                    &res.render_layout,
                    extracted.render_shader.clone(),
                    color_format,
                    msaa_samples,
                );
                res.render_format = color_format;
                res.render_msaa_samples = msaa_samples;
            }
            res.uniform_buf.set(extracted.params);
            res.uniform_buf.write_buffer(&render_device, &render_queue);
            res.anchor_buf.set(extracted.world_anchor);
            res.anchor_buf.write_buffer(&render_device, &render_queue);
        }
        None => {
            let mut res = GpuPbdClientRenderResources::init(
                &extracted,
                &pipeline_cache,
                color_format,
                msaa_samples,
            );
            res.uniform_buf.write_buffer(&render_device, &render_queue);
            res.anchor_buf.write_buffer(&render_device, &render_queue);
            commands.insert_resource(res);
        }
    }
}

fn prepare_gpu_pbd_client_bind_groups(
    extracted: Option<Res<ExtractedGpuPbdClientState>>,
    render_res: Option<ResMut<GpuPbdClientRenderResources>>,
    guard_flags: Res<GpuPbdGuardFlags>,
    gpu_buffers: Res<RenderAssets<GpuShaderBuffer>>,
    view_uniforms: Res<ViewUniforms>,
    pipeline_cache: Res<PipelineCache>,
    render_device: Res<RenderDevice>,
) {
    if guard_flags.amd_llpc_blocked.load(Ordering::Relaxed) {
        return;
    }
    let (Some(extracted), Some(render_res)) = (extracted, render_res) else {
        return;
    };
    let res = render_res.into_inner();
    res.dispatched_this_frame = false;

    let (
        Some(buf_a),
        Some(buf_b),
        Some(buf_counts),
        Some(buf_indices),
        Some(u_binding),
        Some(anchor_binding),
        Some(view_binding),
    ) = (
        gpu_buffers.get(extracted.particles_a),
        gpu_buffers.get(extracted.particles_b),
        gpu_buffers.get(extracted.cell_counts),
        gpu_buffers.get(extracted.cell_indices),
        res.uniform_buf.binding(),
        res.anchor_buf.binding(),
        view_uniforms.uniforms.binding(),
    )
    else {
        return;
    };

    let clear_bg = render_device.create_bind_group(
        "jianghu_gpu_pbd_clear_bg",
        &pipeline_cache.get_bind_group_layout(&res.clear_layout),
        &BindGroupEntries::sequential((u_binding.clone(), buf_counts.buffer.as_entire_binding())),
    );
    let insert_a_bg = render_device.create_bind_group(
        "jianghu_gpu_pbd_insert_a_bg",
        &pipeline_cache.get_bind_group_layout(&res.insert_layout),
        &BindGroupEntries::sequential((
            u_binding.clone(),
            buf_a.buffer.as_entire_binding(),
            buf_counts.buffer.as_entire_binding(),
            buf_indices.buffer.as_entire_binding(),
        )),
    );
    let insert_b_bg = render_device.create_bind_group(
        "jianghu_gpu_pbd_insert_b_bg",
        &pipeline_cache.get_bind_group_layout(&res.insert_layout),
        &BindGroupEntries::sequential((
            u_binding.clone(),
            buf_b.buffer.as_entire_binding(),
            buf_counts.buffer.as_entire_binding(),
            buf_indices.buffer.as_entire_binding(),
        )),
    );
    let solve_a_to_b_bg = render_device.create_bind_group(
        "jianghu_gpu_pbd_solve_a_to_b_bg",
        &pipeline_cache.get_bind_group_layout(&res.solve_layout),
        &BindGroupEntries::sequential((
            u_binding.clone(),
            buf_a.buffer.as_entire_binding(),
            buf_b.buffer.as_entire_binding(),
            buf_counts.buffer.as_entire_binding(),
            buf_indices.buffer.as_entire_binding(),
        )),
    );
    let solve_b_to_a_bg = render_device.create_bind_group(
        "jianghu_gpu_pbd_solve_b_to_a_bg",
        &pipeline_cache.get_bind_group_layout(&res.solve_layout),
        &BindGroupEntries::sequential((
            u_binding.clone(),
            buf_b.buffer.as_entire_binding(),
            buf_a.buffer.as_entire_binding(),
            buf_counts.buffer.as_entire_binding(),
            buf_indices.buffer.as_entire_binding(),
        )),
    );
    let render_bg = render_device.create_bind_group(
        "jianghu_gpu_pbd_render_bg",
        &pipeline_cache.get_bind_group_layout(&res.render_layout),
        &BindGroupEntries::with_indices((
            (0, view_binding),
            (1, u_binding),
            (2, buf_a.buffer.as_entire_binding()),
            (3, anchor_binding),
        )),
    );
    res.clear_bg = Some(clear_bg);
    res.insert_a_bg = Some(insert_a_bg);
    res.insert_b_bg = Some(insert_b_bg);
    res.solve_a_to_b_bg = Some(solve_a_to_b_bg);
    res.solve_b_to_a_bg = Some(solve_b_to_a_bg);
    res.render_bg = Some(render_bg);
}

fn dispatch_gpu_pbd_client_compute(
    _view: ViewQuery<()>,
    extracted: Option<Res<ExtractedGpuPbdClientState>>,
    render_res: Option<ResMut<GpuPbdClientRenderResources>>,
    guard_flags: Res<GpuPbdGuardFlags>,
    pipeline_cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    if guard_flags.amd_llpc_blocked.load(Ordering::Relaxed) {
        return;
    }
    let (Some(extracted), Some(render_res)) = (extracted, render_res) else {
        return;
    };
    let res = render_res.into_inner();
    if !extracted.sim_active
        || !extracted.render_active
        || extracted.grain_count == 0
        || res.dispatched_this_frame
    {
        return;
    }
    let (
        Some(clear_pipe),
        Some(insert_pipe),
        Some(solve_pipe),
        Some(clear_bg),
        Some(insert_a_bg),
        Some(insert_b_bg),
        Some(solve_ab_bg),
        Some(solve_ba_bg),
    ) = (
        pipeline_cache.get_compute_pipeline(res.clear_pipeline),
        pipeline_cache.get_compute_pipeline(res.insert_pipeline),
        pipeline_cache.get_compute_pipeline(res.solve_pipeline),
        res.clear_bg.as_ref(),
        res.insert_a_bg.as_ref(),
        res.insert_b_bg.as_ref(),
        res.solve_a_to_b_bg.as_ref(),
        res.solve_b_to_a_bg.as_ref(),
    )
    else {
        return;
    };

    res.dispatched_this_frame = true;
    let clear_wg = GPU_PBD_GRID_CELLS.div_ceil(GPU_PBD_WORKGROUP_SIZE);
    let grain_wg = extracted.grain_count.div_ceil(GPU_PBD_WORKGROUP_SIZE);
    let encoder = ctx.command_encoder();

    // 2 ping-pong VRCS XPBD substeps (`particles_a -> particles_b -> particles_a`, ZERO CPU readback!)
    for (insert_bg, solve_bg, tag) in [
        (insert_a_bg, solve_ab_bg, "s1"),
        (insert_b_bg, solve_ba_bg, "s2"),
    ] {
        {
            let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
                label: Some(if tag == "s1" {
                    "jianghu_gpu_pbd_clear_s1"
                } else {
                    "jianghu_gpu_pbd_clear_s2"
                }),
                timestamp_writes: None,
            });
            pass.set_pipeline(clear_pipe);
            pass.set_bind_group(0, clear_bg, &[]);
            pass.dispatch_workgroups(clear_wg, 1, 1);
        }
        {
            let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
                label: Some(if tag == "s1" {
                    "jianghu_gpu_pbd_insert_s1"
                } else {
                    "jianghu_gpu_pbd_insert_s2"
                }),
                timestamp_writes: None,
            });
            pass.set_pipeline(insert_pipe);
            pass.set_bind_group(0, insert_bg, &[]);
            pass.dispatch_workgroups(grain_wg, 1, 1);
        }
        {
            let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
                label: Some(if tag == "s1" {
                    "jianghu_gpu_pbd_vrcs_solve_s1"
                } else {
                    "jianghu_gpu_pbd_vrcs_solve_s2"
                }),
                timestamp_writes: None,
            });
            pass.set_pipeline(solve_pipe);
            pass.set_bind_group(0, solve_bg, &[]);
            pass.dispatch_workgroups(grain_wg, 1, 1);
        }
    }
}

fn render_gpu_pbd_client_grains(
    view: ViewQuery<(
        &ExtractedCamera,
        &ViewTarget,
        &ViewDepthStencilTexture,
        &ViewUniformOffset,
        Option<&MainPassResolutionOverride>,
    )>,
    extracted: Option<Res<ExtractedGpuPbdClientState>>,
    render_res: Option<Res<GpuPbdClientRenderResources>>,
    guard_flags: Res<GpuPbdGuardFlags>,
    pipeline_cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    if guard_flags.amd_llpc_blocked.load(Ordering::Relaxed) {
        return;
    }
    let (Some(extracted), Some(res)) = (extracted, render_res) else {
        return;
    };
    if !extracted.render_active || extracted.grain_count == 0 {
        return;
    }
    let (Some(render_pipe), Some(render_bg)) = (
        pipeline_cache.get_render_pipeline(res.render_pipeline),
        res.render_bg.as_ref(),
    ) else {
        return;
    };

    let (camera, target, depth, view_uniform_offset, resolution_override) = view.into_inner();
    let mut render_pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("jianghu_gpu_pbd_grain_render_pass"),
        color_attachments: &[Some(target.get_color_attachment())],
        depth_stencil_attachment: Some(depth.get_attachment(StoreOp::Store)),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });

    if let Some(viewport) =
        Viewport::from_viewport_and_override(camera.viewport.as_ref(), resolution_override)
    {
        render_pass.set_camera_viewport(&viewport);
    }

    render_pass.set_render_pipeline(render_pipe);
    render_pass.set_bind_group(0, render_bg, &[view_uniform_offset.offset]);
    // 1 single hardware-instanced draw call for all 65,536..163,840 faceted octahedral crystal grains!
    render_pass.draw(0..18, 0..extracted.grain_count);
}

#[derive(Default)]
pub struct GpuPbdClientPlugin;

impl Plugin for GpuPbdClientPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<Assets<ShaderBuffer>>() {
            app.init_asset::<ShaderBuffer>();
        }
        let guard_flags = GpuPbdGuardFlags::default();
        app.init_resource::<GpuPbdClientOverride>()
            .init_resource::<GpuPbdClientPulseQueue>()
            .init_resource::<GpuPbdClientTelemetry>()
            .init_resource::<GpuPbdClientWorldState>()
            .insert_resource(guard_flags.clone())
            .add_systems(
                Update,
                sync_gpu_pbd_client_world
                    .in_set(ApplyGrainImpulses)
                    .after(crate::framing::resolve_view)
                    .after(crate::vfx::drain_and_spawn_vfx),
            );

        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .insert_resource(guard_flags)
                .add_systems(ExtractSchedule, extract_gpu_pbd_client_state)
                .add_systems(
                    Render,
                    (
                        prepare_gpu_pbd_client_resources.in_set(RenderSystems::PrepareResources),
                        prepare_gpu_pbd_client_bind_groups.in_set(RenderSystems::PrepareBindGroups),
                    ),
                )
                .add_systems(
                    Core3d,
                    (
                        dispatch_gpu_pbd_client_compute
                            .after(Core3dSystems::Prepass)
                            .before(Core3dSystems::MainPass),
                        render_gpu_pbd_client_grains
                            .after(main_opaque_pass_3d)
                            .before(main_transparent_pass_3d),
                    ),
                );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grain_anchor_stays_for_a_step_and_follows_room_changes() {
        let origin = Vec3::new(7., 0.02, -3.);
        let step = origin + Vec3::X;
        let stairs = origin + Vec3::Y * 0.17;
        let across = origin + Vec3::Z * 2.0;
        assert_eq!(grain_anchor(origin, step, 3., false), origin);
        assert_eq!(grain_anchor(origin, step, 3., true), step);
        assert_eq!(grain_anchor(origin, stairs, 3., false), stairs);
        assert_eq!(grain_anchor(origin, across, 3., false), across);
    }

    #[test]
    fn grain_relocation_reuses_buffers_and_localizes_only_current_impulses() {
        let mut app = grain_app();
        let before = app.world().resource::<SimRes>().0.state_hash();
        let start = Vec3::new(2., 1., -3.);
        let end = Vec3::new(22., -5., 24.);
        app.insert_resource(GpuPbdClientOverride {
            forced_tier: Some(GpuPbdTier::Low64k),
            plate_center: Some(start),
            plate_radius_m: 2.,
        });
        app.world_mut()
            .resource_mut::<GpuPbdClientPulseQueue>()
            .wakes
            .push(GpuPbdWakeImpulse {
                origin: start + Vec3::Y,
                dir: Vec3::X,
                strength: 1.5,
                radius_m: 1.25,
            });
        app.update();
        let state = app.world().resource::<GpuPbdClientWorldState>();
        assert_eq!(state.params.wake_origin_str, Vec4::new(0., 1., 0., 1.5));
        let id = state.allocated.as_ref().unwrap().particles_a.id();
        app.world_mut()
            .resource_mut::<GpuPbdClientOverride>()
            .plate_center = Some(end);
        app.world_mut()
            .resource_mut::<GpuPbdClientPulseQueue>()
            .shockwaves
            .push(GpuPbdShockwaveImpulse {
                origin: end + Vec3::X,
                strength: 1.25,
            });
        app.update();
        let state = app.world().resource::<GpuPbdClientWorldState>();
        let alloc = state.allocated.as_ref().unwrap();
        assert_eq!(alloc.particles_a.id(), id);
        assert_eq!(alloc.plate_center, end);
        assert_eq!(state.params.wake_origin_str.w, 0.);
        assert_eq!(state.params.pyro_origin_str, Vec4::new(1., 0., 0., 1.25));
        assert_eq!(state.params.plate_center_rad.truncate(), Vec3::ZERO);
        app.world_mut()
            .resource_mut::<GpuPbdClientOverride>()
            .plate_radius_m = 0.;
        app.update();
        let state = app.world().resource::<GpuPbdClientWorldState>();
        assert!(!state.render_active && !state.sim_active);
        assert_eq!(state.allocated.as_ref().unwrap().particles_a.id(), id);
        app.world_mut()
            .resource_mut::<GpuPbdClientOverride>()
            .plate_radius_m = 3.;
        app.update();
        let state = app.world().resource::<GpuPbdClientWorldState>();
        assert_eq!(state.allocated.as_ref().unwrap().plate_radius_m, 3.);
        assert_ne!(state.allocated.as_ref().unwrap().particles_a.id(), id);
        let resized = state.allocated.as_ref().unwrap().particles_a.id();
        app.update();
        let state = app.world().resource::<GpuPbdClientWorldState>();
        assert_eq!(state.allocated.as_ref().unwrap().particles_a.id(), resized);
        assert!(!state.sim_active);
        // Emulate a view from one tick in the future without writing to SimWorld.
        let mut state = app.world_mut().resource_mut::<GpuPbdClientWorldState>();
        state.last_tick += 1;
        state.shock_strength = 1.8;
        app.update();
        let state = app.world().resource::<GpuPbdClientWorldState>();
        assert_ne!(state.allocated.as_ref().unwrap().particles_a.id(), resized);
        assert_eq!(state.params.pyro_origin_str.w, 0.);
        assert!(!state.sim_active);
        app.world_mut()
            .resource_mut::<GpuPbdClientOverride>()
            .forced_tier = Some(GpuPbdTier::Off);
        app.update();
        assert!(
            app.world()
                .resource::<GpuPbdClientWorldState>()
                .allocated
                .is_none()
        );
        assert_eq!(app.world().resource::<SimRes>().0.state_hash(), before);
    }

    fn grain_app() -> App {
        use bevy::app::TaskPoolPlugin;
        let sim =
            jianghu_sim::SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Shader>()
            .insert_resource(SimRes(sim))
            .init_resource::<PlayView>()
            .add_plugins(GpuPbdClientPlugin);
        app
    }

    #[test]
    fn loading_at_the_same_or_a_later_tick_replaces_grain_buffers_once() {
        let mut app = grain_app();
        app.insert_resource(GpuPbdClientOverride {
            forced_tier: Some(GpuPbdTier::Low64k),
            plate_center: Some(Vec3::ZERO),
            plate_radius_m: 2.,
        });
        app.update();
        let buffer = |app: &App| {
            let state = app.world().resource::<GpuPbdClientWorldState>();
            state.allocated.as_ref().unwrap().particles_a.id()
        };
        let mut source =
            jianghu_sim::SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        for _ in 0..2 {
            let previous = buffer(&app);
            let slot = source.export_world_save_v2();
            app.world_mut()
                .resource_mut::<SimRes>()
                .0
                .apply_save_snapshot(&slot)
                .unwrap();
            app.world_mut()
                .resource_mut::<GpuPbdClientWorldState>()
                .shock_strength = 1.8;
            app.update();
            let current = buffer(&app);
            assert_ne!(previous, current);
            assert_eq!(
                app.world()
                    .resource::<GpuPbdClientWorldState>()
                    .shock_strength,
                0.
            );
            app.update();
            assert_eq!(buffer(&app), current);
            source.step(jianghu_sim::PlayerIntent::default());
        }
    }

    #[test]
    fn u4_gpu_pbd_off_tier_allocates_zero_vram_and_low64k_fits_budget() {
        assert_eq!(gpu_pbd_grain_count(GpuPbdTier::Off), 0);
        assert_eq!(gpu_pbd_vram_bytes(GpuPbdTier::Off), 0);
        assert_eq!(gpu_pbd_grain_count(GpuPbdTier::Low64k), 65_536);
        assert_eq!(gpu_pbd_grain_count(GpuPbdTier::High160k), 163_840);

        let low_mib = gpu_pbd_vram_mib(GpuPbdTier::Low64k);
        let high_mib = gpu_pbd_vram_mib(GpuPbdTier::High160k);
        assert!(
            (low_mib - 6.25).abs() < 0.05,
            "Low64k should be ~6.25 MiB, got {low_mib}"
        );
        assert!(
            (high_mib - 12.25).abs() < 0.05,
            "High160k should be ~12.25 MiB, got {high_mib}"
        );
    }

    #[test]
    fn u4_lwr14_amd_8060s_windows_vulkan_llpc_guard_blocks_only_amd_vulkan() {
        // NVIDIA RTX 4090 Vulkan is ALWAYS safe
        assert!(!is_amd_windows_vulkan_llpc_unsafe(
            0x10DE,
            "NVIDIA GeForce RTX 4090",
            true
        ));
        // AMD Radeon 8060S on DX12 is ALWAYS safe
        assert!(!is_amd_windows_vulkan_llpc_unsafe(
            PCI_VENDOR_AMD,
            "AMD Radeon(TM) 8060S Graphics",
            false
        ));
        // AMD Radeon 8060S on Windows Vulkan LLPC MUST be guarded (`true` on Windows)
        let amd_vk = is_amd_windows_vulkan_llpc_unsafe(
            PCI_VENDOR_AMD,
            "AMD Radeon(TM) 8060S Graphics",
            true,
        );
        assert_eq!(amd_vk, cfg!(target_os = "windows"));
    }

    #[test]
    fn u4_gpu_pbd_initial_grains_are_bounded_and_deterministic() {
        let center = Vec3::new(10.0, 1.2, -4.0);
        let radius = 3.0;
        let a = build_initial_gpu_grains_bytes(256, center, radius);
        let b = build_initial_gpu_grains_bytes(256, center, radius);
        assert_eq!(a, b);
        assert_eq!(a.len(), 256 * GPU_PBD_GRAIN_STRIDE_BYTES as usize);

        for chunk in a.chunks_exact(32) {
            let px = f32::from_le_bytes(chunk[0..4].try_into().unwrap());
            let py = f32::from_le_bytes(chunk[4..8].try_into().unwrap());
            let pz = f32::from_le_bytes(chunk[8..12].try_into().unwrap());
            let rad = f32::from_le_bytes(chunk[12..16].try_into().unwrap());
            let dist = (px - center.x).hypot(pz - center.z);
            assert!(dist <= radius, "grain radial dist {dist} exceeded {radius}");
            assert!(py >= center.y + rad, "grain sank below plate floor");
        }
    }
}
