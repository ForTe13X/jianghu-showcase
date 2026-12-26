// Track 1 R4: `Core3d` GPU Compute 3D Spatial-Hash PBD — Pass 1 (`clear_grid.wesl`)
// Clears the `64 x 16 x 64 = 65,536` fixed-bucket spatial-hash cell counters in parallel.

struct PbdSimParams {
    plate_center_rad: vec4<f32>,
    grid_origin_inv_cell: vec4<f32>,
    chladni_cfg: vec4<f32>,
    time_and_style: vec4<f32>,
    wake_origin_str: vec4<f32>,
    wake_dir_rad: vec4<f32>,
    pyro_origin_str: vec4<f32>,
    sun_dir_lux: vec4<f32>,
    sun_col_amb: vec4<f32>,
    counts: vec4<u32>,
};

@group(0) @binding(0) var<uniform> params: PbdSimParams;
@group(0) @binding(1) var<storage, read_write> cell_counts: array<atomic<u32>>;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    let total_cells = params.counts.y * params.counts.z * params.counts.w;
    if idx >= total_cells {
        return;
    }
    atomicStore(&cell_counts[idx], 0u);
}
