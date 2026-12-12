import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::globals,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct SongWaterParams {
    deep_color: vec4<f32>,    // rgb = linear deep jade-teal, a = unused
    shallow_color: vec4<f32>, // rgb = linear shallow luminous jade, a = shimmer_boost
    flow_params: vec4<f32>,   // xy = flow_dir, z = speed, w = uv_scale
    bounds_z: vec4<f32>,      // x = min_z (north quay), y = max_z (south quay), z = foam_width_m, w = time_override
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> water: SongWaterParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var water_normal_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var water_normal_sampler: sampler;

fn hash21(p: vec2<f32>) -> f32 {
    let p3 = fract(vec3(p.xyx) * 0.1031);
    let q = p3 + dot(p3, p3.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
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

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let t = select(globals.time, water.bounds_z.w, water.bounds_z.w >= 0.0);
    let xz = in.world_position.xz;
    let flow = water.flow_params.xy;
    let spd = water.flow_params.z;
    let sc = water.flow_params.w;

    // Dual counter-scrolling normal octaves from scanned water-nor_gl.ktx2
    let uv_a = xz * sc + flow * (t * spd);
    let uv_b = xz * (sc * 1.62) + vec2(-flow.y * 0.65, flow.x * 0.76) * (t * spd * 0.72);
    let na = textureSample(water_normal_map, water_normal_sampler, uv_a).rg * 2.0 - 1.0;
    let nb = textureSample(water_normal_map, water_normal_sampler, uv_b).rg * 2.0 - 1.0;
    let rip = (na * 0.62 + nb * 0.48) * 0.42;
    pbr.N = normalize(vec3(rip.x, 1.0, rip.y));

    // Distance to nearest north/south bank drives jade depth shift + animated shoreline foam
    let edge_n = abs(xz.y - water.bounds_z.x);
    let edge_s = abs(xz.y - water.bounds_z.y);
    let edge_d = min(edge_n, edge_s);
    let shallow_t = clamp(1.0 - edge_d / 2.25, 0.0, 1.0);
    let caustic = pow(clamp((na.x * nb.y + 0.52), 0.0, 1.0), 3.4) * water.shallow_color.a;
    let swirl = value_noise(xz * 0.48 + flow * (t * 0.35));

    var base_rgb = mix(water.deep_color.rgb, water.shallow_color.rgb, shallow_t * 0.72 + swirl * 0.24);
    base_rgb += vec3(0.16, 0.30, 0.28) * caustic;

    let fn_val = value_noise(vec2(xz.x * 2.1 + t * 0.85, xz.y * 2.8 - t * 0.45));
    let ripple_band = sin(edge_d * 9.5 - t * 3.4 + fn_val * 2.4) * 0.5 + 0.5;
    let foam_mask = smoothstep(water.bounds_z.z, 0.05, edge_d) * (0.48 + 0.52 * ripple_band * fn_val);
    base_rgb = mix(base_rgb, vec3(0.76, 0.90, 0.88), clamp(foam_mask * 0.78, 0.0, 0.85));

    // Subtle crisp sunlit specular glint riding ripple crests
    let sun_dir = normalize(vec3(0.52, 0.78, 0.34));
    let half_v = normalize(sun_dir + pbr.V);
    let spec_spark = pow(max(dot(pbr.N, half_v), 0.0), 112.0) * 3.4;

    pbr.material.base_color = vec4(base_rgb, 1.0);
    pbr.material.emissive = vec4(base_rgb * 0.18 + vec3(0.84, 0.96, 0.92) * (spec_spark + caustic * 0.55), 1.0);
    pbr.material.perceptual_roughness = mix(0.08, 0.44, foam_mask);
    pbr.material.metallic = 0.08;

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
