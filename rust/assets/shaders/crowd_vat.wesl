// M37 GPU-Instanced Vertex Animation Texture (VAT) Northern Song Crowd Shader
// Adapted from `bevy-survival-lab/assets/shaders/crowd_vat.wesl` (`P4.2`) for Bevy `0.20.1`:
// renders up to 4,096 animated Song Dynasty citizens across <= 8 GPU draw calls (512 instances/batch),
// reading 64-byte `CrowdInstance` records from a read-only storage buffer, decoding octahedron normals,
// unpacking 4-channel historical Song robe/sash/skin/hat palettes, and applying soft silk cloth sheen.
import bevy_pbr::render::{
    mesh_view_bindings::view,
    pbr_functions::{apply_pbr_lighting, calculate_view, main_pass_post_lighting_processing, prepare_world_normal},
    pbr_types::{
        PbrInput,
        STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT,
        pbr_input_new,
    },
    view_transformations::position_world_to_clip,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    render::pbr_prepass_functions,
};
@else
import bevy_pbr::render::forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex};

struct CrowdInstance {
    world_pos: vec3<f32>,
    yaw: f32,
    clip_frame_a: f32,
    clip_frame_b: f32,
    clip_blend: f32,
    height_scale: f32,
    palette_packed: vec4<u32>,
    flags_lod: vec4<u32>,
};

struct VatParams {
    bbox_min: vec4<f32>,
    bbox_max: vec4<f32>,
    tex_info: vec4<f32>, // x = vertex_count, y = total_frames, z = 1/vertex_count, w = 1/total_frames
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> vat_params: VatParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var vat_pos_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var vat_nrm_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var vat_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var<storage, read> instances: array<CrowdInstance>;

fn decode_octa_normal(e: vec2<f32>) -> vec3<f32> {
    var v = vec3<f32>(e.x, e.y, 1.0 - abs(e.x) - abs(e.y));
    if (v.z < 0.0) {
        let ox = v.x;
        let oy = v.y;
        let sx = select(-1.0, 1.0, ox >= 0.0);
        let sy = select(-1.0, 1.0, oy >= 0.0);
        v.x = (1.0 - abs(oy)) * sx;
        v.y = (1.0 - abs(ox)) * sy;
    }
    return normalize(v);
}

fn srgb_to_linear_vec3(c: vec3<f32>) -> vec3<f32> {
    let low = c / 12.92;
    let high = pow((c + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4));
    return select(high, low, c <= vec3<f32>(0.04045));
}

fn unpack_palette_rgba(packed: u32) -> vec4<f32> {
    let r = f32(packed & 0xffu) / 255.0;
    let g = f32((packed >> 8u) & 0xffu) / 255.0;
    let b = f32((packed >> 16u) & 0xffu) / 255.0;
    let a = f32((packed >> 24u) & 0xffu) / 255.0;
    return vec4<f32>(srgb_to_linear_vec3(vec3<f32>(r, g, b)), a);
}

fn resolve_instance_tint(inst: CrowdInstance, region_weights: vec4<f32>) -> vec4<f32> {
    let c0 = unpack_palette_rgba(inst.palette_packed.x); // skin
    let c1 = unpack_palette_rgba(inst.palette_packed.y); // primary Song robe
    let c2 = unpack_palette_rgba(inst.palette_packed.z); // waist sash / trousers / hair
    let c3 = unpack_palette_rgba(inst.palette_packed.w); // cap / boots / accent
    let w_sum = max(dot(region_weights, vec4<f32>(1.0)), 1e-5);
    let w = region_weights / w_sum;
    let rgb = c0.rgb * w.x + c1.rgb * w.y + c2.rgb * w.z + c3.rgb * w.w;
    return vec4<f32>(rgb, 1.0);
}

fn sample_vat_pos(u: f32, frame: f32) -> vec3<f32> {
    let max_vx = max(i32(vat_params.tex_info.x) - 1, 0);
    let max_fy = max(i32(vat_params.tex_info.y) - 1, 0);
    let vx = clamp(i32(floor(u * vat_params.tex_info.x)), 0, max_vx);
    let fy = clamp(i32(round(frame)), 0, max_fy);
    let raw = textureLoad(vat_pos_tex, vec2<i32>(vx, fy), 0).xyz;
    let encoded = clamp(raw, vec3<f32>(0.0), vec3<f32>(1.0));
    return mix(vat_params.bbox_min.xyz, vat_params.bbox_max.xyz, encoded);
}

fn sample_vat_normal(u: f32, frame: f32) -> vec3<f32> {
    let max_vx = max(i32(vat_params.tex_info.x) - 1, 0);
    let max_fy = max(i32(vat_params.tex_info.y) - 1, 0);
    let vx = clamp(i32(floor(u * vat_params.tex_info.x)), 0, max_vx);
    let fy = clamp(i32(round(frame)), 0, max_fy);
    let encoded = textureLoad(vat_nrm_tex, vec2<i32>(vx, fy), 0).xy;
    return decode_octa_normal(encoded);
}

fn rotate_y(v: vec3<f32>, yaw: f32) -> vec3<f32> {
    let c = cos(yaw);
    let s = sin(yaw);
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

// Wave U4 (`LWR-10`): Shortest-arc yaw delta wrapped strictly into `[-pi, pi]`
fn shortest_arc_delta_yaw(delta_rad: f32) -> f32 {
    let pi = 3.14159265359;
    let tau = 6.28318530718;
    let wrapped = delta_rad - tau * floor((delta_rad + pi) / tau);
    return clamp(wrapped, -pi, pi);
}

// Wave U4 (`LWR-10`) + Wave-15 (`W15-4`): Decodes `dt`/yaw-invariant VAT motion deltas
// (`[0, 2]` frame phase delta + `[-pi, pi]` shortest-arc `delta_yaw`) when bit 31 of `flags_lod.x`
// is set, returning exact zero deltas when paused or legacy-unflagged.
fn decode_vat_motion_deltas(inst: CrowdInstance) -> vec2<f32> {
    if (inst.flags_lod.x & 0x80000000u) == 0u {
        return vec2<f32>(0.0, 0.0);
    }
    let packed = inst.flags_lod.w;
    let phase_u16 = packed & 0xffffu;
    let yaw_u16 = (packed >> 16u) & 0xffffu;
    let phase_delta = clamp((f32(phase_u16) / 65535.0) * 2.0, 0.0, 2.0);
    let yaw_signed = f32(i32(yaw_u16) - 32768) / 32767.0;
    let delta_yaw = shortest_arc_delta_yaw(clamp(yaw_signed, -1.0, 1.0) * 3.14159265359);
    return vec2<f32>(phase_delta, delta_yaw);
}

// Wave-15 (`W15-4`): Decodes world-space root translation delta `(dx, dz)` packed in `flags_lod.z`
// (`32768u` = exact `0.0 m`, range `[-0.50, +0.50] m`) for pixel-exact TAA motion vectors.
fn decode_vat_world_delta_xz(inst: CrowdInstance) -> vec2<f32> {
    if (inst.flags_lod.x & 0x80000000u) == 0u {
        return vec2<f32>(0.0, 0.0);
    }
    let packed = inst.flags_lod.z;
    let dx_u16 = packed & 0xffffu;
    let dz_u16 = (packed >> 16u) & 0xffffu;
    let dx = clamp(f32(i32(dx_u16) - 32768) / 32767.0, -1.0, 1.0) * 0.50;
    let dz = clamp(f32(i32(dz_u16) - 32768) / 32767.0, -1.0, 1.0) * 0.50;
    return vec2<f32>(dx, dz);
}

// Wave-15 (`W15-4`): Decodes outgoing dual-clip crossfade frame (8.8 fixed-point), crossfade weight
// `[0, 1]`, and terrain slope pitch `[-0.50, +0.50]` rad packed into `flags_lod.y`.
fn decode_vat_crossfade_and_slope(inst: CrowdInstance) -> vec3<f32> {
    let packed = inst.flags_lod.y;
    let prev_frame = f32(packed & 0xffffu) / 256.0;
    let xfade_w = clamp(f32((packed >> 16u) & 0xffu) / 255.0, 0.0, 1.0);
    let slope_u8 = (packed >> 24u) & 0xffu;
    let slope_i8 = select(i32(slope_u8), i32(slope_u8) - 256, slope_u8 >= 128u);
    let slope_rad = clamp((f32(slope_i8) / 127.0) * 0.50, -0.50, 0.50);
    return vec3<f32>(prev_frame, xfade_w, slope_rad);
}

// Anatomical terrain slope alignment: smoothly conforms feet onto uphill/downhill ramps near y=0
// while applying subtle natural forward lean above the waist (zero backward statue tipping).
fn apply_vat_slope_pos(v: vec3<f32>, slope_pitch: f32) -> vec3<f32> {
    if abs(slope_pitch) < 1e-4 {
        return v;
    }
    let s_clamped = clamp(slope_pitch, -0.45, 0.45);
    let slope_tan = tan(s_clamped);
    let foot_t = clamp((0.65 - v.y) / 0.65, 0.0, 1.0);
    let foot_s = foot_t * foot_t * (3.0 - 2.0 * foot_t);
    var p = vec3<f32>(v.x, v.y + v.z * slope_tan * foot_s, v.z);
    let lean = clamp(s_clamped * 0.42, -0.20, 0.24);
    let upper_t = clamp((p.y - 0.78) / 0.30, 0.0, 1.0);
    let upper_s = upper_t * upper_t * (3.0 - 2.0 * upper_t);
    let a = lean * upper_s;
    let ca = cos(a);
    let sa = sin(a);
    let dy = p.y - 0.78;
    p = vec3<f32>(p.x, 0.78 + dy * ca - p.z * sa, dy * sa + p.z * ca);
    return p;
}

fn apply_vat_slope_normal(n: vec3<f32>, local_y: f32, slope_pitch: f32) -> vec3<f32> {
    if abs(slope_pitch) < 1e-4 {
        return n;
    }
    let s_clamped = clamp(slope_pitch, -0.45, 0.45);
    let lean = clamp(s_clamped * 0.42, -0.20, 0.24);
    let upper_t = clamp((local_y - 0.78) / 0.30, 0.0, 1.0);
    let upper_s = upper_t * upper_t * (3.0 - 2.0 * upper_t);
    let a = lean * upper_s;
    let ca = cos(a);
    let sa = sin(a);
    return normalize(vec3<f32>(n.x, n.y * ca - n.z * sa, n.y * sa + n.z * ca));
}

fn sample_clip_frac_pos(vat_u: f32, frac_frame: f32) -> vec3<f32> {
    let frames_per_clip = max(floor(vat_params.tex_info.y * 0.25), 1.0);
    let clip_base = floor(frac_frame / frames_per_clip) * frames_per_clip;
    let in_clip = clamp(frac_frame - clip_base, 0.0, frames_per_clip - 1e-4);
    let f0 = floor(in_clip);
    let f1 = f0 + 1.0 - frames_per_clip * select(0.0, 1.0, f0 + 1.0 >= frames_per_clip);
    let b = in_clip - f0;
    return mix(sample_vat_pos(vat_u, clip_base + f0), sample_vat_pos(vat_u, clip_base + f1), b);
}

fn sample_clip_frac_normal(vat_u: f32, frac_frame: f32) -> vec3<f32> {
    let frames_per_clip = max(floor(vat_params.tex_info.y * 0.25), 1.0);
    let clip_base = floor(frac_frame / frames_per_clip) * frames_per_clip;
    let in_clip = clamp(frac_frame - clip_base, 0.0, frames_per_clip - 1e-4);
    let f0 = floor(in_clip);
    let f1 = f0 + 1.0 - frames_per_clip * select(0.0, 1.0, f0 + 1.0 >= frames_per_clip);
    let b = in_clip - f0;
    let n0 = sample_vat_normal(vat_u, clip_base + f0);
    let n1 = sample_vat_normal(vat_u, clip_base + f1);
    let nm = mix(n0, n1, b);
    return select(n0, normalize(nm), dot(nm, nm) > 1e-6);
}

fn sample_vat_prev_local_pos(vat_u: f32, inst: CrowdInstance, phase_delta: f32, xfade_prev_frame: f32, xfade_w: f32) -> vec3<f32> {
    let frames_per_clip = max(floor(vat_params.tex_info.y * 0.25), 1.0);
    let clip_base = floor(inst.clip_frame_a / frames_per_clip) * frames_per_clip;
    let cur_in_clip = (inst.clip_frame_a - clip_base) + clamp(inst.clip_blend, 0.0, 1.0);
    let prev_in_clip = cur_in_clip - phase_delta
        + frames_per_clip * select(0.0, 1.0, cur_in_clip < phase_delta);
    let prev_wrapped = prev_in_clip - frames_per_clip * floor(prev_in_clip / frames_per_clip);
    let pf0 = floor(prev_wrapped);
    let pf1 = pf0 + 1.0 - frames_per_clip * select(0.0, 1.0, pf0 + 1.0 >= frames_per_clip);
    let pblend = prev_wrapped - pf0;
    var p_local = mix(
        sample_vat_pos(vat_u, clip_base + pf0),
        sample_vat_pos(vat_u, clip_base + pf1),
        pblend,
    );
    if xfade_w > 0.002 {
        let out_pos = sample_clip_frac_pos(vat_u, xfade_prev_frame);
        p_local = mix(p_local, out_pos, xfade_w);
    }
    return p_local;
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);

    let inst_count = max(arrayLength(&instances), 1u);
    let inst_idx = min(vertex_no_morph.instance_index, inst_count - 1u);
    let inst = instances[inst_idx];

@if(VERTEX_UVS_B)
    let vat_u = vertex.uv_b.x;
@else
    let vat_u = 0.5 * vat_params.tex_info.z;

    let blend = clamp(inst.clip_blend, 0.0, 1.0);
    let xfade_slope = decode_vat_crossfade_and_slope(inst);
    let xfade_prev_frame = xfade_slope.x;
    let xfade_w = xfade_slope.y;
    let slope_pitch = xfade_slope.z;

    let pos_a = sample_vat_pos(vat_u, inst.clip_frame_a);
    let pos_b = sample_vat_pos(vat_u, inst.clip_frame_b);
    var local_pos = mix(pos_a, pos_b, blend);
    if xfade_w > 0.002 {
        let out_pos = sample_clip_frac_pos(vat_u, xfade_prev_frame);
        local_pos = mix(local_pos, out_pos, xfade_w);
    }

    let h_scale = select(1.0, inst.height_scale, inst.height_scale > 0.1);
    let xz_scale = mix(1.0, h_scale, 0.45);
    let scaled_pos = vec3<f32>(local_pos.x * xz_scale, local_pos.y * h_scale, local_pos.z * xz_scale);
    let sloped_pos = apply_vat_slope_pos(scaled_pos, slope_pitch);
    let world_pos = rotate_y(sloped_pos, inst.yaw) + inst.world_pos;

    out.world_position = vec4<f32>(world_pos, 1.0);
    out.position = position_world_to_clip(world_pos);

@if(PREPASS_PIPELINE) {
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS) {
    let nrm_a = sample_vat_normal(vat_u, inst.clip_frame_a);
    let nrm_b = sample_vat_normal(vat_u, inst.clip_frame_b);
    var blended_n = mix(nrm_a, nrm_b, blend);
    if xfade_w > 0.002 {
        let out_n = sample_clip_frac_normal(vat_u, xfade_prev_frame);
        blended_n = mix(blended_n, out_n, xfade_w);
    }
    let safe_n = select(nrm_a, normalize(blended_n), dot(blended_n, blended_n) > 1e-6);
    let sloped_n = apply_vat_slope_normal(safe_n, scaled_pos.y, slope_pitch);
    out.world_normal = normalize(rotate_y(sloped_n, inst.yaw));
}
@if(MOTION_VECTOR_PREPASS) {
    let mv_deltas = decode_vat_motion_deltas(inst);
    let phase_delta = mv_deltas.x;
    let delta_yaw = mv_deltas.y;
    let delta_xz = decode_vat_world_delta_xz(inst);
    if phase_delta > 1e-4 || abs(delta_yaw) > 1e-4 || dot(delta_xz, delta_xz) > 1e-8 {
        let prev_local = sample_vat_prev_local_pos(vat_u, inst, phase_delta, xfade_prev_frame, xfade_w);
        let prev_scaled = vec3<f32>(prev_local.x * xz_scale, prev_local.y * h_scale, prev_local.z * xz_scale);
        let prev_sloped = apply_vat_slope_pos(prev_scaled, slope_pitch);
        let prev_root = inst.world_pos - vec3<f32>(delta_xz.x, 0.0, delta_xz.y);
        let prev_world = rotate_y(prev_sloped, inst.yaw - delta_yaw) + prev_root;
        out.previous_world_position = vec4<f32>(prev_world, 1.0);
    } else {
        out.previous_world_position = out.world_position;
    }
}
}
@else {
    let nrm_a = sample_vat_normal(vat_u, inst.clip_frame_a);
    let nrm_b = sample_vat_normal(vat_u, inst.clip_frame_b);
    var blended_n = mix(nrm_a, nrm_b, blend);
    if xfade_w > 0.002 {
        let out_n = sample_clip_frac_normal(vat_u, xfade_prev_frame);
        blended_n = mix(blended_n, out_n, xfade_w);
    }
    let safe_n = select(nrm_a, normalize(blended_n), dot(blended_n, blended_n) > 1e-6);
    let sloped_n = apply_vat_slope_normal(safe_n, scaled_pos.y, slope_pitch);
    out.world_normal = normalize(rotate_y(sloped_n, inst.yaw));
}

@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;

@if(VERTEX_COLORS)
    out.color = resolve_instance_tint(inst, vertex.color);

@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = 0u;

    return out;
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr: PbrInput = pbr_input_new();
    pbr.is_orthographic = view.clip_from_view[3].w == 1.0;
    pbr.V = calculate_view(in.world_position, pbr.is_orthographic);
    pbr.frag_coord = in.position;
    pbr.world_position = in.world_position;
    pbr.world_normal = prepare_world_normal(in.world_normal, false, is_front);
    pbr.N = normalize(pbr.world_normal);

    pbr.material.flags |= STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
@if(VERTEX_COLORS)
    let raw_col = in.color;
@else
    let raw_col = vec4<f32>(0.55, 0.58, 0.62, 1.0);

    // Wave-11 (`V2`): Matte Song mineral-dyed linen shading with albedo-tinted soft sheen
    // (eliminates bright white grazing outlines & cyborg banding on dark indigo/pine robes).
    let luma = dot(raw_col.rgb, vec3<f32>(0.299, 0.587, 0.114));
    let ndotv = clamp(dot(pbr.N, pbr.V), 0.0, 1.0);
    let cloth_sheen = pow(1.0 - ndotv, 4.0) * 0.045;
    let height_ao = clamp(0.88 + 0.14 * clamp(pbr.N.y * 0.5 + 0.5, 0.0, 1.0), 0.86, 1.02);
    pbr.material.base_color = vec4<f32>(
        clamp(raw_col.rgb * (height_ao + cloth_sheen), vec3<f32>(0.0), vec3<f32>(1.0)),
        raw_col.a,
    );
    pbr.material.perceptual_roughness = mix(0.76, 0.90, clamp(luma * 1.10, 0.0, 1.0));
    pbr.material.metallic = 0.0;
    pbr.material.reflectance = vec3<f32>(0.18);

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}

@if(PREPASS_PIPELINE && PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;
@if(NORMAL_PREPASS)
    out.normal = vec4<f32>(in.world_normal * 0.5 + vec3<f32>(0.5), 1.0);
@if(MOTION_VECTOR_PREPASS)
    out.motion_vector = pbr_prepass_functions::calculate_motion_vector(in.world_position, in.previous_world_position);
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
    return out;
}
