// M87 `AFTERLIGHT` Volumetric Sunbeam & Sandalwood Incense Light Shaft Shader
// Transfers Report 58 Jorge Jimenez Interleaved Gradient Noise (`IGN`) dithering +
// M85 deterministic `u32` PCG wisps + smooth Fresnel silhouette feathering + `DepthPrepass`
// soft scene-depth intersection fade so diagonal Song sunbeams & incense plumes have zero hard edges!
import bevy_pbr::render::forward_io::{FragmentOutput, VertexOutput};
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::depth_ndc_to_view_z;

@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct SongVolumetricShaftParams {
    // rgb = linear light-shaft color tint, a = peak opacity (0.04..0.18)
    tint_opacity: vec4<f32>,
    // x = time_sec, y = upward_scroll_speed, z = wisp_noise_scale, w = fresnel_power
    anim_params: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> shaft_cfg: SongVolumetricShaftParams;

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

// Report 58 Jorge Jimenez (CoD:AW 2014) Interleaved Gradient Noise (`IGN`) for band-free volumetrics
fn jimenez_ign(frag_xy: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(frag_xy, vec2(0.06711056, 0.00583715))));
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let t = shaft_cfg.anim_params.x;
    let scroll = shaft_cfg.anim_params.y;
    let nscale = max(shaft_cfg.anim_params.z, 1.0);
    let fpow = max(shaft_cfg.anim_params.w, 1.0);

    let wp = in.world_position.xyz;
    let wn = normalize(in.world_normal);
    let v_dir = normalize(view.world_position - wp);

    // Soft grazing-angle view attenuation reaches zero cleanly inside the cone silhouette
    // (eliminates hard geometric tube/cone borders from every camera elevation!)
    let ndotv = abs(dot(wn, v_dir));
    let edge_fade = pow(smoothstep(0.12, 0.96, ndotv), fpow);

    // Smooth longitudinal beam fade at window aperture (top) and floor dissipation (bottom)
    let uv = in.uv;
    let v_fade = smoothstep(0.0, 0.30, uv.y) * smoothstep(1.0, 0.22, uv.y);

    // Soft scene-depth intersection fade against floors, columns, tables, and actors
    var depth_fade = 1.0;
    @if(DEPTH_PREPASS) {
        let scene_depth = prepass_depth(in.position, 0u);
        if scene_depth > 0.0 {
            let scene_vz = depth_ndc_to_view_z(scene_depth);
            let frag_vz = depth_ndc_to_view_z(in.position.z);
            let delta_z = frag_vz - scene_vz;
            depth_fade = smoothstep(0.04, 0.85, max(delta_z, 0.0));
        }
    }

    // Dual-layer floating incense wisps & sunlit dust motes (deterministic u32 PCG)
    let p1 = vec2(wp.x * 0.65 + wp.z * 0.75, wp.y * 0.90) * nscale - vec2(t * 0.08, t * scroll);
    let p2 = vec2(wp.x * -0.55 + wp.z * 0.83, wp.y * 1.45) * (nscale * 1.65) + vec2(t * 0.11, -t * scroll * 1.35);
    let wisp = vnoise(p1) * 0.62 + vnoise(p2) * 0.38;
    let dust_shimmer = 0.62 + 0.52 * smoothstep(0.28, 0.84, wisp);

    // Distance softness so camera walking straight through a shaft never pops harshly
    let cam_dist = length(view.world_position - wp);
    let near_fade = smoothstep(0.85, 2.55, cam_dist);

    // Jimenez IGN sub-LSB dither removes subtle 8-bit volumetric alpha staircase banding
    let ign = jimenez_ign(in.position.xy) - 0.5;
    let base_alpha = shaft_cfg.tint_opacity.a * edge_fade * v_fade * depth_fade * dust_shimmer * near_fade;
    let alpha = clamp(base_alpha + ign * (1.25 / 255.0), 0.0, 0.18);

    let rgb = shaft_cfg.tint_opacity.rgb * (0.90 + 0.16 * wisp);
    var out: FragmentOutput;
    out.color = vec4<f32>(rgb, alpha);
    return out;
}
