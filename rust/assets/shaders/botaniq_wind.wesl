// M74 Dynamic Wind-Driven Botaniq 5-Stratum Sway & Four-Season Botanical Palette Shader
// Applied to GPU-batched Botaniq meadow grass, wildflowers/ferns, and shoreline cattail reeds:
//   - @vertex: Dual-octave world-space wind gust displacement weighted strictly by `(1.0 - uv.y)^1.75`
//     so roots remain 100% ground-locked (0.000m float) while tips sway organically with WeatherRegime!
//   - @fragment: Four-Season botanical hue/chroma coupling (Spring tender jade -> Summer deep emerald ->
//     Autumn golden sedge & crimson -> Winter frost-dusted ochre) + backlit sun-rim & rain sheen!
import bevy_pbr::render::{
    mesh_functions,
    view_transformations::position_world_to_clip,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{Vertex, VertexOutput, decompress_vertex};
@else
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct BotaniqWindParams {
    // x = time_sec (deterministic from sim.tick), y = wind_strength (0.2..1.35),
    // z = wind_dir_x, w = wind_dir_z
    wind_params: vec4<f32>,
    // x = season_f (0=Spring, 1=Summer, 2=Autumn, 3=Winter),
    // y = wetness (0..1), z = bend_scale (1.0=grass, 1.45=reeds, 0.85=wildflowers), w = flower_preserve (0..1)
    season_params: vec4<f32>,
    // Wave-12 (`M120`): x,y,z = hero/horse world position, w = radial trample radius in meters
    trample_pos_radius: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> wind_cfg: BotaniqWindParams;

fn compute_trample_offset(world_pos: vec3<f32>, uv_y: f32) -> vec3<f32> {
    let radius = wind_cfg.trample_pos_radius.w;
    if radius <= 0.01 {
        return vec3<f32>(0.0);
    }
    // Only ground-level grass/wildflower blades near hero/horse foot elevation react to trampling;
    // overhead tree canopies remain untouched while blade roots (`uv_y == 1.0`) stay 100% locked!
    let dy = world_pos.y - wind_cfg.trample_pos_radius.y;
    if dy < -0.45 || dy > 1.35 {
        return vec3<f32>(0.0);
    }
    let tip = pow(clamp(1.0 - uv_y, 0.0, 1.0), 1.55);
    if tip <= 0.0001 {
        return vec3<f32>(0.0);
    }
    let delta_xz = world_pos.xz - wind_cfg.trample_pos_radius.xz;
    let dist_sq = dot(delta_xz, delta_xz);
    if dist_sq >= radius * radius {
        return vec3<f32>(0.0);
    }
    let dist = sqrt(max(dist_sq, 0.0004));
    let push_dir = delta_xz / dist;
    let falloff = smoothstep(radius, 0.14, dist);
    let push_mag = falloff * 0.44 * tip;
    let drop_y = -falloff * 0.24 * tip;
    return vec3<f32>(push_dir.x * push_mag, drop_y, push_dir.y * push_mag);
}

fn compute_wind_offset(world_pos: vec3<f32>, uv_y: f32) -> vec3<f32> {
    // uv.y == 1.0 at ground root (strictly zero displacement!), uv.y == 0.0 at blade tip!
    let tip = pow(clamp(1.0 - uv_y, 0.0, 1.0), 1.75);
    let t = wind_cfg.wind_params.x;
    let strength = wind_cfg.wind_params.y * wind_cfg.season_params.z;
    let wdir = normalize(wind_cfg.wind_params.zw + vec2<f32>(0.0001, 0.0));
    let ortho = vec2<f32>(-wdir.y, wdir.x);

    // Dual-octave traveling wind gust wave + micro blade flutter across world space
    let along = dot(world_pos.xz, wdir);
    let across = dot(world_pos.xz, ortho);
    let primary_gust = sin(along * 0.22 - t * (1.85 + strength * 0.95) + sin(across * 0.14) * 1.3);
    let micro_flutter = sin(along * 0.85 + across * 0.62 - t * 3.9) * 0.32;
    let wave = (0.35 + 0.65 * primary_gust + micro_flutter) * strength * 0.16 * tip;
    let cross_sway = cos(across * 0.48 - t * 2.4 + along * 0.18) * strength * 0.055 * tip;

    let disp_xz = wdir * wave + ortho * cross_sway;
    // Slight arc-length drop when bending heavily so blades never rubber-stretch upward
    let drop_y = -min(dot(disp_xz, disp_xz) * 0.42, 0.12);
    return vec3<f32>(disp_xz.x, drop_y, disp_xz.y);
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

    var world_pos = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(vertex.position, 1.0),
    );
@if(VERTEX_UVS_A) {
    let offset = compute_wind_offset(world_pos.xyz, vertex.uv.y)
        + compute_trample_offset(world_pos.xyz, vertex.uv.y);
    world_pos = vec4<f32>(world_pos.xyz + offset, 1.0);
    out.uv = vertex.uv;
}
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;

    out.world_position = world_pos;
    out.position = position_world_to_clip(world_pos.xyz);

@if(PREPASS_PIPELINE) {
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS && VERTEX_NORMALS) {
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        vertex.normal,
        vertex_no_morph.instance_index,
    );
}
@if(MOTION_VECTOR_PREPASS) {
    out.previous_world_position = out.world_position;
}
}
@else {
@if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        vertex.normal,
        vertex_no_morph.instance_index,
    );
@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(
        world_from_local,
        vertex.tangent,
        vertex_no_morph.instance_index,
    );
@if(VERTEX_COLORS)
    out.color = vertex.color;
}

@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

    return out;
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    // Strict AlphaMode::Mask cutout discard (honors 0.45 grass-blade cutoff & 0.34 foliage cutoff)
    let mask_cutoff = max(pbr.material.alpha_cutoff, 0.34);
    if pbr.material.base_color.a < mask_cutoff {
        discard;
    }

    let season_f = clamp(wind_cfg.season_params.x, 0.0, 3.0);
    let wetness = clamp(wind_cfg.season_params.y, 0.0, 1.0);
    let flower_keep = clamp(wind_cfg.season_params.w, 0.0, 1.0);
    let tip = clamp(1.0 - in.uv.y, 0.0, 1.0);

    var col = pbr.material.base_color.rgb;
    // Detect vibrant floral blossoms (pink/crimson/gold petals) so flowers stay colorful across seasons
    let max_c = max(col.r, max(col.g, col.b));
    let is_blossom = smoothstep(0.06, 0.22, col.r - col.g) * flower_keep;

    // Four-Season Song botanical color grading (Spring tender jade -> Summer emerald -> Autumn gold/russet -> Winter frost ochre)
    let spring_tint = vec3<f32>(1.04, 1.12, 0.94);
    let summer_tint = vec3<f32>(0.92, 1.04, 0.96);
    let autumn_tint = vec3<f32>(1.28, 0.94, 0.56);
    let winter_tint = vec3<f32>(0.88, 0.86, 0.78);

    var s_tint = spring_tint;
    if season_f < 1.0 {
        s_tint = mix(spring_tint, summer_tint, season_f);
    } else if season_f < 2.0 {
        s_tint = mix(summer_tint, autumn_tint, season_f - 1.0);
    } else {
        s_tint = mix(autumn_tint, winter_tint, season_f - 2.0);
    }

    // Apply seasonal tint predominantly to foliage blades while keeping blossoms recognizable
    col = mix(col * s_tint, col * mix(vec3<f32>(1.0), s_tint, 0.35), is_blossom);

    // Subtle winter hoarfrost sparkle on blade tips (`season_f > 2.2`)
    let winter_frost = clamp((season_f - 2.15) / 0.85, 0.0, 1.0) * smoothstep(0.45, 0.95, tip);
    col = mix(col, vec3<f32>(0.68, 0.72, 0.76) * max(max_c, 0.35), winter_frost * 0.42);

    // M85 Report 60 / v44 A20: physically motivated sunlit leaf translucency (`0.42` backlit glow)
    // eliminates dark silhouette crushing on maple, willow, bamboo & meadow crowns under low sun!
    let back_glow = 0.42 * smoothstep(0.18, 0.92, tip);
    let warm_trans = vec3<f32>(1.14, 1.06, 0.78);
    col = col * (0.95 + 0.16 * tip) + col * warm_trans * back_glow * 0.24;

    // Live rain wetness sheen on swaying grass & reeds
    if wetness > 0.01 {
        col = col * mix(1.0, 0.78, wetness * 0.55);
        pbr.material.perceptual_roughness = clamp(pbr.material.perceptual_roughness - wetness * 0.32, 0.28, 0.92);
    }

    pbr.material.base_color = vec4<f32>(col, pbr.material.base_color.a);

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
