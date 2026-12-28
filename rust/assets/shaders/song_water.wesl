// M37 Upgraded Northern Song Water Shader — adapted from `bevy-survival-lab/assets/shaders/water.wesl`
// Combines `DepthPrepass` true physical column-depth measurement, Beer-Lambert jade/silt absorption,
// shallow screen-space refraction (`VIEW_TRANSMISSION_TEXTURE`), Schlick Fresnel grazing sky reflection,
// noise-warped organic shoreline/rapids foam, and `is_pool` lotus-pond/oasis caustic shimmer.
import bevy_pbr::{
    render::{
        forward_io::{FragmentOutput, VertexOutput},
        mesh_view_bindings::{globals, lights, view},
        pbr_fragment::pbr_input_from_standard_material,
        pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
        view_transformations::{frag_coord_to_ndc, position_ndc_to_world, depth_ndc_to_view_z},
    },
};

@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

@if(VIEW_TRANSMISSION_TEXTURE)
import bevy_pbr::render::mesh_view_bindings::{view_transmission_sampler, view_transmission_texture};

struct SongWaterParams {
    // rgb = linear deep jade-teal tint, a = Beer-Lambert absorption scale (default ~1.0)
    deep_color: vec4<f32>,
    // rgb = linear shallow luminous jade tint, a = shimmer / caustic boost (0.4..1.1)
    shallow_color: vec4<f32>,
    // xy = flow_dir, z = flow_speed, w = uv_scale
    flow_params: vec4<f32>,
    // x = min_z (or < -500 for freeform river/oasis/creek), y = max_z, z = foam_width_m (< 0.08 => calm pool), w = deterministic time_override (>= 0)
    bounds_z: vec4<f32>,
    hull_a: vec4<f32>,
    hull_b: vec4<f32>,
    speed_mps: vec4<f32>,
    edges: array<vec4<f32>, 22>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> water: SongWaterParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var water_normal_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var water_normal_sampler: sampler;

fn unpack_normal_rg(rg: vec2<f32>) -> vec3<f32> {
    let xy = rg * 2.0 - 1.0;
    let z = sqrt(max(1.0 - dot(xy, xy), 0.0));
    return vec3(xy, z);
}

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

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i), hash21(i + vec2(1.0, 0.0)), u.x),
        mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x),
        u.y,
    );
}

// Two oblique wave trains break up the long specular band. Different
// wavelengths and directions keep the troughs from marching in lockstep.
// Slopes come from a height field. Fade each train before the projected
// spacing approaches a pixel. This adds no normal-map or scene reads.
// The height of the same two wave trains selects a narrow band
// in which to preserve small highlights. Everything is filtered in
// screen space, including the height, before picking out the crests.
fn wind_chop(xz: vec2<f32>, time: f32, wind: vec2<f32>) -> vec3<f32> {
    let across = vec2(-wind.y, wind.x);
    let long_dir = wind * 0.940 + across * 0.342;
    let short_dir = wind * 0.819 - across * 0.574;
    // Angular wavenumber k in radians/metre and frequency sqrt(g k).
    let theta = vec2(13.8 * dot(long_dir, xz), 28.6 * dot(short_dir, xz));
    let weight = 1.0 - smoothstep(vec2(0.48), vec2(1.54), fwidth(theta));
    let phase = theta - vec2(11.635, 16.749) * time;
    let slope = cos(phase) * weight;
    let normal = long_dir * (0.036 * slope.x) + short_dir * (0.025 * slope.y);
    // A slope amplitude of k*A gives about a 3:1 height ratio.
    let crest = dot(vec2(0.75, 0.25), sin(phase) * weight);
    return vec3(normal, crest);
}

// Per-fragment response close to a moving hull. The vector stores the
// centre and forward unit direction. The contact line persists at berth,
// while the bow wash and trailing ripples follow speed through the water.
// Returns horizontal normal perturbation, broken foam and contact shadow.
fn wetted_side(idx: u32, starboard: bool) -> vec2<f32> {
    let row = water.edges[idx];
    return select(vec2(-row.x, row.y), row.zw, starboard);
}

fn hull_water(xz: vec2<f32>, boat: vec4<f32>, motion: f32, t: f32, chop: vec2<f32>, base: u32) -> vec4<f32> {
    let delta = xz - boat.xy;
    if dot(delta, delta) > 64.0 {
        return vec4(0.0);
    }
    let side_axis = vec2(-boat.w, boat.z);
    let lateral = dot(delta, side_axis);
    let side = abs(lateral);
    let along = dot(delta, boat.zw);
    let tail = -along;
    if side > 4.7 || along > 3.1 || tail > 7.3 {
        return vec4(0.0);
    }

    let speed = clamp(motion * 0.38, 0.0, 1.0);
    // Width differs on the two sides of a rolling skiff. Sample
    // the same eleven sections used to build its wetted timber.
    let outside = lateral >= 0.0;
    let nose = wetted_side(base, outside);
    let transom = wetted_side(base + 10u, outside);
    var low = base;
    var high = base + 10u;
    for (var i = 0u; i < 4u; i += 1u) {
        let mid = (low + high) / 2u;
        if wetted_side(mid, outside).y <= tail {
            low = mid;
        } else {
            high = mid;
        }
    }
    let a = wetted_side(low, outside);
    let b = wetted_side(high, outside);
    let width = mix(a.x, b.x, clamp((tail - a.y) / max(0.001, b.y - a.y), 0.0, 1.0));
    let grain = dot(chop, vec2(0.62, 0.38));
    let edge = max(side - width, max(nose.y - tail, tail - transom.y)) + grain * 0.065;
    let dark = (1.0 - smoothstep(-0.05, 0.24, edge)) * 0.52;
    let contact_band = (1.0 - smoothstep(0.03, 0.19, abs(edge - 0.045)));
    let ridge = side - 0.24 - nose.x - 0.34 * (tail - nose.y - 0.29) + 0.09 * grain;
    let wash = smoothstep(-2.72, -1.85, tail) * (1.0 - smoothstep(0.0, 6.0, tail));
    let phi = ridge * 20.0 - t * 1.70;
    let bands = cos(phi) * (1.0 - smoothstep(0.20, 0.91, abs(ridge)));
    let bow = (1.0 - smoothstep(0.015, 0.135, abs(ridge))) * wash;
    let stern = smoothstep(2.18, 2.78, tail) * (1.0 - smoothstep(2.82, 7.25, tail))
        * (1.0 - smoothstep(0.10, 0.92, side));
    let swirl = sin(tail * 17.0 - t * 6.0 + lateral * 3.2 + grain * 9.0);
    let perturb = side_axis * sign(lateral) * (bands * wash * speed * 0.13 + contact_band * 0.07)
        + boat.zw * (swirl * speed * stern * 0.105);
    let flecks = clamp(0.52 + 2.1 * grain + 0.24 * swirl, 0.0, 1.0);
    let white = contact_band * (0.052 + speed * 0.28) +
        speed * (0.27 * bow + 0.075 * max(bands, 0.0) * wash + 0.10 * stern);
    return vec4(perturb, white * flecks, dark);
}

// West Lake only. Follow the reflected ray against the opaque scene the
// camera has already drawn. No extra camera. Missing depth, silhouettes
// without a close intersection and off-screen rays keep the sky response.
@if(VIEW_TRANSMISSION_TEXTURE && DEPTH_PREPASS)
fn reflect_near(origin: vec3<f32>, dir: vec3<f32>) -> vec4<f32> {
    if dir.y < 0.012 {
        return vec4(0.);
    }
    let start = view.clip_from_world * vec4(origin + vec3(0.,0.014,0.),1.);
    let ray = view.clip_from_world * vec4(dir,0.);
    var lo = 0.;
    var hi = 0.;
    var hit = false;
    var coord = vec2(0.);
    var residual = 100.;
    // The first twelve depths are concentrated near the skiff. On the
    // first crossing, spend up to four further samples bracketing it.
    var refinement = 0;
    for (var i = 1; i <= 16; i += 1) {
        if !hit && i > 12 { break; }
        if hit {
            if refinement >= 4 { break; }
            refinement += 1;
        }
        let s = f32(i);
        let t = select(s * (0.055 + s * 0.063), (lo + hi) * 0.5, hit);
        let clip = start + ray * t;
        if clip.w <= 0. { break; }
        let ndc = clip.xyz / clip.w;
        let uv = ndc.xy * vec2(0.5,-0.5) + 0.5;
        if any(uv <= vec2(0.001)) || any(uv >= vec2(0.999)) || ndc.z < 0.000001 || ndc.z > 1. {
            break;
        }
        let pixel = uv * view.viewport.zw + view.viewport.xy;
        let depth = prepass_depth(vec4(pixel,0.,1.), 0u);
        if depth <= ndc.z {
            lo = t;
        } else {
            hi = t;
            coord = pixel;
            residual = depth_ndc_to_view_z(depth) - depth_ndc_to_view_z(ndc.z);
            hit = true;
        }
    }
    if !hit || residual > 0.28 { return vec4(0.); }
    let at = coord / vec2<f32>(textureDimensions(view_transmission_texture));
    let edge = min(at,vec2(1.)-at);
    let confidence = smoothstep(0.,0.058,min(edge.x,edge.y))
        * (1.-smoothstep(0.064,0.28,residual)) * (1.-smoothstep(6.3,9.8,hi));
    let radiance = textureSampleLevel(view_transmission_texture,view_transmission_sampler,at,0.).rgb;
    return vec4(min(radiance,vec3(3.5)),confidence);
}

// Wave U4 (`LWR-03`): Dual-lobe Henyey-Greenstein underwater phase function (0 extra texture taps!)
fn hg_phase(cos_theta: f32, g: f32) -> f32 {
    let g2 = g * g;
    let denom = max(1.0 + g2 - 2.0 * g * cos_theta, 0.04);
    return (1.0 - g2) / (12.5663706 * denom * sqrt(denom));
}

// The sun reflection can cover an entire landing in the bright end
// of the water BRDF. Keep the ripples and the bow's low response.
// A scalar shoulder in exposed linear light preserves chromaticity,
// with unit slope at the join. No texture or additional light sample.
fn lake_return(incident: vec3<f32>, start: f32, span: f32) -> vec3<f32> {
    let peak = max(incident.r, max(incident.g, incident.b));
    let excess = max(peak - start, 0.);
    let ratio = span / (span + excess);
    let limited = start + excess * ratio;
    return incident * min(1., limited / max(peak, start));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);

    let t = select(globals.time, water.bounds_z.w, water.bounds_z.w >= 0.0);
    let xz = in.world_position.xz;
    let lake = water.speed_mps.w > 0.;
    let flow_len = length(water.flow_params.xy);
    let flow_dir = select(vec2(0.92, 0.38), water.flow_params.xy / max(flow_len, 1e-5), flow_len > 1e-4);
    let spd = water.flow_params.z;
    let sc = select(0.22, water.flow_params.w, water.flow_params.w > 0.001);

    // Dual counter-scrolling + rotated fine ripple normal octaves from scanned `water-nor_gl.ktx2`
    let base_uv = xz * sc;
    let uv_a = base_uv + flow_dir * (t * spd);
    let rot = mat2x2<f32>(vec2(0.866, 0.5), vec2(-0.5, 0.866));
    let uv_b = (rot * base_uv) * 1.48 - flow_dir * (t * spd * 0.74);
    let uv_c = base_uv * 2.85 + vec2(-flow_dir.y, flow_dir.x) * (t * spd * 0.42);

    let n_a = unpack_normal_rg(textureSample(water_normal_map, water_normal_sampler, uv_a).rg);
    let n_b = unpack_normal_rg(textureSample(water_normal_map, water_normal_sampler, uv_b).rg);
    let n_c = unpack_normal_rg(textureSample(water_normal_map, water_normal_sampler, uv_c).rg);
    // Band-limit fine ripple octave on non-lake canals so Act III bridge crane pans have zero sub-pixel shimmer
    let fine_aa = select(1.0 - smoothstep(0.05, 0.22, max(length(dpdx(uv_c)), length(dpdy(uv_c)))), 1.0, lake);
    let n_ts = normalize(vec3((n_a.xy * 0.56 + n_b.xy * 0.46 + n_c.xy * (0.28 * fine_aa)) * 0.68, max(n_a.z * n_b.z, 1e-3)));

    var wash = vec4(0.0);
    if water.speed_mps.w > 0.0 {
        wash = hull_water(xz, water.hull_a, water.speed_mps.x, t, n_c.xy, 0u)
            + hull_water(xz, water.hull_b, water.speed_mps.y, t, n_c.xy, 11u);
    }
    let base_n = normalize(pbr.world_normal);
    var surface_slope = vec2(n_ts.x, -n_ts.y);
    var crest = 0.;
    if lake {
        // Short waves lose energy in a breaking wake. Preserve the
        // bow and stern signal and leave the other water bodies alone.
        let wind_ripple = wind_chop(xz, t, flow_dir);
        let unbroken = 1.0 - clamp(2.0 * wash.z, 0.0, 0.87);
        surface_slope -= wind_ripple.xy * unbroken;
        crest = wind_ripple.z * unbroken;
    }
    let world_n = normalize(vec3(base_n.x + surface_slope.x + wash.x, max(base_n.y * n_ts.z, 0.28), base_n.z + surface_slope.y + wash.y));
    pbr.N = world_n;

    // Straight quay distance fallback + true DepthPrepass water column thickness over real submerged bed
    let use_z_bounds = water.bounds_z.x > -500.0;
    let edge_d = min(abs(xz.y - water.bounds_z.x), abs(xz.y - water.bounds_z.y));
    var water_depth = select(1.15, clamp(edge_d * 0.55, 0.0, 2.2), use_z_bounds);

    @if(DEPTH_PREPASS) {
        let bed_depth = prepass_depth(in.position, 0u);
        if bed_depth > 0.0 && bed_depth < 0.999999 {
            let bed_world = position_ndc_to_world(frag_coord_to_ndc(vec4(in.position.xy, bed_depth, 1.0)));
            let dy = max(in.world_position.y - bed_world.y, 0.0);
            let dist = length(in.world_position.xyz - bed_world);
            let measured = select(dy, dist * 0.65, dy < 0.002 && dist > 0.02);
            if measured >= 0.0 && measured < 18.0 {
                water_depth = measured;
            }
        }
    }

    // Effective shore depth smoothly reaches 0.0 right at sloped banks and straight stone quays
    let shore_depth = select(water_depth, min(water_depth, edge_d * 0.48), use_z_bounds);

    // Wave U4 (`LWR-03`): Snell slant-path refracted optical column length (`eta = n_air/n_water = 0.75`)
    // + Beer-Lambert RGB extinction + dual-lobe Henyey-Greenstein underwater in-scattering (`<= 3` taps, 0 extra tex reads)
    let cos_theta_v = clamp(dot(world_n, pbr.V), 0.12, 1.0);
    let sin_theta_v_sq = max(1.0 - cos_theta_v * cos_theta_v, 0.0);
    let cos_theta_t = sqrt(max(1.0 - 0.5625 * sin_theta_v_sq, 0.20));
    let slant_depth = min(water_depth / max(cos_theta_t, 0.35), water_depth * 2.25);

    let absorb_scale = select(1.0, water.deep_color.a, water.deep_color.a > 0.05);
    let sigma = vec3(0.46, 0.17, 0.10) * absorb_scale;
    let transmittance = exp(-slant_depth * sigma);
    let swirl = value_noise(xz * 0.52 + flow_dir * (t * 0.34));
    let swirl_fine = value_noise(xz * 1.95 - flow_dir * (t * 0.56));

    // Live sun direction for dual-lobe Henyey-Greenstein underwater in-scattering & wave-crest sparkle
    var sun_dir = normalize(vec3(0.52, 0.78, 0.34));
    if lights.n_directional_lights > 0u {
        sun_dir = normalize(lights.directional_lights[0].direction_to_light);
    }
    let refr_v_raw = refract(-pbr.V, world_n, 0.75);
    let refr_v = select(-pbr.V, normalize(refr_v_raw), dot(refr_v_raw, refr_v_raw) > 1e-4);
    let refr_l_raw = refract(-sun_dir, vec3(0.0, 1.0, 0.0), 0.75);
    let refr_l = select(-sun_dir, normalize(refr_l_raw), dot(refr_l_raw, refr_l_raw) > 1e-4);
    let cos_hg = clamp(dot(refr_v, refr_l), -1.0, 1.0);
    let hg_dual = mix(hg_phase(cos_hg, -0.25), hg_phase(cos_hg, 0.72), 0.62);
    let hg_sun_gate = smoothstep(0.04, 0.38, sun_dir.y);
    let hg_boost = mix(1.0, clamp(0.84 + hg_dual * 1.15, 0.80, 1.32), hg_sun_gate * (1.0 - transmittance.g));

    let volume_scatter = mix(
        water.deep_color.rgb,
        water.shallow_color.rgb,
        clamp(exp(-slant_depth * 0.54) * 0.82 + swirl_fine * 0.16, 0.0, 1.0),
    ) * hg_boost;

    // Shallow underwater bed refraction via `view_transmission_texture` when enabled, or organic silt bed
    let canal_caustic_boost = select(1.25, 1.0, lake);
    let caustic = pow(clamp(1.0 - abs(n_ts.x - n_ts.y) * 2.35, 0.0, 1.0), 4.2)
        * (0.55 + 0.45 * swirl_fine)
        * water.shallow_color.a
        * canal_caustic_boost;
    var refracted_bed = mix(
        water.deep_color.rgb * 0.72,
        water.shallow_color.rgb * (0.86 + 0.18 * swirl),
        exp(-water_depth * 0.72),
    ) + vec3(0.08, 0.24, 0.22) * caustic * exp(-water_depth * 0.45);

    // Preserve the canal and oasis treatment on views that already
    // configured transmission. The lake transmits through the PBR path.
    @if(VIEW_TRANSMISSION_TEXTURE) {
        if !lake {
            let screen_uv = in.position.xy / view.viewport.zw;
            let refract_uv = clamp(
                screen_uv + world_n.xz * 0.036 * clamp(water_depth * 0.85, 0.05, 1.0),
                vec2(0.001),
                vec2(0.999),
            );
            refracted_bed = textureSample(view_transmission_texture, view_transmission_sampler, refract_uv).rgb
                + vec3(0.05, 0.16, 0.15) * caustic * exp(-water_depth * 0.65);
        }
    }

    // Natural wet-silt bank absorption softens the shallows so water blends into stone/earth banks
    // instead of cutting a sharp luminous cyan seam along the shoreline!
    let shallow_bank_blend = 1.0 - smoothstep(0.0, 0.38, shore_depth);
    let silt_tint = vec3(0.068, 0.074, 0.062);
    let water_body_raw = refracted_bed * transmittance + volume_scatter * (vec3(1.0) - transmittance);
    let water_body = mix(water_body_raw, mix(water_body_raw * 0.72, silt_tint, 0.45), shallow_bank_blend * 0.75);

    // Schlick Fresnel grazing sky & lantern reflection (softened right at shallow edge contact)
    let ndotv = max(dot(world_n, pbr.V), 0.001);
    let f0 = 0.024;
    let fresnel = (f0 + (1.0 - f0) * pow(1.0 - ndotv, 5.0)) * smoothstep(0.0, 0.14, shore_depth);

    // Noise-warped organic shoreline / quay / alpine rapids foam (`bounds_z.z < 0.08` => serene lotus pool)
    let is_pool = water.bounds_z.z > 0.001 && water.bounds_z.z < 0.08;
    let shore_warp = (value_noise(xz * 1.15) - 0.5) * 0.14
        + (value_noise(xz * 3.10 + vec2(4.1, -2.7)) - 0.5) * 0.06;
    let organic_depth = max(shore_depth + shore_warp, 0.0);
    let foam_limit = select(0.36, clamp(water.bounds_z.z * 0.56, 0.18, 0.62), water.bounds_z.z > 0.08);
    // Taper foam cleanly to 0 at the hairline shore contact (`0..0.055 m`) so banks never show a hard white stripe
    let contact_fade = smoothstep(0.0, 0.055, shore_depth);
    let shore_factor = (1.0 - smoothstep(0.04, foam_limit, organic_depth)) * contact_fade;
    let wave_lap = 0.5 + 0.5 * sin(organic_depth * 20.0 - t * 2.6 + n_ts.x * 3.4);
    let f_tex = value_noise(xz * 3.4 + flow_dir * (t * 0.58)) * 0.62
        + value_noise(xz * 8.6 - flow_dir * (t * 0.82)) * 0.38;
    let shore_foam = smoothstep(0.46, 0.84, f_tex + wave_lap * 0.30) * shore_factor;
    let lacy_collar = (1.0 - smoothstep(0.02, 0.16, organic_depth)) * contact_fade * smoothstep(0.48, 0.82, f_tex) * 0.36;
    // Natural alpine rapids whitewater streaks when flowing through curved mountain gorges
    let rapids_foam = select(
        smoothstep(0.72, 0.93, swirl * 0.55 + swirl_fine * 0.45)
            * clamp(water.bounds_z.z * 0.50, 0.0, 0.48)
            * smoothstep(0.06, 0.30, shore_depth),
        0.0,
        use_z_bounds,
    );
    let foam = select(clamp(shore_foam + lacy_collar + rapids_foam, 0.0, 1.0), 0.0, is_pool);

    // Subtle sunlit specular sparkle riding wave crests (faded at shoreline contact)
    let half_v = normalize(sun_dir + pbr.V);
    let spec_spark = pow(max(dot(world_n, half_v), 0.0), 120.0) * 1.45 * (1.0 - foam * 0.85) * contact_fade;

    let foam_albedo = vec3(0.76, 0.79, 0.76);
    let pool_albedo = mix(water_body, mix(water.shallow_color.rgb, water.deep_color.rgb, clamp(water_depth * 0.85, 0.18, 0.72)), 0.38)
        + vec3(0.03, 0.11, 0.10) * caustic * contact_fade;
    let lake_body = select(mix(water_body, foam_albedo, foam * 0.54), pool_albedo, is_pool);
    let final_albedo = mix(lake_body * (1.0 - min(wash.w, 0.62)), foam_albedo, min(wash.z, 0.56));

    let base_alpha = clamp(
        mix(0.48 + 0.44 * (1.0 - transmittance.r), 0.96, fresnel * 0.62 + foam * 0.58),
        0.34,
        0.96,
    );
    // Smooth depth-absorbed shoreline feathering reaches near-zero alpha right at bank contact (eliminates hard seams!)
    let shore_fade = smoothstep(0.0, 0.24, shore_depth);
    let pool_fade = smoothstep(0.0, 0.14, water_depth);
    let natural_alpha = clamp(base_alpha * shore_fade + foam * 0.16 * shore_fade, 0.02, 0.96);
    let alpha = select(
        natural_alpha,
        clamp(mix(0.76, 0.93, fresnel * 0.55) * mix(0.20, 1.0, pool_fade), 0.12, 0.94),
        is_pool,
    );

    pbr.material.base_color = vec4(final_albedo, alpha);
    // Remove artificial `final_albedo * 0.08` cyan self-emission; keep only subtle sunlit wave-crest sparkle
    let sparkle = vec3(0.88, 0.92, 0.86) * (spec_spark * 0.45);
    pbr.material.emissive = vec4(select(sparkle, vec3(0.), lake), 1.0);
    let usual = select(mix(0.075, 0.72, foam), 0.085, is_pool);
    let wind = 0.128 + 0.049 * swirl_fine + 0.016 * swirl;
    pbr.material.perceptual_roughness = select(usual,wind,lake) + min(wash.z, 0.42);
    pbr.material.metallic = 0.02;
    // The lake already gets a second (screen space) reflection at
    // grazing incidence. Leave its dielectric reflectance near F0=0.022.
    pbr.material.reflectance = vec3<f32>(select(clamp(0.40 + fresnel * 0.48, 0.22, 0.92), 0.37, lake));

    var out: FragmentOutput;
    var lit = apply_pbr_lighting(pbr);
    if lake {
        // The background in the transmitted view already went through
        // its own materials. Compress only the lake's return, before
        // mixing near reflections, main fog, bloom and tonemapping.
        // Retain the bright ridges of a reflection without adding any
        // emitters. A shaded crest can never get brighter than its input.
        let crest_mask = smoothstep(0.46, 1.0, crest);
        let span = 0.68 + (1.22 + 0.88 * swirl_fine) * crest_mask * crest_mask;
        lit = vec4(lake_return(lit.rgb, 0.32, span), lit.a);
    } else {
        // Gentle specular shoulder on non-lake canals/rivers prevents harsh cyan-white glare under raking sun
        lit = vec4(lake_return(lit.rgb, 0.42, 1.35), lit.a);
    }
    @if(VIEW_TRANSMISSION_TEXTURE && DEPTH_PREPASS) {
        if lake {
            // The view texture is already exposed. Mix in this same
            // linear HDR space before the scene-wide fog and tonemap.
            let facet = normalize(mix(base_n,world_n,0.46));
            let bounce = reflect_near(in.world_position.xyz,reflect(-pbr.V,facet));
            let veil = min(0.62,0.11 + fresnel * 0.64) * (1. - 0.92 * wash.z);
            lit = vec4(mix(lit.rgb,bounce.rgb * vec3(0.77,0.90,0.90),veil * bounce.a), lit.a);
        }
    }
    out.color = main_pass_post_lighting_processing(pbr,lit);
    return out;
}
