// Wave-16 (`W16-3`): Universal Air-Refraction & Chromatic Fresnel Shockwave Shader (`wuxia_shockwave_refract.wesl`)
// Consumes Houdini 22.0.508 Indie Copernicus 2.0 `qi_shockwave_refract.png` (`512x512` RGBA8):
//   - RG = OpenGL radial refraction normal centered at 0.5 (`(rg * 2.0 - 1.0)`)
//   - B  = razor shockwave rim mask
//   - A  = smooth radial falloff
// Features:
//   - Expanding radial air-refraction distortion lensing with time-modulated heat/qi shimmer
//   - Restrained chromatic Fresnel rim dispersion (`R/G/B` radial micro-split)
//   - Directional live Northern Song sun glint along refractive wavefront slope
//   - `DEPTH_PREPASS` soft ground/wall intersection fade & AgX `lake_return` highlight shoulder.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{lights, view},
    view_transformations::depth_ndc_to_view_z,
};

@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct WuxiaShockwaveRefractParams {
    // rgb = primary shockwave chromatic rim color (linear HDR), a = opacity multiplier (0..1)
    rim_hdr: vec4<f32>,
    // rgb = secondary chromatic dispersion / warm-cool split tint, a = chromatic_split_uv (0.008..0.036)
    chroma_hdr: vec4<f32>,
    // x = progress (0..1 radial expansion), y = ring_thickness (0.08..0.28), z = refract_strength (0.15..0.85), w = sim_time
    wave_cfg: vec4<f32>,
    // x = soft_depth_fade_m (0.38), y = fresnel_power (2.0), z = heat_shimmer_freq (14.0), w = lake_return_span (1.20)
    fade_cfg: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> shock: WuxiaShockwaveRefractParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var refract_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var refract_sampler: sampler;

// Scalar AgX highlight-compression shoulder preventing blown-out white rings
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

    // Precompute derivatives & all texture samples in strict WGSL uniform control flow!
    let uv_dx = dpdx(uv);
    let uv_dy = dpdy(uv);

    let prog = clamp(shock.wave_cfg.x, 0.0, 1.0);
    // W16 R2-2 (`P0-2a`): Razor-thin Mach shockwave band (`0.045..0.075`) — zero thick frosted fog doughnuts!
    let ring_thick = clamp(shock.wave_cfg.y, 0.045, 0.075);
    let refract_amp = clamp(shock.wave_cfg.z, 0.0, 1.0);
    let t = shock.wave_cfg.w;

    let centered = (uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let r = length(centered);
    let r_dir = centered / max(r, 1e-4);
    let angle = atan2(centered.y, centered.x);

    // Subtle radial heat/qi shimmer perturbing Houdini refraction UVs along the wavefront
    let shimmer_freq = max(shock.fade_cfg.z, 4.0);
    let shimmer = sin(r * shimmer_freq - t * 11.0 + cos(angle * 6.0 + t * 3.5) * 1.4) * 0.012 * refract_amp;
    let sample_uv = clamp(uv + r_dir * shimmer, vec2<f32>(0.002), vec2<f32>(0.998));

    let split = clamp(shock.chroma_hdr.a, 0.0, 0.045) * (1.0 - prog * 0.55);
    let uv_r = clamp(sample_uv + r_dir * split, vec2<f32>(0.002), vec2<f32>(0.998));
    let uv_b = clamp(sample_uv - r_dir * split, vec2<f32>(0.002), vec2<f32>(0.998));

    let base_s = textureSampleGrad(refract_tex, refract_sampler, sample_uv, uv_dx, uv_dy);
    let split_r = textureSampleGrad(refract_tex, refract_sampler, uv_r, uv_dx, uv_dy);
    let split_b = textureSampleGrad(refract_tex, refract_sampler, uv_b, uv_dx, uv_dy);

    // Unpack OpenGL radial refraction normal from RG (centered at 0.5)
    let n_xy = (base_s.rg * 2.0 - vec2<f32>(1.0)) * refract_amp;
    let n_z = sqrt(max(1.0 - dot(n_xy, n_xy), 0.08));
    let refract_n_ts = normalize(vec3<f32>(n_xy, n_z));

    // Expanding razor-thin Mach wavefront ring modulated by Houdini B rim mask + A radial falloff
    let ring_radius = mix(0.22, 0.90, prog);
    let ring_dist = abs(r - ring_radius);
    let analytic_ring = 1.0 - smoothstep(ring_thick * 0.14, ring_thick, ring_dist);
    let inner_wake = smoothstep(max(ring_radius - ring_thick * 1.15, 0.0), ring_radius, r)
        * (1.0 - smoothstep(ring_radius, min(ring_radius + ring_thick * 0.45, 1.0), r));
    let outer_clip = 1.0 - smoothstep(0.88, 0.995, r);
    let life_fade = (1.0 - smoothstep(0.62, 1.0, prog)) * smoothstep(0.0, 0.06, prog + 0.04);

    let rim_r = split_r.b;
    let rim_g = base_s.b;
    let rim_b = split_b.b;
    let tex_rim = (rim_r + rim_g + rim_b) * (1.0 / 3.0);

    // Soft scene-depth intersection fade (`DEPTH_PREPASS`) for clean ground/pillar contact
    var depth_fade = 1.0;
    @if(DEPTH_PREPASS) {
        let scene_d = prepass_depth(in.position, 0u);
        if scene_d > 0.0 && scene_d < 0.999999 {
            let scene_vz = depth_ndc_to_view_z(scene_d);
            let frag_vz = depth_ndc_to_view_z(in.position.z);
            let delta_z = frag_vz - scene_vz;
            depth_fade = smoothstep(0.02, max(shock.fade_cfg.x, 0.10), max(delta_z, 0.0));
        }
    }

    // View-space Fresnel rim + refractive normal bend
    let n_w = normalize(in.world_normal + vec3<f32>(0.0, 1e-4, 0.0));
    let up_ref = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(n_w.y) > 0.96);
    let t_w = normalize(cross(up_ref, n_w));
    let b_w = normalize(cross(n_w, t_w));
    let bent_n = normalize(t_w * refract_n_ts.x + b_w * refract_n_ts.y + n_w * refract_n_ts.z);
    let v_dir = normalize(view.world_position - in.world_position.xyz);
    let fresnel_pow = clamp(shock.fade_cfg.y, 1.0, 4.5);
    let fresnel = pow(1.0 - clamp(abs(dot(bent_n, v_dir)), 0.0, 1.0), fresnel_pow);

    // Cut interior wake opacity by -85% (`0.045` vs legacy `0.30`) and strictly cap peak alpha `<= 0.36`
    // so only the razor refractive Mach edge & chromatic Fresnel glint read cleanly over combat!
    let wave_mask = (analytic_ring * (0.42 + 0.68 * tex_rim) + inner_wake * 0.045 * base_s.a)
        * outer_clip
        * life_fade
        * depth_fade;
    let edge_energy = 0.32 + 0.68 * fresnel;
    let alpha = clamp(wave_mask * edge_energy * shock.rim_hdr.a * 0.72, 0.0, 0.36);
    if alpha < 0.012 {
        discard;
    }

    // Pure radial solar specular edge glint riding the Houdini refraction slope (zero muddy gray fill!)
    var sun_spec = 0.0;
    var sun_glint_col = vec3<f32>(1.0, 0.96, 0.88);
    if lights.n_directional_lights > 0u {
        let sun_dir = normalize(lights.directional_lights[0].direction_to_light);
        let half_v = normalize(sun_dir + v_dir);
        sun_spec = pow(clamp(abs(dot(bent_n, half_v)), 0.0, 1.0), 32.0) * refract_amp;
        let raw_sun = lights.directional_lights[0].color.rgb;
        let max_s = max(raw_sun.r, max(raw_sun.g, raw_sun.b));
        if max_s > 0.01 {
            sun_glint_col = raw_sun / max_s;
        }
    }

    // Crisp chromatic Fresnel dispersion + solar specular glint gated strictly to the razor Mach crest
    let chroma_vec = vec3<f32>(rim_r, rim_g, rim_b);
    let rim_col = shock.rim_hdr.rgb * (0.45 + 0.85 * analytic_ring)
        + shock.chroma_hdr.rgb * chroma_vec * (0.40 + 0.75 * fresnel) * analytic_ring
        + sun_glint_col * (sun_spec * (0.75 + 0.65 * fresnel) * analytic_ring);

    let tone_safe = lake_return(rim_col, 0.56, max(shock.fade_cfg.w, 0.60));

    var out: FragmentOutput;
    out.color = vec4<f32>(tone_safe, alpha);
    return out;
}
