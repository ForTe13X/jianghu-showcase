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
    let glow = ((crest - 0.34) * visible.x * 0.14 - (joint - 0.18) * visible.y * 0.19) * roof;
    let ends = (edge - 0.68) * visible.x * 0.54 * rim;
    // The cap and matching underside have no tile coordinates.
    let enabled = step(1e-16, dot(across, across));
    return vec4(side, 1.0 + enabled * (glow + ends));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);

    // Decode Guoman stylized shader controls carried cleanly through unused `StandardMaterial.emissive`:
    // x = rim_light_strength, y = rim_light_power, z = guoman_blend (0..1), w = chroma_scale (0 => 1.0)
    let guoman_pack = pbr.material.emissive;
    let guoman_rim_str = clamp(guoman_pack.x, 0.0, 1.2);
    let guoman_rim_pow = select(3.5, clamp(guoman_pack.y, 1.2, 8.0), guoman_pack.y > 0.05);
    let guoman_blend = clamp(guoman_pack.z, 0.0, 1.0);
    let guoman_chroma = select(1.0, clamp(guoman_pack.w, 0.45, 1.45), guoman_pack.w > 0.05);
    pbr.material.emissive = vec4<f32>(0.0);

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
    // STRICT WGSL UNIFORM CONTROL FLOW: compute screen-space footprint BEFORE any conditional branches!
    let wp_rate = max(length(dpdx(wp)), length(dpdy(wp)));
    let micro_aa = 1.0 - smoothstep(0.014, 0.068, wp_rate);
    let wn = normalize(pbr.world_normal);
    let up_mask = smoothstep(0.42, 0.86, wn.y);
    let side_mask = 1.0 - smoothstep(0.55, 0.90, abs(wn.y));
    let under_eave = 1.0 - smoothstep(-0.75, -0.15, wn.y);

    // Tri-planar-free world-space horizontal coordinate combining X & Z seamlessly across corners
    let h_coord = wp.x * 0.78 + wp.z * 0.62;
    let h_ortho = wp.x * -0.62 + wp.z * 0.78;

    // 1. Stochastic domain-warped macro-noise weathering (breaks visible UV plaster tiling!)
    let warp_uv = vec2(h_coord * 0.17 + h_ortho * 0.11, wp.y * 0.19 - h_ortho * 0.09) * mscale;
    let domain_warp = vec2(
        fbm3(warp_uv + vec2(5.1, -13.4)) - 0.5,
        fbm3(warp_uv * 1.37 + vec2(-18.7, 7.9)) - 0.5,
    );
    let macro_broad = fbm3(
        vec2(h_coord, wp.y * 0.72 + h_ortho * 0.41) * (0.065 * mscale)
            + domain_warp * 1.35
            + vec2(-21.4, 9.3),
    );
    let macro_age = fbm3(
        vec2(h_coord, wp.y * 0.85 + h_ortho * 0.35) * (0.145 * mscale)
            + domain_warp * 0.85
            + vec2(3.7, -8.2),
    );
    let fine_age = fbm3(
        vec2(h_coord * 0.85 + h_ortho * 0.45, wp.y * 1.1) * (0.52 * mscale)
            + domain_warp * 0.35
            + vec2(-14.1, 6.4),
    );
    let age_val = macro_broad * 0.34 + macro_age * 0.42 + fine_age * 0.24;

    // M87 Zero-Bloat 2K Anti-Clay Micro-Grain (4.2 m^-1 carved stone/brick pores + 10.5 m^-1 mineral tooth)
    let micro_uv_a = vec2(h_coord * 4.2 + h_ortho * 1.9, wp.y * 4.6) * mscale + vec2(23.1, -9.4);
    let micro_uv_b = vec2(h_ortho * 10.5 - h_coord * 3.1, wp.y * 11.2) * mscale + vec2(-7.3, 19.8);
    let micro_a = vnoise(micro_uv_a);
    let micro_b = vnoise(micro_uv_b);
    let micro_h0 = micro_a * 0.58 + micro_b * 0.42;
    let micro_grain = (micro_h0 - 0.5) * grain_str;
    // Wave-19 (`W19-4`): Crisp anti-aliased plaster/terracotta/masonry micro-normal relief
    let micro_hx = vnoise(micro_uv_a + vec2(0.18, 0.0)) * 0.58 + vnoise(micro_uv_b + vec2(0.32, 0.0)) * 0.42;
    let micro_hy = vnoise(micro_uv_a + vec2(0.0, 0.18)) * 0.58 + vnoise(micro_uv_b + vec2(0.0, 0.32)) * 0.42;
    let grain_grad = vec2<f32>(micro_h0 - micro_hx, micro_h0 - micro_hy);
    let ref_axis = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(wn.y) > 0.92);
    let grain_t = normalize(cross(ref_axis, wn));
    let grain_b = normalize(cross(wn, grain_t));

    // Subtle warm-ochre damp staining vs pale mineral lime-chalking (efflorescence) + broad trowel variation
    let trowel_drift = mix(0.90, 1.09, macro_broad);
    let age_darken = mix(0.76, 1.07, age_val) * mix(1.0, trowel_drift, side_mask * 0.72) * (1.0 + micro_grain * 0.14);
    let ochre_stain = smoothstep(0.42, 0.78, 1.0 - (macro_age * 0.65 + macro_broad * 0.35)) * grime_str;
    let chalk_efflor = smoothstep(0.66, 0.90, fine_age) * 0.14 * grime_str;

    // 2. Vertical rainwater runoff & eave smoke/incense soot streaks (anisotropic Y-stretched!)
    let streak_a = fbm3(vec2(h_coord * (1.35 * mscale) + domain_warp.x * 0.45, wp.y * 0.16) + vec2(9.2, 1.4));
    let streak_b = vnoise(vec2(h_ortho * (2.60 * mscale), wp.y * 0.22) + vec2(-4.8, 12.7));
    let drip_mask = smoothstep(0.50, 0.82, streak_a * 0.72 + streak_b * 0.28) * side_mask * drip_str;

    // Periodic architectural storey soot band near ceiling/eaves (every ~3.45 m height)
    let storey_frac = fract(max(wp.y, 0.0) / 3.45);
    let eave_soot = (smoothstep(0.68, 0.98, storey_frac) * side_mask + under_eave) * (0.45 + 0.55 * fine_age) * drip_str;

    // 3. Rising capillary ground-seam damp, warped base grime skirt & M87 0.85 m contact-shadow plinth grounding!
    let warped_y = max(wp.y + domain_warp.y * 0.34 * side_mask, 0.0);
    let ground_local_y = fract(max(wp.y + 0.05 + domain_warp.y * 0.18 * side_mask, 0.0) / 12.0) * 12.0;
    let base_splash = (1.0 - smoothstep(0.0, 0.58, warped_y)) * side_mask;
    let low_band = (1.0 - smoothstep(0.0, plinth_h, warped_y))
        + (1.0 - smoothstep(0.0, plinth_h * 0.75, ground_local_y)) * 0.42;
    let plinth_damp = clamp(low_band + base_splash * 0.44, 0.0, 1.15) * (0.56 + 0.44 * fine_age) * grime_str;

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
    // Evaluate crevice threshold in perceptual sRGB space (`base_color.rgb` is linear!)
    let lin_luma = max(dot(base_rgb, vec3(0.2126, 0.7152, 0.0722)), 0.0);
    let luma_srgb = pow(lin_luma, 1.0 / 2.2);
    let crevice = clamp(1.0 - smoothstep(0.18, 0.52, luma_srgb), 0.0, 1.0);

    @if(VERTEX_UVS_B)
    let cover = clay_rolls(wp, wn, pbr.N, in.uv_b);
    @else
    let cover = vec4(pbr.N, 1.0);
    let micro_n_amp = (0.16 + 0.10 * max(grain_str, 0.35)) * micro_aa * (1.0 - wetness * 0.45);
    pbr.N = normalize(cover.xyz + (grain_t * grain_grad.x + grain_b * grain_grad.y) * micro_n_amp);
    var col = base_rgb * age_darken * contact_ao * cover.w;
    // Warm ochre rainwater & clay dust tint
    let stain_tint = mix(vec3(0.18, 0.17, 0.15), vec3(0.24, 0.19, 0.13), warmth);
    col = mix(col, col * 0.62 + stain_tint * 0.32, ochre_stain * (0.34 + 0.32 * crevice));
    // Vertical rainwater runoff & eave soot darkening
    let soot_rgb = vec3(0.055, 0.052, 0.048);
    col = mix(col, soot_rgb, clamp(drip_mask * 0.36 + eave_soot * 0.24, 0.0, 0.52));
    // Rising capillary plinth dampness & warm-slate mud/grime gradient near ground plinths
    let mud_rgb = vec3(0.078, 0.070, 0.055);
    col = mix(col, col * 0.60 + mud_rgb * 0.28, clamp(plinth_damp * 0.58, 0.0, 0.64));
    // Subtle plaster anti-tiling warm/cool limewash hue drift across multi-meter wall spans
    let lime_drift = mix(vec3(0.95, 0.97, 1.01), vec3(1.04, 1.00, 0.94), macro_broad);
    col = col * mix(vec3(1.0), lime_drift, side_mask * 0.55);
    // Pale mineral lime efflorescence specks
    col = col + vec3(0.055, 0.052, 0.045) * chalk_efflor * (1.0 - clamp(plinth_damp, 0.0, 1.0));
    // Natural Song damp olive-moss & crustose lichen
    let moss_rgb = mix(vec3(0.068, 0.112, 0.052), vec3(0.105, 0.135, 0.072), fine_age);
    col = mix(col, moss_rgb, moss_mask * 0.68);

    // 5. Wave-19 (`W19-4` / `W19-P2B`) Anti-Rubber Dry Facade/Roof Roughness Floor (`>= 0.74` walls,
    // `>= 0.89` dry clay roofs). Stops sunlit dry roofs from catching `f90` grazing sun-mirror glare
    // (`#1162 P0-2`) while keeping genuine plaster/terracotta grain tooth and rain sheen (`wetness > 0`).
    let wet_ramp = smoothstep(0.01, 0.22, wetness);
    let dry_floor = mix(0.74, 0.89, up_mask);
    let min_rough = mix(dry_floor, 0.18, wet_ramp);
    let plaster_tooth = (micro_h0 - 0.5) * 0.11 * max(grain_str, 0.45) * micro_aa;
    let damp_slick = smoothstep(0.02, 0.35, wetness);
    var rough = max(pbr.material.perceptual_roughness, mix(dry_floor, 0.0, wet_ramp));
    rough = clamp(
        rough
            + (0.5 - macro_age) * 0.14 * grime_str
            + plaster_tooth
            + moss_mask * 0.18
            - (drip_mask * 0.08 + clamp(plinth_damp, 0.0, 1.0) * 0.09) * damp_slick,
        min_rough,
        0.97,
    );
    // Restrain dry dielectric reflectance on matte walls (`<= 0.30`) & sunlit pitched clay roofs (`<= 0.11`,
    // cutting Bevy 0.20 grazing `f90` from `0.48 -> 0.096` — 5x grazing sun-glare reduction!).
    let dry_refl_cap = mix(mix(0.30, 0.11, up_mask), 1.0, wet_ramp);
    pbr.material.reflectance = min(pbr.material.reflectance, vec3<f32>(dry_refl_cap));

    // 6. Live weather rain darkening & wet water-film sheen on facades & pitched roofs
    if wetness > 0.01 {
        let rain_hit = clamp(up_mask * 0.95 + side_mask * (0.35 + 0.50 * drip_mask), 0.0, 1.0) * wetness;
        col = col * mix(1.0, 0.72, rain_hit * 0.78);
        rough = mix(rough, clamp(rough * 0.46, 0.16, 0.48), rain_hit * 0.82);
        pbr.material.reflectance = mix(pbr.material.reflectance, vec3<f32>(0.76), rain_hit * 0.45);
    }

    // Apply Guoman chroma discipline (`masonry_chroma_cap_bps` / `glazed_tile_vibrance_bps`)
    if abs(guoman_chroma - 1.0) > 0.005 {
        let c_luma = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
        col = max(vec3<f32>(c_luma) + (col - vec3<f32>(c_luma)) * guoman_chroma, vec3<f32>(0.0));
    }

    pbr.material.base_color = vec4(col, pbr.material.base_color.a);
    pbr.material.perceptual_roughness = rough;

    var lit = apply_pbr_lighting(pbr);
    // 7. M87 `AFTERLIGHT` 6-lobe hemisphere indirect bounce lift for shadowed eaves, timber rafters & side walls
    let bounce_mask = clamp(under_eave * 0.85 + side_mask * 0.42, 0.0, 0.92) * contact_ao;
    let indirect_fill = col * gi_tint * (0.048 * bounce_mask);
    lit = vec4<f32>(lit.rgb + indirect_fill, lit.a);

    // 8. Live *国漫绘卷* (Guoman Ink-Scroll) Stylized Shader Pass:
    //    - Soft painterly 3-band scroll value grouping + cool 青黛 shadow tint
    //    - View-dependent Fresnel golden-peach rim light (`rim_light_strength_bps` & `rim_light_power_x100`)
    //    - Subtle sumi-ink normal-crease edge accent (`墨线勾勒`) along eaves & carved bevels
    // Compute screen-space normal derivative in uniform control flow (WGSL/Naga strict uniformity).
    let n_unit = normalize(pbr.N);
    let n_edge = length(fwidth(n_unit));
    if guoman_blend > 0.001 {
        let lit_luma = dot(lit.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        let tone = lit_luma / (lit_luma + 0.35);

        // Soft scroll-wash shadow tint (cool Song indigo-plum in shaded recesses, warm key intact)
        let shadow_band = (1.0 - smoothstep(0.10, 0.40, tone)) * guoman_blend;
        let qingdai_shadow = mix(vec3<f32>(1.0), vec3<f32>(0.85, 0.91, 1.06), shadow_band * 0.52);

        // Gentle painterly tonal step grouping midtone planes without harsh cartoon clipping
        let step_gain = 1.0 + sin(tone * 6.2831853) * 0.045 * guoman_blend;
        var stylized = lit.rgb * qingdai_shadow * step_gain;

        // Live Fresnel golden rim light driven directly by `rim_light_strength_bps` & `rim_light_power_x100`.
        // Wave-19 (`W19-4`): Attenuate upward golden-white glare across horizontal/sloped dry roofs so
        // vertical pillars & eaves keep ink-scroll silhouettes without turning pitched roofs into mirrors.
        let ndotv = clamp(dot(n_unit, pbr.V), 0.0, 1.0);
        let roof_rim_suppress = 1.0 - up_mask * (1.0 - wetness * 0.35) * 0.84;
        let rim_fresnel = pow(1.0 - ndotv, guoman_rim_pow)
            * guoman_rim_str
            * (0.34 + 0.66 * side_mask)
            * roof_rim_suppress;
        let lit_vis = smoothstep(0.015, 0.26, lit_luma);
        let rim_tint = vec3<f32>(1.00, 0.84, 0.65);
        stylized = stylized + rim_tint * (rim_fresnel * lit_vis * 0.14 * guoman_blend);

        // Subtle sumi-ink architectural bevel accent (`fwidth` normal discontinuity)
        let ink_crease = smoothstep(0.24, 0.72, n_edge) * (1.0 - smoothstep(0.0, 0.25, ndotv) * 0.35);
        stylized = stylized * mix(1.0, 0.74, ink_crease * 0.58 * guoman_blend);

        lit = vec4<f32>(stylized, lit.a);
    }

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, lit);
    return out;
}
