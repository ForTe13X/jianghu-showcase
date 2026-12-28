// Track 1 R2: Single-Draw `ShaderBuffer` Instanced Adaptive 8–16 Layer POM & Bimodal Wet-Blood Decal
// Renders up to `220` ground aftermath decals in 1 single forward PBR draw call (`decal_debris_draw_calls <= 4`):
//   - Strict WGSL uniform control flow: computes `dpdx(uv)` / `dpdy(uv)` BEFORE any branch/loop and
//     samples exclusively via `textureSampleGrad` across the adaptive 8–16 layer POM raymarch,
//     secant + 3-step binary refinement, and 4-step tangent-space sun self-shadowing!
//   - `30 m` distance LOD smoothly ramps POM depth (`18 m -> 30 m`) and collapses to fast 1-tap PBR beyond `30 m`.
//   - 6 archetypes in one `ShaderBuffer`: 0=Lightning Crater, 1=Fire Scorch, 2=Wet Blood, 3=Song Wine,
//     4=Frost Rime Ridge, 5=Blade Gouge Scar.
//   - Monotonic `0.04 mm/slot` Y stratification (`6.0..14.8 mm` across 220 slots) eliminates Z-fighting (`ADV-06`).

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_view_bindings::{lights, view},
    pbr_functions::{apply_pbr_lighting, calculate_view, main_pass_post_lighting_processing},
    pbr_types::{
        PbrInput,
        STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT,
        pbr_input_new,
    },
    view_transformations::position_world_to_clip,
};

struct PomDecalGlobalParams {
    // x = sim_time (tick / 60.0), y = base_pom_depth_scale (0.075), z = lod_start_m (18.0), w = lod_end_m (30.0)
    params: vec4<f32>,
    // rgb = fallback sun dir, w = wet_specular_boost
    sun_and_wet: vec4<f32>,
};

struct PomDecalRecord {
    world_pos: vec3<f32>,
    yaw: f32,
    radius_m: f32,
    age_sec: f32,
    // 0 = Lightning POM Fissure, 1 = Fire Scorch POM Fissure, 2 = Glossy Wet Blood Pool,
    // 3 = Spilled Song Wine Pool, 4 = Frost Rime POM Ridge, 5 = Blade Gouge Stone Scar
    kind: u32,
    intensity: f32,
    // rgb = fissure emissive glow / pool tint, a = depth_scale_mult
    glow_color: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> cfg: PomDecalGlobalParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var height_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var decal_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var normal_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var blood_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<storage, read> decals: array<PomDecalRecord>;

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
        mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

fn lake_return(incident: vec3<f32>, start: f32, span: f32) -> vec3<f32> {
    let peak = max(incident.r, max(incident.g, incident.b));
    let excess = max(peak - start, 0.0);
    let ratio = span / (span + excess);
    let limited = start + excess * ratio;
    return incident * min(1.0, limited / max(peak, start));
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);

    let count = max(arrayLength(&decals), 1u);
@if(VERTEX_UVS_B)
    let raw_slot = u32(max(round(vertex.uv_b.x), 0.0));
@else
    let raw_slot = 0u;
    let slot_idx = min(raw_slot, count - 1u);
    let rec = decals[slot_idx];

@if(VERTEX_UVS_A)
    let uv = vertex.uv;
@else
    let uv = vec2<f32>(0.5, 0.5);

    var world_pos = vec3<f32>(0.0, -500.0, 0.0);
    if rec.radius_m > 0.001 {
        let local_xz = (uv * 2.0 - vec2<f32>(1.0, 1.0)) * rec.radius_m;
        let c = cos(rec.yaw);
        let s = sin(rec.yaw);
        let rx = local_xz.x * c + local_xz.y * s;
        let rz = -local_xz.x * s + local_xz.y * c;
        // Monotonic sub-mm Y bias (`6 mm + 0.04 mm/slot` -> max `14.8 mm` across 220 decals) eliminates Z-fight
        let y_bias = 0.006 + f32(slot_idx) * 0.00004;
        world_pos = vec3<f32>(rec.world_pos.x + rx, rec.world_pos.y + y_bias, rec.world_pos.z + rz);
    }

    out.world_position = vec4<f32>(world_pos, 1.0);
    out.position = position_world_to_clip(world_pos);
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);
@if(VERTEX_UVS_A)
    out.uv = uv;
@if(VERTEX_UVS_B)
    out.uv_b = vec2<f32>(f32(slot_idx), 0.0);
@if(VERTEX_COLORS)
    out.color = vec4<f32>(1.0, 1.0, 1.0, 1.0);
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VERTEX_UVS_A)
    let uv = in.uv;
@else
    let uv = vec2<f32>(0.5, 0.5);

    // STRICT WGSL UNIFORM CONTROL FLOW: compute screen-space derivatives BEFORE any branch/loop!
    let uv_dx = dpdx(uv);
    let uv_dy = dpdy(uv);

    let count = max(arrayLength(&decals), 1u);
@if(VERTEX_UVS_B)
    let slot_idx = min(u32(max(round(in.uv_b.x), 0.0)), count - 1u);
@else
    let slot_idx = 0u;
    let rec = decals[slot_idx];

    if rec.radius_m <= 0.001 {
        discard;
    }

    let centered = (uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let radial_r = length(centered);
    if radial_r > 1.0 {
        discard;
    }

    let t_sec = cfg.params.x;
    let c_yaw = cos(rec.yaw);
    let s_yaw = sin(rec.yaw);
    let T = vec3<f32>(c_yaw, 0.0, -s_yaw);
    let B = vec3<f32>(s_yaw, 0.0, c_yaw);
    let N_base = vec3<f32>(0.0, 1.0, 0.0);

    var pbr: PbrInput = pbr_input_new();
    pbr.is_orthographic = view.clip_from_view[3].w == 1.0;
    pbr.V = calculate_view(in.world_position, pbr.is_orthographic);
    pbr.frag_coord = in.position;
    pbr.world_position = in.world_position;
    pbr.world_normal = N_base;
    pbr.material.flags |= STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;

    var sun_dir = normalize(cfg.sun_and_wet.xyz);
    if lights.n_directional_lights > 0u {
        sun_dir = normalize(lights.directional_lights[0].direction_to_light);
    }

    let dist_m = length(view.world_position - in.world_position.xyz);
    let lod_fade = 1.0 - smoothstep(cfg.params.z, cfg.params.w, dist_m);

    if rec.kind <= 1u || rec.kind >= 4u {
        // --- Modes 0 (Lightning), 1 (Fire Scorch), 4 (Frost Rime), 5 (Blade Gouge): Adaptive 8–16 Layer POM ---
        let v_ts = normalize(vec3<f32>(
            dot(pbr.V, T),
            dot(pbr.V, B),
            max(dot(pbr.V, N_base), 0.18),
        ));
        let depth_scale = cfg.params.y * max(rec.glow_color.a, 0.25) * lod_fade;
        var hit_uv = uv;
        var hit_h = textureSampleGrad(height_tex, decal_sampler, uv, uv_dx, uv_dy).r;
        var self_shadow = 1.0;

        // Beyond 30 m (`lod_fade == 0.0`), skip POM + self-shadow loops completely (fast 1-tap PBR decal!)
        if depth_scale > 0.0005 {
            // Clamp grazing parallax vector length so 8–16 linear + 3 binary POM steps NEVER slice-step!
            let raw_parallax = (v_ts.xy / max(v_ts.z, 0.34)) * depth_scale;
            let p_len = length(raw_parallax);
            let parallax_vec = select(raw_parallax, raw_parallax * (0.046 / p_len), p_len > 0.046);

            // Adaptive 8–16 layer POM raymarch: 8 layers steep overhead, 16 layers at low horizon grazing angles
            let num_steps = clamp(i32(round(mix(16.0, 8.0, clamp(v_ts.z, 0.0, 1.0)))), 8, 16);
            let layer_step = 1.0 / f32(num_steps);
            let delta_uv = parallax_vec * layer_step;

            var cur_uv = uv;
            var cur_layer = 0.0;
            var cur_h = hit_h;
            var prev_uv = cur_uv;
            var prev_layer = 0.0;
            var prev_h = cur_h;

            for (var i = 0; i < 16; i = i + 1) {
                if i >= num_steps {
                    break;
                }
                let cur_depth = 1.0 - cur_h;
                if cur_layer >= cur_depth {
                    break;
                }
                prev_uv = cur_uv;
                prev_layer = cur_layer;
                prev_h = cur_h;
                cur_uv = clamp(cur_uv - delta_uv, vec2<f32>(0.005), vec2<f32>(0.995));
                cur_layer = cur_layer + layer_step;
                cur_h = textureSampleGrad(height_tex, decal_sampler, cur_uv, uv_dx, uv_dy).r;
            }

            // Secant interpolation + 3 binary-search refinement steps for crisp 3D crack walls
            let after_d = (1.0 - cur_h) - cur_layer;
            let before_d = (1.0 - prev_h) - prev_layer;
            let sec_w = clamp(after_d / max(after_d - before_d, 1e-4), 0.0, 1.0);
            var lo_uv = prev_uv;
            var hi_uv = cur_uv;
            var lo_l = prev_layer;
            var hi_l = cur_layer;
            hit_uv = mix(cur_uv, prev_uv, sec_w);
            var hit_l = mix(cur_layer, prev_layer, sec_w);
            hit_h = textureSampleGrad(height_tex, decal_sampler, hit_uv, uv_dx, uv_dy).r;

            for (var b = 0; b < 3; b = b + 1) {
                if hit_l < (1.0 - hit_h) {
                    lo_uv = hit_uv;
                    lo_l = hit_l;
                } else {
                    hi_uv = hit_uv;
                    hi_l = hit_l;
                }
                hit_uv = (lo_uv + hi_uv) * 0.5;
                hit_l = (lo_l + hi_l) * 0.5;
                hit_h = textureSampleGrad(height_tex, decal_sampler, hit_uv, uv_dx, uv_dy).r;
            }

            // 4-step tangent-space self-shadowing toward dominant Northern Song sun
            let l_ts = normalize(vec3<f32>(
                dot(sun_dir, T),
                dot(sun_dir, B),
                max(dot(sun_dir, N_base), 0.20),
            ));
            let sh_delta = (l_ts.xy / max(l_ts.z, 0.25)) * depth_scale * 0.25;
            var shadow_occ = 0.0;
            for (var s = 1; s <= 4; s = s + 1) {
                let s_frac = f32(s) * 0.25;
                let s_uv = clamp(hit_uv + sh_delta * f32(s), vec2<f32>(0.005), vec2<f32>(0.995));
                let s_h = textureSampleGrad(height_tex, decal_sampler, s_uv, uv_dx, uv_dy).r;
                let ray_h = hit_h + s_frac * (1.0 - hit_h);
                shadow_occ = max(shadow_occ, clamp((s_h - ray_h) * 3.2, 0.0, 1.0));
            }
            self_shadow = 1.0 - shadow_occ * 0.72;
        }

        // Full 4-channel POM sample at converged `hit_uv` matching `vfx_manifest.json`:
        // R = height, G = incandescent crack glow, B = radial blast scorch, A = boundary mask.
        let hit_tex = textureSampleGrad(height_tex, decal_sampler, hit_uv, uv_dx, uv_dy);

        // Tangent-space perturbed crack normal transformed to world space
        let n_ts_raw = textureSampleGrad(normal_tex, decal_sampler, hit_uv, uv_dx, uv_dy).rgb * 2.0 - vec3<f32>(1.0);
        let n_ts = normalize(vec3<f32>(n_ts_raw.x * 1.55, n_ts_raw.y * 1.55, max(n_ts_raw.z, 0.20)));
        pbr.N = normalize(T * n_ts.x + B * n_ts.y + N_base * n_ts.z);

        let outer_mask = hit_tex.a * (1.0 - smoothstep(0.86, 0.99, radial_r));
        let crack_depth = clamp(1.0 - hit_h, 0.0, 1.0);
        // Tightened fracture thresholds match Houdini 22 Copernicus basalt plates (`R_plateau ~ 0.92`):
        // flat outer plateaus discard completely so warm tavern floorboards show cleanly around deep cracks!
        let crack_mask = smoothstep(0.24, 0.56, crack_depth);
        let deep_canyon = smoothstep(0.46, 0.88, crack_depth);
        let crack_glow = clamp(hit_tex.g * (0.48 + 0.72 * deep_canyon), 0.0, 1.0);
        let scorch_mask = smoothstep(0.35, 0.85, hit_tex.b) * (1.0 - smoothstep(0.54, 0.88, radial_r));
        // High-frequency PCG rubble & charred splinter micro-grain breaks up flat regions on wooden floorboards
        let rubble_grain = vnoise(hit_uv * 28.0) * 0.62 + vnoise(hit_uv * 64.0) * 0.38;

        if rec.kind == 5u {
            // Mode 5: Anisotropic Blade Gouge / Stone Chip Scar (crisp linear furrow chipped into flagstones/wood)
            let gouge_len = 1.0 - smoothstep(0.55, 0.92, abs(centered.x));
            let gouge_w = 1.0 - smoothstep(0.025, 0.11 + 0.05 * crack_depth, abs(centered.y + (hit_h - 0.5) * 0.08));
            let chip_rim = (1.0 - smoothstep(0.05, 0.14, abs(centered.y))) * gouge_len * crack_mask * 0.35;
            let alpha = clamp(max(gouge_w * gouge_len, chip_rim) * clamp(rec.intensity, 0.0, 1.0), 0.0, 0.90);
            if alpha < 0.05 {
                discard;
            }
            let stone_chip = vec3<f32>(0.018, 0.016, 0.016) * (0.55 + 0.85 * rubble_grain) * (0.42 + 0.58 * self_shadow);
            let deep_furrow = vec3<f32>(0.004, 0.0045, 0.0055) * (0.25 + 0.75 * self_shadow);
            pbr.material.base_color = vec4<f32>(mix(stone_chip, deep_furrow, gouge_w), alpha);
            pbr.material.perceptual_roughness = mix(0.92, 0.58, gouge_w);
            pbr.material.metallic = 0.0;
            pbr.material.reflectance = vec3<f32>(0.08);
            pbr.material.emissive = vec4<f32>(0.0, 0.0, 0.0, 0.0);
        } else if rec.kind == 4u {
            // Mode 4: Weathered Slate-Indigo Frost Rime Crevices (ONLY deep carved fracture veins — zero reflective pancake!)
            let vein_mask = max(crack_mask * 0.88, crack_glow);
            let alpha = clamp(outer_mask * vein_mask, 0.0, 0.90);
            if alpha < 0.05 {
                discard;
            }
            let rime_rim = vec3<f32>(0.024, 0.038, 0.058) * (0.40 + 0.60 * self_shadow);
            let glacial_core = vec3<f32>(0.008, 0.020, 0.040) * (0.30 + 0.70 * self_shadow);
            let ndotv = clamp(dot(pbr.N, pbr.V), 0.0, 1.0);
            let ice_fresnel = 0.06 + 0.94 * pow(max(1.0 - ndotv, 1e-4), 4.0);
            let glow_gate = smoothstep(0.04, 0.22, crack_glow);
            let frost_emit = lake_return(
                (vec3<f32>(0.22, 0.56, 0.98) * pow(max(crack_glow, 1e-4), 1.85) * glow_gate
                    + vec3<f32>(0.12, 0.28, 0.46) * ice_fresnel * deep_canyon * 0.28)
                    * rec.intensity,
                0.38,
                1.15,
            );
            pbr.material.base_color = vec4<f32>(mix(rime_rim, glacial_core, crack_mask), alpha);
            pbr.material.perceptual_roughness = mix(0.68, 0.18, deep_canyon);
            pbr.material.metallic = 0.0;
            pbr.material.reflectance = vec3<f32>(0.14 + 0.42 * deep_canyon);
            pbr.material.emissive = vec4<f32>(frost_emit, 0.0);
        } else {
            // Modes 0 (Lightning Crater) & 1 (Fire Scorch Crater): charred basalt crevices + matte edges (zero pale-grey IBL sheet!)
            let pulse = 0.88 + 0.12 * sin(t_sec * 4.6 + hit_uv.x * 11.0 - hit_uv.y * 8.5);
            let scorch_w = select(0.28, 0.45, rec.kind == 1u);
            let decal_presence = max(crack_mask, max(crack_glow, scorch_mask * scorch_w));
            let alpha = clamp(outer_mask * decal_presence, 0.0, 0.94);
            if alpha < 0.05 {
                discard;
            }

            // Deep charred-basalt canyon walls with rubble micro-contrast + 4-step sun self-shadowing (`self_shadow`)
            let basalt_rim = vec3<f32>(0.011, 0.010, 0.011) * (0.58 + 0.84 * rubble_grain) * (0.32 + 0.68 * self_shadow);
            let abyss_wall = vec3<f32>(0.0018, 0.0020, 0.0026) * (0.20 + 0.80 * self_shadow);
            let base_col = mix(basalt_rim, abyss_wall, clamp(scorch_mask * 0.65 + crack_mask * 0.85, 0.0, 1.0));

            // Confine rich saturated incandescent magma / electric Qi glow strictly inside deep canyon crevices
            let glow_gate = smoothstep(0.02, 0.14, crack_glow);
            let core_intensity = pow(max(crack_glow, 1e-4), 1.85) * glow_gate;
            let deep_accent = select(
                vec3<f32>(0.32, 0.85, 2.35), // Electric cyan-violet Lightning fissure floor
                vec3<f32>(2.45, 1.38, 0.26), // Molten amber-gold Fire fissure floor
                rec.kind == 1u,
            );
            let fissure_col = mix(
                rec.glow_color.rgb,
                deep_accent,
                pow(max(crack_glow, 1e-4), 2.6) * glow_gate * 0.55,
            );
            let emit_rgb = lake_return(
                fissure_col * core_intensity * pulse * rec.intensity * (0.55 + 0.45 * self_shadow) * 2.15,
                0.46,
                1.45,
            );

            pbr.material.base_color = vec4<f32>(base_col, alpha);
            pbr.material.perceptual_roughness = mix(0.95, 0.38, core_intensity);
            pbr.material.metallic = 0.0;
            pbr.material.reflectance = vec3<f32>(0.06 + 0.14 * deep_canyon);
            pbr.material.emissive = vec4<f32>(emit_rgb, 0.0);
        }
    } else {
        // --- Modes 2 (Coagulated Glossy Wet Arterial Blood) & 3 (Spilled Northern Song Wine) (`em_U_xk7pBk`) ---
        // Channels from `wet_blood_decal.png`: R=pigment thickness, G=wet meniscus, B=micro-ripple/dry rim, A=splatter+droplets.
        let b_tex = textureSampleGrad(blood_tex, decal_sampler, uv, uv_dx, uv_dy);
        // Trust baked `b_tex.a` directly (zero circular bleed!) so razor-clean whip streaks & 64 satellite droplets read crisply!
        let pool_mask = clamp(b_tex.a, 0.0, 1.0);
        let alpha = smoothstep(0.08, 0.38, pool_mask) * clamp(rec.intensity, 0.0, 1.0);
        if alpha < 0.025 {
            discard;
        }

        // Bimodal wet liquid meniscus: mirror-smooth wet interior (roughness 0.020) + dark matte dried rim (0.64)
        let wet_core = clamp(mix(smoothstep(0.28, 0.72, pool_mask), b_tex.g, 0.72), 0.0, 1.0);
        let coagulated = smoothstep(0.45, 0.92, b_tex.r * wet_core);
        let fresh_ripple_env = exp(-max(rec.age_sec, 0.0) * 0.42);
        let ripple_wave = (sin(radial_r * 28.0 - t_sec * 6.0) * exp(-radial_r * 2.2) * fresh_ripple_env
            + (b_tex.b - 0.5) * 0.42) * 0.075;
        let dir_xz = centered / max(radial_r, 0.02);
        let meniscus_slope = dir_xz * ((1.0 - wet_core) * 0.30 + ripple_wave);
        let world_n = normalize(N_base + T * meniscus_slope.x + B * meniscus_slope.y);
        pbr.N = world_n;

        // Deep coagulated arterial oxblood (`kind=2`) & dark translucent Shaoxing amber-mahogany wine (`kind=3`)
        // (Zero opaque orange paint or flat pink blotches under sunlit PBR!)
        let coag_liquid = select(
            vec3<f32>(0.030, 0.0015, 0.0025),
            vec3<f32>(0.028, 0.009, 0.002),
            rec.kind == 3u,
        );
        let wet_liquid = select(
            vec3<f32>(0.092, 0.004, 0.006),
            vec3<f32>(0.068, 0.024, 0.0045),
            rec.kind == 3u,
        );
        let dry_edge = select(
            vec3<f32>(0.052, 0.006, 0.008),
            vec3<f32>(0.044, 0.016, 0.0035),
            rec.kind == 3u,
        );
        var liquid_albedo = mix(dry_edge, wet_liquid, wet_core);
        liquid_albedo = mix(liquid_albedo, coag_liquid, coagulated * 0.84);

        // Crisp analytic Song sky-dome + sun-reflection mirror sheen across the glossy wet meniscus!
        let ndotv = clamp(dot(world_n, pbr.V), 0.0, 1.0);
        let fresnel = 0.04 + 0.96 * pow(max(1.0 - ndotv, 1e-4), 4.4);
        let refl_v = reflect(-pbr.V, world_n);
        let sky_env = mix(vec3<f32>(0.14, 0.20, 0.28), vec3<f32>(0.68, 0.82, 0.96), clamp(refl_v.y * 0.85 + 0.15, 0.0, 1.0));
        let half_v = normalize(sun_dir + pbr.V);
        let sun_glint = pow(max(dot(world_n, half_v), 1e-4), 196.0) * 1.85 * wet_core;
        let wet_glint = lake_return(
            (sky_env * fresnel * 0.46 * wet_core + vec3<f32>(1.08, 0.98, 0.84) * sun_glint * 0.68)
                * max(cfg.sun_and_wet.w, 0.75),
            0.35,
            1.20,
        );

        let liquid_opacity = select(
            clamp(alpha * 0.88, 0.0, 0.90),
            clamp(alpha * 0.72, 0.0, 0.76),
            rec.kind == 3u,
        );
        pbr.material.base_color = vec4<f32>(liquid_albedo, liquid_opacity);
        pbr.material.perceptual_roughness = mix(0.64, 0.020, wet_core);
        pbr.material.metallic = 0.04;
        pbr.material.reflectance = vec3<f32>(mix(0.38, 0.98, wet_core));
        pbr.material.emissive = vec4<f32>(wet_glint * 0.52, 0.0);
    }

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
