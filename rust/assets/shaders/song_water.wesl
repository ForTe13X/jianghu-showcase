// M37 Upgraded Northern Song Water Shader — adapted from `bevy-survival-lab/assets/shaders/water.wesl`
// Combines `DepthPrepass` true physical column-depth measurement, Beer-Lambert jade/silt absorption,
// shallow screen-space refraction (`VIEW_TRANSMISSION_TEXTURE`), Schlick Fresnel grazing sky reflection,
// noise-warped organic shoreline/rapids foam, and `is_pool` lotus-pond/oasis caustic shimmer.
import bevy_pbr::{
    render::{
        forward_io::{FragmentOutput, VertexOutput},
        mesh_view_bindings::{globals, view},
        pbr_fragment::pbr_input_from_standard_material,
        pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
        view_transformations::{frag_coord_to_ndc, position_ndc_to_world},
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

// Per-fragment response close to a moving hull. The vector stores the
// centre and forward unit direction. The contact line persists at berth,
// while the bow wash and trailing ripples follow speed through the water.
// Returns horizontal normal perturbation, broken foam and contact shadow.
fn hull_water(xz: vec2<f32>, boat: vec4<f32>, motion: f32, t: f32, chop: vec2<f32>) -> vec4<f32> {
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
    // Softly rounded waterline with a fine entry and broad transom.
    let width = 0.818 - 0.18 * smoothstep(0.64, 2.1, abs(along))
        - 0.57 * smoothstep(1.94, 2.69, along)
        - 0.26 * smoothstep(1.98, 2.70, tail);
    let grain = dot(chop, vec2(0.62, 0.38));
    let edge = max(side - width, abs(along) - 2.64) + grain * 0.10;
    let dark = (1.0 - smoothstep(-0.05, 0.24, edge)) * 0.52;
    let contact_band = (1.0 - smoothstep(0.03, 0.19, abs(edge - 0.045)));
    let ridge = side - 0.40 - 0.34 * (2.20 + tail) + 0.09 * grain;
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

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);

    let t = select(globals.time, water.bounds_z.w, water.bounds_z.w >= 0.0);
    let xz = in.world_position.xz;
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
    let n_ts = normalize(vec3((n_a.xy * 0.56 + n_b.xy * 0.46 + n_c.xy * 0.28) * 0.68, max(n_a.z * n_b.z, 1e-3)));

    var wash = vec4(0.0);
    if water.speed_mps.w > 0.0 {
        wash = hull_water(xz, water.hull_a, water.speed_mps.x, t, n_c.xy)
            + hull_water(xz, water.hull_b, water.speed_mps.y, t, n_c.xy);
    }
    let base_n = normalize(pbr.world_normal);
    let world_n = normalize(vec3(base_n.x + n_ts.x + wash.x, max(base_n.y * n_ts.z, 0.28), base_n.z - n_ts.y + wash.y));
    pbr.N = world_n;

    // Straight quay distance fallback + true DepthPrepass water column thickness over real submerged bed
    let use_z_bounds = water.bounds_z.x > -500.0;
    let edge_d = min(abs(xz.y - water.bounds_z.x), abs(xz.y - water.bounds_z.y));
    var water_depth = select(1.15, clamp(edge_d * 0.55 + 0.14, 0.08, 2.2), use_z_bounds);

    @if(DEPTH_PREPASS) {
        let bed_depth = prepass_depth(in.position, 0u);
        if bed_depth > 0.0 {
            let bed_world = position_ndc_to_world(frag_coord_to_ndc(vec4(in.position.xy, bed_depth, 1.0)));
            let dy = max(in.world_position.y - bed_world.y, 0.0);
            let dist = length(in.world_position.xyz - bed_world);
            let measured = select(dy, dist * 0.65, dy < 0.002 && dist > 0.02);
            if measured > 0.005 && measured < 18.0 {
                water_depth = measured;
            }
        }
    }

    // Beer-Lambert jade/silt volume absorption: red attenuates fast, jade-teal lingers cleanly
    let absorb_scale = select(1.0, water.deep_color.a, water.deep_color.a > 0.05);
    let sigma = vec3(0.46, 0.17, 0.10) * absorb_scale;
    let transmittance = exp(-water_depth * sigma);
    let swirl = value_noise(xz * 0.52 + flow_dir * (t * 0.34));
    let swirl_fine = value_noise(xz * 1.95 - flow_dir * (t * 0.56));
    let volume_scatter = mix(
        water.deep_color.rgb,
        water.shallow_color.rgb,
        clamp(exp(-water_depth * 0.58) * 0.85 + swirl_fine * 0.18, 0.0, 1.0),
    );

    // Shallow underwater bed refraction via `view_transmission_texture` when enabled, or organic silt bed
    let caustic = pow(clamp(1.0 - abs(n_ts.x - n_ts.y) * 2.35, 0.0, 1.0), 4.5)
        * (0.55 + 0.45 * swirl_fine)
        * water.shallow_color.a;
    var refracted_bed = mix(
        water.deep_color.rgb * 0.72,
        water.shallow_color.rgb * (0.86 + 0.18 * swirl),
        exp(-water_depth * 0.72),
    ) + vec3(0.08, 0.22, 0.20) * caustic * exp(-water_depth * 0.45);

    @if(VIEW_TRANSMISSION_TEXTURE) {
        let screen_uv = in.position.xy / view.viewport.zw;
        let refract_uv = clamp(
            screen_uv + world_n.xz * 0.036 * clamp(water_depth * 0.85, 0.05, 1.0),
            vec2(0.001),
            vec2(0.999),
        );
        refracted_bed = textureSample(view_transmission_texture, view_transmission_sampler, refract_uv).rgb
            + vec3(0.05, 0.16, 0.15) * caustic * exp(-water_depth * 0.65);
    }

    let water_body = refracted_bed * transmittance + volume_scatter * (vec3(1.0) - transmittance);

    // Schlick Fresnel grazing sky & lantern reflection
    let ndotv = max(dot(world_n, pbr.V), 0.001);
    let f0 = 0.024;
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - ndotv, 5.0);

    // Noise-warped organic shoreline / quay / alpine rapids foam (`bounds_z.z < 0.08` => serene lotus pool)
    let is_pool = water.bounds_z.z > 0.001 && water.bounds_z.z < 0.08;
    let shore_warp = (value_noise(xz * 1.20) - 0.5) * 0.14
        + (value_noise(xz * 3.10 + vec2(4.1, -2.7)) - 0.5) * 0.06;
    let organic_depth = max(select(water_depth, min(water_depth, edge_d * 0.42), use_z_bounds) + shore_warp, 0.0);
    let foam_limit = select(0.32, clamp(water.bounds_z.z * 0.52, 0.16, 0.58), water.bounds_z.z > 0.08);
    let shore_factor = smoothstep(foam_limit, 0.02, organic_depth);
    let wave_lap = 0.5 + 0.5 * sin(organic_depth * 22.0 - t * 2.8 + n_ts.x * 3.6);
    let f_tex = value_noise(xz * 3.4 + flow_dir * (t * 0.58)) * 0.65
        + value_noise(xz * 8.6 - flow_dir * (t * 0.82)) * 0.35;
    let shore_foam = smoothstep(0.40, 0.78, f_tex + wave_lap * 0.36) * shore_factor;
    let wet_splash = smoothstep(0.09, 0.0, organic_depth) * (0.26 + 0.24 * f_tex);
    // Natural alpine rapids whitewater streaks when flowing through curved mountain gorges
    let rapids_foam = select(
        smoothstep(0.70, 0.92, swirl * 0.55 + swirl_fine * 0.45) * clamp(water.bounds_z.z * 0.55, 0.0, 0.55),
        0.0,
        use_z_bounds,
    );
    let foam = select(clamp(shore_foam + wet_splash + rapids_foam, 0.0, 1.0), 0.0, is_pool);

    // Subtle sunlit specular sparkle riding wave crests
    let sun_dir = normalize(vec3(0.52, 0.78, 0.34));
    let half_v = normalize(sun_dir + pbr.V);
    let spec_spark = pow(max(dot(world_n, half_v), 0.0), 120.0) * 2.4 * (1.0 - foam * 0.85);

    let foam_albedo = vec3(0.84, 0.88, 0.87);
    let pool_albedo = mix(water_body, mix(water.shallow_color.rgb, water.deep_color.rgb, clamp(water_depth * 0.85, 0.18, 0.72)), 0.42)
        + vec3(0.04, 0.16, 0.15) * caustic;
    let lake_body = select(mix(water_body, foam_albedo, foam * 0.76), pool_albedo, is_pool);
    let final_albedo = mix(lake_body * (1.0 - min(wash.w, 0.62)), foam_albedo, min(wash.z, 0.56));

    let base_alpha = clamp(
        mix(0.56 + 0.38 * (1.0 - transmittance.r), 0.97, fresnel * 0.62 + foam * 0.72),
        0.38,
        0.98,
    );
    let edge_feather = smoothstep(0.0, 0.16, organic_depth);
    let natural_alpha = clamp(base_alpha * mix(0.28, 1.0, edge_feather) + foam * 0.22 * edge_feather, 0.26, 0.98);
    let alpha = select(natural_alpha, clamp(mix(0.78, 0.94, fresnel * 0.55), 0.76, 0.95), is_pool);

    pbr.material.base_color = vec4(final_albedo, alpha);
    pbr.material.emissive = vec4(
        final_albedo * 0.08 + vec3(0.86, 0.95, 0.92) * (spec_spark + caustic * 0.28),
        1.0,
    );
    pbr.material.perceptual_roughness = select(mix(0.055, 0.68, foam), 0.065, is_pool) + min(wash.z, 0.42);
    pbr.material.metallic = 0.04;
    pbr.material.reflectance = vec3<f32>(clamp(0.46 + fresnel * 0.52, 0.25, 1.0));

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
