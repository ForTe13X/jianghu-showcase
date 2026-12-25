// Track 1 R0: Single-Draw `ShaderBuffer` Instanced 12-Step POM Impact Fissure & Wet Blood/Wine Decal
// Replicates & upgrades `@HKRealTimeVFX` (`5ZQdZOK8hhg` Lightning POM Fissure Crater + `em_U_xk7pBk`
// Fallen Knight glossy wet arterial blood / Song wine specular pool) in Bevy `0.20.1`:
//   - Strict WGSL uniform control flow: computes `dpdx(in.uv)` / `dpdy(in.uv)` BEFORE the 12-step
//     POM raymarch + binary refinement + 4-step tangent-space self-shadowing loop and samples
//     exclusively via `textureSampleGrad`!
//   - All active courtyard decals live in a read-only `ShaderBuffer` (`@binding(5)`) indexed by
//     pre-allocated quad `uv_b.x`, rendering up to 64 POM/wet decals in 1 single PBR draw call.
//   - Monotonic sub-millimeter Y stratification eliminates floor/decal Z-fighting (`ADV-06` safe).

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_view_bindings::{lights, view},
    pbr_functions::{apply_pbr_lighting, calculate_view, main_pass_post_lighting_processing},
    pbr_types::{
        PbrInput,
        STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT,
        pbr_input_new,
    },
    view_transformations::position_world_to_clip,
};

struct PomDecalGlobalParams {
    // x = sim_time (tick / 60.0), y = base_pom_depth_scale (0.075), z = lod_start_m (18.0), w = lod_end_m (30.0)
    params: vec4<f32>,
    // rgb = fallback sun dir, w = wet_specular_boost
    sun_and_wet: vec4<f32>,
};

struct PomDecalRecord {
    world_pos: vec3<f32>,
    yaw: f32,
    radius_m: f32,
    age_sec: f32,
    // 0 = Lightning Violet POM Fissure, 1 = Fire/Magma Scorch POM Fissure, 2 = Glossy Wet Blood Pool, 3 = Spilled Song Wine Pool
    kind: u32,
    intensity: f32,
    // rgb = fissure emissive glow / pool tint, a = depth_scale_mult
    glow_color: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> cfg: PomDecalGlobalParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var height_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var decal_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var normal_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var blood_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<storage, read> decals: array<PomDecalRecord>;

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

fn lake_return(incident: vec3<f32>, start: f32, span: f32) -> vec3<f32> {
    let peak = max(incident.r, max(incident.g, incident.b));
    let excess = max(peak - start, 0.0);
    let ratio = span / (span + excess);
    let limited = start + excess * ratio;
    return incident * min(1.0, limited / max(peak, start));
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);

    let count = max(arrayLength(&decals), 1u);
@if(VERTEX_UVS_B)
    let raw_slot = u32(max(round(vertex.uv_b.x), 0.0));
@else
    let raw_slot = 0u;
    let slot_idx = min(raw_slot, count - 1u);
    let rec = decals[slot_idx];

@if(VERTEX_UVS_A)
    let uv = vertex.uv;
@else
    let uv = vec2<f32>(0.5, 0.5);

    var world_pos = vec3<f32>(0.0, -500.0, 0.0);
    if rec.radius_m > 0.001 {
        let local_xz = (uv * 2.0 - vec2<f32>(1.0, 1.0)) * rec.radius_m;
        let c = cos(rec.yaw);
        let s = sin(rec.yaw);
        let rx = local_xz.x * c + local_xz.y * s;
        let rz = -local_xz.x * s + local_xz.y * c;
        // Subtle monotonic Y bias (`8 mm + 0.25 mm/slot`) prevents floor & cross-decal Z-fight
        let y_bias = 0.008 + f32(slot_idx) * 0.00025;
        world_pos = vec3<f32>(rec.world_pos.x + rx, rec.world_pos.y + y_bias, rec.world_pos.z + rz);
    }

    out.world_position = vec4<f32>(world_pos, 1.0);
    out.position = position_world_to_clip(world_pos);
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);
@if(VERTEX_UVS_A)
    out.uv = uv;
@if(VERTEX_UVS_B)
    out.uv_b = vec2<f32>(f32(slot_idx), 0.0);
@if(VERTEX_COLORS)
    out.color = vec4<f32>(1.0, 1.0, 1.0, 1.0);
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VERTEX_UVS_A)
    let uv = in.uv;
@else
    let uv = vec2<f32>(0.5, 0.5);

    // STRICT WGSL UNIFORM CONTROL FLOW: compute screen-space derivatives BEFORE any branch/loop!
    let uv_dx = dpdx(uv);
    let uv_dy = dpdy(uv);

    let count = max(arrayLength(&decals), 1u);
@if(VERTEX_UVS_B)
    let slot_idx = min(u32(max(round(in.uv_b.x), 0.0)), count - 1u);
@else
    let slot_idx = 0u;
    let rec = decals[slot_idx];

    if rec.radius_m <= 0.001 {
        discard;
    }

    let centered = (uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let radial_r = length(centered);
    if radial_r > 1.0 {
        discard;
    }

    let t_sec = cfg.params.x;
    let c_yaw = cos(rec.yaw);
    let s_yaw = sin(rec.yaw);
    let T = vec3<f32>(c_yaw, 0.0, -s_yaw);
    let B = vec3<f32>(s_yaw, 0.0, c_yaw);
    let N_base = vec3<f32>(0.0, 1.0, 0.0);

    var pbr: PbrInput = pbr_input_new();
    pbr.is_orthographic = view.clip_from_view[3].w == 1.0;
    pbr.V = calculate_view(in.world_position, pbr.is_orthographic);
    pbr.frag_coord = in.position;
    pbr.world_position = in.world_position;
    pbr.world_normal = N_base;
    pbr.material.flags |= STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;

    var sun_dir = normalize(cfg.sun_and_wet.xyz);
    if lights.n_directional_lights > 0u {
        sun_dir = normalize(lights.directional_lights[0].direction_to_light);
    }

    let dist_m = length(view.world_position - in.world_position.xyz);
    let lod_fade = 1.0 - smoothstep(cfg.params.z, cfg.params.w, dist_m);

    if rec.kind <= 1u {
        // --- Modes 0 (Lightning Violet) & 1 (Fire/Magma Scorch): 12-Step Tangent-Space POM Crater ---
        let v_ts = normalize(vec3<f32>(
            dot(pbr.V, T),
            dot(pbr.V, B),
            max(dot(pbr.V, N_base), 0.18),
        ));
        // Clamp grazing parallax vector length so 12 linear + 3 binary POM steps NEVER slice-step!
        let depth_scale = cfg.params.y * max(rec.glow_color.a, 0.25) * lod_fade;
        let raw_parallax = (v_ts.xy / max(v_ts.z, 0.34)) * depth_scale;
        let p_len = length(raw_parallax);
        let parallax_vec = select(raw_parallax, raw_parallax * (0.044 / p_len), p_len > 0.044);

        // 12-step linear POM raymarch (exclusively `textureSampleGrad`!)
        let num_steps = 12;
        let layer_step = 1.0 / f32(num_steps);
        let delta_uv = parallax_vec * layer_step;

        var cur_uv = uv;
        var cur_layer = 0.0;
        var cur_h = textureSampleGrad(height_tex, decal_sampler, cur_uv, uv_dx, uv_dy).r;
        var prev_uv = cur_uv;
        var prev_layer = 0.0;
        var prev_h = cur_h;

        for (var i = 0; i < 12; i = i + 1) {
            let cur_depth = 1.0 - cur_h;
            if cur_layer >= cur_depth {
                break;
            }
            prev_uv = cur_uv;
            prev_layer = cur_layer;
            prev_h = cur_h;
            cur_uv = clamp(cur_uv - delta_uv, vec2<f32>(0.005), vec2<f32>(0.995));
            cur_layer = cur_layer + layer_step;
            cur_h = textureSampleGrad(height_tex, decal_sampler, cur_uv, uv_dx, uv_dy).r;
        }

        // Secant interpolation + 3 binary-search refinement steps for crisp 3D crack walls
        let after_d = (1.0 - cur_h) - cur_layer;
        let before_d = (1.0 - prev_h) - prev_layer;
        let sec_w = clamp(after_d / max(after_d - before_d, 1e-4), 0.0, 1.0);
        var lo_uv = prev_uv;
        var hi_uv = cur_uv;
        var lo_l = prev_layer;
        var hi_l = cur_layer;
        var hit_uv = mix(cur_uv, prev_uv, sec_w);
        var hit_l = mix(cur_layer, prev_layer, sec_w);
        var hit_h = textureSampleGrad(height_tex, decal_sampler, hit_uv, uv_dx, uv_dy).r;

        for (var b = 0; b < 3; b = b + 1) {
            if hit_l < (1.0 - hit_h) {
                lo_uv = hit_uv;
                lo_l = hit_l;
            } else {
                hi_uv = hit_uv;
                hi_l = hit_l;
            }
            hit_uv = (lo_uv + hi_uv) * 0.5;
            hit_l = (lo_l + hi_l) * 0.5;
            hit_h = textureSampleGrad(height_tex, decal_sampler, hit_uv, uv_dx, uv_dy).r;
        }

        // 4-step tangent-space self-shadowing toward dominant Northern Song sun
        let l_ts = normalize(vec3<f32>(
            dot(sun_dir, T),
            dot(sun_dir, B),
            max(dot(sun_dir, N_base), 0.20),
        ));
        let sh_delta = (l_ts.xy / max(l_ts.z, 0.25)) * depth_scale * 0.25;
        var shadow_occ = 0.0;
        for (var s = 1; s <= 4; s = s + 1) {
            let s_frac = f32(s) * 0.25;
            let s_uv = clamp(hit_uv + sh_delta * f32(s), vec2<f32>(0.005), vec2<f32>(0.995));
            let s_h = textureSampleGrad(height_tex, decal_sampler, s_uv, uv_dx, uv_dy).r;
            let ray_h = hit_h + s_frac * (1.0 - hit_h);
            shadow_occ = max(shadow_occ, clamp((s_h - ray_h) * 3.2, 0.0, 1.0));
        }
        let self_shadow = 1.0 - shadow_occ * 0.72;

        // Full 4-channel POM sample at converged `hit_uv` matching `vfx_manifest.json`:
        // R = height, G = incandescent crack glow, B = radial blast scorch, A = boundary mask.
        let hit_tex = textureSampleGrad(height_tex, decal_sampler, hit_uv, uv_dx, uv_dy);

        // Tangent-space perturbed crack normal transformed to world space
        let n_ts_raw = textureSampleGrad(normal_tex, decal_sampler, hit_uv, uv_dx, uv_dy).rgb * 2.0 - vec3<f32>(1.0);
        let n_ts = normalize(vec3<f32>(n_ts_raw.x * 1.35, n_ts_raw.y * 1.35, max(n_ts_raw.z, 0.22)));
        pbr.N = normalize(T * n_ts.x + B * n_ts.y + N_base * n_ts.z);

        // Jagged crater silhouette border + scorch halo blended seamlessly into dark courtyard flagstones!
        // Only cracks & dark blast scorch carry opacity -> ZERO pale-grey circular smudge halo!
        let edge_n = vnoise(centered * 4.5 + vec2<f32>(rec.yaw, rec.radius_m));
        let outer_mask = (1.0 - smoothstep(0.60, 0.94, radial_r + (edge_n - 0.5) * 0.20)) * hit_tex.a;
        let crack_depth = clamp(1.0 - hit_h, 0.0, 1.0);
        let crack_mask = smoothstep(0.08, 0.36, crack_depth);
        let crack_glow = clamp(max(hit_tex.g * 1.25, smoothstep(0.42, 0.88, crack_depth)), 0.0, 1.0);
        let scorch_mask = smoothstep(0.18, 0.78, hit_tex.b) * 0.78;
        let pulse = 0.86 + 0.14 * sin(t_sec * 5.2 + hit_uv.x * 12.0 - hit_uv.y * 9.0);
        let decal_presence = max(crack_mask, max(crack_glow, scorch_mask));
        let alpha = clamp(outer_mask * decal_presence, 0.0, 0.96);
        if alpha < 0.025 {
            discard;
        }

        // Match dark-flagstone linear albedo (`~0.024`) on rim & deep soot black (`~0.007`) in crevices
        let charred_stone = vec3<f32>(0.006, 0.007, 0.009) * self_shadow;
        let rim_stone = vec3<f32>(0.022, 0.024, 0.028) * self_shadow;
        let base_col = mix(rim_stone, charred_stone, max(scorch_mask, crack_mask));
        // NOTE: `emissive.a = 0.0` (pre-exposed linear HDR) so Bevy 0.20.1 `view.exposure` (`ev100=12.15`)
        // does NOT attenuate fissure energy to 0.0002! Compressed with `lake_return` to stay AgX-rich!
        let hot_fissure = mix(rec.glow_color.rgb, vec3<f32>(1.85, 2.05, 2.35), pow(crack_glow, 2.4) * 0.38);
        let emit_rgb = lake_return(hot_fissure * pow(crack_glow, 1.25) * pulse * rec.intensity * 1.95, 0.50, 1.55);

        pbr.material.base_color = vec4<f32>(base_col, alpha);
        pbr.material.perceptual_roughness = mix(0.72, 0.28, crack_glow);
        pbr.material.metallic = 0.04;
        pbr.material.reflectance = vec3<f32>(0.36);
        pbr.material.emissive = vec4<f32>(emit_rgb, 0.0);
    } else {
        // --- Modes 2 (Glossy Wet Crimson Blood) & 3 (Spilled Northern Song Wine) (`em_U_xk7pBk`) ---
        // Channels from `wet_blood_decal.png`: R=pigment, G=wet meniscus, B=micro-ripple/dry rim, A=splatter mask.
        let b_tex = textureSampleGrad(blood_tex, decal_sampler, uv, uv_dx, uv_dy);
        let lobe_n = vnoise(centered * 3.8 + vec2<f32>(rec.yaw * 2.1, 4.7)) * 0.62
            + vnoise(centered * 8.4 - vec2<f32>(3.2, rec.yaw)) * 0.38;
        let organic_mask = 1.0 - smoothstep(0.46, 0.92, radial_r + (lobe_n - 0.5) * 0.34);
        let pool_mask = clamp(max(b_tex.a * 0.92, organic_mask * (0.35 + 0.65 * b_tex.a)), 0.0, 1.0);
        let alpha = smoothstep(0.16, 0.50, pool_mask) * clamp(rec.intensity, 0.0, 1.0);
        if alpha < 0.025 {
            discard;
        }

        // Bimodal wet liquid meniscus: mirror-smooth wet interior (roughness 0.025) + matte drying rim (0.58)
        let wet_core = clamp(mix(smoothstep(0.30, 0.72, pool_mask), b_tex.g, 0.60), 0.0, 1.0);
        let fresh_ripple_env = exp(-max(rec.age_sec, 0.0) * 0.45);
        let ripple_wave = (sin(radial_r * 28.0 - t_sec * 6.5) * exp(-radial_r * 2.2) * fresh_ripple_env
            + (b_tex.b - 0.5) * 0.35) * 0.065;
        let dir_xz = centered / max(radial_r, 0.02);
        let meniscus_slope = dir_xz * ((1.0 - wet_core) * 0.24 + ripple_wave);
        let world_n = normalize(N_base + T * meniscus_slope.x + B * meniscus_slope.y);
        pbr.N = world_n;

        // Deep arterial crimson blood (`kind == 2`) vs rich amber-mahogany Northern Song rice wine (`kind == 3`)
        let deep_liquid = select(
            vec3<f32>(0.115, 0.007, 0.009),
            vec3<f32>(0.165, 0.058, 0.014),
            rec.kind == 3u,
        );
        let rim_liquid = select(
            vec3<f32>(0.22, 0.016, 0.018),
            vec3<f32>(0.34, 0.14, 0.036),
            rec.kind == 3u,
        );
        let liquid_albedo = mix(rim_liquid, deep_liquid, wet_core) * (0.78 + 0.32 * b_tex.r);

        // Crisp grazing Fresnel sky + warm Song lantern sheen across the wet specular surface
        let ndotv = clamp(dot(world_n, pbr.V), 0.0, 1.0);
        let fresnel = pow(1.0 - ndotv, 4.2);
        let half_v = normalize(sun_dir + pbr.V);
        let sun_glint = pow(max(dot(world_n, half_v), 0.0), 140.0) * 1.15 * wet_core;
        let wet_glint = lake_return(
            (rec.glow_color.rgb * fresnel * 0.34 + vec3<f32>(1.0, 0.92, 0.80) * sun_glint * 0.48)
                * max(cfg.sun_and_wet.w, 0.6),
            0.35,
            1.15,
        );

        pbr.material.base_color = vec4<f32>(liquid_albedo, clamp(alpha * 0.92, 0.0, 0.94));
        pbr.material.perceptual_roughness = mix(0.58, 0.025, wet_core);
        pbr.material.metallic = 0.04;
        pbr.material.reflectance = vec3<f32>(mix(0.42, 0.96, wet_core));
        pbr.material.emissive = vec4<f32>(wet_glint * 0.38, 0.0);
    }

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
