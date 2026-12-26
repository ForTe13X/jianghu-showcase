// Track 1 R4: `Core3d` GPU Compute 3D Spatial-Hash PBD — Pass 3 (`pbd_solve.wesl`)
// Advances `65,536..163,840` colliding 3D grains on the Zone 4 Daoist Bagua sand plate:
//   1. Animated Chladni standing-wave eigenmode `(mode_m, mode_n, freq_hz)` + Bagua radial rings
//   2. Live sword-wake aerodynamic vortex push + fireball shockwave impulse ring (uniform-driven)
//   3. Exact `3 x 3 x 3` fixed-bucket XPBD sphere-sphere non-interpenetration projection
//   4. Exact Bagua sand-plate floor & cylindrical stone rim clamping + dry-stone friction damping.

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
    pos_rad: vec4<f32>,
    vel_seed: vec4<f32>,
};

const PI: f32 = 3.14159265359;
const TAU: f32 = 6.28318530718;
const MAX_PER_CELL: u32 = 8u;

@group(0) @binding(0) var<uniform> params: PbdSimParams;
@group(0) @binding(1) var<storage, read> particles_in: array<PbdGrain>;
@group(0) @binding(2) var<storage, read_write> particles_out: array<PbdGrain>;
@group(0) @binding(3) var<storage, read> cell_counts: array<u32>;
@group(0) @binding(4) var<storage, read> cell_indices: array<u32>;

// Analytic square + Bagua circular Chladni standing-wave field & gradient (`C == 0` nodal lines)
fn eval_chladni(lx: f32, lz: f32, inv_r: f32, mode_m: f32, mode_n: f32, phase: f32) -> vec3<f32> {
    let ang = phase * 0.14;
    let sa = sin(ang);
    let ca = cos(ang);
    let u = (lx * ca - lz * sa) * inv_r;
    let v = (lx * sa + lz * ca) * inv_r;

    let km = mode_m * PI;
    let kn = mode_n * PI;

    let smu = sin(km * u);
    let cmu = cos(km * u);
    let snv = sin(kn * v);
    let cnv = cos(kn * v);
    let snu = sin(kn * u);
    let cnu = cos(kn * u);
    let smv = sin(km * v);
    let cmv = cos(km * v);

    let c_sq = cnu * cmv - cmu * cnv;
    let dc_du_sq = -kn * snu * cmv + km * smu * cnv;
    let dc_dv_sq = -km * cnu * smv + kn * cmu * snv;

    let r = max(sqrt(u * u + v * v), 1e-4);
    let kr = (mode_m + mode_n) * 0.55 * PI;
    let sr = sin(kr * r - phase * 0.65);
    let cr = cos(kr * r - phase * 0.65);
    let c_rad = cr * 0.42;
    let dc_dr = -kr * sr * 0.42;
    let dc_du_rad = dc_dr * (u / r);
    let dc_dv_rad = dc_dr * (v / r);

    let mix_rad = 0.28 + 0.14 * sin(phase * 0.45);
    let c = mix(c_sq, c_rad, mix_rad);
    let dc_du = mix(dc_du_sq, dc_du_rad, mix_rad);
    let dc_dv = mix(dc_dv_sq, dc_dv_rad, mix_rad);

    let dc_dx = (dc_du * ca + dc_dv * sa) * inv_r;
    let dc_dz = (-dc_du * sa + dc_dv * ca) * inv_r;
    return vec3<f32>(c, dc_dx, dc_dz);
}

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if idx >= params.counts.x {
        return;
    }

    let g = particles_in[idx];
    let p0 = g.pos_rad.xyz;
    let rad = g.pos_rad.w;
    var vel = g.vel_seed.xyz;
    let seed = g.vel_seed.w;

    let plate_center = params.plate_center_rad.xyz;
    let plate_y = plate_center.y;
    let plate_r = params.plate_center_rad.w;
    let inv_plate_r = 1.0 / max(plate_r, 0.25);

    let sim_time = params.time_and_style.x;
    let sub_dt = params.time_and_style.y;
    let pulse_energy = params.time_and_style.z;
    let mode_m = max(params.chladni_cfg.y, 1.0);
    let mode_n = max(params.chladni_cfg.z, 2.0);
    let freq_hz = max(params.chladni_cfg.w, 0.5);
    let phase = sim_time * freq_hz;

    // 1. Chladni standing-wave gradient force pulling grains cleanly into crisp nodal ridges
    let lx = p0.x - plate_center.x;
    let lz = p0.z - plate_center.z;
    let ch = eval_chladni(lx, lz, inv_plate_r, mode_m, mode_n, phase);
    let c_val = ch.x;
    let abs_c = abs(c_val);
    let grad_scale = -6.2 * c_val;

    var acc = vec3<f32>(
        clamp(grad_scale * ch.y, -15.0, 15.0),
        -16.5,
        clamp(grad_scale * ch.z, -15.0, 15.0),
    );

    let on_plate = p0.y <= (plate_y + rad + 0.015);
    if on_plate && abs_c > 0.14 {
        let vib = sin(sim_time * 32.0 + seed * TAU) * 0.5 + 0.5;
        let kick = vib * (abs_c - 0.14) * 2.2;
        acc.y += kick * 22.0;
    }

    // 2. Live sword-wake aerodynamic vortex push (`wake_origin_str`, `wake_dir_rad`)
    let wake_str = params.wake_origin_str.w;
    if wake_str > 0.01 {
        let to_p = p0 - params.wake_origin_str.xyz;
        let dist_xz = sqrt(to_p.x * to_p.x + to_p.z * to_p.z);
        let wake_r = max(params.wake_dir_rad.w, 0.45);
        if dist_xz < wake_r {
            let falloff = (1.0 - dist_xz / wake_r);
            let env = falloff * falloff * wake_str;
            let radial = select(
                vec2<f32>(1.0, 0.0),
                vec2<f32>(to_p.x, to_p.z) / max(dist_xz, 0.02),
                dist_xz > 0.02,
            );
            let swirl = vec2<f32>(-radial.y, radial.x);
            let tangent = params.wake_dir_rad.xz;
            acc.x += (radial.x * 6.5 + swirl.x * 4.2 + tangent.x * 8.5) * env;
            acc.z += (radial.y * 6.5 + swirl.y * 4.2 + tangent.y * 8.5) * env;
            acc.y += 18.0 * env;
        }
    }

    // 3. Fireball / Chladni resonance shockwave impulse ring (`pyro_origin_str` + `pulse_energy`)
    let shock_str = max(params.pyro_origin_str.w, pulse_energy);
    if shock_str > 0.02 {
        let shock_origin = select(
            plate_center,
            params.pyro_origin_str.xyz,
            params.pyro_origin_str.w > 0.02,
        );
        let dx = p0.x - shock_origin.x;
        let dz = p0.z - shock_origin.z;
        let dist = max(sqrt(dx * dx + dz * dz), 0.05);
        let wave_r = clamp((1.65 - shock_str) * 2.45, 0.15, 3.2);
        let ring_env = exp(-abs(dist - wave_r) * 2.4);
        let push = shock_str * ring_env;
        acc.x += (dx / dist) * push * 6.5;
        acc.z += (dz / dist) * push * 6.5;
        acc.y += push * 14.0;
    }

    vel += acc * sub_dt;
    let damp_xz = select(exp(-0.90 * sub_dt), exp(-5.6 * sub_dt), on_plate);
    vel.x *= damp_xz;
    vel.z *= damp_xz;
    vel.y *= exp(-0.40 * sub_dt);

    var p = p0 + vel * sub_dt;

    // 4. Exact 3x3x3 fixed-bucket spatial-hash XPBD sphere-sphere non-interpenetration projection
    let rel = (p0 - params.grid_origin_inv_cell.xyz) * params.grid_origin_inv_cell.w;
    let gx = i32(params.counts.y);
    let gy = i32(params.counts.z);
    let gz = i32(params.counts.w);
    let cx0 = clamp(i32(floor(rel.x)), 0, gx - 1);
    let cy0 = clamp(i32(floor(rel.y)), 0, gy - 1);
    let cz0 = clamp(i32(floor(rel.z)), 0, gz - 1);

    var corr = vec3<f32>(0.0);
    var hits: u32 = 0u;

    for (var dz_c: i32 = -1; dz_c <= 1; dz_c = dz_c + 1) {
        let nz = cz0 + dz_c;
        if nz < 0 || nz >= gz {
            continue;
        }
        for (var dy_c: i32 = -1; dy_c <= 1; dy_c = dy_c + 1) {
            let ny = cy0 + dy_c;
            if ny < 0 || ny >= gy {
                continue;
            }
            for (var dx_c: i32 = -1; dx_c <= 1; dx_c = dx_c + 1) {
                let nx = cx0 + dx_c;
                if nx < 0 || nx >= gx {
                    continue;
                }
                let cid = (u32(ny) * params.counts.w + u32(nz)) * params.counts.y + u32(nx);
                let cnt = min(cell_counts[cid], MAX_PER_CELL);
                let base_off = cid * MAX_PER_CELL;
                for (var s: u32 = 0u; s < cnt; s = s + 1u) {
                    let j = cell_indices[base_off + s];
                    if j == idx {
                        continue;
                    }
                    let gj = particles_in[j];
                    let delta = p - gj.pos_rad.xyz;
                    let min_d = rad + gj.pos_rad.w;
                    let d2 = dot(delta, delta);
                    if d2 < min_d * min_d {
                        if d2 > 1e-10 {
                            let d = sqrt(d2);
                            corr += (delta / d) * (0.45 * (min_d - d));
                        } else {
                            let ang = f32((idx ^ j) & 1023u) * 1.6180339;
                            corr += vec3<f32>(cos(ang), 0.25, sin(ang)) * (0.35 * min_d);
                        }
                        hits += 1u;
                    }
                }
            }
        }
    }

    if hits > 0u {
        let scale = min(1.0, 2.0 / f32(hits));
        p += corr * scale;
    }

    // 5. Exact Bagua sand-plate floor & cylindrical stone rim containment
    p.y = clamp(p.y, plate_y + rad, plate_y + 1.15);
    let rdx = p.x - plate_center.x;
    let rdz = p.z - plate_center.z;
    let r_lim = max(plate_r - rad, 0.15);
    let r_sq = rdx * rdx + rdz * rdz;
    if r_sq > r_lim * r_lim {
        let r_cur = max(sqrt(r_sq), 1e-5);
        p.x = plate_center.x + rdx * (r_lim / r_cur);
        p.z = plate_center.z + rdz * (r_lim / r_cur);
    }

    // Derive XPBD velocity & clamp to prevent energy blowup
    var v_out = (p - p0) / max(sub_dt, 1e-4);
    let v_len = length(v_out);
    if v_len > 7.2 {
        v_out *= 7.2 / v_len;
    }

    particles_out[idx] = PbdGrain(vec4<f32>(p, rad), vec4<f32>(v_out, seed));
}
