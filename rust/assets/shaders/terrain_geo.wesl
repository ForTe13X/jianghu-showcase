// M37 Upgraded Photorealistic Geology Terrain Shader — adapted from `bevy-survival-lab/assets/shaders/natural_soil.wesl`
// Combines Heitz-Neyret Simplex Hex-Tiling (zero visible grid periodicity at any altitude),
// height-weighted multi-layer splat blending, zoom-faded Parallax Occlusion Mapping (POM),
// world-space triplanar 3D dipping lithological strata (granite / canyon limestone / redrock Yardang),
// Aeolian desert ripples, capillary wet shorelines, and slope-gated alpine snowline + sastrugi grain.
import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct GeoTerrainParams {
    // x = river_water_y, y = oasis_water_y, z = macro_scale, w = strata_strength
    hydrology: vec4<f32>,
    // xy = prevailing desert wind dir (xz normalized), z = ripple_strength, w = snow_sparkle
    aeolian: vec4<f32>,
    // M62 dynamic weather wetness: x = wetness (0..1), y = rain_rate, z = time_sec, w = night_glow
    weather: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> geo: GeoTerrainParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var rock_diff: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var geo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var rock_norm: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var sand_diff: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var sand_norm: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var forest_diff: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var forest_norm: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var grass_diff: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var grass_norm: texture_2d<f32>;

struct HexCell {
    v1: vec2<f32>,
    v2: vec2<f32>,
    v3: vec2<f32>,
    w: vec3<f32>,
};

struct HexSample {
    albedo: vec3<f32>,
    height: f32,
    normal_xy: vec2<f32>,
};

// M85 Report 59 Cross-Vendor Deterministic Integer u32 PCG Hash (NVIDIA RTX 4090 / AMD 8060S parity!)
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

fn hash22(p: vec2<f32>) -> vec2<f32> {
    let ix = bitcast<u32>(i32(floor(p.x)));
    let iy = bitcast<u32>(i32(floor(p.y)));
    let h1 = pcg_u32(ix ^ pcg_u32(iy + 0x9e3779b9u));
    let h2 = pcg_u32(h1 ^ 0x85ebca6bu);
    return vec2<f32>(
        f32(h1 & 0x00FFFFFFu) * (1.0 / 16777216.0),
        f32(h2 & 0x00FFFFFFu) * (1.0 / 16777216.0),
    );
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i), hash21(i + vec2(1.0, 0.0)), u.x),
        mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x),
        u.y,
    );
}

fn fbm3(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var q = p;
    for (var i = 0; i < 3; i = i + 1) {
        sum += vnoise(q) * amp;
        q = mat2x2<f32>(1.62, -1.22, 1.22, 1.62) * q + vec2(17.3, 9.1);
        amp *= 0.5;
    }
    return sum / 0.875;
}

// Heitz-Neyret simplex hex-tiling: 3 equilateral triangle vertices & sharpened barycentric weights.
fn hex_grid(uv: vec2<f32>) -> HexCell {
    let p = uv * 3.4641016;
    let skew = vec2(p.x - 0.57735027 * p.y, 1.15470054 * p.y);
    let i = floor(skew);
    let f = fract(skew);
    let upper = step(f.x, f.y);
    let v1 = i;
    let v2 = i + vec2(1.0 - upper, upper);
    let v3 = i + vec2(1.0, 1.0);
    let w1 = 1.0 - max(f.x, f.y);
    let w2 = abs(f.x - f.y);
    let w3 = min(f.x, f.y);
    var weights = vec3(w1, w2, w3);
    weights = pow(max(weights, vec3(0.0)), vec3(3.0));
    weights /= max(weights.x + weights.y + weights.z, 1e-6);
    return HexCell(v1, v2, v3, weights);
}

// Simplex hex-tiled photogrammetry lookup + crisp high-frequency micro-grain modulation.
fn sample_hex_layer(
    diff_tex: texture_2d<f32>,
    norm_tex: texture_2d<f32>,
    uv: vec2<f32>,
    du: vec2<f32>,
    dv: vec2<f32>,
    hex: HexCell,
) -> HexSample {
    let uv1 = uv + hash22(hex.v1);
    let uv2 = uv + hash22(hex.v2);
    let uv3 = uv + hash22(hex.v3);

    let c1 = textureSampleGrad(diff_tex, geo_sampler, uv1, du, dv).rgb;
    let c2 = textureSampleGrad(diff_tex, geo_sampler, uv2, du, dv).rgb;
    let c3 = textureSampleGrad(diff_tex, geo_sampler, uv3, du, dv).rgb;

    let n1 = textureSampleGrad(norm_tex, geo_sampler, uv1, du, dv).rg * 2.0 - 1.0;
    let n2 = textureSampleGrad(norm_tex, geo_sampler, uv2, du, dv).rg * 2.0 - 1.0;
    let n3 = textureSampleGrad(norm_tex, geo_sampler, uv3, du, dv).rg * 2.0 - 1.0;

    // Fine pebble/fiber micro-detail octave using explicit scaled gradients
    let uv_hi = uv * 2.55 + vec2(-7.1, 3.9);
    let c_hi = textureSampleGrad(diff_tex, geo_sampler, uv_hi, du * 2.55, dv * 2.55).rgb;
    let n_hi = textureSampleGrad(norm_tex, geo_sampler, uv_hi, du * 2.55, dv * 2.55).rg * 2.0 - 1.0;
    let hi_luma = dot(c_hi, vec3(0.299, 0.587, 0.114));

    let w = hex.w;
    let base_rgb = c1 * w.x + c2 * w.y + c3 * w.z;
    let base_luma = dot(base_rgb, vec3(0.299, 0.587, 0.114));
    let final_rgb = base_rgb * (0.78 + 0.48 * hi_luma);
    let final_n = (n1 * w.x + n2 * w.y + n3 * w.z) + n_hi * 0.34;
    let h = clamp(base_luma * 0.65 + hi_luma * 0.35, 0.0, 1.0);
    return HexSample(final_rgb, h, final_n);
}

// Close-range Parallax Occlusion Mapping (POM) using photogrammetry luma height proxy.
fn parallax_offset_uv(
    diff_tex: texture_2d<f32>,
    uv: vec2<f32>,
    du: vec2<f32>,
    dv: vec2<f32>,
    view_xz: vec2<f32>,
    view_y: f32,
    depth_scale: f32,
) -> vec2<f32> {
    let steps = 5;
    let layer_step = 1.0 / f32(steps);
    let dir = (view_xz / max(view_y, 0.32)) * depth_scale;
    let delta_uv = dir * layer_step;

    var cur_uv = uv;
    var cur_depth = 0.0;
    var h_sample = 1.0 - dot(textureSampleGrad(diff_tex, geo_sampler, cur_uv, du, dv).rgb, vec3(0.3, 0.59, 0.11));

    for (var i = 0; i < steps; i = i + 1) {
        if cur_depth >= h_sample {
            break;
        }
        cur_uv -= delta_uv;
        cur_depth += layer_step;
        h_sample = 1.0 - dot(textureSampleGrad(diff_tex, geo_sampler, cur_uv, du, dv).rgb, vec3(0.3, 0.59, 0.11));
    }

    let prev_uv = cur_uv + delta_uv;
    let after_depth = h_sample - cur_depth;
    let prev_h = 1.0 - dot(textureSampleGrad(diff_tex, geo_sampler, prev_uv, du, dv).rgb, vec3(0.3, 0.59, 0.11));
    let before_depth = prev_h - (cur_depth - layer_step);
    let denom = after_depth - before_depth;
    let weight = select(0.5, clamp(after_depth / denom, 0.0, 1.0), abs(denom) > 1e-5);
    return mix(cur_uv, prev_uv, weight);
}

// World-space triplanar stratified cliff rock (zero UV stretch on vertical cliffs & Yardangs!).
fn sample_triplanar_rock(wp: vec3<f32>, wn: vec3<f32>, freq: f32) -> vec3<f32> {
    let bw_raw = pow(abs(wn), vec3(4.0));
    let bw = bw_raw / max(bw_raw.x + bw_raw.y + bw_raw.z, 1e-4);
    let cx = textureSample(rock_diff, geo_sampler, wp.zy * freq).rgb;
    let cy = textureSample(rock_diff, geo_sampler, wp.xz * freq).rgb;
    let cz = textureSample(rock_diff, geo_sampler, wp.xy * freq).rgb;
    let fx = textureSample(rock_diff, geo_sampler, wp.zy * (freq * 2.5)).rgb;
    let fz = textureSample(rock_diff, geo_sampler, wp.xy * (freq * 2.5)).rgb;
    let fine = dot(fx * bw.x + cy * bw.y + fz * bw.z, vec3(0.3, 0.59, 0.11));
    return (cx * bw.x + cy * bw.y + cz * bw.z) * (0.74 + 0.52 * fine);
}

fn sample_triplanar_rock_n(wp: vec3<f32>, wn: vec3<f32>, freq: f32) -> vec3<f32> {
    let bw_raw = pow(abs(wn), vec3(4.0));
    let bw = bw_raw / max(bw_raw.x + bw_raw.y + bw_raw.z, 1e-4);
    let nx_rg = textureSample(rock_norm, geo_sampler, wp.zy * freq).rg * 2.0 - 1.0;
    let ny_rg = textureSample(rock_norm, geo_sampler, wp.xz * freq).rg * 2.0 - 1.0;
    let nz_rg = textureSample(rock_norm, geo_sampler, wp.xy * freq).rg * 2.0 - 1.0;
    let wx = vec3(0.0, nx_rg.y, nx_rg.x) * sign(wn.x);
    // OpenGL nor_gl +Y points along -V (-Z on world XZ plane), matching song_water.wesl!
    let wy = vec3(ny_rg.x, 0.0, -ny_rg.y) * sign(wn.y);
    let wz = vec3(nz_rg.x, nz_rg.y, 0.0) * sign(wn.z);
    return wx * bw.x + wy * bw.y + wz * bw.z;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    // Vertex ATTRIBUTE_COLOR carries geological splat weights: [aridity, wetness, snow, rock]
    let splat = pbr.material.base_color;
    let aridity = clamp(splat.r, 0.0, 1.0);
    let wetness = clamp(splat.g, 0.0, 1.0);
    let snow_w = clamp(splat.b, 0.0, 1.0);
    let rock_w = clamp(splat.a, 0.0, 1.0);

    let wp = in.world_position.xyz;
    let geom_n = normalize(pbr.world_normal);
    let slope = clamp(1.0 - geom_n.y, 0.0, 1.0);

    // Precompute screen-space UV gradients in uniform control flow for hex-tiling + POM
    let lod_bias = exp2(view.mip_bias);
    var base_uv = wp.xz * 0.42;
    let du = dpdx(base_uv) * lod_bias;
    let dv = dpdy(base_uv) * lod_bias;

    // Distance-faded Parallax Occlusion Mapping (active inside ~36 m for crisp close-up/ArchViz relief)
    let cam_dist = length(view.world_position - wp);
    let pom_fade = smoothstep(38.0, 14.0, cam_dist) * smoothstep(0.35, 0.72, geom_n.y);
    if pom_fade > 0.02 {
        let pom_depth = 0.028 * pom_fade;
        if aridity >= 0.48 {
            base_uv = parallax_offset_uv(sand_diff, base_uv, du, dv, pbr.V.xz, pbr.V.y, pom_depth);
        } else if rock_w >= 0.48 {
            base_uv = parallax_offset_uv(rock_diff, base_uv, du, dv, pbr.V.xz, pbr.V.y, pom_depth);
        } else {
            base_uv = parallax_offset_uv(forest_diff, base_uv, du, dv, pbr.V.xz, pbr.V.y, pom_depth);
        }
    }

    // Multi-scale organic world noise for macro breakup & boundary feathering
    let macro_n = fbm3(wp.xz * geo.hydrology.z);
    let detail_n = fbm3(wp.xz * 0.34 + vec2(31.4, -19.7));
    let micro_n = vnoise(wp.xz * 2.8);
    let pebble_n = vnoise(wp.xz * 6.4);

    // 1. Heitz-Neyret Simplex Hex-Tiled photogrammetry layers (zero repeating grid lines!)
    let hex = hex_grid(base_uv);
    let grass_s = sample_hex_layer(grass_diff, grass_norm, base_uv * 0.92, du * 0.92, dv * 0.92, hex);
    let forest_s = sample_hex_layer(forest_diff, forest_norm, base_uv * 1.04, du * 1.04, dv * 1.04, hex);
    let sand_s = sample_hex_layer(sand_diff, sand_norm, base_uv * 1.12, du * 1.12, dv * 1.12, hex);

    let grass_rgb = grass_s.albedo * vec3(0.68, 0.73, 0.56);
    let forest_rgb = forest_s.albedo * vec3(0.65, 0.59, 0.49);
    let dune_tint = mix(vec3(0.76, 0.58, 0.37), vec3(0.90, 0.74, 0.50), macro_n * 0.55 + detail_n * 0.45);
    let sand_rgb = sand_s.albedo * dune_tint * (1.16 + 0.22 * pebble_n);

    // 2. Height-weighted terrestrial splat blending (grass <-> woodland duff <-> desert sand)
    let veg_w = smoothstep(0.20, 0.74, macro_n * 0.55 + clamp((wp.y - 2.4) * 0.11, 0.0, 1.0) * 0.45);
    let sand_w = smoothstep(0.18, 0.72, aridity + (detail_n - 0.5) * 0.24);
    let raw_g = (1.0 - veg_w) * (1.0 - sand_w);
    let raw_f = veg_w * (1.0 - sand_w);
    let raw_s = sand_w;

    let splat_contrast = 0.24;
    let h_scores = vec3(
        select(-10.0, raw_g + grass_s.height * splat_contrast, raw_g > 0.001),
        select(-10.0, raw_f + forest_s.height * splat_contrast, raw_f > 0.001),
        select(-10.0, raw_s + sand_s.height * splat_contrast, raw_s > 0.001),
    );
    let h_max = max(max(h_scores.x, h_scores.y), h_scores.z);
    var hw = max(h_scores - vec3(h_max - splat_contrast), vec3(0.0));
    hw /= max(hw.x + hw.y + hw.z, 1e-5);

    var col = grass_rgb * hw.x + forest_rgb * hw.y + sand_rgb * hw.z;
    let macro_tint = mix(vec3(0.90, 0.94, 0.87), vec3(1.12, 1.08, 0.95), macro_n);
    col *= macro_tint * (0.84 + 0.30 * detail_n);

    // 3. Triplanar 3D dipping geological rock strata (lowland grey -> canyon limestone -> terracotta Yardang -> alpine granite)
    let rock_raw = sample_triplanar_rock(wp, geom_n, 0.46);
    let dip_coord = wp.y * 0.44 + wp.x * 0.022 - wp.z * 0.011 + macro_n * 2.2 + detail_n * 0.85;
    let strata_fine = 0.5 + 0.5 * sin(dip_coord * 6.28318);
    let strata_bold = 0.5 + 0.5 * sin(dip_coord * 1.95 + 0.9);
    let crevice = smoothstep(-0.95, -0.42, sin(dip_coord * 11.4 + detail_n * 2.2));
    let strata_mul = (0.76 + 0.28 * strata_fine * (0.65 + 0.35 * strata_bold)) * (0.68 + 0.32 * crevice);

    let canyon_limestone = mix(vec3(0.56, 0.51, 0.43), vec3(0.72, 0.66, 0.55), strata_bold);
    let yardang_sandstone = mix(vec3(0.60, 0.25, 0.15), vec3(0.86, 0.50, 0.29), strata_fine);
    let alpine_granite = mix(vec3(0.32, 0.35, 0.38), vec3(0.60, 0.61, 0.63), strata_bold);
    let alpine_rock_t = smoothstep(8.5, 15.5, wp.y);
    var lith_tint = mix(canyon_limestone, yardang_sandstone, smoothstep(0.24, 0.72, aridity));
    lith_tint = mix(lith_tint, alpine_granite, alpine_rock_t);
    let rock_rgb = rock_raw * lith_tint * strata_mul;

    // Riparian wet cobbles & mossy oasis shoreline
    let cobble_rgb = rock_raw * mix(vec3(0.42, 0.40, 0.36), vec3(0.62, 0.56, 0.46), pebble_n);
    let bank_rgb = mix(cobble_rgb, grass_rgb * vec3(0.70, 0.90, 0.62), smoothstep(0.36, 0.76, detail_n));
    let wet_mask = smoothstep(0.16, 0.72, wetness);
    col = mix(col, bank_rgb, wet_mask * 0.86);

    // Steep rock cliff & scree exposure (triplanar — zero stretched UVs!)
    let slope_rock = smoothstep(0.09, 0.29, slope + (detail_n - 0.5) * 0.09);
    let rock_mask = clamp(max(rock_w, slope_rock), 0.0, 1.0);
    col = mix(col, rock_rgb, rock_mask);

    // Capillary wet-shoreline darkening right beside incised river & crescent oasis water tables
    let near_river = 1.0 - smoothstep(0.0, 0.96, abs(wp.y - geo.hydrology.x));
    let near_oasis = 1.0 - smoothstep(0.0, 0.82, abs(wp.y - geo.hydrology.y));
    let damp_shore = clamp(wet_mask * max(near_river, near_oasis), 0.0, 1.0);
    col *= mix(1.0, 0.46, damp_shore);

    // 4. Aspect- and slope-gated alpine snow with wind-sculpted sastrugi grain
    let snow_ledge = smoothstep(0.58, 0.86, geom_n.y + (detail_n - 0.45) * 0.28);
    let snow_mask = clamp(smoothstep(0.20, 0.64, snow_w + (macro_n - 0.5) * 0.26) * snow_ledge, 0.0, 1.0);
    let sastrugi = sin(dot(wp.xz, vec2(0.72, 0.69)) * 4.5 + detail_n * 4.0) * 0.5 + 0.5;
    let snow_rgb = mix(vec3(0.70, 0.76, 0.84), vec3(0.93, 0.95, 0.97), 0.42 + 0.36 * sastrugi + 0.22 * micro_n);
    col = mix(col, snow_rgb, snow_mask);

    // 5. Crisp hex-tiled photogrammetry normals + Aeolian sand ripples + 3D strata rock normals
    let surf_n2 = grass_s.normal_xy * hw.x + forest_s.normal_xy * hw.y + sand_s.normal_xy * hw.z;
    let wind_dir = normalize(geo.aeolian.xy);
    let ripple_phase = dot(wp.xz, wind_dir) * 13.5 + macro_n * 6.5 + detail_n * 2.8;
    let ripple_d = cos(ripple_phase) * geo.aeolian.z * 0.62 * hw.z * (1.0 - rock_mask) * (1.0 - wet_mask);
    // Convert OpenGL nor_gl tangent (x, +Y = -Z) to world XZ before adding world-space Aeolian ripples
    let surf_xz = vec2(surf_n2.x, -surf_n2.y) + wind_dir * ripple_d;

    let rock_n3 = sample_triplanar_rock_n(wp, geom_n, 0.46) * (1.12 + 0.38 * geo.hydrology.w);
    let strata_ny = cos(dip_coord * 6.28318) * 0.28 * rock_mask;
    let planar_perturb = vec3(surf_xz.x, 0.0, surf_xz.y) * 0.88;
    let combined_perturb = mix(planar_perturb, rock_n3 + vec3(0.0, strata_ny, 0.0), rock_mask);
    let snow_perturb = vec3(surf_xz.x * 0.36 + (sastrugi - 0.5) * 0.24, 0.0, surf_xz.y * 0.36);
    pbr.N = normalize(geom_n + mix(combined_perturb, snow_perturb, snow_mask));

    // 6. Physically grounded PBR roughness & reflectance + M62 Report-48 bimodal rain puddles
    var rough = 0.86 * hw.x + 0.93 * hw.y + (0.78 - 0.08 * pebble_n) * hw.z;
    rough = mix(rough, 0.82 - 0.14 * strata_fine, rock_mask);
    rough = mix(rough, 0.16, damp_shore);
    rough = mix(rough, 0.44 - 0.12 * micro_n * geo.aeolian.w, snow_mask);

    var refl = mix(0.32, 0.60, max(damp_shore, snow_mask * 0.55));
    let w_wet = clamp(geo.weather.x, 0.0, 1.0);
    if w_wet > 0.01 {
        let flat_ground = smoothstep(0.72, 0.94, geom_n.y) * (1.0 - snow_mask);
        let p_noise = fbm3(wp.xz * 0.13 + vec2(3.7, -6.1)) * 0.68 + detail_n * 0.32;
        let p_mask = smoothstep(0.56, 0.74, p_noise + (w_wet - 0.55) * 0.32)
            * smoothstep(0.20, 0.60, w_wet)
            * flat_ground;
        col *= mix(mix(1.0, 0.78, w_wet * flat_ground), 0.44, p_mask);
        rough = mix(mix(rough, rough * 0.64, w_wet * flat_ground), 0.028, p_mask);
        refl = mix(refl, 0.94, p_mask);
        pbr.N = normalize(mix(pbr.N, vec3<f32>(0.0, 1.0, 0.0), p_mask * 0.92));
    }

    pbr.material.base_color = vec4(col, 1.0);
    pbr.material.perceptual_roughness = clamp(rough, 0.025, 0.96);
    pbr.material.metallic = 0.0;
    pbr.material.reflectance = vec3<f32>(refl);

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
