// M64 + M85 + M87 Real-Time World-Space Architectural Facade, Pillar, Roof & Cliff Weathering Shader
// Eliminates "too clean / immaculate / tiled / clay" facades & masonry across the Northern Song world:
//   1. Rising capillary plinth dampness, ground-seam moss/silt splash & M87 0.85 m contact-shadow plinth AO
//   2. Vertical rainwater runoff & eave smoke/incense soot streaks (anisotropic Y-stretched u32 PCG FBM)
//   3. Multi-meter macro mineral efflorescence, limewash aging & M87 2K-grade dual-scale micro-grain breakup
//   4. Upward-facing roof/ledge/step ochre dust, lichen & rainwater moss accumulation
//   5. Live weather rain darkening & wet vertical water-film sheen coupled to `SimWorld.weather`
//   6. M87 `AFTERLIGHT` 6-lobe hemisphere indirect bounce lift for shadowed eaves & Song interiors
import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct SongWeatheredFacadeParams {
    // x = wetness (0..1 live weather), y = grime_strength (0..1),
    // z = moss_strength (0..1), w = soot_drip_strength (0..1)
    weather_params: vec4<f32>,
    // x = macro_scale (default 1.0), y = patina_warmth (0..1),
    // z = plinth_height_m (default 1.45), w = roof_moss_boost (0..1)
    aging_params: vec4<f32>,
    // M87: xyz = live AFTERLIGHT 6-lobe indirect bounce tint (linear), w = 2K micro-grain & contact AO strength
    gi_bounce_params: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> facade_cfg: SongWeatheredFacadeParams;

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
        q = mat2x2<f32>(1.62, -1.21, 1.21, 1.62) * q + vec2(11.3, 17.9);
        amp *= 0.5;
    }
    return sum / 0.875;
}

// UV1 on the pitched roof only. X measures distance across the courses in
// metres. Y runs up the roof and down the end tiles. Keep the broad scan
// underneath and let the rolled relief drop out below three pixels per tile.
fn clay_rolls(p: vec3<f32>, n: vec3<f32>, normal_map: vec3<f32>, runs: vec2<f32>) -> vec4<f32> {
    let tile = runs / vec2(0.278, 0.244);
    let visible = vec2(1.0) - smoothstep(vec2(0.135), vec2(0.37), fwidth(tile));
    let across = cross(dpdy(p), n) * dpdx(runs.x) + cross(n, dpdx(p)) * dpdy(runs.x);
    let orientation = sign(dot(dpdx(p), cross(dpdy(p), n)));
    let direction = orientation * across * inverseSqrt(max(1e-16, dot(across, across)));
    let lane = fract(tile.x + 0.5) - 0.5;
    let crest = 1.0 - smoothstep(0.04, 0.32, abs(lane));
    let joint = 1.0 - smoothstep(0.0, 0.19, abs(fract(tile.y + 0.5) - 0.5));
    let roof = smoothstep(0.25, 0.60, n.y) * step(0.0, runs.y);
    let rim = 1.0 - smoothstep(-0.04, 0.0, runs.y);
    let edge = 1.0 - smoothstep(0.24, 0.46, abs(lane));
    let pitch = lane * (1.0 - smoothstep(0.16, 0.34, abs(lane)));
    let side = normalize(normal_map + direction * (pitch * 2.05 * visible.x * roof));
    let glow = ((crest - 0.34) * visible.x * 0.30 - (joint - 0.18) * visible.y * 0.19) * roof;
    let ends = (edge - 0.68) * visible.x * 0.54 * rim;
    // The cap and matching underside have no tile coordinates.
    let enabled = step(1e-16, dot(across, across));
    return vec4(side, 1.0 + enabled * (glow + ends));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);

    let wetness = clamp(facade_cfg.weather_params.x, 0.0, 1.0);
    let grime_str = clamp(facade_cfg.weather_params.y, 0.0, 1.5);
    let moss_str = clamp(facade_cfg.weather_params.z, 0.0, 1.5);
    let drip_str = clamp(facade_cfg.weather_params.w, 0.0, 1.5);

    let mscale = max(facade_cfg.aging_params.x, 0.25);
    let warmth = clamp(facade_cfg.aging_params.y, 0.0, 1.0);
    let plinth_h = max(facade_cfg.aging_params.z, 0.35);
    let roof_boost = clamp(facade_cfg.aging_params.w, 0.0, 1.5);

    let gi_tint = max(facade_cfg.gi_bounce_params.xyz, vec3<f32>(0.0));
    let grain_str = clamp(facade_cfg.gi_bounce_params.w, 0.0, 1.25);

    let wp = in.world_position.xyz;
    let wn = normalize(pbr.world_normal);
    let up_mask = smoothstep(0.42, 0.86, wn.y);
    let side_mask = 1.0 - smoothstep(0.55, 0.90, abs(wn.y));
    let under_eave = 1.0 - smoothstep(-0.75, -0.15, wn.y);

    // Tri-planar-free world-space horizontal coordinate combining X & Z seamlessly across corners
    let h_coord = wp.x * 0.78 + wp.z * 0.62;
    let h_ortho = wp.x * -0.62 + wp.z * 0.78;

    // 1. Multi-meter macro mineral aging & patina blotches + M87 2K-grade dual-scale micro-grain
    let macro_age = fbm3(vec2(h_coord, wp.y * 0.85 + h_ortho * 0.35) * (0.13 * mscale) + vec2(3.7, -8.2));
    let fine_age = fbm3(vec2(h_coord * 0.85 + h_ortho * 0.45, wp.y * 1.1) * (0.52 * mscale) + vec2(-14.1, 6.4));
    let age_val = macro_age * 0.68 + fine_age * 0.32;

    // M87 Zero-Bloat 2K Anti-Clay Micro-Grain (4.2 m^-1 carved stone/brick pores + 10.5 m^-1 mineral tooth)
    let micro_a = vnoise(vec2(h_coord * 4.2 + h_ortho * 1.9, wp.y * 4.6) * mscale + vec2(23.1, -9.4));
    let micro_b = vnoise(vec2(h_ortho * 10.5 - h_coord * 3.1, wp.y * 11.2) * mscale + vec2(-7.3, 19.8));
    let micro_grain = (micro_a * 0.58 + micro_b * 0.42 - 0.5) * grain_str;

    // Subtle warm-ochre damp staining vs pale mineral lime-chalking (efflorescence)
    let age_darken = mix(0.76, 1.07, age_val) * (1.0 + micro_grain * 0.14);
    let ochre_stain = smoothstep(0.46, 0.78, 1.0 - macro_age) * grime_str;
    let chalk_efflor = smoothstep(0.66, 0.90, fine_age) * 0.14 * grime_str;

    // 2. Vertical rainwater runoff & eave smoke/incense soot streaks (anisotropic Y-stretched!)
    let streak_a = fbm3(vec2(h_coord * (1.35 * mscale), wp.y * 0.16) + vec2(9.2, 1.4));
    let streak_b = vnoise(vec2(h_ortho * (2.60 * mscale), wp.y * 0.22) + vec2(-4.8, 12.7));
    let drip_mask = smoothstep(0.52, 0.82, streak_a * 0.72 + streak_b * 0.28) * side_mask * drip_str;

    // Periodic architectural storey soot band near ceiling/eaves (every ~3.45 m height)
    let storey_frac = fract(max(wp.y, 0.0) / 3.45);
    let eave_soot = (smoothstep(0.68, 0.98, storey_frac) * side_mask + under_eave) * (0.45 + 0.55 * fine_age) * drip_str;

    // 3. Rising capillary ground-seam damp, moss splash & M87 0.85 m contact-shadow plinth grounding!
    let ground_local_y = fract(max(wp.y + 0.05, 0.0) / 12.0) * 12.0;
    let low_band = (1.0 - smoothstep(0.0, plinth_h, max(wp.y, 0.0)))
        + (1.0 - smoothstep(0.0, plinth_h * 0.75, ground_local_y)) * 0.45;
    let plinth_damp = clamp(low_band, 0.0, 1.0) * (0.55 + 0.45 * fine_age) * grime_str;

    // Contact-shadow seam AO grounding walls/columns solidly into ground & upper floor slabs
    let storey_base_h = storey_frac * 3.45;
    let contact_ao = mix(
        1.0,
        mix(0.79, 1.0, smoothstep(0.0, 0.85, min(max(wp.y, 0.0), storey_base_h))),
        side_mask * clamp(grain_str * 0.82, 0.0, 0.90),
    );

    // Organic olive moss & alpine lichen creeping along damp bases, crevices, and upward-facing ledges/roofs
    let moss_noise = fbm3(vec2(wp.x, wp.z) * (0.42 * mscale) + vec2(wp.y * 0.35, -5.5));
    let base_moss = smoothstep(0.46, 0.76, moss_noise) * clamp(low_band, 0.0, 1.0) * moss_str;
    let ledge_moss = smoothstep(0.54, 0.82, moss_noise) * up_mask * (moss_str * (0.55 + 0.55 * roof_boost));
    let moss_mask = clamp(base_moss * 0.78 + ledge_moss * 0.65, 0.0, 0.72);

    // 4. Composite weathered albedo (grounded Northern Song mineral dirt, soot, lime & moss palette)
    let base_rgb = pbr.material.base_color.rgb;
    let luma = dot(base_rgb, vec3(0.299, 0.587, 0.114));
    let crevice = clamp(1.0 - smoothstep(0.08, 0.55, luma), 0.0, 1.0);

    @if(VERTEX_UVS_B)
    let cover = clay_rolls(wp, wn, pbr.N, in.uv_b);
    @else
    let cover = vec4(pbr.N, 1.0);
    pbr.N = cover.xyz;
    var col = base_rgb * age_darken * contact_ao * cover.w;
    // Warm ochre rainwater & clay dust tint
    let stain_tint = mix(vec3(0.18, 0.17, 0.15), vec3(0.24, 0.19, 0.13), warmth);
    col = mix(col, col * 0.62 + stain_tint * 0.32, ochre_stain * (0.34 + 0.32 * crevice));
    // Vertical rainwater runoff & eave soot darkening
    let soot_rgb = vec3(0.055, 0.052, 0.048);
    col = mix(col, soot_rgb, clamp(drip_mask * 0.36 + eave_soot * 0.24, 0.0, 0.52));
    // Rising capillary plinth dampness & mud splash
    let mud_rgb = vec3(0.085, 0.075, 0.058);
    col = mix(col, col * 0.64 + mud_rgb * 0.26, clamp(plinth_damp * 0.55, 0.0, 0.58));
    // Pale mineral lime efflorescence specks
    col = col + vec3(0.055, 0.052, 0.045) * chalk_efflor * (1.0 - plinth_damp);
    // Natural Song damp olive-moss & crustose lichen
    let moss_rgb = mix(vec3(0.068, 0.112, 0.052), vec3(0.105, 0.135, 0.072), fine_age);
    col = mix(col, moss_rgb, moss_mask * 0.68);

    // 5. Roughness breakup (2K micro-tooth + weathered plaster rougher; worn stone/damp streaks slicker)
    var rough = pbr.material.perceptual_roughness;
    rough = clamp(
        rough
            + (0.5 - macro_age) * 0.18 * grime_str
            - micro_grain * 0.16
            + moss_mask * 0.22
            - drip_mask * 0.10
            - plinth_damp * 0.12,
        0.18,
        0.97,
    );

    // 6. Live weather rain darkening & wet water-film sheen on facades & pitched roofs
    if wetness > 0.01 {
        let rain_hit = clamp(up_mask * 0.95 + side_mask * (0.35 + 0.50 * drip_mask), 0.0, 1.0) * wetness;
        col = col * mix(1.0, 0.72, rain_hit * 0.78);
        rough = mix(rough, clamp(rough * 0.46, 0.16, 0.48), rain_hit * 0.82);
        pbr.material.reflectance = mix(pbr.material.reflectance, vec3<f32>(0.76), rain_hit * 0.45);
    }

    pbr.material.base_color = vec4(col, pbr.material.base_color.a);
    pbr.material.perceptual_roughness = rough;

    var lit = apply_pbr_lighting(pbr);
    // 7. M87 `AFTERLIGHT` 6-lobe hemisphere indirect bounce lift for shadowed eaves, timber rafters & side walls
    let bounce_mask = clamp(under_eave * 0.85 + side_mask * 0.42, 0.0, 0.92) * contact_ao;
    let indirect_fill = col * gi_tint * (0.048 * bounce_mask);
    lit = vec4<f32>(lit.rgb + indirect_fill, lit.a);

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, lit);
    return out;
}
