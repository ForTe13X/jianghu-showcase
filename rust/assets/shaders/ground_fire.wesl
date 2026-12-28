// Fire left behind after the impact. The furnace bed and curved, rooted
// flame strips share a mesh. UV ranges are disjoint, with no texture atlas.
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::depth_ndc_to_view_z;
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> fire: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var turbulence: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var flow_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let t = fire.x;
    let phase = fire.z + in.color.r;
    let pulse = fire.w;
    let v = in.uv.y;
    let bed = in.uv.x > 1.5;
    let disk = (in.uv - vec2<f32>(2.5, 0.5)) * 2.0;
    let lateral = in.uv.x - 0.5;

    // The noise map streams along U. Scroll it *up* each strip, then
    // displace the faster incandescent filaments with the slow soot field.
    let flow = vec2<f32>(v * 0.43 - t * (0.49 + 0.14 * in.color.r), lateral * 0.17);
    let uv = select(flow, disk * 0.64 + vec2<f32>(0.041, -0.073) * t, bed) + vec2<f32>(phase);
    let n = textureSample(turbulence, flow_sampler, uv);
    let flame = textureSample(turbulence, flow_sampler,
        uv * 1.71 + vec2<f32>(-0.17 * t, 0.20 * (n.b - 0.5)));

    var heat = 0.0;
    var alpha = 0.0;
    if bed {
        let r = length(disk);
        let ring_band = smoothstep(0.42, 0.78, r) * (1.0 - smoothstep(0.90, 1.0, r));
        let rim = (1.0 - smoothstep(0.0, 0.085, abs(r - 0.86 + 0.13 * (n.b - 0.5))))
            * smoothstep(0.28, 0.66, n.r);
        let cracks = smoothstep(0.54, 0.78, flame.g + n.g * 0.20) * (0.35 + 0.65 * ring_band);
        let fallout = 1.0 - smoothstep(0.92, 1.0, r);
        heat = clamp(0.32 * rim + 0.36 * cracks + 0.12 * n.r + 0.08 * pulse, 0.0, 0.58);
        alpha = fallout * (0.04 + 0.22 * rim + 0.14 * cracks);
    } else {
        let curl = 0.13 * sin(phase * 24.0 + v * 8.0 - t * 5.2) + (n.b - 0.5) * 0.34;
        let edge = abs(lateral + curl * v);
        let strip_gate = smoothstep(0.22, 0.68, 0.5 + 0.5 * sin(in.color.r * 37.7 + t * 2.1));
        let taper = 1.0 - smoothstep(0.09 - 0.08 * v, 0.27 - 0.14 * v, edge);
        let envelope = taper * (1.0 - smoothstep(0.26, 0.44, abs(lateral)))
            * (1.0 - smoothstep(0.44, 0.76, v));
        let lick = n.r * 0.58 + flame.g * 0.42 + 0.10 * pulse - v * 0.56;
        let body = smoothstep(0.12, 0.44, lick);
        heat = clamp((lick + 0.06) * 1.15 * taper, 0.0, 1.0);
        alpha = envelope * body * (0.28 + 0.26 * strip_gate);
    }

    @if(DEPTH_PREPASS) {
        let depth = prepass_depth(in.position, 0u);
        if depth > 0.0 {
            let gap = depth_ndc_to_view_z(in.position.z) - depth_ndc_to_view_z(depth);
            alpha *= smoothstep(0.0, select(0.14, 0.022, bed), max(0.0, gap));
        }
    }
    let near = smoothstep(0.48, 1.95, distance(view.world_position, in.world_position.xyz));
    let coal = vec3<f32>(0.055, 0.036, 0.028);
    let flame_red = vec3<f32>(0.76, 0.31, 0.14);
    let gold = vec3<f32>(1.38, 1.02, 0.62);
    let hot = mix(coal, flame_red, smoothstep(0.10, 0.58, heat));
    var out: FragmentOutput;
    out.color = vec4<f32>(mix(hot, gold, smoothstep(0.62, 1.0, heat)), alpha * near * fire.y);
    return out;
}
