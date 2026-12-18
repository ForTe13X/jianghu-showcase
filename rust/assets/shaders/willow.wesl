// Foreground window for double-sided willow sprays. Colour, normal,
// motion and depth use the same coverage. Light views keep the full leaf.
import bevy_pbr::render::mesh_view_bindings::view;
@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io,
    render::{pbr_prepass_functions, pbr_functions::prepare_world_normal},
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct WindowBand {
    heel: vec4<f32>,
    eye: vec4<f32>,
    toward_eye: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> band: WindowBand;

fn clear_foreground(p: vec3<f32>, uv: vec2<f32>) {
    let delta = view.world_position.xyz - band.eye.xyz;
    if band.heel.w <= 0.0 || dot(delta, delta) > 0.0025 {
        return;
    }

    // Distance to the projected vertical capsule through the actor,
    // measured in metres, independent of zoom and view resolution.
    let n = band.toward_eye.xyz;
    let d = p - band.heel.xyz;
    let y = clamp((d.y - dot(d, n) * n.y) / max(0.01, 1.0 - n.y * n.y), 0.22, 1.81);
    let v = d - vec3(0.0, y, 0.0);
    let depth = dot(v, n);
    if depth > band.toward_eye.w {
        let gap = length(v - n * depth);
        // Stagger the cut along individual sprays. The contour belongs
        // to their geometry, so it stays still during zoom and camera shake.
        if gap < band.heel.w {
            discard;
        }
        if gap < band.heel.w + band.eye.w {
            let ripple = sin(dot(p, vec3(5.5, 2.6, 5.1))) * 0.18
                       + sin(dot(uv, vec2(51.0, -11.0))) * 0.096
                       + sin(dot(uv, vec2(22.0, 36.0))) * 0.079;
            let contour = 0.28 + 0.22 * abs(uv.x - 0.5) + 0.25 * uv.y + ripple;
            if gap < band.heel.w + band.eye.w * clamp(contour, 0.0, 1.0) {
                discard;
            }
        }
    }
}

@if(PREPASS_PIPELINE && PREPASS_FRAGMENT)
@fragment
fn fragment(in: io::VertexOutput, @builtin(front_facing) front: bool) -> io::FragmentOutput {
    pbr_prepass_functions::prepass_sample_color_and_alpha_discard(in);
    clear_foreground(in.world_position.xyz, in.uv);
    var out: io::FragmentOutput;
    @if(NORMAL_PREPASS)
    out.normal = vec4(0.5 * prepare_world_normal(in.world_normal, true, front) + vec3(0.5), 1.0);
    @if(MOTION_VECTOR_PREPASS)
    out.motion_vector = pbr_prepass_functions::calculate_motion_vector(in.world_position, in.previous_world_position);
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
    return out;
}

@if(PREPASS_PIPELINE && !PREPASS_FRAGMENT)
@fragment
fn fragment(in: io::VertexOutput) {
    pbr_prepass_functions::prepass_sample_color_and_alpha_discard(in);
    clear_foreground(in.world_position.xyz, in.uv);
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, front);
    pbr.material.base_color = alpha_discard(pbr.material.flags, pbr.material.alpha_cutoff, pbr.material.base_color);
    clear_foreground(in.world_position.xyz, in.uv);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
