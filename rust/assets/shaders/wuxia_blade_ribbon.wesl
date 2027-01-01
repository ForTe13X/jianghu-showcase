// Wave-16 (`W16-3`): Universal Optical-Flow Swept Blade Ribbon Shader (`wuxia_blade_ribbon.wesl`)
// Consumes Houdini 22.0.508 Indie Copernicus 2.0 textures (`rust/assets/vfx/battle/`):
//   - `blade_slash_ink_flow.png` (RGBA8): R = forged-steel leading core, G = ink/qi filament
//     density, B = organic edge-erosion mask, A = alpha falloff.
//   - `blade_slash_flow_uv.png` (RGBA8): RG = optical-flow velocity warp centered at 0.5,
//     B = vorticity / curl detail, A = 1.0.
// Features:
//   - Dual-phase ping-pong optical-flow UV advection (silky fluid curl, zero texture sliding seams)
//   - Blade-tip velocity-driven edge erosion & incandescent forged-steel leading edge sharpening
//   - Per-weapon spectral core/body/sumi-ink uniforms with AgX `lake_return` highlight shoulder
//   - Analytic `fwidth` sumi-ink calligraphy contour (guoman clarity over bright sky & flagstones)
//   - `DEPTH_PREPASS` soft intersection fade eliminating hard floor/table/pillar clipping.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{lights, view},
    view_transformations::depth_ndc_to_view_z,
};

@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct WuxiaBladeRibbonParams {
    // rgb = forged-steel / spectral leading core linear HDR, a = opacity multiplier (0..1)
    core_hdr: vec4<f32>,
    // rgb = billowing wuxia ink / qi mid-ribbon body linear HDR, a = tip_speed_norm (0..1)
    body_hdr: vec4<f32>,
    // rgb = dark sumi-ink outer calligraphy stroke color, a = ink_contour_weight (0..1)
    rim_ink: vec4<f32>,
    // x = sim_time (tick/60), y = optical_flow_strength (0.04..0.18), z = uv_scroll_speed, w = erosion_prog (0..1)
    flow_cfg: vec4<f32>,
    // x = soft_depth_fade_m (0.28), y = core_width (0.14..0.34), z = fwidth_contour_px (1.6), w = lake_return_span (1.35)
    style_cfg: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> ribbon: WuxiaBladeRibbonParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var ink_flow_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var ribbon_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var flow_uv_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var flow_uv_sampler: sampler;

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

    // Precompute derivatives & texture samples in strict WGSL uniform control flow (BEFORE any discard!)
    let uv_dx = dpdx(uv);
    let uv_dy = dpdy(uv);

    let t = ribbon.flow_cfg.x;
    let flow_amp = clamp(ribbon.flow_cfg.y, 0.0, 0.28);
    let scroll_spd = ribbon.flow_cfg.z;
    let erosion_prog = clamp(ribbon.flow_cfg.w, 0.0, 0.98);
    let speed_norm = clamp(ribbon.body_hdr.a, 0.0, 1.0);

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

    // uv.x = 0 (oldest tail) -> 1 (fresh leading blade edge); uv.y = 0 (hilt) -> 1 (blade tip)
    let along = clamp(uv.x, 0.0, 1.0);
    let across = clamp(uv.y, 0.0, 1.0);

    // Smooth calligraphic envelope: crisp forged tip, feathered hilt, velocity-elongated wake
    let tail_fade = smoothstep(0.0, 0.28 + 0.14 * (1.0 - speed_norm), along);
    let lead_cap = 1.0 - smoothstep(0.965, 1.0, along) * 0.35;
    let hilt_fade = smoothstep(0.02, 0.24, across);
    let tip_fade = 1.0 - smoothstep(0.94, 1.0, across);
    let shape_env = tail_fade * lead_cap * hilt_fade * tip_fade;

    // Velocity-driven organic erosion from the trailing tail (`slash.b` + `vorticity`)
    let erode_field = slash.b * 0.72 + vorticity * 0.28;
    let tail_erode_bias = (1.0 - along) * (0.48 + 0.35 * (1.0 - speed_norm)) + erosion_prog * 0.85;
    let raw_mask = slash.a * shape_env * (0.52 + 0.68 * slash.g) - tail_erode_bias * (1.05 - erode_field);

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
    let view_soft = 0.42 + 0.58 * pow(ndotv, 0.45);

    let alpha_body = smoothstep(0.02, 0.02 + mask_fw * 2.2 + 0.14, raw_mask);
    let alpha = clamp(alpha_body * depth_fade * view_soft * ribbon.core_hdr.a, 0.0, 0.96);
    if alpha < 0.015 {
        discard;
    }

    // Analytic `fwidth` sumi-ink calligraphy border hugging the ribbon's outer threshold
    let ink_band = smoothstep(0.01, 0.01 + mask_fw * contour_px, raw_mask)
        * (1.0 - smoothstep(0.05 + mask_fw * contour_px, 0.16 + mask_fw * contour_px * 2.2, raw_mask));
    let ink_weight = clamp(ink_band * ribbon.rim_ink.a * (0.55 + 0.45 * (1.0 - along)), 0.0, 0.92);

    // Sharp forged-steel leading edge concentrating along outer tip (`across -> 0.7..0.96`) & front (`along -> 1.0`)
    let core_w = clamp(ribbon.style_cfg.y, 0.10, 0.45);
    let lead_edge = smoothstep(1.0 - core_w * 1.65, 0.98, along) * smoothstep(0.32, 0.92, across);
    let tip_arc = smoothstep(0.62, 0.94, across) * smoothstep(0.28, 0.95, along);
    let steel_core = clamp(
        (slash.r * 0.65 + lead_edge * 0.75 + tip_arc * 0.45) * (0.55 + 0.75 * speed_norm),
        0.0,
        1.0,
    );

    // Subtle directional sun sheen along the forged-steel edge so slashes integrate with live lighting
    var sun_boost = 1.0;
    if lights.n_directional_lights > 0u {
        let sun_dir = normalize(lights.directional_lights[0].direction_to_light);
        let half_v = normalize(sun_dir + v_dir);
        let spec = pow(clamp(abs(dot(n_w, half_v)), 0.0, 1.0), 12.0);
        sun_boost = 1.0 + spec * 0.32 * steel_core;
    }

    // Layered composition: sumi-ink contour -> billowing wuxia qi/ink body -> forged-steel core
    let filament_luma = 0.68 + 0.56 * slash.g + 0.24 * vorticity;
    let body_rgb = ribbon.body_hdr.rgb * filament_luma;
    let core_rgb = ribbon.core_hdr.rgb * (0.95 + 0.55 * speed_norm) * sun_boost;
    let lit_ribbon = mix(body_rgb, core_rgb, smoothstep(0.22, 0.86, steel_core));
    let final_hdr = mix(lit_ribbon, ribbon.rim_ink.rgb, ink_weight);

    // AgX highlight compression shoulder keeps luminous steel & chromatic qi vibrant with zero whiteout!
    let tone_safe = lake_return(final_hdr, 0.56, max(ribbon.style_cfg.w, 0.65));

    var out: FragmentOutput;
    out.color = vec4<f32>(tone_safe, alpha);
    return out;
}
