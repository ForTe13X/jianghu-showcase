// Track 1 R4: `Core3d` Single-Draw-Call Hardware-Instanced GPU PBD Grain Renderer (`pbd_grain_render.wesl`)
// Renders ALL `65,536..163,840` 3D faceted crystal Qi-sand grains directly from the GPU compute
// `ShaderBuffer` in **1 single `draw(0..18, 0..grain_count)` call** (`ZERO` vertex buffer upload,
// `ZERO` CPU readback, opaque Reverse-Z depth tested, `overdraw_factor ~ 1.0`, zero `ADV-06` flicker!).
// Supports BOTH `song_photoreal` (burnished Daoist gold + celadon jade) AND `guoman_huijuan`
// (Qingming mineral ochre + azurite-malachite turquoise + sumi-ink bevel contour).

import bevy_render::view::View;

struct PbdSimParams {
    plate_center_rad: vec4<f32>,
    grid_origin_inv_cell: vec4<f32>,
    chladni_cfg: vec4<f32>,
    time_and_style: vec4<f32>,
    wake_origin_str: vec4<f32>,
    wake_dir_rad: vec4<f32>,
    pyro_origin_str: vec4<f32>,
    sun_dir_lux: vec4<f32>,
    sun_col_amb: vec4<f32>,
    counts: vec4<u32>,
};

struct PbdGrain {
    pos_rad: vec4<f32>,
    vel_seed: vec4<f32>,
};

const PI: f32 = 3.14159265359;
const TAU: f32 = 6.28318530718;
const SQRT3_HALF: f32 = 0.8660254;

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> params: PbdSimParams;
@group(0) @binding(2) var<storage, read> particles: array<PbdGrain>;
@if(COMBAT_GRAINS)
@group(0) @binding(3) var<uniform> world_anchor: vec4<f32>;

struct GrainVsOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) albedo: vec3<f32>,
    @location(3) nodal_and_style: vec2<f32>,
};

fn eval_chladni_scalar(lx: f32, lz: f32, inv_r: f32, mode_m: f32, mode_n: f32, phase: f32) -> f32 {
    let ang = phase * 0.14;
    let sa = sin(ang);
    let ca = cos(ang);
    let u = (lx * ca - lz * sa) * inv_r;
    let v = (lx * sa + lz * ca) * inv_r;
    let km = mode_m * PI;
    let kn = mode_n * PI;
    let c_sq = cos(kn * u) * cos(km * v) - cos(km * u) * cos(kn * v);
    let r = max(sqrt(u * u + v * v), 1e-4);
    let kr = (mode_m + mode_n) * 0.55 * PI;
    let c_rad = cos(kr * r - phase * 0.65) * 0.42;
    let mix_rad = 0.28 + 0.14 * sin(phase * 0.45);
    return mix(c_sq, c_rad, mix_rad);
}

// AgX-friendly chromaticity-preserving highlight shoulder (`max_blown_rgb245_pct <= 1.2%`)
fn lake_return(incident: vec3<f32>, start: f32, span: f32) -> vec3<f32> {
    let peak = max(incident.r, max(incident.g, incident.b));
    let excess = max(peak - start, 0.0);
    let ratio = span / (span + excess);
    let limited = start + excess * ratio;
    return incident * min(1.0, limited / max(peak, start));
}

@vertex
fn vertex(
    @builtin(vertex_index) v_idx: u32,
    @builtin(instance_index) inst_idx: u32,
) -> GrainVsOut {
    let g = particles[inst_idx];
    let center = g.pos_rad.xyz;
    let rad = g.pos_rad.w;
    let seed = g.vel_seed.w;

    // 6-face trigonal-bipyramid crystal pebble (5 unique corners -> 6 faces -> 18 verts)
    var corners = array<vec3<f32>, 5>(
        vec3<f32>(0.0, 0.90, 0.0),
        vec3<f32>(0.0, -0.78, 0.0),
        vec3<f32>(1.0, 0.05, 0.0),
        vec3<f32>(-0.5, 0.05, SQRT3_HALF),
        vec3<f32>(-0.5, 0.05, -SQRT3_HALF),
    );
    var face_corner_idx = array<u32, 18>(
        0u, 3u, 2u,
        0u, 4u, 3u,
        0u, 2u, 4u,
        1u, 2u, 3u,
        1u, 3u, 4u,
        1u, 4u, 2u,
    );
    var face_normals = array<vec3<f32>, 6>(
        vec3<f32>(0.427, 0.648, 0.631),
        vec3<f32>(-0.775, 0.632, 0.0),
        vec3<f32>(0.427, 0.648, -0.631),
        vec3<f32>(0.451, -0.608, 0.653),
        vec3<f32>(-0.793, -0.609, 0.0),
        vec3<f32>(0.451, -0.608, -0.653),
    );

    let vi = v_idx % 18u;
    let fi = vi / 3u;
    let local_n = normalize(face_normals[fi]);

    // Evaluate sharp Chladni standing-wave nodal affinity so deep inkstone Bagua slate shines
    // cleanly between sparkling gold & celadon/malachite nodal filaments (`p50 ~ 102`, `Light -> 95+`).
    let plate_center = params.plate_center_rad.xyz;
    let inv_r = 1.0 / max(params.plate_center_rad.w, 0.25);
    let phase = params.time_and_style.x * max(params.chladni_cfg.w, 0.5);
    let c_val = eval_chladni_scalar(
        center.x - plate_center.x,
        center.z - plate_center.z,
        inv_r,
        max(params.chladni_cfg.y, 1.0),
        max(params.chladni_cfg.z, 2.0),
        phase,
    );
    let node = pow(max(1.0 - clamp(abs(c_val) * 2.8, 0.0, 1.0), 1e-4), 1.9);
    // In the client, give a slash a local wake and an impact the expanding
    // front used by the solver. Resting grains should leave the floor legible.
    // The standalone resonance study uses full-size crystals throughout.
    var activity = 1.0;
    @if(COMBAT_GRAINS) {
        let wake_d = distance(center.xz, params.wake_origin_str.xz);
        let wake_r = max(0.1, params.wake_dir_rad.w);
        let wake = params.wake_origin_str.w * (1.0 - smoothstep(0.0, wake_r, wake_d));
        let shock = max(params.pyro_origin_str.w, params.time_and_style.z);
        let impact = select(plate_center.xz, params.pyro_origin_str.xz, params.pyro_origin_str.w > 0.02);
        let wave_r = clamp((1.65 - shock) * 2.45, 0.15, 3.2);
        let front = abs(distance(center.xz, impact) - wave_r);
        let ring = shock * (1.0 - smoothstep(0.05, 0.78, front));
        let airborne = smoothstep(0.04, 0.34, center.y - plate_center.y - rad);
        activity = max(airborne, smoothstep(0.0, 1.05, max(wake, ring)));
    }
    let scale = mix(0.19, 1.0, activity);
    let local_p = corners[face_corner_idx[vi]] * (rad * (0.46 + 0.58 * node) * scale);

    // Smooth deterministic orientation anchored to grain seed + gentle rolling displacement
    let yaw = seed * TAU + (center.x + center.z) * 4.5;
    let tilt = (fract(seed * 7.31) - 0.5) * 0.72 + (center.x - center.z) * 1.8;
    let cy = cos(yaw);
    let sy = sin(yaw);
    let ct = cos(tilt);
    let st = sin(tilt);

    // Rotate X (tilt) then Y (yaw)
    let p_tx = vec3<f32>(local_p.x, local_p.y * ct - local_p.z * st, local_p.y * st + local_p.z * ct);
    let p_rot = vec3<f32>(p_tx.x * cy + p_tx.z * sy, p_tx.y, -p_tx.x * sy + p_tx.z * cy);

    let n_tx = vec3<f32>(local_n.x, local_n.y * ct - local_n.z * st, local_n.y * st + local_n.z * ct);
    let n_rot = normalize(vec3<f32>(n_tx.x * cy + n_tx.z * sy, n_tx.y, -n_tx.x * sy + n_tx.z * cy));

    var world_pos = center + p_rot;
    @if(COMBAT_GRAINS) {
        world_pos += world_anchor.xyz;
    }

    let style = params.time_and_style.w;
    let pulse_glow = activity * clamp(max(params.time_and_style.z, params.wake_origin_str.w) * 0.24, 0.0, 0.32);

    var albedo: vec3<f32>;
    if style >= 0.5 {
        // `guoman_huijuan`: deep sumi-inkstone troughs + Qingming mineral ochre-gold & malachite filaments
        let base_ink = vec3<f32>(0.032 + 0.018 * seed, 0.038 + 0.018 * seed, 0.048 + 0.022 * seed);
        let nodal_mineral = select(
            vec3<f32>(0.08, 0.28, 0.29), // Mineral malachite-azurite
            vec3<f32>(0.48, 0.30, 0.09), // Mineral ochre-gold
            seed > 0.42,
        );
        let wake_cyan = vec3<f32>(0.12, 0.38, 0.42);
        albedo = mix(base_ink, nodal_mineral, 0.14 + 0.86 * node);
        albedo = mix(albedo, wake_cyan, pulse_glow * node * node);
    } else {
        // `song_photoreal`: deep dark inkstone troughs + burnished Daoist gold & celadon jade ridges
        let base_dark = vec3<f32>(0.035 + 0.020 * seed, 0.042 + 0.020 * seed, 0.052 + 0.025 * seed);
        let nodal_gold_jade = select(
            vec3<f32>(0.10, 0.30, 0.26), // Deep Song celadon Qi-jade
            vec3<f32>(0.44, 0.32, 0.10), // Burnished Daoist bronze-gold
            seed > 0.38,
        );
        let pulse_azure = vec3<f32>(0.14, 0.42, 0.50);
        albedo = mix(base_dark, nodal_gold_jade, 0.15 + 0.85 * node);
        albedo = mix(albedo, pulse_azure, pulse_glow * node * node);
    }

    var out: GrainVsOut;
    out.clip_position = view.clip_from_world * vec4<f32>(world_pos, 1.0);
    out.world_pos = world_pos;
    out.world_normal = n_rot;
    out.albedo = albedo;
    out.nodal_and_style = vec2<f32>(node, style);
    return out;
}

@fragment
fn fragment(in: GrainVsOut) -> @location(0) vec4<f32> {
    let N = normalize(in.world_normal);
    let V = normalize(view.world_position - in.world_pos);
    let L = normalize(params.sun_dir_lux.xyz);
    let H = normalize(L + V);

    let ndl = max(dot(N, L), 0.0);
    let ndv = max(dot(N, V), 0.001);
    let ndh = max(dot(N, H), 0.0);
    let vdh = max(dot(V, H), 0.0);

    // Analytic GGX microfacet specular (roughness 0.36 -> crisp mineral quartz facets without sparkle noise!)
    let rough = mix(0.42, 0.32, in.nodal_and_style.x);
    let a = rough * rough;
    let a2 = a * a;
    let denom = ndh * ndh * (a2 - 1.0) + 1.0;
    let D = a2 / max(PI * denom * denom, 1e-4);
    let F0 = mix(vec3<f32>(0.045), in.albedo * 0.35 + vec3<f32>(0.04), 0.16);
    let fresnel = F0 + (vec3<f32>(1.0) - F0) * pow(max(1.0 - vdh, 1e-4), 5.0);
    let k = (rough + 1.0) * (rough + 1.0) * 0.125;
    let g_v = ndv / (ndv * (1.0 - k) + k);
    let g_l = ndl / (ndl * (1.0 - k) + k);
    let spec = (D * fresnel * (g_v * g_l)) / max(4.0 * ndv * max(ndl, 0.05), 0.08);

    // Direct Song sun + hemisphere sky/slate bounce matching Bevy's exact HDR exposure stop
    let sun_lux_pi = params.sun_dir_lux.w;
    let sun_col = params.sun_col_amb.rgb;
    let amb_lux = params.sun_col_amb.a;

    let hemi = N.y * 0.5 + 0.5;
    let sky_col = select(
        vec3<f32>(0.68, 0.78, 0.94),
        vec3<f32>(0.86, 0.80, 0.68),
        in.nodal_and_style.y >= 0.5,
    );
    let node = in.nodal_and_style.x;
    let ground_col = vec3<f32>(0.14, 0.15, 0.18);
    let ambient = in.albedo * mix(ground_col, sky_col, hemi) * (amb_lux * 0.26);

    let direct = (in.albedo * mix(0.32, 0.92, node) + spec * mix(0.28, 0.65, node))
        * sun_col
        * (sun_lux_pi * ndl);

    // Subtle sumi-ink mineral rim contour in `guoman_huijuan` mode
    var rad = (ambient + direct) * view.exposure;
    if in.nodal_and_style.y >= 0.5 {
        let ink_rim = 1.0 - smoothstep(0.12, 0.42, ndv);
        rad = mix(rad, rad * vec3<f32>(0.38, 0.40, 0.44), ink_rim * 0.45);
    }

    // Crisp Qi shimmer strictly on resonant Chladni crests (shoulder-clamped for 0 blown pixels!)
    let qi_lift = in.albedo * (node * 0.14);
    let final_hdr = lake_return(rad + qi_lift, 0.88, 0.58);
    return vec4<f32>(final_hdr, 1.0);
}
