// M62 / M64 / Wave U4 (`LWR-03`) Real-Time Macro Ground Aging + Deferred SSR-Ready Rain Puddles
// Adapted from `survival-lab-audit` Report 48 (Layer 3 & §5.1) + `living-worlds-research` (`LWR-03`):
//   * Always-on macro mineral staining (8–18 m FBM), road-dust/silt packed into mortar crevices,
//     damp olive-moss/lichen creep, and pedestrian-polished wear lanes (`roughness` contrast)
//   * Live weather bimodal patchy rain puddles (~28% Deferred SSR mirror `roughness -> 0.018`,
//     ~72% damp rough stone crowns) with concentric animated raindrop ripples (strictly guarded
//     out of `PREPASS_PIPELINE` so Deferred GBuffer / SSR stay 100% temporally rock-solid!).
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{FragmentOutput, VertexOutput},
    deferred::functions::deferred_output,
};
@else
import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct SongWetPavementParams {
    // x = wetness (0.0 dry .. 1.0 drenched monsoon), y = rain_rate (0..1 active drop ripples),
    // z = time_sec, w = night_glow (0..1 lantern-lit evening reflection boost)
    weather_params: vec4<f32>,
    // xyz = sky/lantern Fresnel reflection bounce tint (linear), w = puddle_scale (default 1.0)
    puddle_tint: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> wet_cfg: SongWetPavementParams;

// M85 Report 59 Cross-Vendor Deterministic Integer u32 PCG Hash (NVIDIA/AMD 99.98% parity!)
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
        q = mat2x2<f32>(1.64, -1.18, 1.18, 1.64) * q + vec2(13.7, 7.9);
        amp *= 0.5;
    }
    return sum / 0.875;
}

// Procedural multi-cell concentric raindrop ripples inside shallow rain puddles
fn rain_ripple_normal(xz: vec2<f32>, t: f32) -> vec2<f32> {
    let cell = floor(xz * 1.45);
    let local = fract(xz * 1.45) - vec2(0.5, 0.5);
    let seed = hash21(cell + vec2(3.1, 7.7));
    let phase = fract(t * (1.15 + seed * 0.55) + seed * 6.2831);
    let center = (vec2(hash21(cell + vec2(11.3, 2.7)), hash21(cell + vec2(5.9, 19.1))) - vec2(0.5)) * 0.48;
    let dvec = local - center;
    let dist = length(dvec);
    let ring_r = phase * 0.44;
    let wave = sin((dist - ring_r) * 44.0) * exp(-abs(dist - ring_r) * 14.0) * (1.0 - phase);
    let dir = dvec / max(dist, 0.005);
    return dir * wave * 0.14;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);

    let wetness = clamp(wet_cfg.weather_params.x, 0.0, 1.0);
    let p_scale = max(wet_cfg.puddle_tint.w, 0.25);

    let wp = in.world_position.xz;
    // STRICT WGSL UNIFORM CONTROL FLOW: compute screen-space footprint BEFORE any conditional branches!
    let wp_rate = max(length(dpdx(wp)), length(dpdy(wp)));
    let ripple_aa_fade = 1.0 - smoothstep(0.032, 0.11, wp_rate);
    let micro_aa_fade = 1.0 - smoothstep(0.010, 0.058, wp_rate);
    let up_facing = smoothstep(0.55, 0.92, pbr.world_normal.y);
    // Estimate micro-crown height in perceptual sRGB space (`base_color.rgb` is linear!) so only true
    // mortar crevices & plank grooves classify as recessed valleys instead of entire mid-dark flagstones.
    let lin_luma = max(dot(pbr.material.base_color.rgb, vec3(0.2126, 0.7152, 0.0722)), 0.0);
    let luma_srgb = pow(lin_luma, 1.0 / 2.2);
    let stone_valley = clamp(1.0 - smoothstep(0.18, 0.52, luma_srgb), 0.0, 1.0);

    // --- M64 Permanent World-Space Surface Aging & Lived-In Patina (active BOTH dry & wet!) ---
    let macro_patina = fbm3(wp * (0.095 * p_scale) + vec2(-6.3, 11.4));
    let silt_noise = fbm3(wp * (0.28 * p_scale) + vec2(17.1, -9.2));
    let moss_field = fbm3(wp * (0.21 * p_scale) + vec2(-21.5, -4.8));

    // Wave-19 (`W19-4`): Band-limited world-space stone/brick/packed-earth micro-grain relief
    // (breaks smooth silicone cobble/brick/dirt specular planes at native shader resolution).
    let mg_eps = 0.045;
    let mg_a0 = vnoise(wp * 7.8 + vec2(3.7, -11.2));
    let mg_b0 = vnoise(wp * 17.5 + vec2(-14.6, 8.9));
    let mg_h0 = mg_a0 * 0.58 + mg_b0 * 0.42;
    let mg_hx = vnoise((wp + vec2(mg_eps, 0.0)) * 7.8 + vec2(3.7, -11.2)) * 0.58
        + vnoise((wp + vec2(mg_eps, 0.0)) * 17.5 + vec2(-14.6, 8.9)) * 0.42;
    let mg_hz = vnoise((wp + vec2(0.0, mg_eps)) * 7.8 + vec2(3.7, -11.2)) * 0.58
        + vnoise((wp + vec2(0.0, mg_eps)) * 17.5 + vec2(-14.6, 8.9)) * 0.42;
    let mg_grad = vec2<f32>(mg_h0 - mg_hx, mg_h0 - mg_hz);
    pbr.N = normalize(
        pbr.N + vec3<f32>(mg_grad.x, 0.0, mg_grad.y) * (0.38 * micro_aa_fade * up_facing),
    );
    let micro_rough = (mg_h0 - 0.5) * 0.11 * micro_aa_fade;

    // 1. Multi-meter tonal aging & foot-traffic wear breakup (calm architectural rest over stone faces)
    var aged_rgb = pbr.material.base_color.rgb
        * mix(0.86, 1.06, macro_patina)
        * (1.0 + (mg_h0 - 0.5) * 0.09 * micro_aa_fade);
    // 2. Road dust / clay silt concentrated inside recessed stone mortar joints & plank seams
    let grime_mask = clamp(smoothstep(0.42, 0.80, silt_noise) * (0.14 + 0.86 * stone_valley), 0.0, 0.65) * up_facing;
    let silt_rgb = mix(vec3(0.115, 0.102, 0.084), vec3(0.165, 0.145, 0.112), macro_patina);
    aged_rgb = mix(aged_rgb, aged_rgb * 0.60 + silt_rgb * 0.40, grime_mask * 0.56);
    // 3. Organic crevice olive-moss & damp lichen tufts (anchored inside mortar joints)
    let moss_mask = smoothstep(0.58, 0.84, moss_field) * (0.10 + 0.90 * stone_valley) * up_facing;
    let moss_rgb = vec3(0.068, 0.118, 0.052);
    aged_rgb = mix(aged_rgb, moss_rgb, moss_mask * 0.54);
    pbr.material.base_color = vec4(aged_rgb, pbr.material.base_color.a);

    // 4. Anti-rubber dry roughness floor (`>= 0.85` on dry stone/brick/dirt) + rain-only wear polish.
    // Eliminates `#1120`/`#1162` sunlit dry brick alley `f90` grazing glare while keeping rain puddles crisp.
    let wet_ramp = smoothstep(0.01, 0.18, wetness);
    let dry_floor = mix(0.85, 0.24, wet_ramp);
    let wear_polish = smoothstep(0.56, 0.84, macro_patina) * (1.0 - stone_valley);
    let wet_wear_polish = wear_polish * 0.10 * smoothstep(0.04, 0.30, wetness);
    let base_rough = max(pbr.material.perceptual_roughness, dry_floor);
    pbr.material.perceptual_roughness = clamp(
        base_rough + grime_mask * 0.14 + moss_mask * 0.16 + micro_rough - wet_wear_polish,
        dry_floor,
        0.96,
    );
    // Restrain dry porous masonry/dirt dielectric Fresnel F0 (`<= 0.14`, cutting Bevy 0.20 grazing
    // `f90` from `0.62 -> 0.15` — 4x sunlit brick glare reduction; rain puddles release via `wet_ramp`!).
    let dry_refl_cap = mix(0.14, 1.0, wet_ramp);
    pbr.material.reflectance = min(pbr.material.reflectance, vec3<f32>(dry_refl_cap));

    // --- M62 / Wave U4 (`LWR-03`) Deferred SSR-Ready Bimodal Rain Puddles (`0.018` roughness) ---
    if wetness > 0.01 {
        let macro_basin = fbm3(wp * (0.14 * p_scale) + vec2(4.2, -3.1));
        let micro_basin = vnoise(wp * (0.62 * p_scale) + vec2(-9.4, 5.8));
        let puddle_field = macro_basin * 0.64 + micro_basin * 0.16 + stone_valley * 0.28 + (wetness - 0.55) * 0.34;

        // Report 48 / LWR-03 bimodal puddle mask: ~32% Deferred SSR mirror puddles (`0.018`), ~68% damp stone crowns
        let puddle = smoothstep(0.52, 0.68, puddle_field) * smoothstep(0.16, 0.52, wetness) * up_facing;
        let damp = wetness * up_facing;

        // 1. Porous darkening: damp basalt darkens 0.72x, submerged puddle absorbs water down to 0.42x
        let damp_darken = mix(1.0, 0.72, damp * 0.88);
        let puddle_darken = mix(damp_darken, 0.42, puddle);
        pbr.material.base_color = vec4(pbr.material.base_color.rgb * puddle_darken, pbr.material.base_color.a);

        // 2. Bimodal roughness: damp stone stays tactile (0.26..0.60), puddles snap to crisp SSR mirror (`0.018`)
        let base_r = pbr.material.perceptual_roughness;
        let damp_r = mix(base_r, clamp(base_r * 0.54, 0.26, 0.60), damp);
        pbr.material.perceptual_roughness = mix(damp_r, 0.018, puddle);

        // 3. Water meniscus specular reflectance + flattened normal (guard animated ripples & time out of `PREPASS_PIPELINE`!)
        pbr.material.reflectance = mix(pbr.material.reflectance, vec3<f32>(0.98), puddle);
@if(!PREPASS_PIPELINE) {
        let rain_rate = clamp(wet_cfg.weather_params.y, 0.0, 1.0);
        let t_sec = wet_cfg.weather_params.z;
        let night_glow = clamp(wet_cfg.weather_params.w, 0.0, 1.0);
        // Band-limit animated raindrop rings by `ripple_aa_fade` so distant wet puddles NEVER alias under moving pans!
        let ripple = rain_ripple_normal(wp, t_sec) * rain_rate * puddle * ripple_aa_fade;
        let meniscus_n = normalize(vec3<f32>(ripple.x, 1.0, ripple.y));
        pbr.N = normalize(mix(pbr.N, meniscus_n, puddle * 0.94));

        // 4. Grazing sky / warm Song lantern Fresnel mirror sheen inside wet basalt puddles
        let ndotv = clamp(dot(pbr.N, normalize(pbr.V)), 0.0, 1.0);
        let fresnel = 0.04 + 0.96 * pow(max(1.0 - ndotv, 1e-4), 4.0);
        let sky_bounce = mix(vec3<f32>(0.16, 0.22, 0.28), wet_cfg.puddle_tint.rgb, 0.65);
        let glint_rgb = sky_bounce * (0.36 + night_glow * 0.92);
        pbr.material.emissive += vec4(glint_rgb * fresnel * puddle * 0.42, 0.0);
} @else {
        // Deferred GBuffer / Prepass writes temporally rock-solid mirror meniscus normal (`0.018` SSR ready, zero time flicker)
        pbr.N = normalize(mix(pbr.N, vec3<f32>(0.0, 1.0, 0.0), puddle * 0.94));
}
    }

@if(PREPASS_PIPELINE) {
    return deferred_output(in, pbr);
} @else {
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
}
