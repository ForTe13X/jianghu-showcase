// Direct light, mapped colour and the fitted actors' measured surfaces.
// Keep the same mesh, morphs, shadow maps, fog and main-pass transforms.
// No history buffers or neighbouring screen colours are used.
// Wave-19 (`W19-4`): Universal anti-rubber character PBR surface shader across
//   * layer 0: Skin (micro-pore normal/roughness breakup + optical SSS / warm terminator wrap)
//   * layer 1: Linen/Cotton/Sash (high-freq woven warp/weft micro-normal + matte Charlie sheen)
//   * layer 2: Silk/Mantle/Brocade (fine diagonal twill micro-normal + soft velvet grazing sheen)
//   * layer 3: Hair (Kajiya-Kay dual-lobe anisotropic strand breakup, zero wet-latex crush)
//   * layer 4: RidingCoat (silk brocade front + dark indigo back-lining when `!front`)
//   * layer 5: Leather/Boots/Straps (multi-scale pebbled leather grain & crease roughness breakup)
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

// Deterministic cross-vendor integer u32 PCG hash for shader-resolution micro-detail
// (slices crisply through 256^2 baked fabric/leather/hair textures without extra VRAM!).
fn char_pcg_u32(v_in: u32) -> u32 {
    let state = v_in * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

fn char_hash21(p: vec2<f32>) -> f32 {
    let ix = bitcast<u32>(i32(floor(p.x)));
    let iy = bitcast<u32>(i32(floor(p.y)));
    let h = char_pcg_u32(ix ^ char_pcg_u32(iy + 0x9e3779b9u));
    return f32(h & 0x00FFFFFFu) * (1.0 / 16777216.0);
}

fn char_vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(char_hash21(i), char_hash21(i + vec2(1.0, 0.0)), u.x),
        mix(char_hash21(i + vec2(0.0, 1.0)), char_hash21(i + vec2(1.0, 1.0)), u.x),
        u.y,
    );
}

// Single-pass analytic value noise + gradient (`x = val, y = d/dx, z = d/dy`) — 3x fewer PCG
// hashes than finite-difference taps for lean SPIR-V across leather & skin micro-detail.
fn char_vnoise_grad(p: vec2<f32>) -> vec3<f32> {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let du = 6.0 * f * (1.0 - f);
    let a = char_hash21(i);
    let b = char_hash21(i + vec2<f32>(1.0, 0.0));
    let c = char_hash21(i + vec2<f32>(0.0, 1.0));
    let d = char_hash21(i + vec2<f32>(1.0, 1.0));
    let val = mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
    let dx = mix(b - a, d - c, u.y) * du.x;
    let dy = mix(c - a, d - b, u.x) * du.y;
    return vec3<f32>(val, dx, dy);
}

// Probe the lighting on the local curved surface at the same pigmentation.
// Keep the fine specular detail at the centre of the filter.
// Wave-19 Hotfix: strictly gated behind `VERTEX_UVS_B && STANDARD_MATERIAL_DIFFUSE_TRANSMISSION`
// so ALL non-UV1-skin pipelines (cloth, hair, leather, Hero UV1 brocade coat, companions, 72J citizens)
// compile ONLY 1x `apply_pbr_lighting()` (4x smaller SPIR-V, ~10x faster NVIDIA Vulkan compile!).
@if(VERTEX_UVS_B && STANDARD_MATERIAL_DIFFUSE_TRANSMISSION)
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
    let dye_weight = select(0.08, 0.16, tissue.layer == 2u || tissue.layer == 4u);
    let dyed = max(0.64 * colour, colour + dye_weight * (colour - vec3(lit)));
    var paint = dyed * mix(purple, paper, key) * fold;
    if tissue.layer == 3u {
        // Hold one subtle cool reflective filament sheen in Guoman hair without latex plastic bands.
        let glint = smoothstep(0.28, 0.54, facing) * (1.0 - smoothstep(0.54, 0.82, facing));
        paint = colour * vec3(0.86, 0.88, 0.97)
            + vec3(0.18, 0.22, 0.30) * min(vec3(lit), colour * 1.15) * glint * key;
    }
    let edge = vec3(1.0) - vec3(0.44, 0.42, 0.3) * turn;
    return mix(colour, paint * edge, tissue.wash * (1.0 - protective));
}

// Compute anti-aliased hair strand tangent frame & lock harmonics in uniform control flow.
// Returns `vec4(streak_val, strand_slope, strand_shift, resolved_aa)`.
fn hair_strand_signal(v: VertexOutput, uv_a: vec2<f32>, uv_rate: f32) -> vec4<f32> {
    let fine_u = uv_a.x * 116.0 + 1.15 * sin(uv_a.y * 5.2 + uv_a.x * 2.1);
    let fine_aa = 1.0 - smoothstep(0.14, 0.48, uv_rate * 116.0);
    var streak = sin(6.2831853 * fine_u) * fine_aa;
    var slope = cos(6.2831853 * fine_u) * fine_aa;
    @if(VERTEX_UVS_A) {
        let dx = dpdx(v.uv);
        let dy = dpdy(v.uv);
        let area = abs(dx.x * dy.y - dx.y * dy.x);
        let world_u = dpdx(v.world_position.xyz) * dy.y - dpdy(v.world_position.xyz) * dx.y;
        let broad = smoothstep(0.032, 0.12, length(world_u) / max(1e-10, area));
        let knot = v.uv.x * 3.85 + 0.22 * sin(v.uv.y * 5.3);
        let crown = v.uv.x * 54.0 + 0.92 * sin(v.uv.y * 4.1 + 1.7 * v.uv.x);
        let u = vec2(knot, crown);
        let resolved = vec2(1.0) - smoothstep(vec2(0.14), vec2(0.49), fwidth(u));
        let locks = sin(6.2831853 * u) * resolved;
        let lock_d = cos(6.2831853 * u) * resolved;
        let lock_s = mix(locks.x, locks.y, broad);
        let lock_slope = mix(lock_d.x, lock_d.y, broad);
        streak = clamp(lock_s * 0.62 + streak * 0.38, -1.0, 1.0);
        slope = clamp(lock_slope * 0.58 + slope * 0.42, -1.0, 1.0);
    }
    let shift = char_vnoise(vec2(uv_a.x * 26.0, uv_a.y * 4.0) + vec2(3.7, -8.1)) - 0.5;
    return vec4<f32>(streak, slope, shift, fine_aa);
}

// Kajiya-Kay dual-lobe anisotropic hair highlight (narrow cool-neutral primary + warm shifted secondary).
// Strictly gated by post-shadow lit luminance so shadowed hair locks never glow in the dark!
fn kajiya_kay_hair_sheen(
    p: PbrInput,
    along: vec3<f32>,
    direct_rgb: vec3<f32>,
    strand: vec4<f32>,
) -> vec3<f32> {
    let k = vec3<f32>(0.2126, 0.7152, 0.0722);
    let lit_luma = max(dot(direct_rgb, k), 0.0);
    let lit_gate = smoothstep(0.012, 0.16, lit_luma) * min(lit_luma * 1.45, 0.52);
    let v_dir = normalize(p.V);
    // Approximate top-key sun/sky half vector aligned with Song outdoor/interior overhead key light.
    let key_dir = normalize(vec3<f32>(0.34, 0.86, 0.38));
    let h_dir = normalize(v_dir + key_dir);
    let n_unit = normalize(p.N);

    let shift = strand.z * 0.16 + strand.x * 0.05;
    let t1 = normalize(along + n_unit * (-0.11 + shift));
    let t2 = normalize(along + n_unit * (0.14 + shift * 1.15));
    let td1 = clamp(dot(t1, h_dir), -1.0, 1.0);
    let td2 = clamp(dot(t2, h_dir), -1.0, 1.0);
    let sin1 = sqrt(max(0.0, 1.0 - td1 * td1));
    let sin2 = sqrt(max(0.0, 1.0 - td2 * td2));

    let primary = pow(sin1, 42.0) * 0.085;
    let secondary = pow(sin2, 16.0) * 0.055;
    let filament = 0.52 + 0.48 * clamp(strand.x * 0.5 + 0.5, 0.0, 1.0);
    let hair_tint = max(p.material.base_color.rgb, vec3<f32>(0.04, 0.035, 0.032));
    let primary_col = vec3<f32>(0.88, 0.90, 0.95) * primary;
    let secondary_col = mix(vec3<f32>(0.30, 0.23, 0.18), hair_tint * 2.4, 0.55) * secondary;
    return (primary_col + secondary_col) * filament * lit_gate;
}

// Always-on photoreal Charlie / velvet micro-fiber grazing sheen for woven Song linen & silk
// (active BOTH in `song_photoreal` when `wash == 0.0` AND under `guoman_huijuan`!).
fn charlie_cloth_sheen(
    p: PbrInput,
    direct_rgb: vec3<f32>,
    is_silk: bool,
    weave_crest: f32,
) -> vec3<f32> {
    let k = vec3<f32>(0.2126, 0.7152, 0.0722);
    let lit_luma = max(dot(direct_rgb, k), 0.0);
    let lit_gate = smoothstep(0.010, 0.15, lit_luma) * min(lit_luma * 1.25, 0.48);
    let ndotv = clamp(dot(normalize(p.N), normalize(p.V)), 0.0, 1.0);
    let power = select(3.6, 2.9, is_silk);
    let grazing = pow(max(1.0 - ndotv, 0.0), power) * smoothstep(0.02, 0.20, ndotv);
    let albedo = p.material.base_color.rgb;
    let a_luma = dot(albedo, k);
    let sheen_tint = mix(vec3<f32>(a_luma), albedo, 0.58) + vec3<f32>(0.055);
    let strength = select(0.14, 0.21, is_silk) * (0.78 + 0.22 * weave_crest);
    return sheen_tint * (grazing * strength * lit_gate);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var p = pbr_input_from_standard_material(in, front);

    // STRICT WGSL UNIFORM CONTROL FLOW: compute ALL screen-space derivatives BEFORE any branch!
    @if(VERTEX_UVS_A)
    let base_uv = in.uv;
    @else
    let base_uv = vec2<f32>(
        in.world_position.x * 1.85 + in.world_position.z * 1.45,
        in.world_position.y * 2.25,
    );
    let uv_rate = max(length(dpdx(base_uv)), length(dpdy(base_uv)));
    let hair_sig = hair_strand_signal(in, base_uv, uv_rate);

    // Orthonormal tangent basis (fitted `world_tangent` when present, stable world-up fallback otherwise).
    let n_base = normalize(p.N);
    let pole = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(n_base.y) > 0.94);
    var t_dir = normalize(cross(pole, n_base));
    var has_fitted_tangent = false;
    @if(VERTEX_TANGENTS) {
        let proj = in.world_tangent.xyz - dot(in.world_tangent.xyz, n_base) * n_base;
        if dot(proj, proj) > 0.001 {
            t_dir = normalize(proj);
            has_fitted_tangent = true;
        }
    }
    let b_dir = normalize(cross(n_base, t_dir));

    // Precompute band-limiting fades in uniform control flow for all character micro-detail layers.
    let linen_aa = 1.0 - smoothstep(0.14, 0.46, uv_rate * 92.0);
    let silk_aa = 1.0 - smoothstep(0.14, 0.46, uv_rate * 148.0);
    let leather_aa = 1.0 - smoothstep(0.14, 0.46, uv_rate * 64.0);
    let skin_pore_aa = 1.0 - smoothstep(0.14, 0.46, uv_rate * 155.0);

    // U = opposite surface distance (mm / 28), V = convex curvature (per mm / 0.24).
    // Open cuts and unmeasured areas are opaque.
    @if(VERTEX_UVS_B && STANDARD_MATERIAL_DIFFUSE_TRANSMISSION)
    let gauge = clamp(in.uv_b, vec2<f32>(0.0), vec2<f32>(1.0));

    let is_silk = tissue.layer == 2u || tissue.layer == 4u;
    let is_cloth = tissue.layer == 1u || is_silk;
    let is_leather = tissue.layer == 5u;
    var weave_crest = 0.5;

    // --- Phase 1: Pre-Lighting Surface Micro-Detail (unified BEFORE single `apply_pbr_lighting`) ---
    if tissue.layer == 0u {
        // Layer 0: Skin (anti-waxy micro-pore normal/roughness breakup + UV1 thin-edge transmission)
        // Preserve Houdini 22 Copernicus ORM lip/nose-bridge subtle sheen (`>= 0.46`) while lifting
        // uncalibrated waxy plastic (`< 0.46`) and keeping baked facial anatomy normals crisp.
        let pore = char_vnoise_grad(base_uv * 155.0 + vec2<f32>(7.3, -13.1));
        p.N = normalize(
            p.N - (t_dir * pore.y + b_dir * pore.z) * (0.028 * skin_pore_aa),
        );
        let skin_rough_base = select(
            p.material.perceptual_roughness,
            max(p.material.perceptual_roughness, 0.58),
            p.material.perceptual_roughness < 0.46,
        );
        p.material.perceptual_roughness = clamp(
            skin_rough_base + (pore.x - 0.5) * 0.045 * skin_pore_aa,
            0.46,
            0.74,
        );
        p.material.reflectance = min(p.material.reflectance, vec3<f32>(0.36));

        @if(VERTEX_UVS_B && STANDARD_MATERIAL_DIFFUSE_TRANSMISSION) {
            let depth_mm = gauge.x * 28.0;
            p.material.thickness = depth_mm * 0.001;
            // Only a thin edge should admit appreciable light from behind.
            // Stop the rear Lambert lobe before a socket or a tooth cavity
            // can illuminate the cheek from inside.
            let edge = 1.0 - smoothstep(5.0, 10.0, depth_mm);
            p.material.diffuse_transmission = 0.24 * edge * exp2(-depth_mm / 1.85);
        }
    } else if tissue.layer == 3u {
        // Layer 3: Hair (anti-swim-cap Kajiya-Kay dual-lobe anisotropic strand breakup;
        // preserves Houdini 22 Groom comb-normal & ORM roughness sheen in `[0.46, 0.78]`!)
        let strand_val = hair_sig.x;
        let strand_slope = hair_sig.y;
        let strand_aa = hair_sig.w;

        p.N = normalize(n_base + t_dir * (strand_slope * 0.14 * max(strand_aa, 0.35)));
        let hair_rough_base = select(
            p.material.perceptual_roughness,
            max(p.material.perceptual_roughness, 0.58),
            p.material.perceptual_roughness < 0.46,
        );
        p.material.perceptual_roughness = clamp(
            hair_rough_base + 0.055 * strand_val + 0.03 * tissue.wash,
            0.46,
            0.78,
        );
        p.material.reflectance = min(p.material.reflectance, vec3<f32>(0.28));
        p.material.base_color = vec4<f32>(
            p.material.base_color.rgb * (1.0 + 0.12 * strand_val + 0.06 * hair_sig.z),
            p.material.base_color.a,
        );

        @if(STANDARD_MATERIAL_ANISOTROPY) {
            let pv = abs(dot(p.V, b_dir));
            let aniso_base = select(0.32, max(tissue.profile.x, 0.48), has_fitted_tangent);
            p.anisotropy_T = select(t_dir, -b_dir, pv > 0.9995);
            p.anisotropy_B = select(b_dir, t_dir, pv > 0.9995);
            p.anisotropy_strength = aniso_base * (1.0 - smoothstep(0.95, 0.999, pv));
        }
    } else if tissue.layer == 4u && !front {
        // Back-face of the split riding coat carries dark indigo lining.
        let lining = vec3<f32>(0.012, 0.021, 0.038) + 0.12 * p.material.base_color.rgb;
        p.material.base_color = vec4<f32>(lining, p.material.base_color.a);
        p.material.perceptual_roughness = 0.93;
        p.material.reflectance = min(p.material.reflectance, vec3<f32>(0.20));
    } else if is_cloth {
        // Layers 1, 2, 4 (front): Always-on woven warp/weft micro-normal & roughness tooth on
        // dielectric silk/linen, smoothly yielding to authored metallic gold-thread embroidery
        // (`p.material.metallic >= 0.45` from Houdini 22 ORM blue channel) so gold stitches gleam!
        let metal_w = smoothstep(0.15, 0.45, p.material.metallic);
        let dielectric_w = 1.0 - metal_w;
        let freq = select(92.0, 148.0, is_silk);
        let w_aa = select(linen_aa, silk_aa, is_silk);
        let w_uv = base_uv * freq;
        let wx = 6.2831853 * w_uv.x;
        let wy = 6.2831853 * (w_uv.y + select(0.0, w_uv.x * 0.25, is_silk));
        let warp = sin(wx);
        let weft = sin(wy);
        let dwarp = cos(wx);
        let dweft = cos(wy);
        let slub = char_vnoise(base_uv * 22.0 + vec2<f32>(5.3, -9.1)) - 0.5;
        // Refine dark obsidian/midnight cloth baked normal intensity smoothly toward geometric
        // `p.world_normal` at 1:1 close-up (preventing coarse pebbled normal clumping on dark
        // Song robes while keeping bright crimson/celadon brocade & gold embroidery at 100%!).
        let cloth_luma = dot(p.material.base_color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        let bump_keep = mix(0.42, 1.0, smoothstep(0.04, 0.26, cloth_luma));
        let n_refined = normalize(mix(p.world_normal, p.N, bump_keep));
        let weave_amp = select(0.15, 0.09, is_silk) * w_aa * dielectric_w * bump_keep;
        p.N = normalize(n_refined + (t_dir * dwarp + b_dir * dweft) * weave_amp);

        let weave_val = 0.5 * (warp * weft) + 0.35 * slub;
        weave_crest = clamp(0.5 + 0.5 * weave_val, 0.0, 1.0);
        let rough_floor = select(0.78, 0.66, is_silk);
        let refl_cap = select(0.24, 0.28, is_silk);
        let cloth_rough = clamp(
            max(p.material.perceptual_roughness, rough_floor) - weave_val * 0.045 * w_aa,
            rough_floor,
            0.94,
        );
        p.material.perceptual_roughness = mix(cloth_rough, p.material.perceptual_roughness, metal_w);
        p.material.reflectance = mix(
            min(p.material.reflectance, vec3<f32>(refl_cap)),
            p.material.reflectance,
            metal_w,
        );
        let yarn_ao = mix(
            clamp(1.0 - (0.5 - weave_crest) * 0.09 * w_aa + slub * 0.05, 0.88, 1.07),
            1.0,
            metal_w,
        );
        p.material.base_color = vec4<f32>(
            p.material.base_color.rgb * yarn_ao,
            p.material.base_color.a,
        );
    } else if is_leather {
        // Layer 5: Multi-scale pebbled cowhide micro-normal & crease roughness breakup
        // using single-pass analytic gradients (zero smooth rubber boot highlight!).
        let peb_a = char_vnoise_grad(base_uv * 64.0 + vec2<f32>(11.7, -4.3));
        let peb_b = char_vnoise_grad(base_uv * 132.0 + vec2<f32>(-6.1, 17.5));
        let crease = char_vnoise(base_uv * 14.0 + vec2<f32>(2.4, 9.8)) - 0.5;
        let h0 = peb_a.x * 0.62 + peb_b.x * 0.38;
        let l_grad = peb_a.yz * 0.62 + peb_b.yz * 0.38;
        p.N = normalize(p.N - (t_dir * l_grad.x + b_dir * l_grad.y) * (0.12 * leather_aa));
        p.material.perceptual_roughness = clamp(
            max(p.material.perceptual_roughness, 0.64) + (h0 - 0.5) * 0.11 * leather_aa + crease * 0.07,
            0.64,
            0.84,
        );
        p.material.reflectance = min(p.material.reflectance, vec3<f32>(0.30));
        p.material.base_color = vec4<f32>(
            p.material.base_color.rgb * clamp(1.0 + (h0 - 0.5) * 0.10 * leather_aa + crease * 0.06, 0.88, 1.09),
            p.material.base_color.a,
        );
    }

    // --- Phase 2: SINGLE Unified PBR Lighting Evaluation (1x SPIR-V expansion for all layers!) ---
    let direct = apply_pbr_lighting(p);
    var col = direct;

    // --- Phase 3: Post-Lighting Optical Sheen, Skin SSS & Guoman Stylization ---
    if tissue.layer != 0u {
        var shaded = direct.rgb;
        if tissue.layer == 3u {
            shaded = shaded + kajiya_kay_hair_sheen(p, b_dir, direct.rgb, hair_sig);
        } else if is_cloth && !(tissue.layer == 4u && !front) {
            let cloth_sheen_w = 1.0 - smoothstep(0.15, 0.45, p.material.metallic);
            shaded = shaded + charlie_cloth_sheen(p, direct.rgb, is_silk, weave_crest) * cloth_sheen_w;
        }
        if tissue.wash > 0.0 {
            shaded = painted_fibre(p, shaded);
        }
        col = vec4<f32>(shaded, direct.a);
    } else if !p.is_orthographic {
        var skin = direct.rgb;
        @if(VERTEX_UVS_B && STANDARD_MATERIAL_DIFFUSE_TRANSMISSION) {
            // Fitted UV1 skin optical transport (dual curved-surface probes).
            let n = p.world_normal;
            let up = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(n.y) > 0.95);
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
            skin = mix(direct.rgb, spread, lobe);
            if gauge.y < 0.001 {
                let s_luma = max(dot(skin, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0);
                let term_band = smoothstep(0.025, 0.22, s_luma) * (1.0 - smoothstep(0.22, 0.56, s_luma));
                let warm_sss = p.material.base_color.rgb * vec3<f32>(1.12, 0.62, 0.44);
                skin = skin + warm_sss * (term_band * 0.075);
            }
        } @else {
            // Characters without measured UV1 thickness/curvature (72J citizens & standard companions):
            // subtle warm hemoglobin terminator wrap scatter with ZERO extra PBR lighting probes!
            let s_luma = max(dot(skin, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0);
            let term_band = smoothstep(0.025, 0.22, s_luma) * (1.0 - smoothstep(0.22, 0.56, s_luma));
            let warm_sss = p.material.base_color.rgb * vec3<f32>(1.12, 0.62, 0.44);
            skin = skin + warm_sss * (term_band * 0.075);
        }
        col = vec4<f32>(colour_planes(p, skin), direct.a);
    }

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(p, col);
    return out;
}
