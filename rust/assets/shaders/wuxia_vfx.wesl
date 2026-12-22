import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

struct WuxiaVfxParams {
    core_hdr: vec4<f32>,      // rgb = linear HDR core color, a = opacity
    rim_color: vec4<f32>,     // rgb = dark sumi-ink outer stroke / urgent edge color, a = ink_width
    scroll_params: vec4<f32>, // x = scroll_u, y = scroll_v, z = noise_scale, w = phase_time
    shape_params: vec4<f32>,  // x = erosion or fill_prog (0..1), y = mode (0=streak,1=ring,2=beam,3=tg_circle,4=tg_cone,5=pool,6=vortex,7=fresnel_shell), z = edge_soft, w = half_arc_rad
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> fx: WuxiaVfxParams;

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

fn fbm(p: vec2<f32>) -> f32 {
    var acc = vnoise(p) * 0.56;
    acc += vnoise(p * 2.12 + vec2(7.3, 1.9)) * 0.29;
    acc += vnoise(p * 4.35 + vec2(2.1, 11.4)) * 0.15;
    return acc;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = fx.scroll_params.w;
    let uv = in.uv;
    let mode = fx.shape_params.y;

    // Mode 2: Vertical soft-faded silk-shimmer loot light pillar (zero blunt top/bottom cutoff)
    if (mode >= 1.5 && mode < 2.5) {
        let h = clamp(uv.y, 0.0, 1.0); // 0 = chest mouth base, 1 = soaring vanishing sky tip
        let base_in = smoothstep(0.0, 0.07, h);
        let top_out = pow(clamp(1.0 - h, 0.0, 1.0), 2.38);
        let n_silk = fbm(vec2(uv.x * fx.scroll_params.z, h * 3.8 - t * fx.scroll_params.y));
        let ribbon_a = pow(sin(uv.x * 18.849556 + n_silk * 2.5 - t * 1.4) * 0.5 + 0.5, 1.9);
        let ribbon_b = pow(sin(uv.x * 31.415926 - n_silk * 1.9 + t * 2.1) * 0.5 + 0.5, 2.6);
        let shimmer = 0.42 + 0.42 * ribbon_a + 0.28 * ribbon_b;
        let erode = clamp(1.0 - fx.shape_params.x * (0.55 + 0.45 * h), 0.0, 1.0);
        // View-dependent grazing softness along vertical cylinder silhouette
        let nrm_xz = normalize(vec2(in.world_normal.x, in.world_normal.z) + vec2(0.0001, 0.0));
        let v_to_cam = view.world_position - in.world_position.xyz;
        let cam_xz = normalize(vec2(v_to_cam.x, v_to_cam.z) + vec2(0.0001, 0.0));
        let facing = pow(clamp(abs(dot(nrm_xz, cam_xz)), 0.0, 1.0), 0.78);
        let alpha = base_in * top_out * shimmer * facing * erode * fx.core_hdr.a;
        if (alpha < 0.015) {
            discard;
        }
        let hot_base = pow(clamp(1.0 - h, 0.0, 1.0), 3.4);
        let rgb = mix(fx.rim_color.rgb, fx.core_hdr.rgb, clamp(0.45 + 0.55 * ribbon_a, 0.0, 1.0))
            * (0.76 + 0.74 * hot_base + 0.28 * ribbon_b);
        return vec4(rgb, alpha);
    }

    // Mode 5: Physically Grounded Translucent Substance Surface Pool (keeps stone/terrain visible underneath!)
    if (mode >= 4.5 && mode < 5.5) {
        let p = (uv - vec2(0.5)) * 2.0;
        let r = length(p);
        let wobble = fbm(p * 3.4 + vec2(t * 0.35, -t * 0.28)) * 0.22;
        let edge = 1.0 - smoothstep(0.60, 0.94, r + wobble - 0.06);
        if (edge < 0.025) {
            discard;
        }
        // Dual-frequency organic ripples + fine specular caustic filaments (never an opaque cream blob!)
        let q = vec2(
            fbm(p * fx.scroll_params.z + vec2(t * fx.scroll_params.x, t * fx.scroll_params.y)),
            fbm(p * fx.scroll_params.z * 1.55 + vec2(-t * fx.scroll_params.y * 0.75, t * fx.scroll_params.x * 1.05) + vec2(4.2, 1.7)),
        );
        let detail = fbm(p * fx.scroll_params.z * 1.9 + q * 2.1 - vec2(t * 0.75, -t * 0.55));
        let ridge = 1.0 - abs(detail * 2.0 - 1.0);
        let caustic = pow(clamp(sin((r * 13.0 - t * 3.8) + detail * 5.6) * 0.5 + 0.5, 0.0, 1.0), 4.2) * ridge;
        let rim_film = smoothstep(0.54, 0.86, r + wobble * 0.55) * edge;
        let fade_out = clamp(1.0 - fx.shape_params.x, 0.0, 1.0);
        // Subtle semi-transparent film preserving cobblestones beneath while catching sharp edge/caustic glints
        let alpha = clamp((0.26 + 0.34 * detail + 0.38 * caustic + 0.16 * rim_film) * edge * fade_out * fx.core_hdr.a, 0.0, 0.72);
        if (alpha < 0.025) {
            discard;
        }
        let body = mix(fx.rim_color.rgb, fx.core_hdr.rgb, clamp(0.24 + 0.56 * detail, 0.0, 1.0));
        let glint = mix(fx.core_hdr.rgb, vec3(1.15, 1.12, 1.08), 0.28) * (0.62 * caustic + 0.16 * rim_film);
        let final_rgb = body + glint;
        return vec4(final_rgb, alpha);
    }

    // Mode 7: Soft Fresnel Ink-Ribbon Translucent Qi Dome / Energy Shell
    // Hollow translucent center keeps combatants & plaza ground crisp while rim sweeps sumi-ink ribbons!
    if (mode >= 6.5) {
        let wn = normalize(in.world_normal);
        let v_dir = normalize(view.world_position - in.world_position.xyz);
        let ndotv = clamp(abs(dot(wn, v_dir)), 0.0, 1.0);
        let fresnel = pow(1.0 - ndotv, 1.85);

        let swirl_u = uv.x * fx.scroll_params.z + uv.y * 2.2 - t * fx.scroll_params.x;
        let swirl_v = uv.y * fx.scroll_params.z * 0.85 - t * fx.scroll_params.y;
        let warp = fbm(vec2(swirl_u * 0.65, swirl_v * 0.75));
        let ribbon = fbm(vec2(swirl_u + warp * 1.45, swirl_v - warp * 0.95));
        let brush_band = smoothstep(0.32, 0.82, ribbon);

        let erode = clamp(fx.shape_params.x, 0.0, 0.94);
        let soft = max(fx.shape_params.z, 0.10);
        let life_mask = smoothstep(erode, erode + soft, ribbon * 0.72 + fresnel * 0.58);
        let pole_fade = smoothstep(0.02, 0.16, uv.y) * smoothstep(0.98, 0.80, uv.y);

        // Keep center hollow (~0.04 wispy veil), peak softly along Fresnel ink rim (max alpha 0.54)
        let shell_a = (0.04 + fresnel * (0.48 + 0.34 * brush_band)) * life_mask * pole_fade * fx.core_hdr.a;
        let alpha = clamp(shell_a, 0.0, 0.54);
        if (alpha < 0.015) {
            discard;
        }
        // Dark sumi-ink inner edge framing a clean saturated chromatic rim (zero blown-out white!)
        let ink_w = clamp(fx.rim_color.a, 0.08, 0.45);
        let body_t = smoothstep(0.18 + ink_w * 0.35, 0.76, fresnel * 0.75 + brush_band * 0.45);
        let rgb = mix(fx.rim_color.rgb, fx.core_hdr.rgb, body_t) * (0.78 + 0.38 * fresnel);
        return vec4(rgb, alpha);
    }

    // Mode 6: Volumetric Domain-Warped Swirling Vortex / Flame Plume / Storm Tornado / Incense Smoke
    if (mode >= 5.5) {
        let h = clamp(uv.y, 0.0, 1.0);
        let base_in = smoothstep(0.0, 0.12, h);
        let top_out = pow(clamp(1.0 - h, 0.0, 1.0), 1.45);
        let swirl_u = uv.x * fx.scroll_params.z + h * 2.8 - t * fx.scroll_params.x;
        let swirl_v = h * fx.scroll_params.z * 0.72 - t * fx.scroll_params.y;
        let warp = fbm(vec2(swirl_u * 0.65, swirl_v * 0.85));
        let tendril = fbm(vec2(swirl_u + warp * 1.85, swirl_v - warp * 1.2));
        let erode = clamp(fx.shape_params.x, 0.0, 0.92);
        let soft = max(fx.shape_params.z, 0.08);
        let mask = smoothstep(erode, erode + soft, tendril) * base_in * top_out;
        let nrm_xz = normalize(vec2(in.world_normal.x, in.world_normal.z) + vec2(0.0001, 0.0));
        let v_to_cam = view.world_position - in.world_position.xyz;
        let cam_xz = normalize(vec2(v_to_cam.x, v_to_cam.z) + vec2(0.0001, 0.0));
        let facing = pow(clamp(abs(dot(nrm_xz, cam_xz)), 0.0, 1.0), 0.62);
        let alpha = mask * facing * fx.core_hdr.a;
        if (alpha < 0.02) {
            discard;
        }
        let core_hot = pow(clamp(tendril, 0.0, 1.0), 2.1) * (1.15 - 0.50 * h);
        let rgb = mix(fx.rim_color.rgb, fx.core_hdr.rgb, clamp(0.35 + 0.65 * core_hot, 0.0, 1.0))
            * (0.74 + 0.76 * core_hot);
        return vec4(rgb, alpha);
    }

    // Mode 3 (Circle) & Mode 4 (Cone sector): Deterministic filling raid boss danger telegraph
    if (mode >= 2.5) {
        let p = (uv - vec2(0.5)) * 2.0; // +X matches actor forward under sim_yaw_quat
        let r = length(p);
        if (r > 1.0) {
            discard;
        }
        let prog = clamp(fx.shape_params.x, 0.0, 1.0);
        var edge_line = 0.0;
        var arc_mask = 1.0;
        if (mode >= 3.5) {
            let half_arc = max(fx.shape_params.w, 0.12);
            let ang = abs(atan2(p.y, p.x));
            if (ang > half_arc + 0.025) {
                discard;
            }
            arc_mask = 1.0 - smoothstep(half_arc - 0.018, half_arc + 0.022, ang);
            let side_dist = (half_arc - ang) * max(r, 0.12);
            edge_line = 1.0 - smoothstep(0.012, 0.048, abs(side_dist));
        }
        let outer_rim = smoothstep(0.892, 0.958, r) * (1.0 - smoothstep(0.985, 1.0, r));
        let inner_ring = (1.0 - smoothstep(0.012, 0.052, abs(r - prog))) * step(0.03, prog);
        let filled = 1.0 - smoothstep(prog - 0.02, prog + 0.015, r);
        let stripe = sin((r * 22.0 - t * 7.5) + fbm(p * 4.5) * 1.4) * 0.5 + 0.5;
        let brush_grain = 0.80 + 0.20 * fbm(p * 6.0 - vec2(t * 1.6, t * 0.9));
        let base_a = 0.25 + 0.09 * stripe;
        let fill_a = filled * (0.34 + 0.26 * pow(clamp(r / max(prog, 0.05), 0.0, 1.0), 1.6));
        let rim_a = max(outer_rim, max(edge_line, inner_ring)) * 0.96;
        let alpha = clamp((base_a + fill_a) * brush_grain + rim_a, 0.0, 0.94) * arc_mask * fx.core_hdr.a;
        if (alpha < 0.02) {
            discard;
        }
        // Shift outer/leading rim brightly gold-white inside the final deflect timing window (>74%)
        let urgent = smoothstep(0.70, 0.95, prog);
        let floor_rgb = mix(fx.rim_color.rgb, fx.core_hdr.rgb, filled * 0.72 + stripe * 0.14);
        let crest_rgb = mix(fx.core_hdr.rgb * 1.45, vec3(2.9, 2.25, 0.78), urgent * 0.78);
        let final_rgb = mix(floor_rgb, crest_rgb, clamp(max(outer_rim * 0.92, max(edge_line * 0.85, inner_ring)), 0.0, 1.0));
        return vec4(final_rgb, alpha);
    }

    let flow_uv = uv * fx.scroll_params.z + fx.scroll_params.xy * t;
    let n = fbm(flow_uv);

    var mask: f32;
    if (mode > 0.5) {
        let d = length(uv * 2.0 - vec2(1.0));
        let ring = 1.0 - abs(d - 0.66) * 2.9;
        mask = clamp(ring, 0.0, 1.0) * (0.48 + 0.78 * n);
    } else {
        // Tapered calligraphic blade/flame streak riding U along arc & V across width
        let along = sin(clamp(uv.x, 0.0, 1.0) * 3.14159265);
        let across = sin(clamp(uv.y, 0.0, 1.0) * 3.14159265);
        let brush = fbm(vec2(uv.x * fx.scroll_params.z * 0.55 - t * fx.scroll_params.x, uv.y * fx.scroll_params.z * 1.9));
        mask = pow(max(along, 0.0), 0.45) * pow(max(across, 0.0), 0.55) * (0.42 + 0.88 * mix(n, brush, 0.6));
    }

    let cut = fx.shape_params.x;
    let soft = max(fx.shape_params.z, 0.02);
    let alpha = smoothstep(cut, cut + soft, mask) * fx.core_hdr.a;
    if (alpha < 0.02) {
        discard;
    }

    // Crisp sumi-ink dry-brush outer border framing a deeply saturated chromatic core under AgX.
    // Preserve hue without neutral white washout so plaza strikes stay crisp and readable.
    let ink_w = fx.rim_color.a;
    let body_t = smoothstep(cut + ink_w * 0.35, cut + ink_w + 0.13, mask);
    let hot_t = smoothstep(cut + 0.56, cut + 0.86, mask);
    let lit = mix(fx.rim_color.rgb, fx.core_hdr.rgb, body_t);
    let peak_tint = fx.core_hdr.rgb * 1.26;
    let final_rgb = mix(lit, peak_tint, hot_t * 0.34);
    return vec4(final_rgb, alpha);
}
