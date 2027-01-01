// Wave-16 (`W16-3`) + Wave-21 (`W21-2` FORMA `MmflSP0Q3Yo`):
// Universal Air-Refraction Shockwave & Detached Convex-Front `剑气` Arc Shader (`wuxia_shockwave_refract.wesl`)
// Consumes Houdini 22.0.508 Indie Copernicus 2.0 textures (`rust/assets/vfx/battle/`):
//   - `qi_shockwave_refract.png` (RGBA8): RG = OpenGL radial refraction normal centered at 0.5,
//     B = razor shockwave rim mask, A = smooth radial falloff.
//   - `forma_edge_streak_erosion.png` (RGBA8): R = razor convex-front density, G = Worley/FBM rear
//     erosion mask, B = directional streak filaments, A = combined front + eroding wake envelope.
//   - `forma_qi_tendrils_alpha.png` (RGBA8): fine branching outer-rim qi tendrils for sword waves.
// Modes (`forma_arc_cfg.x`):
//   - `arc_mode < 0.5`: Subtle razor-thin refractive Mach shock-ripple (`0.045..0.075`, `alpha <= 0.36`,
//     breaking flat concentric white rings with tangential Fresnel glint & streak modulation).
//   - `arc_mode >= 0.5`: Detached FORMA "Tight Convex Front, Eroding Wispy Wake" `剑气` crescent wave
//     launched on `Light3` / `Heavy` / `Riposte` / `Ultimate` finishers!

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{lights, view},
    view_transformations::depth_ndc_to_view_z,
};

@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct WuxiaShockwaveRefractParams {
    // rgb = primary leading-core / shockwave chromatic rim color (linear HDR), a = opacity multiplier (0..1)
    rim_hdr: vec4<f32>,
    // rgb = secondary mid_hue / chromatic dispersion tint, a = chromatic_split_uv (0.008..0.036)
    chroma_hdr: vec4<f32>,
    // x = progress (0..1 expansion/travel), y = ring_thickness (0.045..0.075), z = refract_strength (0.15..0.85), w = sim_time
    wave_cfg: vec4<f32>,
    // x = soft_depth_fade_m (0.38), y = fresnel_power (2.0), z = heat_shimmer_freq (14.0), w = lake_return_span (1.20)
    fade_cfg: vec4<f32>,
    // x = arc_mode (0.0 radial shock-ripple, 1.0 detached convex-front sword wave), y = arc_half_angle_rad,
    // z = outer_tendril_weight (0..1), w = outer_wisp_darken (0..1)
    forma_arc_cfg: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> shock: WuxiaShockwaveRefractParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var refract_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var refract_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var arc_erosion_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var arc_erosion_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var arc_tendrils_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var arc_tendrils_sampler: sampler;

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

    // Precompute derivatives & ALL texture samples in strict WGSL uniform control flow!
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

    // FORMA detached convex-front sword-wave (`剑气`) coordinates: +X forward travel, angular crescent sweep
    let arc_half_ang = clamp(shock.forma_arc_cfg.y, 0.55, 1.55);
    let crest_r = mix(0.56, 0.90, prog) - 0.08 * pow(clamp(abs(angle) / arc_half_ang, 0.0, 1.0), 2.0);
    let behind_crest = crest_r - r;
    let wake_depth = mix(0.40, 0.54, 1.0 - prog * 0.35);
    let arc_u = fract((angle / (arc_half_ang * 2.0) + 0.5) * 1.60 - t * 1.15);
    let arc_v = clamp(behind_crest / wake_depth, 0.002, 0.998);
    let arc_erosion_s = textureSampleGrad(
        arc_erosion_tex,
        arc_erosion_sampler,
        vec2<f32>(arc_u, arc_v),
        uv_dx,
        uv_dy,
    );
    let arc_tendril_s = textureSampleGrad(
        arc_tendrils_tex,
        arc_tendrils_sampler,
        vec2<f32>(fract(arc_u * 1.55 + t * 0.35), clamp(arc_v * 1.65, 0.002, 0.998)),
        uv_dx,
        uv_dy,
    );

    // Unpack OpenGL radial refraction normal from RG (centered at 0.5)
    let n_xy = (base_s.rg * 2.0 - vec2<f32>(1.0)) * refract_amp;
    let n_z = sqrt(max(1.0 - dot(n_xy, n_xy), 0.08));
    let refract_n_ts = normalize(vec3<f32>(n_xy, n_z));

    // Expanding razor-thin Mach wavefront ring modulated by Houdini B rim mask + organic streak breakup
    // (eliminating flat opaque white concentric arcade rings!)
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

    // Mode 0 (Radial): subtle tangential organic breakup + Fresnel lensing, strictly capped `<= 0.36`
    let radial_breakup = 0.56 + 0.44 * sin(angle * 7.0 + t * 8.0) * 0.35 + 0.28 * arc_erosion_s.b;
    let wave_mask = (analytic_ring * (0.36 + 0.64 * tex_rim) * clamp(radial_breakup, 0.45, 1.05)
        + inner_wake * 0.035 * base_s.a)
        * outer_clip
        * life_fade
        * depth_fade;
    let edge_energy = 0.26 + 0.74 * fresnel;
    let radial_alpha = clamp(wave_mask * edge_energy * shock.rim_hdr.a * 0.68, 0.0, 0.36);

    // Mode 1 (Detached FORMA "Tight Convex Front, Eroding Wispy Wake" `剑气` crescent arc):
    let ang_norm = clamp(abs(angle) / arc_half_ang, 0.0, 1.5);
    let ang_env = (1.0 - smoothstep(0.58, 1.0, ang_norm)) * smoothstep(0.0, 0.22, 1.0 - ang_norm * 0.70);
    let front_cut = smoothstep(-0.022, 0.006, behind_crest) * (1.0 - smoothstep(wake_depth * 0.88, wake_depth, behind_crest));
    let front_core = front_cut
        * (1.0 - smoothstep(0.015, 0.14, arc_v))
        * (0.65 + 0.55 * arc_erosion_s.r)
        * ang_env;
    let rear_erode_thresh = smoothstep(0.08, 0.92, arc_v) * (0.52 + 0.44 * prog) + prog * 0.36;
    let erosion_noise = arc_erosion_s.g * 0.68 + arc_erosion_s.b * 0.32;
    let wake_alpha = front_cut
        * smoothstep(rear_erode_thresh - 0.12, rear_erode_thresh + 0.16, erosion_noise)
        * pow(clamp(1.0 - arc_v, 0.0, 1.0), 1.45)
        * (0.55 + 0.45 * arc_erosion_s.a)
        * ang_env;
    let tendril_w = clamp(shock.forma_arc_cfg.z, 0.0, 1.0);
    let arc_tendrils = front_cut
        * (1.0 - smoothstep(0.04, 0.24, arc_v))
        * smoothstep(0.30, 0.76, max(arc_tendril_s.r, arc_tendril_s.a))
        * tendril_w
        * ang_env;
    let arc_life = (1.0 - smoothstep(0.58, 1.0, prog)) * smoothstep(0.0, 0.07, prog + 0.04);
    let arc_mask = max(wake_alpha * 0.78, front_core * 0.96) + arc_tendrils * 0.64;
    let arc_alpha = clamp(
        arc_mask * arc_life * depth_fade * min(shock.rim_hdr.a * 2.25, 0.84),
        0.0,
        0.84,
    );

    let is_arc = step(0.5, shock.forma_arc_cfg.x);
    let alpha = mix(radial_alpha, arc_alpha, is_arc);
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

    // Mode 0 color: crisp chromatic Fresnel dispersion + solar specular glint strictly on Mach crest
    let chroma_vec = vec3<f32>(rim_r, rim_g, rim_b);
    let radial_col = shock.rim_hdr.rgb * (0.42 + 0.82 * analytic_ring)
        + shock.chroma_hdr.rgb * chroma_vec * (0.38 + 0.72 * fresnel) * analytic_ring
        + sun_glint_col * (sun_spec * (0.75 + 0.65 * fresnel) * analytic_ring);

    // Mode 1 color: 3-tier FORMA sword-wave palette (dark ink wake -> mid_hue streaks -> white-hot convex front!)
    let wisp_dark = clamp(shock.forma_arc_cfg.w, 0.15, 0.95);
    let wake_col = mix(
        shock.chroma_hdr.rgb * (0.45 + 0.65 * arc_erosion_s.b),
        shock.chroma_hdr.rgb * 0.12,
        clamp(pow(arc_v, 1.1) * wisp_dark, 0.0, 0.82),
    );
    let tendril_col = mix(shock.chroma_hdr.rgb * 1.15, shock.rim_hdr.rgb * 0.92, 0.48);
    let arc_body = mix(wake_col, tendril_col, clamp(arc_tendrils * 0.85, 0.0, 0.88));
    let arc_col = mix(
        arc_body,
        shock.rim_hdr.rgb * (1.05 + 0.25 * sun_spec),
        smoothstep(0.18, 0.76, front_core),
    );

    let combined_col = mix(radial_col, arc_col, is_arc);
    let tone_safe = lake_return(combined_col, 0.62, max(shock.fade_cfg.w, 0.68));

    var out: FragmentOutput;
    out.color = vec4<f32>(tone_safe, alpha);
    return out;
}
