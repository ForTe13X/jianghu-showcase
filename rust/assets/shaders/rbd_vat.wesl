// Track 1 R0: Deterministic Pivot+Quaternion Rigid-Body Fracture VAT 3.0 Shader
// Replicates `@HKRealTimeVFX` (`em_U_xk7pBk` Fallen Knight Houdini Fracture -> VAT) using a
// zero-Houdini Blender 5.3 / procedural Pivot+Quat VAT pipeline in Bevy `0.20.1`:
//   - `vat_pos_tex` (`Rgba32Float`, Nearest, `piece_count x (frame_count + 1)`):
//       row 0 = per-chunk rest-pose pivot `xyz` in local space
//       row f+1 = per-frame chunk displacement `delta_pos.xyz`
//   - `vat_rot_tex` (`Rgba32Float`, Nearest, `piece_count x frame_count`):
//       row f = per-frame chunk unit rotation quaternion `(qx, qy, qz, qw)`
//   - Exact hemisphere-aligned quaternion `nlerp` preserves 100% rigid shard silhouettes!
//   - Mirrored `prepass_vertex_shader()` and `prepass_fragment_shader()` keep DepthPrepass,
//     NormalPrepass, ContactShadows, and Directional Shadows 100% locked to every flying shard.

import bevy_pbr::render::{
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io as prepass_io,
    render::pbr_prepass_functions,
};
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    pbr_functions::{apply_pbr_lighting, calculate_view, main_pass_post_lighting_processing, prepare_world_normal},
    pbr_types::{
        PbrInput,
        STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT,
        pbr_input_new,
    },
};

struct RbdVatParams {
    // x = frame_f (0..frame_count-1), y = piece_count, z = frame_count, w = sim_time
    playback: vec4<f32>,
    // rgb = exterior glazed ceramic albedo, a = exterior perceptual_roughness (0.24)
    exterior_pbr: vec4<f32>,
    // rgb = interior raw terracotta fracture albedo, a = interior perceptual_roughness (0.84)
    interior_pbr: vec4<f32>,
    // x = tex_width (`64.0` for baked `wine_jar_rbd_base.glb` TEXCOORD_1 = `(piece+0.5)/64.0`), y = shatter_progress (0..1), z = metallic, w = use_vertex_color_pbr (`1.0` for GLB COLOR_0)
    cfg: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> vat: RbdVatParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var vat_pos_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var vat_rot_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var vat_sampler: sampler;

struct RbdChunkTransform {
    pivot: vec3<f32>,
    delta_pos: vec3<f32>,
    quat: vec4<f32>,
};

fn quat_rotate(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

// Cross-vendor deterministic u32 PCG hash (`S21`-safe) for weathered timber & clay grain
fn pcg_u32(v_in: u32) -> u32 {
    let state = v_in * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

fn hash21(p: vec2<f32>) -> f32 {
    let ix = bitcast<u32>(i32(floor(p.x)));
    let iy = bitcast<u32>(i32(floor(p.y)));
    let h = pcg_u32(ix ^ pcg_u32(iy + 0x9e3779b9u));
    return f32(h & 0x00FFFFFFu) * (1.0 / 16777216.0);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

fn eval_rbd_chunk_at(uv_b_x: f32, frame_in: f32) -> RbdChunkTransform {
    let piece_count = max(i32(round(vat.playback.y)), 1);
    let frame_count = max(i32(round(vat.playback.z)), 1);
    let max_piece = piece_count - 1;
    let max_frame = frame_count - 1;

    let uv_scale = max(vat.cfg.x, f32(piece_count));
    let piece_idx = clamp(i32(floor(uv_b_x * uv_scale)), 0, max_piece);

    let f_clamped = clamp(frame_in, 0.0, f32(max_frame));
    let f0 = clamp(i32(floor(f_clamped)), 0, max_frame);
    let f1 = min(f0 + 1, max_frame);
    let frac = fract(f_clamped);

    let pivot = textureLoad(vat_pos_tex, vec2<i32>(piece_idx, 0), 0).xyz;
    let dp0 = textureLoad(vat_pos_tex, vec2<i32>(piece_idx, f0 + 1), 0).xyz;
    let dp1 = textureLoad(vat_pos_tex, vec2<i32>(piece_idx, f1 + 1), 0).xyz;
    let delta_pos = mix(dp0, dp1, frac);

    let q0 = textureLoad(vat_rot_tex, vec2<i32>(piece_idx, f0), 0);
    let q1_raw = textureLoad(vat_rot_tex, vec2<i32>(piece_idx, f1), 0);
    // Hemisphere-align quaternion before nlerp so shards always follow shortest rigid arc
    let q1 = select(q1_raw, -q1_raw, dot(q0, q1_raw) < 0.0);
    let q_mix = mix(q0, q1, frac);
    let q_len_sq = dot(q_mix, q_mix);
    let q_unit = select(vec4<f32>(0.0, 0.0, 0.0, 1.0), q_mix * inverseSqrt(q_len_sq), q_len_sq > 1e-8);

    return RbdChunkTransform(pivot, delta_pos, q_unit);
}

fn eval_rbd_chunk(uv_b_x: f32) -> RbdChunkTransform {
    return eval_rbd_chunk_at(uv_b_x, vat.playback.x);
}

@if(PREPASS_PIPELINE)
@vertex
fn vertex(vertex_no_morph: prepass_io::Vertex) -> prepass_io::VertexOutput {
    var out: prepass_io::VertexOutput;
    let vertex = prepass_io::decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

@if(VERTEX_UVS_B)
    let piece_u = vertex.uv_b.x;
@else
    let piece_u = 0.0;

    let xform = eval_rbd_chunk(piece_u);
    let local_pos = quat_rotate(xform.quat, vertex.position - xform.pivot) + xform.pivot + xform.delta_pos;
    let world_pos = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(local_pos, 1.0),
    );
    out.world_position = world_pos;
    out.position = position_world_to_clip(world_pos.xyz);

@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(VERTEX_COLORS)
    out.color = vertex.color;

@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS && VERTEX_NORMALS) {
    let rot_n = normalize(quat_rotate(xform.quat, vertex.normal));
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        rot_n,
        vertex_no_morph.instance_index,
    );
}
@if(MOTION_VECTOR_PREPASS) {
    let prev_model = mesh_functions::get_previous_world_from_local(vertex_no_morph.instance_index);
    if vat.playback.x > 1e-4 {
        let prev_xform = eval_rbd_chunk_at(piece_u, max(vat.playback.x - 1.0, 0.0));
        let prev_local = quat_rotate(prev_xform.quat, vertex.position - prev_xform.pivot)
            + prev_xform.pivot
            + prev_xform.delta_pos;
        out.previous_world_position = mesh_functions::mesh_position_local_to_world(
            prev_model,
            vec4<f32>(prev_local, 1.0),
        );
    } else {
        out.previous_world_position = mesh_functions::mesh_position_local_to_world(
            prev_model,
            vec4<f32>(local_pos, 1.0),
        );
    }
}
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

    return out;
}

@if(!PREPASS_PIPELINE)
@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

@if(VERTEX_UVS_B)
    let piece_u = vertex.uv_b.x;
@else
    let piece_u = 0.0;

    let xform = eval_rbd_chunk(piece_u);
    let local_pos = quat_rotate(xform.quat, vertex.position - xform.pivot) + xform.pivot + xform.delta_pos;
    let world_pos = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(local_pos, 1.0),
    );
    out.world_position = world_pos;
    out.position = position_world_to_clip(world_pos.xyz);

@if(VERTEX_NORMALS) {
    let rot_n = normalize(quat_rotate(xform.quat, vertex.normal));
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        rot_n,
        vertex_no_morph.instance_index,
    );
} @else {
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);
}
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(VERTEX_TANGENTS) {
    let rot_t = normalize(quat_rotate(xform.quat, vertex.tangent.xyz));
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(
        world_from_local,
        vec4<f32>(rot_t, vertex.tangent.w),
        vertex_no_morph.instance_index,
    );
}
@if(VERTEX_COLORS)
    out.color = vertex.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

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

    // `uv_b.y > 0.5` tags raw interior stoneware fracture faces vs smooth Song celadon/brown glaze exterior
@if(VERTEX_UVS_B)
    let is_interior = step(0.5, in.uv_b.y);
@else
    let is_interior = 0.0;

@if(VERTEX_UVS_A)
    let uv = in.uv;
@else
    let uv = vec2<f32>(0.5, 0.5);

    // Weathered Song walnut timber grain + fractured stoneware mineral speckle (zero flat Lego faces!)
    let grain_uv = uv * vec2<f32>(18.0, 5.5) + in.world_position.xz * 2.4;
    let fiber_hi = vnoise(grain_uv * vec2<f32>(1.0, 4.2));
    let fiber_lo = vnoise(grain_uv * vec2<f32>(0.45, 1.6) + vec2<f32>(7.3, 2.1));
    let speckle = vnoise(uv * 36.0 + in.world_position.xy * 9.0);
    let plank_grain = 0.62 + 0.56 * (fiber_hi * 0.55 + fiber_lo * 0.30 + speckle * 0.15);
    let glaze_band = 0.90 + 0.14 * sin(uv.y * 24.0 + uv.x * 6.2831);
    var col = vec3<f32>(0.20, 0.12, 0.07);
    var base_rough = 0.58;
    var interior_weight = is_interior;

@if(VERTEX_COLORS) {
    if vat.cfg.w > 0.5 {
        // `@blender-baker` GLB `COLOR_0` packs linear PBR albedo (`ClayGlaze / FracturedClay / RedSeal / HempCord`)
        // in RGB and surface roughness hint (`0.32` glaze, `0.86` fracture interior, `0.78` seal) in Alpha;
        // `vat.exterior_pbr.rgb` carries dark weathered Song walnut/stoneware/celadon linear tint!
        base_rough = clamp(in.color.a + 0.18, 0.48, 0.95);
        interior_weight = step(0.55, in.color.a);
        let surf_mod = mix(glaze_band * (0.78 + 0.34 * fiber_hi), plank_grain, 0.65 + 0.35 * interior_weight);
        col = in.color.rgb * surf_mod * vat.exterior_pbr.rgb;
    } else {
        let neck_seal = smoothstep(0.76, 0.92, uv.y);
        let ext_col = mix(vat.exterior_pbr.rgb * glaze_band * plank_grain, vec3<f32>(0.24, 0.06, 0.04), neck_seal * 0.55);
        let int_col = vat.interior_pbr.rgb * plank_grain;
        col = mix(ext_col, int_col, is_interior) * in.color.rgb;
        base_rough = clamp(mix(vat.exterior_pbr.a, vat.interior_pbr.a, is_interior) + 0.14, 0.48, 0.95);
    }
} @else {
    let neck_seal = smoothstep(0.76, 0.92, uv.y);
    let ext_col = mix(vat.exterior_pbr.rgb * glaze_band * plank_grain, vec3<f32>(0.24, 0.06, 0.04), neck_seal * 0.55);
    let int_col = vat.interior_pbr.rgb * plank_grain;
    col = mix(ext_col, int_col, is_interior);
    base_rough = clamp(mix(vat.exterior_pbr.a, vat.interior_pbr.a, is_interior) + 0.14, 0.48, 0.95);
}

    // Fresh wet Song wine splash darkening + restrained gloss across shattered shards (`cfg.y = shatter_progress`)
    let wet_splash = clamp(vat.cfg.y * 0.52, 0.0, 0.44) * (0.45 + 0.55 * interior_weight);
    col = mix(col, col * vec3<f32>(0.58, 0.46, 0.40), wet_splash);
    // Clamp upper albedo ceiling so fractured splinters never read as pastel white/beige Lego blocks
    col = min(col, vec3<f32>(0.24, 0.21, 0.18));

    pbr.material.base_color = vec4<f32>(col, 1.0);
    pbr.material.perceptual_roughness = mix(base_rough, 0.36, wet_splash * 0.42);
    pbr.material.metallic = vat.cfg.z;
    pbr.material.reflectance = vec3<f32>(mix(0.32, 0.52, wet_splash * 0.40));

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}

@if(PREPASS_PIPELINE && PREPASS_FRAGMENT)
@fragment
fn fragment(in: prepass_io::VertexOutput) -> prepass_io::FragmentOutput {
    var out: prepass_io::FragmentOutput;
@if(NORMAL_PREPASS)
    out.normal = vec4<f32>(normalize(in.world_normal) * 0.5 + vec3<f32>(0.5), 1.0);
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
@if(MOTION_VECTOR_PREPASS) {
    out.motion_vector = pbr_prepass_functions::calculate_motion_vector(
        in.world_position,
        in.previous_world_position,
    );
}
    return out;
}
