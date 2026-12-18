// A small, material-local approximation for the two fitted performers.
// Keep the same mesh, morphs, shadow maps, fog and main-pass transforms.
// No history buffers or neighbouring screen colours are used.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::PbrInput,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> tissue: vec4<f32>;

// Probe the lighting on the local curved surface at the same pigmentation.
// Keep the fine specular detail at the centre of the filter.
fn beside(p: PbrInput, along: vec3<f32>, curvature: f32) -> vec3<f32> {
    var q = p;
    let step_mm = tissue.w;
    let slope = min(0.53, step_mm * curvature);
    let arc = along - 0.5 * slope * p.world_normal;
    q.world_position = p.world_position + vec4(arc * (0.001 * step_mm), 0.0);
    q.world_normal = normalize(p.world_normal + along * slope);
    q.N = normalize(mix(p.N, p.world_normal, 0.72) + along * slope);
    return apply_pbr_lighting(q).rgb;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var p = pbr_input_from_standard_material(in, front);
    // U = opposite surface distance (mm / 28), V = convex curvature
    // (per mm / 0.24). Open cuts and unmeasured areas are opaque.
    @if(VERTEX_UVS_B)
    let gauge = clamp(in.uv_b, vec2(0.0), vec2(1.0));
    @else
    let gauge = vec2(1.0, 0.0);
    let thin = 1.0 - gauge.x;
    p.material.thickness = gauge.x * 0.028;
    p.material.diffuse_transmission = 0.22 * thin * thin;

    let centre = apply_pbr_lighting(p);
    var col = centre;
    if !p.is_orthographic {
        // Use the fitted surface tangent, with a stable fallback for a
        // degenerate UV. The complementary weights sum to one per band.
        let n = p.world_normal;
        let up = select(vec3(0.0, 1.0, 0.0), vec3(0.0, 0.0, 1.0), abs(n.y) > 0.95);
        var tangent = normalize(cross(up, n));
        @if(VERTEX_TANGENTS) {
            let d = in.world_tangent.xyz - n * dot(n, in.world_tangent.xyz);
            if dot(d, d) > 0.001 {
                tangent = normalize(d);
            }
        }
        let k = 0.24 * gauge.y;
        let spread = 0.5 * (beside(p, tangent, k) + beside(p, -tangent, k));
        let lobe = tissue.rgb * smoothstep(0.18, 0.57, p.material.perceptual_roughness);
        col = vec4(mix(centre.rgb, spread, lobe), centre.a);
    }

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(p, col);
    return out;
}
