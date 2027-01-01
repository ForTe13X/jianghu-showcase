// Wave-16 (`W16-3`) + Wave-21 (`W21-2` FORMA `MmflSP0Q3Yo`):
// Universal Optical-Flow & 3-Tier FORMA Swept Blade Ribbon Shader (`wuxia_blade_ribbon.wesl`)
// Consumes Houdini 22.0.508 Indie Copernicus 2.0 textures (`rust/assets/vfx/battle/`):
//   - `blade_slash_ink_flow.png` (RGBA8): R = forged-steel leading core, G = ink/qi filament
//     density, B = organic edge-erosion mask, A = alpha falloff.
//   - `blade_slash_flow_uv.png` (RGBA8): RG = optical-flow velocity warp centered at 0.5,
//     B = vorticity / curl detail, A = 1.0.
//   - `forma_edge_streak_erosion.png` (RGBA8): R = razor leading-edge streak density (`V=0..0.15`),
//     G = multi-scale Worley/FBM erosion mask, B = directional velocity streak filaments,
//     A = combined leading-edge + eroding tail alpha envelope.
//   - `forma_qi_tendrils_alpha.png` (RGBA8): branching outer-rim electric/qi filament tendrils.
// Features:
//   - FORMA Rule #1: Near-white HDR emissive (`> 1.25`) reserved strictly for outer ~12% leading
//     blade edge + steep inward UV-V alpha & luminance decay protecting hero silhouette clarity
//   - FORMA Rule #1b: Fine branching outer qi/wind tendrils riding the outer rim (`forma_v < 0.22`)
//   - FORMA Rule #2: 3-swatch weapon-school triad (`core_hdr`, `body_hdr` mid-hue, `rim_ink` outer
//     wisp) scaled cleanly across `Light1 -> Light2 -> Light3/Heavy` combo beats
//   - Dual-phase ping-pong optical-flow UV advection + analytic `fwidth` sumi-ink contour
//   - `DEPTH_PREPASS` soft intersection fade & AgX `lake_return` highlight shoulder.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{lights, view},
    view_transformations::depth_ndc_to_view_z,
};

@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct WuxiaBladeRibbonParams {
    // rgb = forged-steel / near-white leading core linear HDR (outer ~12%), a = opacity multiplier (0..1)
    core_hdr: vec4<f32>,
    // rgb = weapon-school mid_hue linear HDR, a = tip_speed_norm (0..1)
    body_hdr: vec4<f32>,
    // rgb = dark outer_wisp / sumi-ink contour color, a = ink_contour_weight (0..1)
    rim_ink: vec4<f32>,
    // x = sim_time (tick/60), y = optical_flow_strength (0.04..0.18), z = uv_scroll_speed, w = erosion_prog (0..1)
    flow_cfg: vec4<f32>,
    // x = soft_depth_fade_m (0.28), y = core_width (0.10..0.16), z = fwidth_contour_px (1.6), w = lake_return_span (1.35)
    style_cfg: vec4<f32>,
    // x = outer_tendril_weight (0..1), y = inward_erosion_steepness (1.6..3.2), z = streak_detail_weight (0.55..1.0), w = beat_energy (0.72..1.35)
    forma_cfg: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> ribbon: WuxiaBladeRibbonParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var ink_flow_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var ribbon_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var flow_uv_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var flow_uv_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var forma_edge_streak_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var forma_edge_streak_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var forma_qi_tendrils_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(8) var forma_qi_tendrils_sampler: sampler;

// Scalar AgX highlight-compression shoulder preserving saturated spectral hues (zero whiteout!)
fn lake_return(incident: vec3<f32>, start: f32, span: f32) -> vec3<f32> {
    let peak = max(incident.r, max(incident.g, incident.b));
    let excess = max(peak - start, 0.0);
    let ratio = span / (span + excess);
    let limited = start + excess * ratio;
    return incident * min(1.0, limited / max(peak, start));
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
@if(VERTEX_UVS_A)
    let uv = in.uv;
@else
    let uv = vec2<f32>(0.5, 0.5);

    // Precompute derivatives & ALL texture samples in strict WGSL uniform control flow (BEFORE any discard!)
    let uv_dx = dpdx(uv);
    let uv_dy = dpdy(uv);

    let t = ribbon.flow_cfg.x;
    let flow_amp = clamp(ribbon.flow_cfg.y, 0.0, 0.28);
    let scroll_spd = ribbon.flow_cfg.z;
    let erosion_prog = clamp(ribbon.flow_cfg.w, 0.0, 0.98);
    let speed_norm = clamp(ribbon.body_hdr.a, 0.0, 1.0);

    // uv.x = 0 (oldest tail) -> 1 (fresh leading blade edge); uv.y = 0 (inner/hilt) -> 1 (outer blade tip).
    // FORMA maps place the razor leading edge at V = 0.0..0.15 decaying inward toward V = 1.0 -> `forma_v = 1.0 - across`.
    let along = clamp(uv.x, 0.0, 1.0);
    let across = clamp(uv.y, 0.0, 1.0);
    let forma_v = clamp(1.0 - across, 0.002, 0.998);

    // Dual-phase ping-pong optical-flow advection along Houdini `blade_slash_flow_uv.rg`
    let flow_base_uv = vec2<f32>(fract(uv.x - t * scroll_spd * 0.25), clamp(uv.y, 0.002, 0.998));
    let flow_sample = textureSampleGrad(flow_uv_tex, flow_uv_sampler, flow_base_uv, uv_dx, uv_dy);
    let flow_vec = (flow_sample.rg * 2.0 - vec2<f32>(1.0)) * flow_amp * (0.45 + 0.85 * speed_norm);
    let vorticity = flow_sample.b;

    let phase0 = fract(t * (0.72 + 0.45 * speed_norm));
    let phase1 = fract(phase0 + 0.5);
    let ping_blend = abs(phase0 * 2.0 - 1.0);

    let uv_a = clamp(uv - flow_vec * phase0, vec2<f32>(0.002), vec2<f32>(0.998));
    let uv_b = clamp(uv - flow_vec * phase1, vec2<f32>(0.002), vec2<f32>(0.998));

    let tex_a = textureSampleGrad(ink_flow_tex, ribbon_sampler, uv_a, uv_dx, uv_dy);
    let tex_b = textureSampleGrad(ink_flow_tex, ribbon_sampler, uv_b, uv_dx, uv_dy);
    let slash = mix(tex_a, tex_b, ping_blend);

    // FORMA directional edge-streak erosion + outer branching qi tendrils (Repeat U / ClampToEdge V)
    let streak_uv = vec2<f32>(
        fract(along * 1.65 - t * scroll_spd * 0.40 - flow_vec.x * 0.35),
        clamp(forma_v - flow_vec.y * 0.14, 0.002, 0.998),
    );
    let forma_streak = textureSampleGrad(
        forma_edge_streak_tex,
        forma_edge_streak_sampler,
        streak_uv,
        uv_dx,
        uv_dy,
    );

    let tendril_uv = vec2<f32>(
        fract(along * 2.40 - t * scroll_spd * 0.62 - flow_vec.x * 0.50),
        clamp(forma_v * 1.50, 0.002, 0.998),
    );
    let forma_tendril = textureSampleGrad(
        forma_qi_tendrils_tex,
        forma_qi_tendrils_sampler,
        tendril_uv,
        uv_dx,
        uv_dy,
    );

    // Smooth calligraphic envelope: taut outer cutting edge, briskly feathered inner edge & trailing tail
    let tail_fade = smoothstep(0.0, 0.24 + 0.14 * (1.0 - speed_norm), along);
    let lead_cap = 1.0 - smoothstep(0.97, 1.0, along) * 0.28;
    let hilt_fade = smoothstep(0.03, 0.30, across);
    let tip_fade = 1.0 - smoothstep(0.965, 1.0, across) * 0.45;
    let shape_env = tail_fade * lead_cap * hilt_fade * tip_fade;

    // FORMA Rule #1: Reserve razor-sharp near-white HDR leading edge strictly to the outer ~12% (`core_w`)
    let core_w = clamp(ribbon.style_cfg.y, 0.09, 0.18);
    let outer_edge_band = (1.0 - smoothstep(core_w * 0.22, core_w * 1.15, forma_v))
        * smoothstep(0.0, 0.014, forma_v);
    let lead_arc_env = smoothstep(0.18, 0.88, along) * (1.0 - smoothstep(0.975, 1.0, along) * 0.20);
    let razor_core = clamp(
        (outer_edge_band * (0.64 + 0.56 * forma_streak.r) + slash.r * outer_edge_band * 0.40)
            * lead_arc_env
            * (0.72 + 0.40 * speed_norm),
        0.0,
        1.0,
    );

    // Steep inward UV-V alpha & luminance decay modulated by directional streak erosion noise
    // so the hero's body silhouette stays 100% crisp and readable mid-combo!
    let inward_steep = clamp(ribbon.forma_cfg.y, 1.4, 3.6);
    let streak_detail = clamp(ribbon.forma_cfg.z, 0.35, 1.0);
    let inward_decay = pow(clamp(1.0 - forma_v, 0.0, 1.0), inward_steep);
    let streak_filaments = mix(1.0, 0.38 + 0.88 * forma_streak.b, streak_detail);
    let erode_field = forma_streak.g * 0.56 + slash.b * 0.28 + vorticity * 0.16;
    let inward_erode_bias = pow(forma_v, 1.32) * 0.56
        + (1.0 - along) * (0.46 + 0.30 * (1.0 - speed_norm))
        + erosion_prog * 0.84;
    let body_density = (slash.a * 0.42 + forma_streak.a * 0.58)
        * inward_decay
        * streak_filaments
        * shape_env;

    // Fine branching outer qi/wind tendrils along the outer edge (`forma_v < 0.22`) for lethal silhouette breakup
    let tendril_w = clamp(ribbon.forma_cfg.x, 0.0, 1.0);
    let outer_tendril_zone = (1.0 - smoothstep(0.05, 0.22, forma_v))
        * smoothstep(0.08, 0.85, along)
        * (1.0 - smoothstep(0.955, 1.0, along));
    let tendril_ridge = max(forma_tendril.r, forma_tendril.a);
    let tendril_mask = smoothstep(0.30, 0.78, tendril_ridge) * outer_tendril_zone * tendril_w;

    let eroded_body = body_density * (0.56 + 0.58 * slash.g) - inward_erode_bias * (1.02 - erode_field);
    let raw_mask = max(eroded_body, razor_core * 0.86) + tendril_mask * 0.62;

    // Compute analytic `fwidth` BEFORE any non-uniform branch or discard!
    let mask_fw = clamp(fwidth(raw_mask), 0.004, 0.14);
    let contour_px = max(ribbon.style_cfg.z, 0.6);

    // Soft scene-depth intersection fade (`DEPTH_PREPASS`) eliminating harsh ground/table cuts
    var depth_fade = 1.0;
    @if(DEPTH_PREPASS) {
        let scene_d = prepass_depth(in.position, 0u);
        if scene_d > 0.0 && scene_d < 0.999999 {
            let scene_vz = depth_ndc_to_view_z(scene_d);
            let frag_vz = depth_ndc_to_view_z(in.position.z);
            let delta_z = frag_vz - scene_vz;
            depth_fade = smoothstep(0.015, max(ribbon.style_cfg.x, 0.08), max(delta_z, 0.0));
        }
    }

    // Gentle grazing-angle stability so edge-on ribbon triangles never harsh-sparkle
    let n_w = normalize(in.world_normal + vec3<f32>(0.0, 1e-4, 0.0));
    let v_dir = normalize(view.world_position - in.world_position.xyz);
    let ndotv = clamp(abs(dot(n_w, v_dir)), 0.0, 1.0);
    let view_soft = 0.44 + 0.56 * pow(ndotv, 0.42);

    // Steep inward alpha decay keeps mid-body crisp & translucent while outer 12% leading edge stays punchy
    let alpha_body = smoothstep(0.02, 0.02 + mask_fw * 2.0 + 0.13, raw_mask);
    let alpha_tier = mix(0.62 * inward_decay + 0.20, 1.0, max(razor_core, tendril_mask * 0.85));
    let alpha = clamp(alpha_body * alpha_tier * depth_fade * view_soft * ribbon.core_hdr.a, 0.0, 0.94);
    if alpha < 0.015 {
        discard;
    }

    // Analytic `fwidth` sumi-ink calligraphy border hugging the ribbon's outer threshold
    let ink_band = smoothstep(0.01, 0.01 + mask_fw * contour_px, raw_mask)
        * (1.0 - smoothstep(0.05 + mask_fw * contour_px, 0.15 + mask_fw * contour_px * 2.0, raw_mask));
    let ink_weight = clamp(
        ink_band * ribbon.rim_ink.a * (0.48 + 0.52 * (1.0 - along)) * (1.0 - razor_core * 0.88),
        0.0,
        0.88,
    );

    // Subtle directional sun sheen along the forged-steel edge so slashes integrate with live lighting
    var sun_boost = 1.0;
    if lights.n_directional_lights > 0u {
        let sun_dir = normalize(lights.directional_lights[0].direction_to_light);
        let half_v = normalize(sun_dir + v_dir);
        let spec = pow(clamp(abs(dot(n_w, half_v)), 0.0, 1.0), 14.0);
        sun_boost = 1.0 + spec * 0.30 * razor_core;
    }

    // FORMA 3-Swatch Hierarchy:
    //   1. `rim_ink.rgb` (`outer_wisp`) darkens the eroding inner/trailing wake for crisp value separation
    //   2. `body_hdr.rgb` (`mid_hue`) carries directional velocity streak filaments with steep inward lum decay
    //   3. `core_hdr.rgb` (`core_hdr > 1.25`) fires strictly inside the outer ~12% leading blade edge!
    let beat_energy = clamp(ribbon.forma_cfg.w, 0.65, 1.45);
    let inward_luma = 0.22 + 0.78 * pow(clamp(1.0 - forma_v, 0.0, 1.0), 1.30);
    let filament_luma = (0.48 + 0.62 * forma_streak.b + 0.22 * slash.g + 0.14 * vorticity)
        * inward_luma
        * (0.82 + 0.24 * beat_energy);
    let mid_rgb = ribbon.body_hdr.rgb * filament_luma;
    let wisp_mix = clamp(pow(forma_v, 1.15) * 0.64 + (1.0 - along) * 0.44, 0.0, 0.84);
    let shaded_body = mix(mid_rgb, ribbon.rim_ink.rgb * 1.45, wisp_mix);

    let tendril_rgb = mix(ribbon.body_hdr.rgb * 1.12, ribbon.core_hdr.rgb * 0.86, 0.42);
    let with_tendrils = mix(shaded_body, tendril_rgb, clamp(tendril_mask * 0.86, 0.0, 0.88));

    let core_rgb = ribbon.core_hdr.rgb
        * (0.96 + 0.34 * speed_norm)
        * (0.86 + 0.20 * beat_energy)
        * sun_boost;
    let lit_ribbon = mix(with_tendrils, core_rgb, smoothstep(0.18, 0.76, razor_core));
    let final_hdr = mix(lit_ribbon, ribbon.rim_ink.rgb, ink_weight);

    // AgX highlight compression shoulder keeps outer 12% steel edge bright while mid-body never clips!
    let tone_safe = lake_return(final_hdr, 0.68, max(ribbon.style_cfg.w, 0.80));

    var out: FragmentOutput;
    out.color = vec4<f32>(tone_safe, alpha);
    return out;
}
