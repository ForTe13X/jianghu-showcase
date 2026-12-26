// Track 1 R4: `Core3d` GPU Compute 3D Spatial-Hash PBD — Pass 2 (`insert_grid.wesl`)
// Scatters `65,536..163,840` Qi-sand grains into the `64 x 16 x 64` fixed-bucket 3D grid
// (`max_per_cell = 8`) via lock-free `atomicAdd`.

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

struct PbdGrain {
    // xyz = world position (m), w = grain radius (m)
    pos_rad: vec4<f32>,
    // xyz = linear velocity (m/s), w = deterministic seed tint [0, 1)
    vel_seed: vec4<f32>,
};

const MAX_PER_CELL: u32 = 8u;

@group(0) @binding(0) var<uniform> params: PbdSimParams;
@group(0) @binding(1) var<storage, read> particles_in: array<PbdGrain>;
@group(0) @binding(2) var<storage, read_write> cell_counts: array<atomic<u32>>;
@group(0) @binding(3) var<storage, read_write> cell_indices: array<u32>;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if idx >= params.counts.x {
        return;
    }
    let pos = particles_in[idx].pos_rad.xyz;
    let rel = (pos - params.grid_origin_inv_cell.xyz) * params.grid_origin_inv_cell.w;

    let gx = i32(params.counts.y);
    let gy = i32(params.counts.z);
    let gz = i32(params.counts.w);

    let cx = u32(clamp(i32(floor(rel.x)), 0, gx - 1));
    let cy = u32(clamp(i32(floor(rel.y)), 0, gy - 1));
    let cz = u32(clamp(i32(floor(rel.z)), 0, gz - 1));

    let cell_id = (cy * params.counts.w + cz) * params.counts.y + cx;
    let slot = atomicAdd(&cell_counts[cell_id], 1u);
    if slot < MAX_PER_CELL {
        cell_indices[cell_id * MAX_PER_CELL + slot] = idx;
    }
}
