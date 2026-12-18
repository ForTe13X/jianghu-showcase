// Direct light, mapped colour and the fitted actors' measured surfaces.
// Keep the same mesh, morphs, shadow maps, fog and main-pass transforms.
// No history buffers or neighbouring screen colours are used.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::PbrInput,
};

struct Transport {
    profile: vec4<f32>,
    wash: f32,
    layer: u32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> tissue: Transport;

// Probe the lighting on the local curved surface at the same pigmentation.
// Keep the fine specular detail at the centre of the filter.
fn beside(p: PbrInput, along: vec3<f32>, curvature: f32) -> vec3<f32> {
    var q = p;
    let step_mm = tissue.profile.w;
    let slope = min(0.53, step_mm * curvature);
    let arc = along - 0.5 * slope * p.world_normal;
    q.world_position = p.world_position + vec4(arc * (0.001 * step_mm), 0.0);
    q.world_normal = normalize(p.world_normal + along * slope);
    q.N = normalize(mix(p.N, p.world_normal, 0.72) + along * slope);
    return apply_pbr_lighting(q).rgb;
}

// Group adjacent lit planes of the face, neck and hand. Recover a
// bounded light level relative to the *same* skin pigment after the
// three optical probes, shadows and indirect light. Zero stays black.
// The softer response on the upper lobe keeps wet lips and hard
// specular glints. Eyelashes, hair and the iris have other materials.
fn colour_planes(p: PbrInput, colour: vec3<f32>) -> vec3<f32> {
    let weight = vec3(0.2126, 0.7152, 0.0722);
    let lit = max(dot(colour, weight), 0.0);
    let pigment = max(dot(p.material.base_color.rgb, weight), 0.016);
    let light = lit / (lit + pigment);
    let diffuse = smoothstep(0.23, 0.56, p.material.perceptual_roughness)
        * (1.0 - smoothstep(0.68, 0.95, light));
    let facing = abs(dot(p.world_normal, p.V));
    let turn = 1.0 - smoothstep(0.08, 0.33, facing);
    let warm = smoothstep(0.217, 0.322, light);
    let pearl = smoothstep(0.473, 0.557, light);
    let level = 1.175 - 1.185 * light + 0.365 * warm + 0.301 * pearl;
    let tone = mix(vec3(1.035, 0.945, 1.155), vec3(1.038, 1.007, 1.052), warm);
    let contour = vec3(1.0) - vec3(0.23, 0.31, 0.205) * turn;
    let paint = colour * level * tone * contour;
    return mix(colour, paint, tissue.wash * diffuse);
}

// Separate light and shade over the local weave. Work in the scene
// lighting, before distance fog and colour grading. Keep the reflected
// colour on dark sleeves. A black cloth cannot generate its own light.
fn painted_fibre(p: PbrInput, colour: vec3<f32>) -> vec3<f32> {
    let k = vec3(0.2126, 0.7152, 0.0722);
    let lit = max(dot(colour, k), 0.0);
    let dye = max(dot(p.material.base_color.rgb, k), 0.012);
    let light = lit / (dye + lit);
    let facing = abs(dot(p.world_normal, p.V));
    let turn = 1.0 - smoothstep(0.04, 0.37, facing);
    let key = smoothstep(0.238, 0.363, light);
    let high = smoothstep(0.515, 0.624, light);
    let fold = 1.032 - 1.16 * light + 0.493 * key + 0.322 * high;
    let purple = vec3(1.081, 0.915, 1.152);
    let paper = vec3(1.085, 1.042, 0.986);
    let protective = smoothstep(0.66, 0.94, light);
    let dye_weight = select(0.08, 0.16, tissue.layer == 2u);
    let dyed = max(0.64 * colour, colour + dye_weight * (colour - vec3(lit)));
    var paint = dyed * mix(purple, paper, key) * fold;
    if tissue.layer == 3u {
        // Hold one cool reflective band in the hair. It must go around
        // the head as it turns, and disappear with the light.
        let glint = smoothstep(0.26, 0.52, facing) * (1.0 - smoothstep(0.52, 0.81, facing));
        paint = colour * vec3(0.81, 0.83, 0.95)
            + vec3(0.36, 0.42, 0.52) * min(vec3(lit), colour * 1.3) * glint * key;
    }
    let edge = vec3(1.0) - vec3(0.44, 0.42, 0.3) * turn;
    return mix(colour, paint * edge, tissue.wash * (1.0 - protective));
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
    if tissue.layer != 0u {
        let direct = apply_pbr_lighting(p);
        var dyed = direct;
        if tissue.wash > 0.0 {
            dyed = vec4(painted_fibre(p, direct.rgb), direct.a);
        }
        var cloth_out: FragmentOutput;
        cloth_out.color = main_pass_post_lighting_processing(p, dyed);
        return cloth_out;
    }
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
        let lobe = tissue.profile.rgb * smoothstep(0.18, 0.57, p.material.perceptual_roughness);
        let skin = mix(centre.rgb, spread, lobe);
        col = vec4(colour_planes(p, skin), centre.a);
    }

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(p, col);
    return out;
}
