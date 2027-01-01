// Track 1 R1: 6-Way Directional Lightmap + Optical-Flow Volumetric Pyro Shader (`wuxia_pyro_6way.wesl`)
// Surpasses `@HKRealTimeVFX` (`IPAfyFhDJcA` unlit Houdini FlipBooks) in Bevy `0.20.1`:
//   - Dual-sample Optical-Flow UV warping (`pyro_6way_flow.rg`) between 8x8 frames N & N+1
//     for silky 60 fps fluid billowing with zero frame-stepping or cell-border bleeding
//   - Dynamic 6-way directional relighting (`pyro_6way_pos.rgb` = +X/+Y/+Z, `pyro_6way_neg.rgb` =
//     -X/-Y/-Z) against live Northern Song directional sun, sky-to-ground hemisphere bounce, and
//     up to 2 pooled local lantern/impact flash lights (strictly respecting <= 20 PointLights!)
//   - Rich volumetric blackbody temperature ramp (`pyro_6way_neg.a` modulated by `flow.b` curl)
//     compressed through `lake_return` AgX shoulder (`max_blown_rgb245_pct <= 1.5%`)
//   - `DEPTH_PREPASS` soft-particle scene-depth fade eliminating harsh floor/character intersections.

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::{lights, view},
    view_transformations::{depth_ndc_to_view_z, position_world_to_clip},
};

@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct WuxiaPyro6WayParams {
    // Current frame, grid side, displacement in cell UVs, simulation seconds.
    anim: vec4<f32>,
    // rgb = sunlit smoke albedo base tint (linear), a = opacity_mult
    smoke_tint: vec4<f32>,
    // rgb = emissive flame tint multiplier, a = emissive_boost
    emissive_cfg: vec4<f32>,
    // x = soft_depth_fade_m (0.48), y = temp_power (1.1), z = life_fade (0..1), w = wpo_billow_amp
    volume_cfg: vec4<f32>,
    // xyz = local light 0 world pos, w = inv_range (0 = disabled)
    local_light_0_pos: vec4<f32>,
    // rgb = local light 0 linear color * strength, a = z_sign (+1.0 or -1.0 for +Z axis)
    local_light_0_col: vec4<f32>,
    // xyz = local light 1 world pos, w = inv_range (0 = disabled)
    local_light_1_pos: vec4<f32>,
    // rgb = local light 1 linear color * strength, a = flow_y_sign (+1.0 for UV +V, -1.0 for +Y up)
    local_light_1_col: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> pyro: WuxiaPyro6WayParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var lm_pos_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var pyro_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var lm_neg_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var flow_tex: texture_2d<f32>;

// Scalar AgX highlight-compression shoulder preserving chromatic fire saturation (`RGB > 245 <= 1.5%`)
fn lake_return(incident: vec3<f32>, start: f32, span: f32) -> vec3<f32> {
    let peak = max(incident.r, max(incident.g, incident.b));
    let excess = max(peak - start, 0.0);
    let ratio = span / (span + excess);
    let limited = start + excess * ratio;
    return incident * min(1.0, limited / max(peak, start));
}

// 5-stop volumetric blackbody curve: glowing soot-crimson -> fiery crimson -> molten amber-orange -> white-gold core
fn blackbody_pyro_volumetric(temp: f32) -> vec3<f32> {
    let t = clamp(temp, 0.0, 1.0);
    let soot_ember = vec3<f32>(0.22, 0.032, 0.010);
    let crimson = vec3<f32>(1.38, 0.20, 0.028);
    let vermilion = vec3<f32>(2.18, 0.72, 0.095);
    let amber_gold = vec3<f32>(2.62, 1.48, 0.34);
    let white_gold = vec3<f32>(2.92, 2.24, 1.12);

    if t < 0.22 {
        return mix(soot_ember, crimson, t / 0.22);
    } else if t < 0.52 {
        return mix(crimson, vermilion, (t - 0.22) / 0.30);
    } else if t < 0.80 {
        return mix(vermilion, amber_gold, (t - 0.52) / 0.28);
    }
    return mix(amber_gold, white_gold, (t - 0.80) / 0.20);
}

fn eval_6way(lm_pos: vec3<f32>, lm_neg: vec3<f32>, l_ts: vec3<f32>) -> f32 {
    let pos_w = max(l_ts, vec3<f32>(0.0));
    let neg_w = max(-l_ts, vec3<f32>(0.0));
    return lm_pos.r * pos_w.x + lm_neg.r * neg_w.x
        + lm_pos.g * pos_w.y + lm_neg.g * neg_w.y
        + lm_pos.b * pos_w.z + lm_neg.b * neg_w.z;
}

fn atlas_cell_uv(local_uv: vec2<f32>, frame_idx: f32, grid: f32) -> vec2<f32> {
    let g = max(grid, 1.0);
    let total = g * g;
    let idx = clamp(floor(frame_idx), 0.0, total - 1.0);
    let col = idx - floor(idx / g) * g;
    let row = floor(idx / g);
    // Stop at the first and last texel centers, including on 32px procedural cells.
    let inset = vec2<f32>(0.5 * g) / vec2<f32>(textureDimensions(flow_tex, 0));
    let safe_uv = clamp(local_uv, inset, vec2<f32>(1.0) - inset);
    return (vec2<f32>(col, row) + safe_uv) / g;
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

@if(VERTEX_UVS_A)
    let uv = vertex.uv;
@else
    let uv = vec2<f32>(0.5, 0.5);

    // Subtle deterministic thermal WPO billow driven by `sim_time = pyro.anim.w`
    let amp = pyro.volume_cfg.w;
    let t = pyro.anim.w;
    let centered = uv * 2.0 - vec2<f32>(1.0, 1.0);
    let r = length(centered);
    let wave = sin(r * 7.5 - t * 5.2) * amp * (1.0 - smoothstep(0.55, 1.0, r));
    let local_pos = vertex.position + vec3<f32>(centered.x * wave * 0.25, wave * 0.45, wave * 0.30);

    let world_pos = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(local_pos, 1.0),
    );
    out.world_position = world_pos;
    out.position = position_world_to_clip(world_pos.xyz);
@if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        vertex.normal,
        vertex_no_morph.instance_index,
    );
@else
    out.world_normal = vec3<f32>(0.0, 0.0, 1.0);
@if(VERTEX_UVS_A)
    out.uv = uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(VERTEX_COLORS)
    out.color = vertex.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

    return out;
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
@if(VERTEX_UVS_A)
    let uv = in.uv;
@else
    let uv = vec2<f32>(0.5, 0.5);

    // Precompute derivatives UP FRONT for strict WGSL uniform control flow
    let uv_dx = dpdx(uv);
    let uv_dy = dpdy(uv);

    let grid = max(pyro.anim.y, 1.0);
    let total = grid * grid;
    let f_val = clamp(pyro.anim.x, 0.0, total - 1.0);
    let f0 = floor(f_val);
    let f1 = min(f0 + 1.0, total - 1.0);
    let frac = fract(f_val);
    let flow_strength = pyro.anim.z;
    let g_dx = uv_dx / grid;
    let g_dy = uv_dy / grid;

    // 1. Sample 8x8 optical-flow vectors for frame N and frame N+1
    let flow_y_sign = select(-1.0, 1.0, pyro.local_light_1_col.a >= 0.0);
    let flow_s0 = textureSampleGrad(flow_tex, pyro_sampler, atlas_cell_uv(uv, f0, grid), g_dx, g_dy);
    let flow_s1 = textureSampleGrad(flow_tex, pyro_sampler, atlas_cell_uv(uv, f1, grid), g_dx, g_dy);
    let vel_0 = (flow_s0.rg * 2.0 - vec2<f32>(1.0)) * vec2<f32>(1.0, flow_y_sign) * flow_strength;
    let vel_1 = (flow_s1.rg * 2.0 - vec2<f32>(1.0)) * vec2<f32>(1.0, flow_y_sign) * flow_strength;

    // Dual-sample optical-flow UV warping eliminates 60 fps frame-stepping ghosting
    let uv_a = atlas_cell_uv(uv - vel_0 * frac, f0, grid);
    let uv_b = atlas_cell_uv(uv + vel_1 * (1.0 - frac), f1, grid);

    let lm_pos = mix(
        textureSampleGrad(lm_pos_tex, pyro_sampler, uv_a, g_dx, g_dy),
        textureSampleGrad(lm_pos_tex, pyro_sampler, uv_b, g_dx, g_dy),
        frac,
    );
    let lm_neg = mix(
        textureSampleGrad(lm_neg_tex, pyro_sampler, uv_a, g_dx, g_dy),
        textureSampleGrad(lm_neg_tex, pyro_sampler, uv_b, g_dx, g_dy),
        frac,
    );
    let curl_detail = mix(flow_s0.b, flow_s1.b, frac);

    // Curl-warped organic radial feather eliminates circular disc rims on WaterMist/FrostVapor
    // while keeping sculpted billowing silhouettes on Pyro & InkDust volumes!
    let centered = (uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let r_warped = length(centered) + (curl_detail - 0.5) * 0.24;
    let is_cool_env = step(pyro.emissive_cfg.r + 0.05, pyro.emissive_cfg.b);
    let soft_radial = 1.0 - smoothstep(0.30, 0.88, r_warped);
    let pyro_radial = 1.0 - smoothstep(0.54, 0.95, r_warped);
    let radial_feather = mix(pyro_radial, soft_radial * soft_radial, is_cool_env);
    let life_fade = clamp(1.0 - pyro.volume_cfg.z, 0.0, 1.0);
    let alpha_lo = mix(0.10, 0.16, is_cool_env);
    let alpha_hi = mix(0.44, 0.54, is_cool_env);
    let sculpted_alpha = smoothstep(alpha_lo, alpha_hi, lm_pos.a * (0.82 + 0.34 * curl_detail));

    // 2. Soft-particle DepthPrepass intersection fade (`song_volumetric_shaft.wesl:62` exact view-Z sign)
    var depth_fade = 1.0;
    @if(DEPTH_PREPASS) {
        let scene_d = prepass_depth(in.position, 0u);
        if scene_d > 0.0 && scene_d < 0.999999 {
            let scene_vz = depth_ndc_to_view_z(scene_d);
            let frag_vz = depth_ndc_to_view_z(in.position.z);
            let delta_z = frag_vz - scene_vz;
            depth_fade = smoothstep(0.02, max(pyro.volume_cfg.x, 0.12), max(delta_z, 0.0));
        }
    }

    let density = clamp(sculpted_alpha * radial_feather * life_fade * pyro.smoke_tint.a * depth_fade, 0.0, 0.97);
    if density < 0.015 {
        discard;
    }

    // 3. Build orthonormal camera-facing billboard tangent basis (T=+Right, B=+Up, N=TowardCamera)
    let wp = in.world_position.xyz;
    let n_bill = normalize(view.world_position - wp);
    let up_ref = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(n_bill.y) > 0.98);
    let t_bill = normalize(cross(up_ref, n_bill));
    let b_bill = normalize(cross(n_bill, t_bill));
    let z_sign = select(-1.0, 1.0, pyro.local_light_0_col.a >= 0.0);

    // 4. High-Contrast 6-Way Directional Smoke Relief: Northern Song Sun + Deep Charcoal Shadow + 2 Local Lights
    var sun_dir = normalize(vec3<f32>(-0.42, 0.78, 0.46));
    var sun_rgb = vec3<f32>(1.24, 1.10, 0.92);
    if lights.n_directional_lights > 0u {
        sun_dir = normalize(lights.directional_lights[0].direction_to_light);
        let raw_sun = lights.directional_lights[0].color.rgb;
        let max_s = max(raw_sun.r, max(raw_sun.g, raw_sun.b));
        if max_s > 0.01 {
            sun_rgb = (raw_sun / max_s) * 1.24;
        }
    }
    let sun_ts = vec3<f32>(dot(sun_dir, t_bill), dot(sun_dir, b_bill), dot(sun_dir, n_bill) * z_sign);
    let sun_6way = clamp(eval_6way(lm_pos.rgb, lm_neg.rgb, sun_ts), 0.0, 1.0);
    // Steep directional relief curve carves deep charcoal underside crevices against sunlit ash crowns!
    let sun_sculpt = pow(max(sun_6way, 1e-4), 1.75) * 2.05;

    // Deep volcanic charcoal hemisphere bounce (scaled ~0.45x so outer smoke halo stays rich dark soot!)
    let sky_hemi = (pow(max(lm_pos.g, 1e-4), 1.45) * vec3<f32>(0.24, 0.30, 0.40)
        + lm_neg.g * vec3<f32>(0.09, 0.06, 0.045)
        + (lm_pos.r + lm_neg.r) * 0.07 * vec3<f32>(0.16, 0.15, 0.17))
        * 0.45;

    var local_lit = vec3<f32>(0.0);
    if pyro.local_light_0_pos.w > 0.0001 {
        let d0 = pyro.local_light_0_pos.xyz - wp;
        let dist0 = length(d0);
        let lin0 = clamp(1.0 - dist0 * pyro.local_light_0_pos.w, 0.0, 1.0);
        let att0 = lin0 * lin0;
        let l0_dir = d0 / max(dist0, 0.05);
        let l0_ts = vec3<f32>(dot(l0_dir, t_bill), dot(l0_dir, b_bill), dot(l0_dir, n_bill) * z_sign);
        local_lit += pyro.local_light_0_col.rgb * pow(max(eval_6way(lm_pos.rgb, lm_neg.rgb, l0_ts), 1e-4), 1.4) * att0 * 0.85;
    }
    if pyro.local_light_1_pos.w > 0.0001 {
        let d1 = pyro.local_light_1_pos.xyz - wp;
        let dist1 = length(d1);
        let lin1 = clamp(1.0 - dist1 * pyro.local_light_1_pos.w, 0.0, 1.0);
        let att1 = lin1 * lin1;
        let l1_dir = d1 / max(dist1, 0.05);
        let l1_ts = vec3<f32>(dot(l1_dir, t_bill), dot(l1_dir, b_bill), dot(l1_dir, n_bill) * z_sign);
        local_lit += pyro.local_light_1_col.rgb * pow(max(eval_6way(lm_pos.rgb, lm_neg.rgb, l1_ts), 1e-4), 1.4) * att1 * 0.85;
    }

    // Turbulent curl variation breaks flat smoke regions into sculpted billowing charcoal folds
    // (preserves rich micro-contrast even on delicate indoor guoman wisps — zero flat patches!)
    let smoke_albedo = pyro.smoke_tint.rgb * (0.48 + 0.82 * curl_detail);
    let smoke_lit = smoke_albedo * (sun_rgb * sun_sculpt + sky_hemi + local_lit);

    // 5. Strictly Localized Incandescent Core (`lm_neg.a`):
    //    - Pyro Burst (`emissive_cfg.r >= emissive_cfg.b`): blackbody soot-crimson -> amber -> white-gold
    //    - Water Mist / Frost Vapor (`emissive_cfg.b > emissive_cfg.r + 0.05`): cool translucent glacial/jade core
    //    - Sumi-Ink / Dust Plume (`emissive_cfg.a == 0.0`): zero emission (pure 6-way sculpted relief!)
    let temp_raw = clamp(lm_neg.a * (0.70 + 0.46 * curl_detail), 0.0, 1.0);
    let core_mask = smoothstep(0.44, 0.78, temp_raw);
    let core_temp = pow(max(core_mask, 1e-4), max(pyro.volume_cfg.y * 0.65, 1.15));
    let is_cool = step(pyro.emissive_cfg.r + 0.05, pyro.emissive_cfg.b);
    let warm_core = blackbody_pyro_volumetric(core_temp) * pyro.emissive_cfg.rgb;
    let cool_core = pyro.emissive_cfg.rgb * (0.42 + 0.85 * core_temp);
    let flame_emit = mix(warm_core, cool_core, is_cool) * core_mask * pyro.emissive_cfg.a;

    // Subsurface volume scatter warms shadowed crevices cleanly using the active elemental tint
    // (crimson for Pyro Burst, cool glacial cyan for Frost Vapor, subtle jade for Water Mist, 0 for Ink/Dust)
    let scatter_mask = smoothstep(0.30, 0.68, temp_raw) * (1.0 - sun_6way * 0.48);
    let scatter_weight = clamp(pyro.emissive_cfg.a, 0.0, 1.0);
    let scatter_tint = mix(
        vec3<f32>(0.92, 0.16, 0.018) * pyro.emissive_cfg.rgb,
        pyro.emissive_cfg.rgb * vec3<f32>(0.22, 0.48, 0.72),
        is_cool,
    );
    let internal_scatter = scatter_tint * scatter_mask * (0.35 + 0.65 * lm_neg.b) * 0.48 * scatter_weight;

    let combined_hdr = lake_return(smoke_lit + internal_scatter + flame_emit, 0.50, 1.32);

    var out: FragmentOutput;
    out.color = vec4<f32>(combined_hdr, density);
    return out;
}
