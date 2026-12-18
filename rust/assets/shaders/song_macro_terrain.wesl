// M74 Stochastic World-Space Song Macro-Terrain Shader (`千里江山 · 远黛重峦`)
// Eliminates repeating elevation contour-line banding on Ring 2 (96 m) & Ring 3 (384 m)
// distant mountain clipmaps by replacing planar-height UV stripes with:
//   1. Multi-scale stochastic forested tree-crown canopy relief & micro-shadowing (zero soft blur!)
//   2. Organic fractured Song granite/sandstone cliff rock exclusively on steep crags (zero zebra stripes)
//   3. Four-Season botanical ridge palette coupling (Spring jade/blossom, Summer emerald, Autumn maple/ginkgo, Winter snowline)
//   4. Balanced Rayleigh *Qinglv Shanshui* (`青绿山水`) atmospheric aerial perspective scatter
@if(DISTANCE_FOG) import bevy_pbr::render::{
    mesh_view_bindings::fog,
    mesh_view_types,
    pbr_functions::apply_fog,
    pbr_types,
};
import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct SongMacroTerrainParams {
    // x = season_idx (0=Spring, 1=Summer, 2=Autumn, 3=Winter),
    // y = wetness (0..1 live weather), z = mist_density (0..1), w = lake_air (0..1)
    season_weather: vec4<f32>,
    // rgb = linear Rayleigh aerial scatter horizon tint (Qinglv Shanshui cool mineral-azure),
    // w = haze_strength (default ~0.46)
    haze_tint: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> macro_cfg: SongMacroTerrainParams;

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

fn fbm4(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var q = p;
    for (var i = 0; i < 4; i = i + 1) {
        sum += vnoise(q) * amp;
        q = mat2x2<f32>(1.64, -1.18, 1.18, 1.64) * q + vec2(17.3, 29.1);
        amp *= 0.5;
    }
    return sum / 0.9375;
}

// The paving, canopy and actors share one short, linear view fog.
// At the waterline use it unchanged. In high ground beyond the bank,
// separate the lower mist from the longer path of light between hills.
// Join the near segment with matching value and first derivative.
fn hillside_fog(distance_m: f32, start: f32, end: f32, height_m: f32, mist: f32) -> f32 {
    let x = max((distance_m - start) / max(0.001, end - start), 0.0);
    let near = 0.39;
    let u = max(0.0, x - near);
    let ridge = smoothstep(3.0, 96.0, height_m);
    let clear = mix(0.32, 0.61, ridge) * (1.0 - 0.42 * mist);
    let thin = 0.155 + 0.20 * mist;
    let deep = (1.0 / (1.0 - near) - clear * thin) / (1.0 - clear);
    let transmission = (1.0 - near) * mix(exp(-u * deep), exp(-u * thin), clear);
    let falloff = 1.0 - transmission * (1.0 - smoothstep(1750.0, 2390.0, distance_m));
    return select(falloff, x, x <= near);
}

// Bring the sun-tinted mist off the upper slopes. The foreshore
// shares the view fog all the way across the mouth of the canal.
// High ridges return the value of the local fog in cooler pigments.
fn mountain_air(height_m: f32, path: f32, lake: f32) -> f32 {
    let rise = smoothstep(4., 42., height_m);
    let depth = smoothstep(0.39, 1.31, path);
    return rise * depth * lake;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);

    let season_f = clamp(macro_cfg.season_weather.x, 0.0, 3.0);
    let wetness = clamp(macro_cfg.season_weather.y, 0.0, 1.0);
    let mist = clamp(macro_cfg.season_weather.z, 0.0, 1.0);

    let wp = in.world_position.xyz;
    let wn = normalize(pbr.world_normal);
    let slope = clamp(1.0 - wn.y, 0.0, 1.0);

    let vcol = in.color.rgb;
    // Strictly isolate true Northwest Hexi Desert / Gobi redrock (`wp.x < -1800m`), so Jiangnan/Yangzhou hills stay forested!
    let nw_corridor = smoothstep(-1600.0, -2400.0, wp.x);
    let arid_mask = smoothstep(0.11, 0.22, vcol.r - vcol.g) * smoothstep(0.50, 0.66, vcol.r) * nw_corridor;
    let snow_vcol = smoothstep(0.70, 0.85, min(vcol.r, min(vcol.g, vcol.b)));

    // 1. Domain-warped world-space geological coordinates (100% zero elevation contour banding!)
    let warp = vec2(
        fbm4(wp.xz * 0.005 + vec2(4.2, -9.1)) - 0.5,
        fbm4(wp.xz * 0.005 + vec2(-13.7, 6.8)) - 0.5,
    ) * 38.0;
    let g_xz = wp.xz + warp;

    // Multi-scale crisp forested canopy crowns (macro groves + individual 6-12m tree crowns + fine needle grain!)
    let macro_grove = fbm4(g_xz * 0.015 + vec2(11.4, -3.2));
    let crown_cell = vnoise(wp.xz * 0.22 + warp * 0.08);
    let crown_fine = vnoise(wp.xz * 0.64 + vec2(crown_cell * 2.4, -crown_cell * 1.9));
    let crown_micro = vnoise(wp.xz * 1.85 + vec2(-7.1, 14.3));
    // Crisp tree-crown light/shadow contrast (breaks up any flat/blurry green patches on distant hills!)
    let crown_relief = smoothstep(0.18, 0.84, crown_cell * 0.44 + crown_fine * 0.34 + crown_micro * 0.22);
    let canopy_dapple = clamp(macro_grove * 0.34 + crown_relief * 0.66, 0.0, 1.0);

    // 2. Organic fractured Song granite / shale cliff rock (domain-warped 3D coordinates — zero stripes!)
    let rock_coord = vec2(
        wp.x * 0.065 + wp.z * 0.048 + warp.x * 0.05,
        wp.y * 0.055 + warp.y * 0.052,
    );
    let rock_fissure = fbm4(rock_coord);
    let rock_crag = vnoise(vec2(wp.x * 0.28 - wp.z * 0.22, wp.y * 0.32));
    let rock_micro = vnoise(vec2(wp.x * 0.92 + wp.z * 0.74, wp.y * 0.86));
    // Ground and skirts carry one in the alpha channel. The separate
    // crown batch shares their weather but has no exposed rock.
    let ground = in.color.a;
    let cliff_mask = ground * smoothstep(0.20, 0.52, slope + (rock_fissure - 0.5) * 0.22);

    // Perturb world normal slightly with tree-crown / cliff-crag slope so sun casts crisp macro micro-relief!
    let eps = 0.65;
    let h_c = mix(crown_cell * 0.6 + crown_fine * 0.4, rock_fissure * 0.65 + rock_crag * 0.35, cliff_mask);
    let h_x = mix(vnoise((wp.xz + vec2(eps, 0.0)) * 0.16 + warp * 0.08), vnoise(rock_coord + vec2(0.08, 0.0)), cliff_mask);
    let h_z = mix(vnoise((wp.xz + vec2(0.0, eps)) * 0.16 + warp * 0.08), vnoise(rock_coord + vec2(0.0, 0.08)), cliff_mask);
    let bump_str = mix(0.26, 0.42, cliff_mask);
    let pert_n = normalize(wn + vec3((h_c - h_x) * bump_str, 0.0, (h_c - h_z) * bump_str));
    pbr.world_normal = pert_n;

    // 3. Four-Season Song mountain woodland palette (Spring / Summer / Autumn / Winter)
    let spring_forest = mix(vec3(0.036, 0.095, 0.044), vec3(0.115, 0.205, 0.072), canopy_dapple);
    let spring_blossom = smoothstep(0.74, 0.90, macro_grove * 0.6 + crown_fine * 0.4) * (1.0 - smoothstep(45.0, 140.0, wp.y));
    let col_spring = mix(spring_forest, vec3(0.32, 0.19, 0.22), spring_blossom * 0.28);

    let col_summer = mix(vec3(0.026, 0.078, 0.038), vec3(0.086, 0.174, 0.064), canopy_dapple);

    // Autumn (2): iconic Song *层林尽染* — deep pines dappled with crimson maple & golden ginkgo!
    let autumn_pine = mix(vec3(0.034, 0.082, 0.046), vec3(0.135, 0.145, 0.055), canopy_dapple);
    let autumn_gold = vec3(0.34, 0.21, 0.042);
    let autumn_maple = vec3(0.32, 0.068, 0.036);
    let deciduous_patch = smoothstep(0.36, 0.72, macro_grove);
    let maple_vs_gold = smoothstep(0.38, 0.68, crown_cell);
    let col_autumn = mix(autumn_pine, mix(autumn_gold, autumn_maple, maple_vs_gold), deciduous_patch * 0.84);

    // Winter (3): deep slate-spruce evergreens + frosted ochre hillsides + expansive snow ridges!
    let col_winter = mix(vec3(0.036, 0.066, 0.054), vec3(0.145, 0.140, 0.108), canopy_dapple);

    var seasonal_forest = col_spring;
    if season_f < 1.0 {
        seasonal_forest = mix(col_spring, col_summer, season_f);
    } else if season_f < 2.0 {
        seasonal_forest = mix(col_summer, col_autumn, season_f - 1.0);
    } else {
        seasonal_forest = mix(col_autumn, col_winter, season_f - 2.0);
    }

    let forest_rgb = mix(seasonal_forest, seasonal_forest * (0.64 + vcol * 1.08), 0.32);

    // Arid Hexi wind-rippled desert dunes & warm redrock sandstone
    let dune_ripple = fbm4(vec2(wp.x * 0.048 + wp.z * 0.024, wp.z * 0.065 - wp.x * 0.02) + warp * 0.03);
    let arid_rgb = vcol * mix(0.72, 1.18, dune_ripple * 0.60 + crown_fine * 0.25 + crown_micro * 0.15);

    var surf_rgb = mix(forest_rgb, arid_rgb, arid_mask);

    // Blend weathered Song granite/shale rock on steep cliff faces (high micro-contrast crag grain)
    let rock_base = mix(vec3(0.11, 0.115, 0.125), vec3(0.24, 0.21, 0.175), rock_fissure);
    let rock_rgb = rock_base * mix(0.68, 1.24, rock_crag * 0.65 + rock_micro * 0.35);
    surf_rgb = mix(surf_rgb, rock_rgb, cliff_mask * (1.0 - arid_mask * 0.40));

    // High-altitude alpine snowline (expands dramatically across peaks in Winter season_f > 2.0!)
    let winter_boost = clamp(season_f - 2.0, 0.0, 1.0);
    let elev_snow = smoothstep(200.0 - winter_boost * 135.0, 310.0 - winter_boost * 130.0, wp.y + (macro_grove - 0.5) * 38.0);
    let snow_mask = clamp(max(snow_vcol, elev_snow * (0.30 + winter_boost * 0.70)) * (1.0 - cliff_mask * 0.68), 0.0, 0.90) * (1.0 - arid_mask * 0.80);
    let snow_rgb = mix(vec3(0.58, 0.65, 0.74), vec3(0.78, 0.82, 0.88), crown_fine * 0.6 + crown_micro * 0.4);
    surf_rgb = mix(surf_rgb, snow_rgb, snow_mask);

    // Crisp canopy / rock crevice self-shadowing (guarantees rich high-frequency naturalism!)
    let micro_ao = mix(0.54, 1.28, crown_relief * (1.0 - cliff_mask * 0.45) + (rock_crag * 0.58 + rock_micro * 0.42) * cliff_mask * 0.45);
    surf_rgb = surf_rgb * micro_ao;

    if wetness > 0.01 {
        surf_rgb = surf_rgb * mix(1.0, 0.76, wetness * 0.62);
    }

    pbr.material.base_color = vec4(surf_rgb, 1.0);
    pbr.material.perceptual_roughness = clamp(
        mix(0.92, 0.80, cliff_mask) - wetness * 0.16 + snow_mask * 0.04,
        0.55,
        0.98,
    );
    pbr.material.reflectance = vec3<f32>(mix(0.18, 0.28, cliff_mask + snow_mask * 0.3));

    var lit = apply_pbr_lighting(pbr);

    // 4. Balanced Rayleigh *Qinglv Shanshui* (`千里江山图`) Aerial Perspective Depth Scatter
    let cam_dist = length(wp - view.world_position.xyz);
    let dist_km = max(cam_dist - 160.0, 0.0) * 0.001;
    let valley_mist = (1.0 - smoothstep(6.0, 110.0, wp.y)) * (0.10 + mist * 0.30);
    let haze_k = (0.30 + mist * 0.52) * max(macro_cfg.haze_tint.w, 0.1);
    let aerial_t = clamp((1.0 - exp(-dist_km * haze_k)) * 0.54 + valley_mist * clamp(dist_km * 1.1, 0.0, 0.8), 0.0, 0.56);
    let haze_rgb = mix(macro_cfg.haze_tint.rgb, vec3(0.36, 0.44, 0.52), mist * 0.40 + winter_boost * 0.25);
    lit = vec4(mix(lit.rgb, haze_rgb, aerial_t), lit.a);

    @if(DISTANCE_FOG) {
        let flag = pbr_types::STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
        if macro_cfg.season_weather.w > 0.0 && !pbr.is_orthographic
            && (pbr.material.flags & flag) != 0u && fog.mode == mesh_view_types::FOG_MODE_LINEAR {
            // Change only the fraction of light transmitted. Use the
            // actual triangle, cascades, sun and camera for scatter.
            var layer = fog;
            let near = fog.be.x;
            let far = fog.be.y;
            let strength = hillside_fog(cam_dist, near, far, wp.y, mist);
            let linear = clamp((cam_dist - near) / max(0.001, far - near), 0.0, 1.0);
            if linear > 0.39 {
                layer.base_color.a *= mix(1.0, strength / linear, macro_cfg.season_weather.w);
                let path = (cam_dist - near) / max(0.001, far - near);
                let lift = mountain_air(wp.y, path, macro_cfg.season_weather.w);
                let value = dot(layer.base_color.rgb, vec3(0.2126, 0.7152, 0.0722));
                let mineral = vec3(0.67, 1.045, 1.53) * value;
                layer.base_color = vec4(mix(layer.base_color.rgb, mineral, 0.78 * lift), layer.base_color.a);
                // Keep the real light direction and shadow, but soften
                // the excess additive sun already present in the horizon.
                layer.directional_light_color.a *= 1.0 - 0.87 * lift;
                // The crowns stand proud of the mist pooled in the
                // valleys. Keep their seasonal colour and depth cues.
                let shelter = (1. - ground) * macro_cfg.season_weather.w
                    * smoothstep(0.39, 1.03, path) * (1. - 0.56 * mist);
                layer.base_color.a *= 1. - 0.22 * shelter;
                layer.directional_light_color.a *= 1. - 0.55 * shelter;
            }
            lit = apply_fog(layer, lit, wp, view.world_position.xyz, pbr.frag_coord.xy);
            pbr.material.flags = pbr.material.flags & (~flag);
        }
    }

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, lit);
    return out;
}
