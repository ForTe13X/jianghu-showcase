// M37 Northern Song Box-Projected Interior-Mapping Parallax Lattice Windows
// Adapted from `bevy-survival-lab/assets/shaders/facade_glass.wesl` for traditional Song Dynasty
// timber lattice frames (`冰裂纹/步步锦` mullions) over oiled-silk/rice-paper translucent glazing
// revealing warm candlelit/oil-lamp interior room depth, bookshelves, ink scrolls & silk curtains.
// Uses `-pbr.V` so box-projected parallax stays exact in BOTH Orthographic & ArchViz Perspective!
import bevy_pbr::{
    render::{
        forward_io::{FragmentOutput, VertexOutput},
        pbr_fragment::pbr_input_from_standard_material,
        pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    },
};

struct SongWindowParams {
    // x = room_depth (default 1.75), y = night_glow (0.45 day .. 3.4 dusk/night), z = lit_share (0.35 day .. 0.82 night), w = lattice_opacity (0.85)
    interior_params: vec4<f32>,
    // xyz = sky reflection tint (linear), w = fresnel_strength (0.65)
    reflection_params: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> win_cfg: SongWindowParams;

// M85 Report 59 Cross-Vendor Deterministic Integer u32 PCG Hash (NVIDIA/AMD 99.98% parity!)
fn pcg_u32(v_in: u32) -> u32 {
    let state = v_in * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

fn hash31(p: vec3<f32>) -> f32 {
    let ix = bitcast<u32>(i32(floor(p.x)));
    let iy = bitcast<u32>(i32(floor(p.y)));
    let iz = bitcast<u32>(i32(floor(p.z)));
    let h = pcg_u32(ix ^ pcg_u32(iy ^ pcg_u32(iz + 0x9e3779b9u)));
    return f32(h & 0x00FFFFFFu) * (1.0 / 16777216.0);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let n = normalize(pbr.world_normal);
    let view_to_cam = normalize(pbr.V);
    let ray_world = -view_to_cam;
    let is_horiz_face = abs(n.y) >= 0.72;

    let right = select(
        normalize(cross(vec3(0.0, 1.0, 0.0), n)),
        vec3(1.0, 0.0, 0.0),
        is_horiz_face,
    );
    let up = select(vec3(0.0, 1.0, 0.0), normalize(cross(n, right)), is_horiz_face);

    // Deterministic per-room seed quantized cleanly across facades, storeys & bays
    let cell_u = dot(in.world_position.xz, right.xz);
    let cell_n = dot(in.world_position.xz, n.xz);
    let room_id = floor(vec3(cell_u * 0.42, in.world_position.y * 0.34, cell_n * 0.60));
    let r0 = hash31(room_id);
    let r1 = hash31(room_id + vec3(17.3, 5.1, 11.7));
    let r2 = hash31(room_id + vec3(41.9, 23.4, 3.8));
    let r3 = hash31(room_id + vec3(9.2, 61.7, 29.1));

    // Normalized pane coordinates `uv` in [0, 1]
    let uv = fract(in.uv);
    let p2 = uv * 2.0 - vec2(1.0, 1.0);
    let depth = select(1.75, win_cfg.interior_params.x, win_cfg.interior_params.x > 0.2);

    // Ray-box intersection inside `[-1, 1] x [-1, 1] x [0, depth]`
    let rdx_raw = dot(ray_world, right);
    let rdy_raw = -dot(ray_world, up);
    let rdx = select(rdx_raw, 0.0005, abs(rdx_raw) < 0.0005);
    let rdy = select(rdy_raw, 0.0005, abs(rdy_raw) < 0.0005);
    let rdz = max(dot(ray_world, -n), 0.14);

    let tx = (select(-1.0, 1.0, rdx > 0.0) - p2.x) / rdx;
    let ty = (select(-1.0, 1.0, rdy > 0.0) - p2.y) / rdy;
    let tz = depth / rdz;
    let t_hit = min(min(tx, ty), tz);
    let hit = vec3(p2.x + rdx * t_hit, p2.y + rdy * t_hit, rdz * t_hit);

    let is_back = tz <= tx && tz <= ty;
    let is_horiz = !is_back && ty <= tx;
    let is_ceiling = is_horiz && rdy < 0.0;

    // Authentic Northern Song interior palette: limewashed plaster, cedar panelling, celadon study, lacquered pavilion
    var wall_col = vec3(0.28, 0.24, 0.18);
    if r0 < 0.30 {
        wall_col = vec3(0.32, 0.27, 0.20); // Song warm limewash
    } else if r0 < 0.58 {
        wall_col = vec3(0.24, 0.16, 0.10); // lacquered timber hall
    } else if r0 < 0.80 {
        wall_col = vec3(0.21, 0.25, 0.22); // celadon scholar study
    } else {
        wall_col = vec3(0.29, 0.18, 0.14); // vermilion winehouse alcove
    }

    // Three authentic Song night-lamp temperatures: 2100K beeswax candle, 2700K sesame oil lantern, 3600K silk shade
    var lamp_warm = vec3(1.00, 0.56, 0.19);
    if r1 >= 0.72 {
        lamp_warm = vec3(1.00, 0.80, 0.46);
    } else if r1 >= 0.36 {
        lamp_warm = vec3(1.00, 0.68, 0.30);
    }

    var room_col = wall_col * 0.76;
    var fixture_boost = 0.0;

    if is_ceiling {
        // Dark timber Song ceiling beams & central hanging silk lantern glow
        let beam = 0.72 + 0.28 * step(0.22, fract(hit.x * 2.5));
        room_col = vec3(0.20, 0.14, 0.09) * beam;
        let cz = abs(hit.z / depth - 0.46);
        let in_lantern = abs(hit.x) < 0.26 && cz < 0.18;
        fixture_boost = select(0.0, 1.85, in_lantern);
    } else if is_horiz {
        // Dark cypress plank floor
        let plank = 0.82 + 0.18 * sin(hit.x * 14.0 + r2 * 6.28);
        room_col = vec3(0.14, 0.095, 0.062) * plank;
    } else if is_back {
        // Wainscot dado + shan-shui hanging scroll or lacquered bookshelves + warm lantern pool
        let wainscot = select(1.0, 0.54, hit.y > 0.58);
        let lamp_pool = exp(-dot(hit.xy - vec2((r2 - 0.5) * 0.6, -0.14), hit.xy - vec2((r2 - 0.5) * 0.6, -0.14)) * 2.8);
        let has_scroll = r1 > 0.44 && abs(hit.x) < 0.28 && hit.y > -0.52 && hit.y < 0.26;
        let has_shelves = r1 <= 0.44 && hit.y > -0.20 && hit.y < 0.68 && fract(hit.y * 4.8) < 0.26;
        var detail = wall_col * wainscot * (0.76 + 0.52 * lamp_pool);
        if has_scroll {
            detail = mix(detail, vec3(0.36, 0.33, 0.26), 0.74);
        } else if has_shelves {
            detail *= 0.58;
        }
        room_col = detail;
    } else {
        let wall_grad = mix(1.04, 0.62, clamp(hit.y * 0.5 + 0.5, 0.0, 1.0));
        room_col = wall_col * 0.68 * wall_grad;
    }

    let depth_ao = exp(-hit.z * 0.52);
    room_col *= depth_ao;

    // Subtle vertical silk drapes & bamboo sun-blinds behind carved wooden lattice
    if !is_horiz_face {
        let blind_drop = select(0.0, 0.14 + r2 * 0.34, r1 < 0.55);
        if uv.y < blind_drop {
            let bamboo_slat = 0.74 + 0.26 * sin(uv.y * 62.0);
            room_col = mix(room_col, vec3(0.28, 0.22, 0.13) * bamboo_slat, 0.78);
            fixture_boost *= 0.25;
        }
        if r3 < 0.48 {
            let edge = 0.66 + r0 * 0.20;
            if abs(p2.x) > edge {
                let fold = 0.78 + 0.22 * sin(p2.x * 26.0);
                let silk_col = mix(vec3(0.28, 0.12, 0.10), vec3(0.16, 0.23, 0.20), step(0.5, r2));
                room_col = mix(room_col, silk_col * fold, 0.82);
                fixture_boost *= 0.20;
            }
        }
    }

    // Separate the procedural `tex.lattice_window` dark carved timber muntins from the luminous translucent paper cells!
    // Darker pixels in `pbr.material.base_color` are wood muntin frames; brighter pixels are rice-paper panes.
    let tex_rgb = pbr.material.base_color.rgb;
    let tex_luma = dot(tex_rgb, vec3(0.299, 0.587, 0.114));
    let pane_mask = smoothstep(0.14, 0.34, tex_luma);
    let wood_mullion_col = tex_rgb * vec3(0.92, 0.84, 0.72);

    // Sash perimeter AO & shichen-driven lit occupancy
    let edge_d = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
    let sash_ao = smoothstep(0.0, 0.09, edge_d);
    let lit_share = win_cfg.interior_params.z;
    let night_glow = win_cfg.interior_params.y;
    let is_ground_shop = in.world_position.y < 3.6;
    let eff_share = select(lit_share, min(lit_share + 0.26, 0.88), is_ground_shop);
    let is_lit = r3 < eff_share;
    let lit_strength = select(0.08, 0.58 + 0.52 * r2, is_lit);

    // Subtle Fresnel sky reflection on oiled-silk/lacquered window panes
    let refl = reflect(ray_world, n);
    let horizon_col = win_cfg.reflection_params.rgb * vec3(0.84, 0.88, 0.92);
    let zenith_col = win_cfg.reflection_params.rgb * vec3(0.38, 0.56, 0.84);
    let sky_refl = mix(horizon_col, zenith_col, pow(clamp(refl.y, 0.0, 1.0), 0.68));
    let ndotv = max(dot(n, view_to_cam), 0.001);
    let fresnel = clamp((0.06 + 0.54 * pow(1.0 - ndotv, 3.4)) * win_cfg.reflection_params.w, 0.06, 0.58);

    // Blend parallax interior room depth gently through translucent Song rice-paper glazing
    let paper_tint = mix(room_col * sash_ao * (0.58 + 0.55 * lit_strength), tex_rgb * 0.42, 0.22);
    let pane_base = mix(paper_tint, sky_refl, fresnel * 0.38);
    let final_base = mix(wood_mullion_col, pane_base, pane_mask);

    let room_emissive = (room_col * lamp_warm * (0.76 + fixture_boost * 1.10) + lamp_warm * fixture_boost * 0.26)
        * sash_ao
        * lit_strength
        * night_glow
        * pane_mask
        * (1.0 - fresnel * 0.25);

    pbr.material.base_color = vec4(clamp(final_base, vec3(0.015), vec3(0.84)), 1.0);
    pbr.material.emissive = vec4(0.0);
    pbr.material.perceptual_roughness = mix(0.68, 0.16, pane_mask);
    pbr.material.metallic = 0.0;
    pbr.material.reflectance = vec3<f32>(mix(0.24, 0.62, pane_mask));

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(
        pbr,
        apply_pbr_lighting(pbr) + vec4(room_emissive * 1.18, 0.0),
    );
    return out;
}
