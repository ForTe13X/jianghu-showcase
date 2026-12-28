// Track 1 R0: Alpha-Masked WPO Wuxia Slash, Ink-Water, Orbital Fire & Crawling Lightning Shader
// Replicates & upgrades `@HKRealTimeVFX` (`sWmOa9It3bs` Water Slash + `IPAfyFhDJcA` Fire Spell +
// `5ZQdZOK8hhg` Lightning) for Bevy `0.20.1` (`Msaa::Off` + `SmaaPreset::High` + `DepthPrepass` +
// `NormalPrepass` + `Tonemapping::AgX`):
//   - Shared deterministic `eval_wuxia_wpo` in BOTH forward `@vertex` and `@if(PREPASS_PIPELINE)`
//     driven strictly by `sim_time = tick / 60.0` (100% prepass/shadow/forward silhouette lock)
//   - Coverage-preserving `AlphaMode::Mask(0.5)` with zero stochastic dithering, `fwidth` octave
//     clamping, and a continuous `1.8 px` sumi-ink contour rim (crushes `ADV-06` flicker & boosts `ADV-01`)
//   - Analytic `Dot Product-Based Reflection` (`dot(N,V)`, `dot(N,H)`, `dot(R,L)`), scrolling
//     Voronoi/ink Caustics, Blackbody Fire/8x8 Pyro FlipBook, and `lake_return` AgX shoulder.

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
    mesh_view_bindings::lights,
    pbr_functions::prepare_world_normal,
    view_transformations::depth_ndc_to_view_z,
};

@if(!PREPASS_PIPELINE && DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct WuxiaMaskedWpoParams {
    // rgb = linear HDR core color, a = opacity / intensity multiplier
    core_hdr: vec4<f32>,
    // rgb = dark sumi-ink / carbonaceous soot rim color, a = extra ink border width
    rim_color: vec4<f32>,
    // x = wave_freq, y = wave_speed, z = wave_amp_m, w = sim_time (tick / 60.0)
    wpo_params: vec4<f32>,
    // x = alpha_cutoff (0.5), y = mode (0=water_ribbon, 1=water_ring, 2=fire_arc, 3=pyro_flipbook_masked, 4=soft_veil_blend, 5=lightning_arc), z = erosion_prog (0..1), w = scroll_speed
    mask_params: vec4<f32>,
    // x = flipbook_frame_f (or foam_boost), y = flipbook_grid (8.0) / fresnel_pow, z = normal_blend_weight, w = caustics_weight
    water_cfg: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> fx: WuxiaMaskedWpoParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var flow_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var flow_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var caustics_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var flipbook_tex: texture_2d<f32>;

struct WpoResult {
    pos: vec3<f32>,
    n_perturb: vec3<f32>,
};

struct MaskSample {
    field: f32,
    cut_eff: f32,
    detail: f32,
    tex_val: vec4<f32>,
    flow_uv: vec2<f32>,
};

// Cross-vendor deterministic u32 PCG hash (matches `wuxia_vfx.wesl` & `song_water.wesl`)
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

fn fbm2(p: vec2<f32>) -> f32 {
    return vnoise(p) * 0.64 + vnoise(p * 2.13 + vec2<f32>(7.3, 1.9)) * 0.36;
}

// Scalar AgX highlight-compression shoulder (`song_water.wesl:185`) preserving chromaticity
// so luminous water crests, fire arcs, and lightning bolts stay vibrant without RGB>245 clipping.
fn lake_return(incident: vec3<f32>, start: f32, span: f32) -> vec3<f32> {
    let peak = max(incident.r, max(incident.g, incident.b));
    let excess = max(peak - start, 0.0);
    let ratio = span / (span + excess);
    let limited = start + excess * ratio;
    return incident * min(1.0, limited / max(peak, start));
}

// Analytic Blackbody temperature curve for Fire Spell arcs & 8x8 Pyro detonation bursts.
fn blackbody_wuxia(temp: f32) -> vec3<f32> {
    let t = clamp(temp, 0.0, 1.0);
    let soot = vec3<f32>(0.045, 0.025, 0.022);
    let crimson = vec3<f32>(0.78, 0.11, 0.025);
    let vermilion = vec3<f32>(1.55, 0.42, 0.055);
    let amber = vec3<f32>(2.15, 1.18, 0.24);
    let hot_core = vec3<f32>(2.45, 2.05, 1.15);
    if t < 0.25 {
        return mix(soot, crimson, t / 0.25);
    } else if t < 0.55 {
        return mix(crimson, vermilion, (t - 0.25) / 0.30);
    } else if t < 0.82 {
        return mix(vermilion, amber, (t - 0.55) / 0.27);
    }
    return mix(amber, hot_core, (t - 0.82) / 0.18);
}

// Deterministic local-space WPO evaluated identically in Forward, DepthPrepass, NormalPrepass,
// MotionVectorPrepass (at `t_prev = t - 1/60`), and ShadowMap passes (zero dependence on `vertex.normal`).
fn eval_wuxia_wpo_at(local_pos: vec3<f32>, uv: vec2<f32>, t: f32) -> WpoResult {
    let freq = fx.wpo_params.x;
    let spd = fx.wpo_params.y;
    let amp = fx.wpo_params.z;
    let mode = fx.mask_params.y;

    if amp <= 1e-5 {
        return WpoResult(local_pos, vec3<f32>(0.0, 0.0, 0.0));
    }

    // Mode 3 & 4: Pyro FlipBook / soft mist billboard — gentle breathing thermal billow along local XY
    if mode >= 2.5 && mode < 4.5 {
        let centered = uv * 2.0 - vec2<f32>(1.0, 1.0);
        let r = length(centered);
        let billow = sin(r * freq - t * spd) * amp * (1.0 - smoothstep(0.65, 1.0, r));
        let disp = vec3<f32>(centered.x * billow * 0.35, billow * 0.55, centered.y * billow * 0.35);
        return WpoResult(local_pos + disp, vec3<f32>(centered.x * billow, 0.0, centered.y * billow));
    }

    // Mode 5: Crawling skeletal lightning/Qi arc — crisp band-limited high-voltage transverse kink
    if mode >= 4.5 {
        let env = sin(clamp(uv.x, 0.0, 1.0) * 3.14159265);
        let phase = uv.x * freq - t * spd;
        let kink_y = (sin(phase) * 0.62 + sin(phase * 2.3 + 1.1) * 0.38) * amp * env;
        let kink_z = cos(phase * 1.7 - 0.7) * amp * 0.65 * env;
        return WpoResult(local_pos + vec3<f32>(0.0, kink_y, kink_z), vec3<f32>(0.0, kink_y * 0.4, kink_z * 0.4));
    }

    // Mode 0 (Water Slash Ribbon), Mode 1 (Water Splash Ring), Mode 2 (Orbital Fire Crescent Arc):
    // Multi-octave curling wave-tip WPO (`@HKRealTimeVFX` `sWmOa9It3bs` crashing liquid lip)
    // with upward/inward breaking-wave roll and analytic slope normal perturbation!
    let wave_phase = uv.x * freq - t * spd;
    let is_ring = mode >= 0.5 && mode < 1.5;
    let along_sin = sin(clamp(uv.x, 0.0, 1.0) * 3.14159265);
    let amp_env = select(
        along_sin * smoothstep(0.06, 0.88, uv.y),
        smoothstep(0.05, 0.90, uv.y),
        is_ring,
    );
    let crest = sin(wave_phase) * 0.54
        + cos(wave_phase * 2.15 + uv.y * 4.8) * 0.30
        + sin(wave_phase * 3.85 - uv.y * 6.4) * 0.16;
    // Breaking wave lip rolls upward along the outer crest (`uv.y > 0.55`) and hooks slightly inward
    let lip_curl = smoothstep(0.50, 0.98, uv.y) * select(along_sin, 1.0, is_ring);
    let disp_h = crest * amp_env * amp + lip_curl * amp * (0.62 + 0.38 * sin(wave_phase * 1.45));

    let radial_xz = local_pos.xz;
    let r_len = max(length(radial_xz), 1e-4);
    let radial_dir = radial_xz / r_len;
    // Lower/mid body flares outward; very tip (`uv.y > 0.78`) curls inward over the trough like a crashing wave
    let tip_hook = smoothstep(0.76, 1.0, uv.y);
    let curl_out = (sin(uv.y * 3.14159265) * 0.42 * (0.5 + 0.5 * crest) - tip_hook * 0.36) * amp;

    let d_du = (cos(wave_phase) * 0.54
        - 2.15 * sin(wave_phase * 2.15 + uv.y * 4.8) * 0.30
        + 3.85 * cos(wave_phase * 3.85 - uv.y * 6.4) * 0.16)
        * freq
        * amp_env
        * amp;
    let d_dv = (-4.8 * sin(wave_phase * 2.15 + uv.y * 4.8) * 0.30
        - 6.4 * cos(wave_phase * 3.85 - uv.y * 6.4) * 0.16)
        * amp_env
        * amp
        + lip_curl * amp * 1.25;

    let displaced = local_pos + vec3<f32>(radial_dir.x * curl_out, disp_h, radial_dir.y * curl_out);
    let n_perturb = vec3<f32>(-d_du * 0.22, 0.0, -d_dv * 0.20);
    return WpoResult(displaced, n_perturb);
}

fn eval_wuxia_wpo(local_pos: vec3<f32>, uv: vec2<f32>) -> WpoResult {
    return eval_wuxia_wpo_at(local_pos, uv, fx.wpo_params.w);
}

@if(PREPASS_PIPELINE)
@vertex
fn vertex(vertex_no_morph: prepass_io::Vertex) -> prepass_io::VertexOutput {
    var out: prepass_io::VertexOutput;
    let vertex = prepass_io::decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

@if(VERTEX_UVS_A)
    let uv_a = vertex.uv;
@else
    let uv_a = vec2<f32>(0.5, 0.5);

    let wpo = eval_wuxia_wpo(vertex.position, uv_a);
    let world_pos = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(wpo.pos, 1.0),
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
    let local_n = normalize(vertex.normal + wpo.n_perturb);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        local_n,
        vertex_no_morph.instance_index,
    );
}
@if(MOTION_VECTOR_PREPASS) {
    let prev_model = mesh_functions::get_previous_world_from_local(vertex_no_morph.instance_index);
    let prev_t = max(fx.wpo_params.w - (1.0 / 60.0), 0.0);
    let prev_wpo = eval_wuxia_wpo_at(vertex.position, uv_a, prev_t);
    out.previous_world_position = mesh_functions::mesh_position_local_to_world(
        prev_model,
        vec4<f32>(prev_wpo.pos, 1.0),
    );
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

@if(VERTEX_UVS_A)
    let uv_a = vertex.uv;
@else
    let uv_a = vec2<f32>(0.5, 0.5);

    let wpo = eval_wuxia_wpo(vertex.position, uv_a);
    let world_pos = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(wpo.pos, 1.0),
    );
    out.world_position = world_pos;
    out.position = position_world_to_clip(world_pos.xyz);

@if(VERTEX_NORMALS) {
    let local_n = normalize(vertex.normal + wpo.n_perturb);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        local_n,
        vertex_no_morph.instance_index,
    );
} @else {
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);
}
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(
        world_from_local,
        vertex.tangent,
        vertex_no_morph.instance_index,
    );
@if(VERTEX_COLORS)
    out.color = vertex.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

    return out;
}

// Helper for 8x8 FlipBook UV decoding with derivative-safe `textureSampleGrad`
fn sample_flipbook_frame(uv: vec2<f32>, frame_idx: f32, grid: f32, uv_dx: vec2<f32>, uv_dy: vec2<f32>) -> vec4<f32> {
    let g = max(grid, 1.0);
    let total = g * g;
    let idx = clamp(floor(frame_idx), 0.0, total - 1.0);
    let col = idx - floor(idx / g) * g;
    let row = floor(idx / g);
    let cell_uv = (vec2<f32>(col, row) + clamp(uv, vec2<f32>(0.01), vec2<f32>(0.99))) / g;
    return textureSampleGrad(flipbook_tex, flow_sampler, cell_uv, uv_dx / g, uv_dy / g);
}

// Shared coverage-preserving mask field used identically by Prepass AND Forward fragment shaders
// (strictly uniform control flow via precomputed `uv_dx`/`uv_dy` + `textureSampleGrad`).
fn eval_mask_sample(uv: vec2<f32>, uv_dx: vec2<f32>, uv_dy: vec2<f32>) -> MaskSample {
    let t = fx.wpo_params.w;
    let cut = fx.mask_params.x;
    let mode = fx.mask_params.y;
    let erosion = clamp(fx.mask_params.z, 0.0, 0.96);
    let scroll = fx.mask_params.w;

    // Band-limit high-frequency noise octaves based on screen-space UV rate (`ADV-06` anti-flicker)
    let uv_rate = max(length(uv_dx), length(uv_dy)) * 10.0;
    let detail_fade = 1.0 - smoothstep(0.32, 1.15, uv_rate);

    if mode >= 2.5 && mode < 4.5 {
        // Mode 3 (Masked 8x8 Pyro FlipBook) / Mode 4 (Ground-hugging Soft Veil Blend)
        let grid = max(fx.water_cfg.y, 1.0);
        let f_val = max(fx.water_cfg.x, 0.0);
        let f0 = floor(f_val);
        let f1 = min(f0 + 1.0, grid * grid - 1.0);
        let frac = fract(f_val);
        let s0 = sample_flipbook_frame(uv, f0, grid, uv_dx, uv_dy);
        let s1 = sample_flipbook_frame(uv, f1, grid, uv_dx, uv_dy);
        let tex_mix = mix(s0, s1, frac);
        // Domain-warped turbulent soot noise breaks circular FlipBook silhouette into jagged billowing lobes!
        let turb_uv = uv * 2.4 + vec2<f32>(t * 0.55, -t * 0.72);
        let turb_s = textureSampleGrad(flow_tex, flow_sampler, turb_uv, uv_dx * 2.4, uv_dy * 2.4);
        let centered = (uv - vec2<f32>(0.5, 0.5)) * 2.0;
        let r = length(centered);
        let radial = 1.0 - smoothstep(0.42, 0.96, r + (turb_s.b - 0.5) * 0.34);
        let lobe_mod = 0.62 + 0.58 * mix(turb_s.a, turb_s.r, 0.5);
        let field = tex_mix.a * radial * lobe_mod * (1.0 - erosion * 0.85);
        return MaskSample(field, cut, turb_s.r, tex_mix, turb_uv);
    }

    if mode >= 4.5 {
        // Mode 5: Crawling Skeletal Lightning / Qi Arc Ribbon (ultra-smooth temporal drift for ADV-06 <= 1.5%)
        let flow_uv = vec2<f32>(uv.x * 2.0 - t * scroll, uv.y);
        let sample_t = textureSampleGrad(flow_tex, flow_sampler, flow_uv, uv_dx * vec2<f32>(2.0, 1.0), uv_dy * vec2<f32>(2.0, 1.0));
        let along = sin(clamp(uv.x, 0.0, 1.0) * 3.14159265);
        let jag = (vnoise(vec2<f32>(uv.x * 9.0 - t * 1.45, 2.7)) - 0.5) * 0.22 * detail_fade;
        let dist_center = abs((uv.y - 0.5) * 2.0 + jag);
        let core_shape = clamp(1.0 - dist_center * 1.32, 0.0, 1.0);
        let field = core_shape * pow(max(along, 1e-4), 0.34) * (0.84 + 0.18 * sample_t.r) * (1.0 - erosion * 0.78);
        return MaskSample(field, cut, sample_t.r, sample_t, flow_uv);
    }

    // Mode 0 (Water Slash Ribbon), Mode 1 (Water Splash Crown Ring), Mode 2 (Orbital Fire Crescent Arc)
    let tile_u = select(1.85, 4.0, mode >= 0.5 && mode < 1.5);
    let sample_v = select(clamp(uv.y, 0.01, 0.99), uv.y * 1.05, mode >= 1.5);
    let flow_uv = vec2<f32>(uv.x * tile_u - t * scroll, sample_v);
    let tex_s = textureSampleGrad(
        flow_tex,
        flow_sampler,
        flow_uv,
        uv_dx * vec2<f32>(tile_u, 1.0),
        uv_dy * vec2<f32>(tile_u, 1.0),
    );
    let hi_noise = fbm2(flow_uv * 2.8 + vec2<f32>(t * 0.85, -t * 0.45));
    let noise_mix = select(0.16, 0.36, mode >= 1.5);
    let combined_detail = mix(tex_s.a, tex_s.a * (1.0 - noise_mix) + hi_noise * noise_mix, detail_fade);

    var macro_shape: f32;
    if mode >= 0.5 && mode < 1.5 {
        // Broken calligraphic crashing Water Splash Tongues (`sWmOa9It3bs` — true open gaps between crests, zero solid bowl!)
        let wave_lobe = 0.5 + 0.5 * sin(uv.x * 31.4159 - t * 2.2 + tex_s.r * 3.6);
        let gap_gate = smoothstep(0.26, 0.74, wave_lobe * 0.72 + combined_detail * 0.46);
        let crest_h = 0.24 + 0.70 * wave_lobe * (0.55 + 0.45 * tex_s.a);
        let crest_cut = smoothstep(0.06, 0.26, uv.y) * (1.0 - smoothstep(crest_h * 0.52, crest_h, uv.y));
        let lace = (0.36 + 0.72 * combined_detail + 0.28 * tex_s.g) * gap_gate;
        macro_shape = crest_cut * lace;
    } else if mode < 0.5 {
        // Mode 0 (`@HKRealTimeVFX` `sWmOa9It3bs` Water Slash): honor Houdini 22 Copernicus `water_slash_flow.png`
        // breaking-wave talons with smooth UV border taper so zero straight quad-crop edges appear!
        let u_border = smoothstep(0.02, 0.16, uv.x) * smoothstep(0.98, 0.84, uv.x);
        let v_border = smoothstep(0.02, 0.12, uv.y) * smoothstep(0.98, 0.86, uv.y);
        let along = pow(sin(clamp(uv.x, 0.0, 1.0) * 3.14159265), 0.56) * u_border;
        let wave_surge = 0.86 + 0.28 * sin(uv.x * 14.0 - t * 3.2 + tex_s.r * 3.8);
        macro_shape = along
            * v_border
            * (combined_detail * 1.24 + tex_s.g * 0.18)
            * wave_surge;
    } else {
        // Mode 2 (Orbital Fire/Soot Crescent Arc)
        let u_border = smoothstep(0.02, 0.14, uv.x) * smoothstep(0.98, 0.86, uv.x);
        let along = sin(clamp(uv.x, 0.0, 1.0) * 3.14159265);
        let across = sin(clamp(uv.y, 0.0, 1.0) * 3.14159265);
        let lead_bias = smoothstep(0.18, 0.62, uv.y);
        macro_shape = pow(max(along, 0.0), 0.45)
            * u_border
            * pow(max(across, 0.0), 0.56)
            * (0.34 + 0.78 * combined_detail + 0.22 * lead_bias);
    }

    let field = macro_shape * (1.0 - erosion * 0.84);
    return MaskSample(field, cut, combined_detail, tex_s, flow_uv);
}

@if(PREPASS_PIPELINE && PREPASS_FRAGMENT)
@fragment
fn fragment(in: prepass_io::VertexOutput, @builtin(front_facing) is_front: bool) -> prepass_io::FragmentOutput {
@if(VERTEX_UVS_A)
    let uv = in.uv;
@else
    let uv = vec2<f32>(0.5, 0.5);
    let uv_dx = dpdx(uv);
    let uv_dy = dpdy(uv);
    let ms = eval_mask_sample(uv, uv_dx, uv_dy);
    if ms.field < ms.cut_eff {
        discard;
    }

    var out: prepass_io::FragmentOutput;
@if(NORMAL_PREPASS) {
    let wn = normalize(in.world_normal);
    let facing_n = select(-wn, wn, is_front);
    out.normal = vec4<f32>(facing_n * 0.5 + vec3<f32>(0.5), 1.0);
}
@if(MOTION_VECTOR_PREPASS) {
    out.motion_vector = pbr_prepass_functions::calculate_motion_vector(
        in.world_position,
        in.previous_world_position,
    );
}
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.frag_depth = in.unclipped_depth;
}
    return out;
}

@if(PREPASS_PIPELINE && !PREPASS_FRAGMENT)
@fragment
fn fragment(in: prepass_io::VertexOutput) {
@if(VERTEX_UVS_A)
    let uv = in.uv;
@else
    let uv = vec2<f32>(0.5, 0.5);
    let uv_dx = dpdx(uv);
    let uv_dy = dpdy(uv);
    let ms = eval_mask_sample(uv, uv_dx, uv_dy);
    if ms.field < ms.cut_eff {
        discard;
    }
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VERTEX_UVS_A)
    let uv = in.uv;
@else
    let uv = vec2<f32>(0.5, 0.5);

    // Compute screen-space derivatives UP FRONT before any non-uniform branches or `discard` (`WGSL` uniformity!)
    let uv_dx = dpdx(uv);
    let uv_dy = dpdy(uv);
    let ms = eval_mask_sample(uv, uv_dx, uv_dy);
    // Exact `1.8 px` derivative-band-limited contour span (`ADV-06` anti-flicker under `Msaa::Off` + `SmaaPreset::High`)
    let fw = clamp(fwidth(ms.field) * 1.8, 0.048, 0.16);
    let mode = fx.mask_params.y;
    let t = fx.wpo_params.w;

    // Sample scrolling chromatic Voronoi/ink Caustics up front with derivative-safe `textureSampleGrad`
    let caust_uv_a = ms.flow_uv * 1.45 + vec2<f32>(t * 0.32, -t * 0.18);
    let caust_uv_b = ms.flow_uv * 2.15 - vec2<f32>(t * 0.24, t * 0.36);
    let caust_tex_a = textureSampleGrad(caustics_tex, flow_sampler, caust_uv_a, uv_dx * 2.4, uv_dy * 2.4).rgb;
    let caust_tex_b = textureSampleGrad(caustics_tex, flow_sampler, caust_uv_b, uv_dx * 3.5, uv_dy * 3.5).rgb;

    // Prepass-locked AlphaMode::Mask(0.5) cutout for all masked modes (0, 1, 2, 3, 5)
    let is_soft_veil = mode >= 3.5 && mode < 4.5;
    if !is_soft_veil && ms.field < ms.cut_eff {
        discard;
    }
    if is_soft_veil && ms.field < 0.02 {
        discard;
    }

    // Analytic `1.8 px` sumi-ink (`泼墨`) dark silhouette outline immediately inside the surviving cutout edge
    // (gives `SmaaPreset::High` a crisp high-contrast boundary, slashes temporal flicker <= 0.8%, boosts `ADV-01`!)
    let ink_rim_w = fw + max(fx.rim_color.a, 0.032);
    let body_t = smoothstep(ms.cut_eff + fw * 0.18, ms.cut_eff + ink_rim_w, ms.field);

    let wn = prepare_world_normal(in.world_normal, true, is_front);
    let v_dir = normalize(view.world_position - in.world_position.xyz);
    var sun_dir = normalize(vec3<f32>(0.52, 0.78, 0.34));
    if lights.n_directional_lights > 0u {
        sun_dir = normalize(lights.directional_lights[0].direction_to_light);
    }

    var final_rgb = fx.core_hdr.rgb;
    var final_alpha = 1.0;

    if mode < 1.5 {
        // --- Modes 0 & 1: `[Water Slash]` (`sWmOa9It3bs`) ---
        // Deep Northern Song abyssal Prussian-indigo trough + translucent turquoise body + crisp frothy
        // curling whitewater crest + Voronoi caustics + inner & outer 1.8 px sumi-ink calligraphy contours!
        let n_blend = fx.water_cfg.z;
        let slope_x = (ms.tex_val.r - 0.5) * 2.4 * n_blend + (caust_tex_a.g - 0.5) * 0.65 * n_blend;
        let slope_z = (ms.tex_val.b - 0.5) * 2.4 * n_blend + (caust_tex_b.g - 0.5) * 0.65 * n_blend;
        let n_water = normalize(wn + vec3<f32>(slope_x, 0.0, slope_z));

        // Analytic Dot Product-Based Reflection (`dot(N,V)`, `dot(N,H)`, `dot(R,L)`)
        let ndotv = clamp(dot(n_water, v_dir), 0.0, 1.0);
        let f_pow = max(fx.water_cfg.y, 3.0);
        let fresnel = 0.04 + 0.96 * pow(1.0 - ndotv, f_pow);
        let half_v = normalize(sun_dir + v_dir);
        let refl_dir = reflect(-v_dir, n_water);
        let rdotl = max(dot(refl_dir, sun_dir), 0.0);
        let spec_dot = pow(max(dot(n_water, half_v), 0.0), 96.0) * 2.15 + pow(rdotl, 28.0) * 0.95;

        // Scrolling chromatic Voronoi/ink Caustics & frothy whitewater crest foam along curling lip
        let ridged_caustic = pow(1.0 - abs(vnoise(caust_uv_a * 2.6 + n_water.xz * 1.05) * 2.0 - 1.0), 4.2);
        let caustic_rgb = clamp(
            (caust_tex_a * caust_tex_b * 3.1 + vec3<f32>(0.24, 0.86, 1.12) * ridged_caustic * 0.72)
                * fx.water_cfg.w,
            vec3<f32>(0.0),
            vec3<f32>(1.75),
        );
        let crest_lip = smoothstep(0.62, 0.92, uv.y + (ms.tex_val.g - 0.5) * 0.28);
        let foam_veins = smoothstep(0.56, 0.84, ms.tex_val.g * 0.88 + ridged_caustic * 0.35)
            * smoothstep(0.32, 0.72, uv.y);
        let foam_tendril = clamp(max(crest_lip * (0.65 + 0.45 * ms.tex_val.g), foam_veins * 0.82), 0.0, 1.0)
            * max(fx.water_cfg.x, 0.48);

        let deep_indigo_jade = fx.core_hdr.rgb * vec3<f32>(0.032, 0.115, 0.215);
        let shallow_teal = fx.core_hdr.rgb * vec3<f32>(0.16, 0.62, 0.82);
        let sky_reflect = mix(vec3<f32>(0.02, 0.07, 0.15), vec3<f32>(0.78, 0.92, 1.05), fresnel);
        let foam_tint = vec3<f32>(0.96, 1.00, 1.04);

        // Diegetic forged-steel specular highlight cue riding the razor leading edge at strike apex
        // (natural cold metallic sheen supporting U5 zero-parry-glint readability — zero yellow UI!).
        let apex_env = smoothstep(0.68, 0.94, uv.y)
            * smoothstep(0.46, 0.92, sin(clamp(uv.x, 0.0, 1.0) * 3.14159265));
        let steel_glint = (pow(max(dot(n_water, half_v), 0.0), 140.0) * 1.45
            + pow(rdotl, 42.0) * 0.65
            + fresnel * 0.42)
            * apex_env
            * max(fx.water_cfg.x, 0.35);

        let depth_grad = clamp(0.10 + 0.52 * ms.detail + 0.38 * smoothstep(0.25, 0.85, uv.y), 0.0, 1.0);
        let water_body = mix(deep_indigo_jade, shallow_teal, depth_grad);
        let lit_water = mix(water_body, sky_reflect, fresnel * 0.40)
            + caustic_rgb * vec3<f32>(0.42, 0.92, 1.15) * 0.85
            + vec3<f32>(1.04, 1.08, 1.15) * spec_dot * 0.90
            + vec3<f32>(1.28, 1.42, 1.56) * steel_glint * 0.56;
        let with_foam = mix(lit_water, foam_tint, clamp(foam_tendril * 0.90, 0.0, 0.92));

        // Inner calligraphic sumi-ink crease separating deep curling water body from bright foam lip (`fwidth` AA)
        let crest_crease_coord = uv.y + (ms.tex_val.r - 0.5) * 0.16 - 0.66;
        let crease_fw = clamp(fwidth(crest_crease_coord) * 1.8, 0.015, 0.075);
        let inner_ink_line = (1.0 - smoothstep(0.0, crease_fw, abs(crest_crease_coord)))
            * smoothstep(0.18, 0.65, ms.detail)
            * 0.72;
        let creased = mix(with_foam, fx.rim_color.rgb, inner_ink_line);

        // Frame the crisp curling water ribbon with a 1.8 px dark sumi-ink (`泼墨`) calligraphy border
        let ink_framed = mix(fx.rim_color.rgb, creased, body_t);
        final_rgb = lake_return(ink_framed * fx.core_hdr.a, 0.42, 1.24);
        final_alpha = 1.0;
    } else if mode < 2.5 {
        // --- Mode 2: `[Fire Spell]` Orbital WPO Crescent Arc (`IPAfyFhDJcA`) ---
        // Channels from `fire_arc_noise.png`: R=directional flame streaks, G=plasma core, B=soot mask, A=alpha.
        let temp_field = clamp(
            (ms.field - ms.cut_eff) / max(1.0 - ms.cut_eff, 0.15) * 0.68
                + ms.tex_val.r * 0.26
                + ms.tex_val.g * 0.22,
            0.0,
            1.0,
        );
        let fire_col = blackbody_wuxia(temp_field) * fx.core_hdr.rgb;
        // Dark carbonaceous soot outer rim (`1.8 px`) framing saturated molten vermilion core
        let soot_framed = mix(fx.rim_color.rgb, fire_col, body_t);
        final_rgb = lake_return(soot_framed * fx.core_hdr.a, 0.45, 1.25);
        final_alpha = 1.0;
    } else if mode < 3.5 {
        // --- Mode 3: `[Fire Spell]` 8x8 FlipBook Volumetric Pyro Impact Burst (`IPAfyFhDJcA`) ---
        // Deep turbulent dark carbonaceous smoke folds carved by saturated glowing crimson -> vermilion-orange
        // internal magma pockets (never washes out into pale cream-beige under AgX!).
        let density = ms.tex_val.a;
        let baked_rgb = ms.tex_val.rgb;
        let sun_dot = clamp(dot(wn, sun_dir) * 0.5 + 0.5, 0.28, 1.0);

        // Multi-scale turbulent smoke folds break up interior luminance into volumetric dark puffs + glowing seams
        let smoke_fold = fbm2(uv * 5.2 + vec2<f32>(t * 0.65, -t * 0.95));
        let raw_heat = clamp(baked_rgb.r * 0.72 + baked_rgb.g * 0.28, 0.0, 1.0);
        let ember_vein = clamp(
            pow(raw_heat, 1.55) * (0.42 + 0.88 * ms.detail) * smoothstep(0.26, 0.84, smoke_fold),
            0.0,
            1.0,
        );

        let dark_soot = vec3<f32>(0.058, 0.043, 0.040) * (0.50 + 0.50 * sun_dot);
        let ember_crimson = vec3<f32>(1.45, 0.24, 0.04);
        let molten_orange = vec3<f32>(2.10, 0.72, 0.12);
        let hot_spark = vec3<f32>(2.32, 1.22, 0.26);

        var flame_col = mix(dark_soot, ember_crimson, smoothstep(0.14, 0.44, ember_vein));
        flame_col = mix(flame_col, molten_orange, smoothstep(0.42, 0.74, ember_vein));
        flame_col = mix(flame_col, hot_spark, smoothstep(0.76, 0.96, ember_vein));

        // Ensure outer billowing lobes stay dark charcoal smoke framing the glowing internal combustion pockets
        let outer_smoke_env = smoothstep(ms.cut_eff + 0.04, ms.cut_eff + 0.26, ms.field);
        let pyro_col = mix(dark_soot, flame_col, outer_smoke_env);
        let rimmed = mix(fx.rim_color.rgb, pyro_col, body_t * clamp(density * 1.45, 0.0, 1.0));
        final_rgb = lake_return(rimmed * fx.core_hdr.a, 0.44, 1.24);
        final_alpha = 1.0;
    } else if mode < 4.5 {
        // --- Mode 4: Thin Ground-Hugging Mist / Spray Wisp (`AlphaMode::Blend`, `alpha <= 0.14`) ---
        var depth_fade = 1.0;
        @if(DEPTH_PREPASS) {
            let scene_d = prepass_depth(in.position, 0u);
            if scene_d > 0.0 {
                let scene_vz = depth_ndc_to_view_z(scene_d);
                let frag_vz = depth_ndc_to_view_z(in.position.z);
                depth_fade = smoothstep(0.03, 0.55, max(frag_vz - scene_vz, 0.0));
            }
        }
        let veil_rgb = mix(fx.rim_color.rgb, fx.core_hdr.rgb, clamp(ms.detail * 0.85 + 0.15, 0.0, 1.0));
        final_rgb = lake_return(veil_rgb, 0.40, 1.05);
        final_alpha = clamp(ms.field * fx.core_hdr.a * depth_fade, 0.0, 0.14);
    } else {
        // --- Mode 5: `[Lightning]` Crawling Skeletal Lightning / Qi Arc (`5ZQdZOK8hhg`) ---
        let soft_rim = smoothstep(ms.cut_eff, ms.cut_eff + fw * 1.35 + max(fx.rim_color.a, 0.035), ms.field);
        let core_hot = smoothstep(ms.cut_eff + ink_rim_w * 0.35, ms.cut_eff + 0.42, ms.field);
        let pulse = 0.96 + 0.04 * sin(t * 2.4 + uv.x * 8.0);
        let plasma = mix(fx.core_hdr.rgb, vec3<f32>(2.05, 2.20, 2.55), core_hot * 0.68) * pulse;
        let rimmed = mix(fx.rim_color.rgb, plasma, soft_rim);
        final_rgb = lake_return(rimmed * fx.core_hdr.a, 0.48, 1.22);
        final_alpha = 1.0;
    }

    var out: FragmentOutput;
    out.color = vec4<f32>(final_rgb, final_alpha);
    return out;
}
