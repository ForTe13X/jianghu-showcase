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
    // C2-continuous quintic Hermite interpolation for liquid-smooth gradients without grid kinks
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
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

// Wave-25 (`W25-6`): C2-continuous quintic ease (`f'=0, f''=0` at 0 & 1) for fluid VFX dissolves.
fn quintic(t: f32) -> f32 {
    let x = clamp(t, 0.0, 1.0);
    return x * x * x * (x * (x * 6.0 - 15.0) + 10.0);
}

fn qstep(e0: f32, e1: f32, x: f32) -> f32 {
    let denom = max(abs(e1 - e0), 1e-5);
    let t = select((e0 - x) / denom, (x - e0) / denom, e1 >= e0);
    return quintic(t);
}

// Wave-25 (`W25-6`): 2D divergence-free curl-noise velocity field `(dN/dy, -dN/dx)`
// producing swirling liquid Song sumi-ink eddies without chaotic noise tearing.
fn curl2(p: vec2<f32>) -> vec2<f32> {
    let eps = 0.045;
    let n_y1 = fbm(p + vec2(0.0, eps));
    let n_y0 = fbm(p - vec2(0.0, eps));
    let n_x1 = fbm(p + vec2(eps, 0.0));
    let n_x0 = fbm(p - vec2(eps, 0.0));
    let inv = 0.5 / eps;
    return vec2((n_y1 - n_y0) * inv, -(n_x1 - n_x0) * inv);
}

// Wave-25 (`W25-6`): Smooth grazing Fresnel view-angle feathering preventing harsh flat-card cuts
// when slash ribbons or qi arcs turn nearly edge-on toward the camera.
fn fresnel_card_feather(world_pos: vec3<f32>, world_normal: vec3<f32>, power: f32) -> f32 {
    let wn = normalize(world_normal + vec3(0.0, 0.0001, 0.0));
    let v_dir = normalize(view.world_position - world_pos);
    let ndotv = clamp(abs(dot(wn, v_dir)), 0.0, 1.0);
    return pow(qstep(0.04, 0.88, ndotv), power);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = fx.scroll_params.w;
    let uv = in.uv;
    let mode = fx.shape_params.y;

    // Mode 2: Vertical soft-faded silk-shimmer loot light pillar (zero blunt top/bottom cutoff)
    if (mode >= 1.5 && mode < 2.5) {
        let h = clamp(uv.y, 0.0, 1.0); // 0 = chest mouth base, 1 = soaring vanishing sky tip
        let base_in = qstep(0.0, 0.08, h);
        let top_out = pow(clamp(1.0 - h, 0.0, 1.0), 2.38);
        let silk_uv = vec2(uv.x * fx.scroll_params.z, h * 3.8 - t * fx.scroll_params.y);
        let curl_s = curl2(silk_uv * 0.55) * 0.08;
        let n_silk = fbm(silk_uv + curl_s);
        let ribbon_a = pow(sin(uv.x * 18.849556 + n_silk * 2.5 - t * 1.4) * 0.5 + 0.5, 1.9);
        let ribbon_b = pow(sin(uv.x * 31.415926 - n_silk * 1.9 + t * 2.1) * 0.5 + 0.5, 2.6);
        let shimmer = 0.42 + 0.42 * ribbon_a + 0.28 * ribbon_b;
        let erode = clamp(1.0 - quintic(fx.shape_params.x) * (0.55 + 0.45 * h), 0.0, 1.0);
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
        let curl_p = curl2(p * 2.1 + vec2(t * 0.22, -t * 0.18)) * 0.09;
        let wobble = fbm(p * 3.4 + curl_p + vec2(t * 0.35, -t * 0.28)) * 0.22;
        let edge = 1.0 - qstep(0.58, 0.94, r + wobble - 0.06);
        if (edge < 0.025) {
            discard;
        }
        // Dual-frequency organic ripples + fine specular caustic filaments (never an opaque cream blob!)
        let q = vec2(
            fbm(p * fx.scroll_params.z + curl_p + vec2(t * fx.scroll_params.x, t * fx.scroll_params.y)),
            fbm(p * fx.scroll_params.z * 1.55 - curl_p + vec2(-t * fx.scroll_params.y * 0.75, t * fx.scroll_params.x * 1.05) + vec2(4.2, 1.7)),
        );
        let detail = fbm(p * fx.scroll_params.z * 1.9 + q * 2.1 - vec2(t * 0.75, -t * 0.55));
        let ridge = 1.0 - abs(detail * 2.0 - 1.0);
        let caustic = pow(clamp(sin((r * 13.0 - t * 3.8) + detail * 5.6) * 0.5 + 0.5, 0.0, 1.0), 4.2) * ridge;
        let rim_film = qstep(0.54, 0.86, r + wobble * 0.55) * edge;
        let fade_out = 1.0 - quintic(fx.shape_params.x);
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

    // Mode 7 (6.5..7.5): Soft Fresnel Ink-Ribbon Translucent Qi Dome / Spectral Dodge Echo Shell
    // Hollow translucent center keeps combatants & plaza ground crisp while rim sweeps curl-advected ink ribbons!
    if (mode >= 6.5 && mode < 7.5) {
        let wn = normalize(in.world_normal + vec3(0.0, 0.0001, 0.0));
        let v_dir = normalize(view.world_position - in.world_position.xyz);
        let ndotv = clamp(abs(dot(wn, v_dir)), 0.0, 1.0);
        let fresnel = pow(1.0 - ndotv, 1.85);

        let swirl_u = uv.x * fx.scroll_params.z + uv.y * 2.2 - t * fx.scroll_params.x;
        let swirl_v = uv.y * fx.scroll_params.z * 0.85 - t * fx.scroll_params.y;
        let eddy = curl2(vec2(swirl_u * 0.55, swirl_v * 0.65)) * 0.36;
        let warp = fbm(vec2(swirl_u * 0.65, swirl_v * 0.75) + eddy);
        let ribbon = fbm(vec2(swirl_u + warp * 1.35 + eddy.x, swirl_v - warp * 0.90 + eddy.y));
        let brush_band = qstep(0.30, 0.84, ribbon);

        let erode = quintic(clamp(fx.shape_params.x, 0.0, 0.95));
        let soft = max(fx.shape_params.z, 0.12);
        let life_mask = qstep(erode, erode + soft, ribbon * 0.70 + fresnel * 0.58 + 0.06 * (1.0 - uv.y));
        let pole_fade = qstep(0.02, 0.18, uv.y) * qstep(0.98, 0.78, uv.y);

        // Keep center hollow (~0.04 wispy veil), peak softly along Fresnel ink rim (max alpha 0.54)
        let shell_a = (0.04 + fresnel * (0.48 + 0.34 * brush_band)) * life_mask * pole_fade * fx.core_hdr.a;
        let alpha = clamp(shell_a, 0.0, 0.54);
        if (alpha < 0.015) {
            discard;
        }
        // Dark sumi-ink inner edge framing a clean saturated chromatic rim (zero blown-out white!)
        let ink_w = clamp(fx.rim_color.a, 0.08, 0.45);
        let body_t = qstep(0.18 + ink_w * 0.35, 0.76, fresnel * 0.75 + brush_band * 0.45);
        let rgb = mix(fx.rim_color.rgb, fx.core_hdr.rgb, body_t) * (0.78 + 0.38 * fresnel);
        return vec4(rgb, alpha);
    }

    // Mode 6 (5.5..6.5): Volumetric Curl-Advected Swirling Vortex / Flame Plume / Storm Tornado / Incense Smoke
    if (mode >= 5.5 && mode < 6.5) {
        let h = clamp(uv.y, 0.0, 1.0);
        let base_in = qstep(0.0, 0.14, h);
        let top_out = pow(clamp(1.0 - h, 0.0, 1.0), 1.48);
        let vel_scale = 0.75 + 0.55 * h;
        let swirl_u = uv.x * fx.scroll_params.z + h * 2.8 - t * fx.scroll_params.x * vel_scale;
        let swirl_v = h * fx.scroll_params.z * 0.72 - t * fx.scroll_params.y * vel_scale;
        let eddy = curl2(vec2(swirl_u * 0.52, swirl_v * 0.62)) * (0.28 + 0.24 * h);
        let warp = fbm(vec2(swirl_u * 0.65, swirl_v * 0.85) + eddy);
        let tendril = fbm(vec2(swirl_u + warp * 1.65 + eddy.x, swirl_v - warp * 1.15 + eddy.y));
        let erode = quintic(clamp(fx.shape_params.x, 0.0, 0.94));
        let soft = max(fx.shape_params.z, 0.10);
        // Bottom-to-top billowing dissipation so smoke/flames rise & dissolve organically
        let height_erode = clamp(erode * (0.78 + 0.36 * h), 0.0, 0.96);
        let mask = qstep(height_erode, height_erode + soft, tendril) * base_in * top_out;
        let nrm_xz = normalize(vec2(in.world_normal.x, in.world_normal.z) + vec2(0.0001, 0.0));
        let v_to_cam = view.world_position - in.world_position.xyz;
        let cam_xz = normalize(vec2(v_to_cam.x, v_to_cam.z) + vec2(0.0001, 0.0));
        let facing = pow(clamp(abs(dot(nrm_xz, cam_xz)), 0.0, 1.0), 0.68);
        let alpha = mask * facing * fx.core_hdr.a;
        if (alpha < 0.02) {
            discard;
        }
        let core_hot = pow(clamp(tendril, 0.0, 1.0), 2.1) * (1.15 - 0.50 * h);
        let rgb = mix(fx.rim_color.rgb, fx.core_hdr.rgb, clamp(0.35 + 0.65 * core_hot, 0.0, 1.0))
            * (0.74 + 0.76 * core_hot);
        return vec4(rgb, alpha);
    }

    // Wave-23 (`W23-5`) + Wave-25 (`W25-6`) Fluid Calligraphic & Tectonic Ground Telegraphs:
    //   mode 3.0 = Legacy Circle (hollow ink-ring)       mode 4.0 = Legacy Cone (hollow ink-sector)
    //   mode 8.0 = CalligraphyArc (dry-brush crescent)   mode 9.0 = EarthFissureLine (fault corridor)
    //   mode 10.0 = VortexDrillCone (helical lance)      mode 11.0 = CrystalFanVolley (5-lane fan)
    //   mode 12.0 = InkCrossFlank (Cross-X shadow cut)   mode 13.0 = VajraDomeWave (octagonal bell ring)
    //   mode 14.0 = SonicCrescentWall (3-tier chords)    mode 15.0 = WhipSnareTether (sinuous S-lash)
    //   mode 16.0 = MandalaVolleyRing (hollow Bagua rim)
    // Strictly hollow interiors + C2 quintic startup/sweep fades (zero binary step() pops!).
    if (mode >= 2.5 && (mode < 4.5 || mode >= 7.5)) {
        let p = (uv - vec2(0.5)) * 2.0; // +X matches actor forward under sim_yaw_quat
        let r = length(p);
        if (r > 1.0) {
            discard;
        }
        let prog = clamp(fx.shape_params.x, 0.0, 1.0);
        let prog_ease = mix(prog, quintic(prog), 0.35);
        let prog_on = qstep(0.01, 0.10, prog);
        let half_arc = max(fx.shape_params.w, 0.14);
        let ang = atan2(p.y, p.x);
        let abs_ang = abs(ang);
        let ink_curl = curl2(p * 3.2 + vec2(-t * 0.65, t * 0.42)) * 0.045;
        let n_brush = fbm(p * 7.5 + ink_curl * 4.5 + vec2(-t * 1.4, t * 0.8));
        let dry_bristle = qstep(0.22, 0.78, fbm(vec2(ang * 9.0 + r * 6.0 + ink_curl.x * 6.0, r * 14.0 - t * 2.2 + ink_curl.y * 6.0)));
        let urgent = qstep(0.72, 0.96, prog);

        var ink_stroke = 0.0;
        var crest_line = 0.0;
        var dust_veil = 0.0;

        if (mode >= 15.5) {
            // Mode 16: MandalaVolleyRing — strictly hollow center (r < 0.66 clear!) + octagonal Bagua outer rim
            let oct = 0.94 + 0.045 * cos(ang * 8.0);
            let outer_band = (1.0 - qstep(0.012, 0.050, abs(r - 0.94 * oct))) * (0.65 + 0.35 * dry_bristle);
            let inner_band = (1.0 - qstep(0.010, 0.038, abs(r - 0.74))) * 0.68;
            let ticks = pow(clamp(cos(ang * 16.0 - t * 1.8) * 0.5 + 0.5, 0.0, 1.0), 8.0)
                * qstep(0.72, 0.78, r) * (1.0 - qstep(0.90, 0.96, r));
            let sweep_ang = clamp((ang + 3.14159265) / 6.2831853, 0.0, 1.0);
            let lit_notches = ticks * (0.25 + 0.75 * qstep(sweep_ang - 0.08, sweep_ang + 0.02, prog_ease));
            let pulse_ring = (1.0 - qstep(0.010, 0.036, abs(r - mix(0.72, 0.96, prog_ease)))) * prog_on;
            ink_stroke = max(outer_band * 0.78, inner_band * 0.55);
            crest_line = max(pulse_ring * 0.92, lit_notches * 0.85);
            dust_veil = qstep(0.68, 0.84, r) * (1.0 - qstep(0.92, 1.0, r)) * 0.09 * n_brush;
        } else if (mode >= 14.5) {
            // Mode 15: WhipSnareTether — sinuous crimson S-curve lash corridor along +X + snare loop at tip
            if (p.x < -0.10) {
                discard;
            }
            let x_n = clamp(p.x, 0.0, 1.0);
            let wave_y = sin(x_n * 9.4 - t * 5.2) * (0.12 + 0.07 * x_n);
            let d_whip = abs(p.y - wave_y);
            let corridor = (1.0 - qstep(0.022, 0.070, d_whip)) * qstep(-0.04, 0.06, p.x) * (1.0 - qstep(0.94, 1.0, x_n));
            let active_tip = qstep(x_n - 0.14, x_n + 0.02, prog_ease);
            let snare_d = length(p - vec2(prog_ease * 0.92, sin(prog_ease * 8.6 - t * 5.2) * 0.14));
            let snare_ring = (1.0 - qstep(0.014, 0.044, abs(snare_d - 0.13))) * qstep(0.04, 0.14, prog);
            ink_stroke = corridor * (0.55 + 0.45 * dry_bristle);
            crest_line = max(corridor * active_tip * 0.85, snare_ring);
            dust_veil = (1.0 - qstep(0.06, 0.22, d_whip)) * 0.09 * n_brush;
        } else if (mode >= 13.5) {
            // Mode 14: SonicCrescentWall — 3 nested Chladni harmonic bow-wave arcs sweeping forward
            if (abs_ang > half_arc + 0.05) {
                discard;
            }
            let arc_env = 1.0 - qstep(half_arc - 0.04, half_arc + 0.04, abs_ang);
            let chord_w = sin(ang * 12.0 - t * 4.5) * 0.024;
            let wave1 = 1.0 - qstep(0.012, 0.044, abs(r - (0.34 + prog_ease * 0.56) + chord_w));
            let wave2 = (1.0 - qstep(0.010, 0.038, abs(r - (0.20 + prog_ease * 0.56) - chord_w))) * 0.72;
            let wave3 = (1.0 - qstep(0.012, 0.044, abs(r - 0.93))) * 0.62;
            ink_stroke = max(wave2, wave3) * arc_env * (0.62 + 0.38 * dry_bristle);
            crest_line = wave1 * arc_env;
            dust_veil = qstep(0.18, 0.92, r) * arc_env * 0.07 * n_brush;
        } else if (mode >= 12.5) {
            // Mode 13: VajraDomeWave — octagonal Song bronze temple-bell ring + 8 radial struts
            let oct = 0.93 + 0.055 * cos(ang * 8.0);
            let outer_rim = 1.0 - qstep(0.014, 0.048, abs(r - 0.93 * oct));
            let mid_rim = (1.0 - qstep(0.010, 0.034, abs(r - 0.58))) * 0.48;
            let spokes = pow(clamp(cos(ang * 4.0) * 0.5 + 0.5, 0.0, 1.0), 22.0) * qstep(0.32, 0.44, r) * (1.0 - qstep(0.88, 0.95, r));
            let ripple = (1.0 - qstep(0.012, 0.040, abs(r - prog_ease * 0.94))) * prog_on;
            ink_stroke = max(outer_rim * 0.80, max(mid_rim, spokes * 0.55));
            crest_line = ripple * 0.92;
            dust_veil = qstep(0.55, 0.94, r) * 0.08 * n_brush;
        } else if (mode >= 11.5) {
            // Mode 12: InkCrossFlank — razor dual-axis Cross-X (+/-42 deg) shadow-dagger corridors
            let ca = 0.7431;
            let sa = 0.6691;
            let d1 = abs(p.x * sa - p.y * ca);
            let d2 = abs(p.x * sa + p.y * ca);
            let arm_len = 1.0 - qstep(0.86, 0.98, r);
            let cross_edge = max(
                (1.0 - qstep(0.032, 0.075, d1)) * (0.62 + 0.38 * dry_bristle),
                (1.0 - qstep(0.032, 0.075, d2)) * (0.62 + 0.38 * dry_bristle),
            ) * arm_len;
            let inner_cut = max(
                1.0 - qstep(0.008, 0.028, d1),
                1.0 - qstep(0.008, 0.028, d2),
            ) * (1.0 - qstep(prog_ease * 0.96 - 0.05, prog_ease * 0.96 + 0.07, r)) * arm_len;
            ink_stroke = cross_edge * 0.86;
            crest_line = inner_cut;
            dust_veil = max(1.0 - qstep(0.06, 0.16, d1), 1.0 - qstep(0.06, 0.16, d2)) * arm_len * 0.09 * n_brush;
        } else if (mode >= 10.5) {
            // Mode 11: CrystalFanVolley — 5 discrete faceted radial ice/arrow lanes across fan arc
            if (abs_ang > half_arc + 0.04) {
                discard;
            }
            let arc_env = 1.0 - qstep(half_arc - 0.03, half_arc + 0.03, abs_ang);
            let lane_phase = (ang / max(half_arc, 0.2)) * 2.5;
            let lane_d = abs(fract(lane_phase + 0.5) - 0.5) * max(r, 0.18);
            let lane_line = (1.0 - qstep(0.014, 0.044, lane_d)) * qstep(0.14, 0.28, r);
            let outer_arc = 1.0 - qstep(0.012, 0.040, abs(r - 0.94));
            let chevron_tip = (1.0 - qstep(0.014, 0.046, abs(r - prog_ease * 0.94))) * lane_line;
            ink_stroke = max(lane_line * 0.62, outer_arc * 0.72) * arc_env;
            crest_line = max(chevron_tip, outer_arc * urgent * 0.75) * arc_env;
            dust_veil = qstep(0.22, 0.94, r) * arc_env * 0.06 * n_brush;
        } else if (mode >= 9.5) {
            // Mode 10: VortexDrillCone — narrow forward piercing lance + counter-spiraling wind lines
            if (abs_ang > half_arc + 0.04) {
                discard;
            }
            let arc_env = 1.0 - qstep(half_arc - 0.02, half_arc + 0.03, abs_ang);
            let side_d = (half_arc - abs_ang) * max(r, 0.12);
            let side_edge = 1.0 - qstep(0.010, 0.038, abs(side_d));
            let spiral_a = pow(clamp(sin(r * 26.0 - t * 9.0 + ang * 6.0) * 0.5 + 0.5, 0.0, 1.0), 6.0);
            let center_lance = (1.0 - qstep(0.010, 0.034, abs(p.y))) * qstep(0.05, 0.95, p.x);
            let lance_reach = 1.0 - qstep(prog_ease + 0.02, prog_ease + 0.12, r);
            let tip_pulse = (1.0 - qstep(0.015, 0.050, abs(r - prog_ease * 0.95))) * arc_env * prog_on;
            ink_stroke = max(side_edge * 0.82, spiral_a * 0.44 * arc_env);
            crest_line = max(center_lance * lance_reach * 0.85, tip_pulse * 0.92);
            dust_veil = arc_env * 0.08 * n_brush;
        } else if (mode >= 8.5) {
            // Mode 9: EarthFissureLine — narrow tectonic fault corridor + jagged magma fracture seam
            if (p.x < -0.10 || abs(p.y) > 0.36) {
                discard;
            }
            let jitter = (fbm(vec2(p.x * 9.5, 2.3)) - 0.5) * 0.13;
            let main_crack = 1.0 - qstep(0.008, 0.034, abs(p.y - jitter));
            let side_branch = 1.0 - qstep(0.008, 0.030, abs(abs(p.y - jitter * 0.6) - 0.14 - 0.06 * sin(p.x * 16.0)));
            let len_mask = qstep(-0.06, 0.05, p.x) * (1.0 - qstep(0.92, 1.0, p.x));
            let crawl = 1.0 - qstep(prog_ease * 0.96 - 0.05, prog_ease * 0.96 + 0.08, max(p.x, 0.0));
            let edge_rails = (1.0 - qstep(0.010, 0.034, abs(abs(p.y) - 0.27))) * len_mask * 0.58;
            ink_stroke = max(edge_rails, (main_crack * 0.65 + side_branch * 0.48) * len_mask);
            crest_line = (main_crack * 0.95 + side_branch * 0.55) * crawl * len_mask;
            dust_veil = (1.0 - qstep(0.10, 0.32, abs(p.y))) * len_mask * 0.10 * n_brush;
        } else if (mode >= 7.5) {
            // Mode 8: CalligraphyArc — asymmetric dry-brush `飞白` sweeping slash crescent
            if (abs_ang > half_arc + 0.06) {
                discard;
            }
            let arc_env = 1.0 - qstep(half_arc - 0.05, half_arc + 0.05, abs_ang);
            let taper = pow(clamp(cos((ang / max(half_arc, 0.25)) * 1.5707963), 0.0, 1.0), 0.55);
            let band_w = 0.075 * (0.45 + 0.55 * taper);
            let outer_brush = (1.0 - qstep(band_w * 0.38, band_w, abs(r - 0.88 + 0.04 * (n_brush - 0.5))))
                * (0.52 + 0.48 * dry_bristle);
            let lead_r = mix(0.28, 0.90, prog_ease);
            let lead_sweep = (1.0 - qstep(0.012, 0.046, abs(r - lead_r))) * (0.55 + 0.45 * taper);
            ink_stroke = outer_brush * arc_env * 0.86;
            crest_line = lead_sweep * arc_env * 0.92;
            dust_veil = qstep(0.54, 0.92, r) * arc_env * taper * 0.08 * n_brush;
        } else {
            // Mode 3 (Circle) & Mode 4 (Cone): Refined hollow ink-brush perimeter + advancing crest
            var arc_mask = 1.0;
            var edge_line = 0.0;
            if (mode >= 3.5) {
                if (abs_ang > half_arc + 0.025) {
                    discard;
                }
                arc_mask = 1.0 - qstep(half_arc - 0.018, half_arc + 0.022, abs_ang);
                let side_dist = (half_arc - abs_ang) * max(r, 0.12);
                edge_line = 1.0 - qstep(0.010, 0.042, abs(side_dist));
            }
            let outer_rim = (1.0 - qstep(0.012, 0.048, abs(r - 0.94))) * (0.62 + 0.38 * dry_bristle);
            let inner_ring = (1.0 - qstep(0.010, 0.038, abs(r - prog_ease * 0.94))) * prog_on;
            ink_stroke = max(outer_rim, edge_line) * arc_mask * 0.80;
            crest_line = inner_ring * arc_mask * 0.88;
            dust_veil = qstep(0.68, 0.96, r) * arc_mask * 0.08 * n_brush;
        }

        // Strict anti-slop alpha & HDR ceiling: dark sumi-ink outer stroke + muted chromatic crest (zero neon floor disc!)
        let alpha = clamp((ink_stroke * 0.52 + crest_line * 0.62 + dust_veil) * fx.core_hdr.a, 0.0, 0.62);
        if (alpha < 0.02) {
            discard;
        }
        let ink_rgb = mix(vec3(0.04, 0.045, 0.055), fx.rim_color.rgb, 0.55);
        let core_clamped = min(fx.core_hdr.rgb, vec3(1.65, 1.65, 1.65));
        let crest_rgb = mix(core_clamped, vec3(1.92, 1.52, 0.64), urgent * 0.45);
        let final_rgb = mix(ink_rgb, crest_rgb, clamp(crest_line * 0.92 + dust_veil * 1.4, 0.0, 1.0));
        return vec4(final_rgb, alpha);
    }

    // Wave-25 (`W25-6`): Modes 0 (Calligraphic Slash Ribbons / Ink Arcs) & 1 (Qi Shockwave Rings):
    // Velocity-modulated UV advection + divergence-free curl-noise ink turbulence +
    // C2 quintic head-to-tail calligraphic dissolve erosion + Fresnel grazing edge feathering!
    let u = clamp(uv.x, 0.0, 1.0);
    let v = clamp(uv.y, 0.0, 1.0);
    let vel_mag = length(fx.scroll_params.xy);
    let adv_gain = 0.72 + 0.58 * quintic(u) + 0.14 * min(vel_mag, 4.0);
    let base_flow_uv = uv * fx.scroll_params.z + fx.scroll_params.xy * (t * adv_gain);
    let ink_eddy = curl2(base_flow_uv * 0.55 - vec2(t * 0.35, -t * 0.25)) * (0.14 + 0.18 * (1.0 - u));
    let n = fbm(base_flow_uv + ink_eddy);
    let grazing_feather = 0.24 + 0.76 * fresnel_card_feather(in.world_position.xyz, in.world_normal, 0.68);

    var mask: f32;
    var tail_dissolve_bias = 0.0;
    if (mode > 0.5) {
        // Mode 1: Smooth Gaussian-ring qi shockwave with tangential curl-ink turbulence
        let p_ring = uv * 2.0 - vec2(1.0);
        let d = length(p_ring);
        let ang_r = atan2(p_ring.y, p_ring.x);
        let ring_curl = curl2(vec2(ang_r * 1.8 - t * 0.85, d * 4.5 - t * fx.scroll_params.y)) * 0.06;
        let radial_w = exp(-pow((d - 0.66 + ring_curl.y) / 0.21, 2.0));
        let ring_outer = 1.0 - qstep(0.86, 0.99, d);
        let ring_inner = qstep(0.28, 0.44, d);
        mask = clamp(radial_w * ring_outer * ring_inner, 0.0, 1.0) * (0.46 + 0.80 * n);
    } else {
        // Mode 0: Liquid calligraphic slash ribbon / ink arc riding U (0=wispy tail -> 1=forged tip) & V across width
        let head_taper = 1.0 - qstep(0.84, 1.0, u);
        let tail_taper = qstep(0.0, 0.26, u);
        let along = pow(tail_taper * head_taper, 0.68);
        let across_c = 1.0 - abs(v * 2.0 - 1.0);
        let across = pow(quintic(across_c), 0.58);
        // Dry-brush `飞白` bristles swept along U by velocity-modulated curl advection
        let brush_uv = vec2(
            u * fx.scroll_params.z * 0.58 - t * fx.scroll_params.x * adv_gain,
            v * fx.scroll_params.z * 1.95 + ink_eddy.y * 1.4,
        );
        let brush = fbm(brush_uv + ink_eddy * 0.65);
        // Progressive calligraphic dissolve: wispy tail (u -> 0) erodes earlier than the hot forged blade tip (u -> 1)
        tail_dissolve_bias = (1.0 - quintic(u)) * 0.34;
        mask = along * across * (0.44 + 0.86 * mix(n, brush, 0.62));
    }

    let cut = clamp(quintic(fx.shape_params.x) + tail_dissolve_bias * fx.shape_params.x, 0.0, 0.98);
    let soft = max(fx.shape_params.z, 0.055);
    let alpha = qstep(cut, cut + soft, mask) * grazing_feather * fx.core_hdr.a;
    if (alpha < 0.018) {
        discard;
    }

    // Crisp sumi-ink dry-brush outer border framing a deeply saturated chromatic core under AgX.
    // Preserve hue without neutral white washout so plaza strikes stay crisp and readable.
    let ink_w = clamp(fx.rim_color.a, 0.02, 0.55);
    let body_t = qstep(cut + ink_w * 0.32, cut + ink_w + 0.16, mask);
    let hot_t = qstep(cut + 0.52, cut + 0.86, mask) * (0.55 + 0.45 * quintic(u));
    let lit = mix(fx.rim_color.rgb, fx.core_hdr.rgb, body_t);
    let peak_tint = fx.core_hdr.rgb * 1.24;
    let final_rgb = mix(lit, peak_tint, hot_t * 0.34);
    return vec4(final_rgb, alpha);
}
