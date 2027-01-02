//! Wave-25 (`M133`, Track `W25-6`) — Zero-Allocation Centripetal Catmull-Rom VFX Ribbon Spline Solver.
//!
//! Upgrades blade slash ribbons, ink arcs, and weapon trails with:
//! 1. **Centripetal Catmull-Rom (`alpha = 0.5`) cubic interpolation**: guarantees C1 smoothness with
//!    ZERO cusps or self-intersecting loops even across sharp `180°` wuxia parry/snap reversals.
//! 2. **Parallel-transport (Bishop) ribbon frame propagation**: keeps ribbon binormals twist-free
//!    across arbitrary 3D curved slash trajectories (no `180°` ribbon-flip pinch artifacts).
//! 3. **Exact arc-length UV parameterization & C2 quintic tapered width/dissolve envelopes**: ensures
//!    `wuxia_vfx.wesl` UV advection flows at uniform physical speed along tight curves with wispy
//!    dry-brush tail vanish and crisp forged leading-edge taper.
//! 4. **Zero per-frame heap allocations**: pure stack/inline fixed-capacity ring storage (`Copy` PODs).

use crate::battle_catalog::WeaponFamily;
use glam::Vec3;

/// Single captured blade/trail control point along a curved VFX arc.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RibbonControlPoint {
    /// World-space midpoint (or hilt-to-tip midpoint) along the swept trail.
    pub pos: Vec3,
    /// Unit direction spanning across ribbon width (e.g., blade hilt -> tip axis).
    pub across_dir: Vec3,
    /// Full ribbon width (`m`) at this control sample.
    pub width: f32,
    /// Instantaneous tip speed (`m/s`) driving velocity-modulated UV advection & tip flare.
    pub speed_mps: f32,
    /// Sample age (`s`, `0.0` at fresh leading edge).
    pub age_s: f32,
}

/// Resampled fluid ribbon vertex slice emitted into a caller-owned fixed array (`0` heap allocs).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RibbonSample {
    pub pos: Vec3,
    pub tangent: Vec3,
    pub across: Vec3,
    pub normal: Vec3,
    pub half_width: f32,
    /// Exact arc-length normalized parameter (`0.0` = trailing tail, `1.0` = hot leading blade tip).
    pub u: f32,
    /// Smooth C2 quintic head-to-tail dissolve opacity (`0.0..=1.0`).
    pub opacity: f32,
    /// Velocity-modulated UV advection rate (`>= 0.25`) aligned with `wuxia_vfx.wesl`.
    pub advect_speed: f32,
    pub outer_pos: Vec3,
    pub inner_pos: Vec3,
}

/// Weapon-specific ribbon fluidity & calligraphic taper parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RibbonFluidityProfile {
    pub family: WeaponFamily,
    /// Normalized leading-edge tip taper length (`0.05..0.25`).
    pub head_taper_u: f32,
    /// Normalized trailing dry-brush tail vanish length (`0.18..0.48`).
    pub tail_taper_u: f32,
    /// Extra ribbon width flare under high swing velocity (`0.0..0.45`).
    pub velocity_flare_gain: f32,
    /// Sub-samples generated per control-point span (`3..=6`).
    pub subdivisions_per_span: usize,
    /// Base UV advection speed multiplier synchronized with [`crate::battle_catalog::WeaponSpectralProfile::flow_speed`].
    pub base_advect_speed: f32,
}

impl RibbonFluidityProfile {
    #[must_use]
    pub const fn for_family(family: WeaponFamily) -> Self {
        let flow = family.spectral_profile().flow_speed;
        match family {
            WeaponFamily::Jian => Self {
                family,
                head_taper_u: 0.14,
                tail_taper_u: 0.36,
                velocity_flare_gain: 0.28,
                subdivisions_per_span: 4,
                base_advect_speed: flow,
            },
            WeaponFamily::Dadao => Self {
                family,
                head_taper_u: 0.10,
                tail_taper_u: 0.30,
                velocity_flare_gain: 0.38,
                subdivisions_per_span: 4,
                base_advect_speed: flow,
            },
            WeaponFamily::Qiang => Self {
                family,
                head_taper_u: 0.18,
                tail_taper_u: 0.42,
                velocity_flare_gain: 0.22,
                subdivisions_per_span: 4,
                base_advect_speed: flow,
            },
            WeaponFamily::Tieshan => Self {
                family,
                head_taper_u: 0.16,
                tail_taper_u: 0.44,
                velocity_flare_gain: 0.34,
                subdivisions_per_span: 5,
                base_advect_speed: flow,
            },
            WeaponFamily::Tiegon => Self {
                family,
                head_taper_u: 0.12,
                tail_taper_u: 0.32,
                velocity_flare_gain: 0.30,
                subdivisions_per_span: 4,
                base_advect_speed: flow,
            },
            WeaponFamily::Shuangbi => Self {
                family,
                head_taper_u: 0.16,
                tail_taper_u: 0.38,
                velocity_flare_gain: 0.26,
                subdivisions_per_span: 4,
                base_advect_speed: flow,
            },
            WeaponFamily::Unarmed => Self {
                family,
                head_taper_u: 0.20,
                tail_taper_u: 0.46,
                velocity_flare_gain: 0.32,
                subdivisions_per_span: 4,
                base_advect_speed: flow,
            },
        }
    }
}

/// C2-continuous quintic Hermite ease (`f' = f'' = 0` at `0` and `1`).
#[inline]
#[must_use]
pub fn quintic_ease(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

/// Smooth tapered calligraphic width envelope (`0` at both ends, full lush brush belly mid-arc).
#[inline]
#[must_use]
pub fn smooth_taper_width(u: f32, head_taper_u: f32, tail_taper_u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    let tail_w = quintic_ease(u / tail_taper_u.max(0.02));
    let head_w = quintic_ease((1.0 - u) / head_taper_u.max(0.02));
    (tail_w * head_w).clamp(0.0, 1.0)
}

/// Smooth C2 quintic head-to-tail calligraphic dissolve opacity (`life_01`: `0` spawn -> `1` expired).
///
/// Sweeps cleanly in on spawn (`life_01 < 0.12`), holds crisp velocity-energized body mid-life,
/// and dissolves progressively from trailing ink tail (`u = 0`) toward the sharp leading tip (`u = 1`).
#[inline]
#[must_use]
pub fn quintic_dissolve_opacity(
    u: f32,
    life_01: f32,
    velocity_norm: f32,
    head_taper_u: f32,
    tail_taper_u: f32,
) -> f32 {
    let u = u.clamp(0.0, 1.0);
    let life = life_01.clamp(0.0, 1.0);
    let spawn_in = quintic_ease(life / 0.12);
    // Tail erodes ahead of the leading blade tip so arcs dissolve like a calligraphic ink stroke.
    let tail_lead = (1.0 - quintic_ease(u)) * 0.42;
    let dissolve_t = ((life - 0.18 + tail_lead) / 0.82).clamp(0.0, 1.0);
    let life_out = 1.0 - quintic_ease(dissolve_t);
    let shape = smooth_taper_width(u, head_taper_u, tail_taper_u).powf(0.65);
    let vel_energy = 0.72 + 0.28 * velocity_norm.clamp(0.0, 1.0);
    (spawn_in * life_out * shape * vel_energy).clamp(0.0, 1.0)
}

/// Evaluates one point along a **Centripetal Catmull-Rom (`alpha = 0.5`)** cubic spline segment
/// between `p1` and `p2` using flanking points `p0` and `p3` (`t in [0, 1]`).
#[inline]
#[must_use]
pub fn eval_centripetal_catmull_rom(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t_norm: f32) -> Vec3 {
    let d01 = p0.distance(p1).max(1e-4).sqrt();
    let d12 = p1.distance(p2).max(1e-4).sqrt();
    let d23 = p2.distance(p3).max(1e-4).sqrt();

    let t0 = 0.0_f32;
    let t1 = t0 + d01;
    let t2 = t1 + d12;
    let t3 = t2 + d23;
    let t = t1 + t_norm.clamp(0.0, 1.0) * (t2 - t1);

    let a1 = p0 * ((t1 - t) / (t1 - t0)) + p1 * ((t - t0) / (t1 - t0));
    let a2 = p1 * ((t2 - t) / (t2 - t1)) + p2 * ((t - t1) / (t2 - t1));
    let a3 = p2 * ((t3 - t) / (t3 - t2)) + p3 * ((t - t2) / (t3 - t2));

    let b1 = a1 * ((t2 - t) / (t2 - t0)) + a2 * ((t - t0) / (t2 - t0));
    let b2 = a2 * ((t3 - t) / (t3 - t1)) + a3 * ((t - t1) / (t3 - t1));

    b1 * ((t2 - t) / (t2 - t1)) + b2 * ((t - t1) / (t2 - t1))
}

/// Fixed-capacity zero-allocation Centripetal Catmull-Rom VFX ribbon buffer (`0` heap allocations).
#[derive(Clone, Copy, Debug)]
pub struct CentripetalCatmullRomRibbon<const MAX_CTRL: usize> {
    points: [RibbonControlPoint; MAX_CTRL],
    len: usize,
}

impl<const MAX_CTRL: usize> Default for CentripetalCatmullRomRibbon<MAX_CTRL> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const MAX_CTRL: usize> CentripetalCatmullRomRibbon<MAX_CTRL> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            points: [RibbonControlPoint {
                pos: Vec3::ZERO,
                across_dir: Vec3::Y,
                width: 0.0,
                speed_mps: 0.0,
                age_s: 0.0,
            }; MAX_CTRL],
            len: 0,
        }
    }

    #[inline]
    pub fn clear(&mut self) {
        self.len = 0;
    }

    #[inline]
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[inline]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Pushes a new leading-edge control point (drops oldest sample if full; zero allocation).
    pub fn push(&mut self, pt: RibbonControlPoint) {
        if MAX_CTRL == 0 {
            return;
        }
        if self.len < MAX_CTRL {
            self.points[self.len] = pt;
            self.len += 1;
        } else {
            self.points.copy_within(1..MAX_CTRL, 0);
            self.points[MAX_CTRL - 1] = pt;
        }
    }

    /// Advances sample ages by `dt_s` and drops points older than `max_age_s` in-place.
    pub fn age_and_prune(&mut self, dt_s: f32, max_age_s: f32) {
        let dt = dt_s.max(0.0);
        let mut keep_start = 0;
        for i in 0..self.len {
            self.points[i].age_s += dt;
            if self.points[i].age_s > max_age_s && keep_start == i {
                keep_start = i + 1;
            }
        }
        if keep_start > 0 {
            let remaining = self.len.saturating_sub(keep_start);
            self.points.copy_within(keep_start..self.len, 0);
            self.len = remaining;
        }
    }

    /// Resamples the ribbon into caller-provided `out` slice with Centripetal Catmull-Rom cubic
    /// interpolation, exact arc-length `u in [0, 1]`, parallel-transport twist-free frames, and
    /// quintic calligraphic width/dissolve envelopes. Returns the number of samples written.
    pub fn resample_into(
        &self,
        profile: RibbonFluidityProfile,
        life_01: f32,
        out: &mut [RibbonSample],
    ) -> usize {
        if self.len < 2 || out.len() < 2 {
            return 0;
        }
        let spans = self.len - 1;
        let sub = profile.subdivisions_per_span.clamp(1, 8);
        let raw_count = (spans * sub + 1).min(out.len());
        if raw_count < 2 {
            return 0;
        }

        // 1. Evaluate cubic spline positions & linearly smooth scalar attributes along each span.
        let mut count = 0usize;
        for s_idx in 0..raw_count {
            let g = if raw_count > 1 {
                (s_idx as f32 / (raw_count - 1) as f32) * spans as f32
            } else {
                0.0
            };
            let seg = (g.floor() as usize).min(spans - 1);
            let local_t = (g - seg as f32).clamp(0.0, 1.0);

            let p1 = self.points[seg];
            let p2 = self.points[seg + 1];
            let p0_pos = if seg > 0 {
                self.points[seg - 1].pos
            } else {
                p1.pos + (p1.pos - p2.pos)
            };
            let p3_pos = if seg + 2 < self.len {
                self.points[seg + 2].pos
            } else {
                p2.pos + (p2.pos - p1.pos)
            };

            let pos = eval_centripetal_catmull_rom(p0_pos, p1.pos, p2.pos, p3_pos, local_t);
            let across_raw = p1
                .across_dir
                .lerp(p2.across_dir, local_t)
                .normalize_or(Vec3::Y);
            let width = p1.width + (p2.width - p1.width) * local_t;
            let speed = p1.speed_mps + (p2.speed_mps - p1.speed_mps) * local_t;

            out[count] = RibbonSample {
                pos,
                tangent: Vec3::Z,
                across: across_raw,
                normal: Vec3::Y,
                half_width: width.max(0.0) * 0.5,
                u: 0.0,
                opacity: 0.0,
                advect_speed: speed,
                outer_pos: pos,
                inner_pos: pos,
            };
            count += 1;
        }

        // 2. Compute exact cumulative arc-length UV parameterization (`u in [0, 1]`).
        let mut total_arc = 0.0_f32;
        out[0].u = 0.0;
        for i in 1..count {
            total_arc += out[i].pos.distance(out[i - 1].pos);
            out[i].u = total_arc;
        }
        let inv_arc = if total_arc > 1e-5 {
            1.0 / total_arc
        } else {
            1.0 / (count - 1).max(1) as f32
        };
        for (i, sample) in out.iter_mut().take(count).enumerate() {
            sample.u = if total_arc > 1e-5 {
                (sample.u * inv_arc).clamp(0.0, 1.0)
            } else {
                i as f32 / (count - 1).max(1) as f32
            };
        }

        // 3. Parallel-transport (Bishop) frame propagation + quintic calligraphic width/dissolve.
        let mut prev_tangent = (out[1].pos - out[0].pos).normalize_or(Vec3::Z);
        let mut prev_across =
            (out[0].across - prev_tangent * out[0].across.dot(prev_tangent)).normalize_or(Vec3::Y);

        for i in 0..count {
            let tangent = if i == 0 {
                (out[1].pos - out[0].pos).normalize_or(prev_tangent)
            } else if i + 1 == count {
                (out[i].pos - out[i - 1].pos).normalize_or(prev_tangent)
            } else {
                (out[i + 1].pos - out[i - 1].pos).normalize_or(prev_tangent)
            };

            // Parallel-transport previous across-axis onto the new tangent plane, then softly align
            // with the blade's measured `across_dir` so twists stay 100% continuous (no 180° flips!).
            let rot = glam::Quat::from_rotation_arc(prev_tangent, tangent);
            let transported = (rot * prev_across).normalize_or(prev_across);
            let mut hint =
                (out[i].across - tangent * out[i].across.dot(tangent)).normalize_or(transported);
            if hint.dot(transported) < 0.0 {
                hint = -hint;
            }
            let across = (transported.lerp(hint, 0.35)
                - tangent * transported.lerp(hint, 0.35).dot(tangent))
            .normalize_or(transported);
            let normal = tangent.cross(across).normalize_or(Vec3::Y);

            prev_tangent = tangent;
            prev_across = across;

            let u = out[i].u;
            let vel_norm = (out[i].advect_speed / 12.0).clamp(0.0, 1.0);
            let taper = smooth_taper_width(u, profile.head_taper_u, profile.tail_taper_u);
            let flare = 1.0 + profile.velocity_flare_gain * vel_norm * quintic_ease(u);
            let half_w = out[i].half_width * taper * flare;
            let opacity = quintic_dissolve_opacity(
                u,
                life_01,
                vel_norm,
                profile.head_taper_u,
                profile.tail_taper_u,
            );
            let advect = profile.base_advect_speed * (0.75 + 0.65 * vel_norm);

            out[i].tangent = tangent;
            out[i].across = across;
            out[i].normal = normal;
            out[i].half_width = half_w;
            out[i].opacity = opacity;
            out[i].advect_speed = advect;
            out[i].outer_pos = out[i].pos + across * half_w;
            out[i].inner_pos = out[i].pos - across * half_w;
        }

        count
    }
}

/// Generates a smooth cubic-eased circular/elliptical wuxia slash arc into caller buffer `out`
/// with zero heap allocations, parameterized by [`WeaponFamily`] spectral & fluidity presets.
#[allow(clippy::too_many_arguments)]
pub fn eval_blade_arc_ribbon(
    family: WeaponFamily,
    center: Vec3,
    radius_m: f32,
    width_m: f32,
    start_yaw_rad: f32,
    sweep_rad: f32,
    pitch_tilt_rad: f32,
    life_01: f32,
    speed_mps: f32,
    out: &mut [RibbonSample],
) -> usize {
    let profile = RibbonFluidityProfile::for_family(family);
    let spectral = family.spectral_profile();
    let eff_width = (width_m * spectral.ribbon_width_scale).max(0.02);
    let mut ribbon = CentripetalCatmullRomRibbon::<10>::new();
    let ctrl_n = 10usize;
    let tilt_q = glam::Quat::from_rotation_x(pitch_tilt_rad);

    for i in 0..ctrl_n {
        let f = i as f32 / (ctrl_n - 1) as f32;
        // Slight quintic acceleration along the swing sweep for authentic martial whip pacing.
        let eased_f = f * 0.72 + quintic_ease(f) * 0.28;
        let ang = start_yaw_rad + sweep_rad * eased_f;
        let local_rad = Vec3::new(ang.sin(), 0.0, ang.cos());
        let world_rad = tilt_q * local_rad;
        let pos = center + world_rad * radius_m.max(0.15);
        ribbon.push(RibbonControlPoint {
            pos,
            across_dir: world_rad.normalize_or(Vec3::X),
            width: eff_width,
            speed_mps: speed_mps * (0.65 + 0.55 * quintic_ease(f)),
            age_s: (1.0 - f) * 0.16,
        });
    }
    ribbon.resample_into(profile, life_01, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI};

    #[test]
    fn w25_vfx_fluidity_centripetal_spline_has_zero_cusps_and_monotone_arc_uv() {
        // Sharp 180-degree wuxia snap-reversal trajectory that causes loops in uniform Catmull-Rom.
        let mut ribbon = CentripetalCatmullRomRibbon::<8>::new();
        let ctrl = [
            Vec3::new(-0.8, 1.0, 0.0),
            Vec3::new(0.0, 1.15, 0.65),
            Vec3::new(0.75, 1.20, 0.15),
            Vec3::new(0.78, 1.18, 0.05), // Tight hairpin turn!
            Vec3::new(0.20, 1.05, -0.55),
            Vec3::new(-0.55, 0.95, -0.30),
        ];
        for (i, pos) in ctrl.iter().enumerate() {
            ribbon.push(RibbonControlPoint {
                pos: *pos,
                across_dir: Vec3::Y,
                width: 0.36,
                speed_mps: 9.0 + i as f32 * 0.6,
                age_s: (ctrl.len() - 1 - i) as f32 * 0.025,
            });
        }
        let mut out = [RibbonSample::default(); 32];
        let n = ribbon.resample_into(
            RibbonFluidityProfile::for_family(WeaponFamily::Jian),
            0.30,
            &mut out,
        );
        assert!(n >= 16, "expected smooth resampled curve, got {n}");

        // Exact arc-length monotonicity & finite unit Bishop frames
        assert!((out[0].u - 0.0).abs() < 1e-5);
        assert!((out[n - 1].u - 1.0).abs() < 1e-5);
        for i in 0..n {
            assert!(out[i].pos.is_finite());
            assert!(out[i].tangent.is_normalized());
            assert!(out[i].across.is_normalized());
            assert!(out[i].normal.is_normalized());
            assert!(
                out[i].tangent.dot(out[i].across).abs() < 1e-4,
                "across must stay orthogonal to tangent"
            );
            if i > 0 {
                assert!(
                    out[i].u >= out[i - 1].u,
                    "arc-length UV must be non-decreasing"
                );
                assert!(
                    out[i].across.dot(out[i - 1].across) > 0.35,
                    "parallel-transport Bishop frame must never flip 180 deg (dot={})",
                    out[i].across.dot(out[i - 1].across)
                );
            }
        }
        // Tapered calligraphic head/tail boundaries
        assert!(out[0].half_width < 1e-4 && out[n - 1].half_width < 1e-4);
        assert!(out[n / 2].half_width > 0.14);
    }

    #[test]
    fn w25_vfx_fluidity_head_to_tail_quintic_dissolve_erodes_tail_before_tip() {
        let mid_life = 0.68;
        let tail_op = quintic_dissolve_opacity(0.15, mid_life, 0.85, 0.14, 0.36);
        let head_op = quintic_dissolve_opacity(0.80, mid_life, 0.85, 0.14, 0.36);
        assert!(
            head_op > tail_op + 0.10,
            "trailing ink tail ({tail_op:.3}) must dissolve before hot leading blade tip ({head_op:.3})"
        );
        // Zero instant-pop on spawn (life=0) and complete vanish at expiry (life=1)
        assert_eq!(quintic_dissolve_opacity(0.5, 0.0, 1.0, 0.14, 0.36), 0.0);
        assert!(quintic_dissolve_opacity(0.5, 1.0, 1.0, 0.14, 0.36) < 1e-5);
    }

    #[test]
    fn w25_vfx_fluidity_all_weapon_families_emit_distinct_smooth_slash_arcs() {
        let mut out = [RibbonSample::default(); 40];
        let mut dadao_peak_w = 0.0_f32;
        let mut shuangbi_peak_w = 0.0_f32;
        for family in WeaponFamily::ALL {
            let n = eval_blade_arc_ribbon(
                family,
                Vec3::new(0.0, 1.15, 0.0),
                1.25,
                0.34,
                -FRAC_PI_2,
                PI * 1.15,
                0.18,
                0.32,
                10.5,
                &mut out,
            );
            assert!(n >= 24, "{family:?} should produce dense smooth ribbon");
            let peak_w = out[..n]
                .iter()
                .map(|s| s.half_width)
                .fold(0.0_f32, f32::max);
            let peak_op = out[..n].iter().map(|s| s.opacity).fold(0.0_f32, f32::max);
            assert!(peak_w > 0.10 && peak_op > 0.55);
            if family == WeaponFamily::Dadao {
                dadao_peak_w = peak_w;
            }
            if family == WeaponFamily::Shuangbi {
                shuangbi_peak_w = peak_w;
            }
        }
        assert!(
            dadao_peak_w > shuangbi_peak_w * 1.35,
            "heavy Dadao cleave ribbon ({dadao_peak_w:.3}) should be wider than agile Shuangbi ({shuangbi_peak_w:.3})"
        );
    }

    #[test]
    fn w25_vfx_fluidity_wuxia_vfx_shader_exposes_curl_quintic_fresnel_and_zero_hard_steps() {
        let src = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/shaders/wuxia_vfx.wesl"),
        )
        .expect("read wuxia_vfx.wesl");
        assert!(
            src.contains("fn curl2("),
            "missing divergence-free curl2 ink turbulence"
        );
        assert!(
            src.contains("fn quintic("),
            "missing C2 quintic dissolve helper"
        );
        assert!(
            src.contains("fn fresnel_card_feather("),
            "missing Fresnel edge feathering"
        );
        let code_without_comments: String = src
            .lines()
            .map(|l| l.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !code_without_comments.contains(" step(")
                && !code_without_comments.contains("(step(")
                && !code_without_comments.contains("\tstep("),
            "hard binary step() pops must be replaced by C2 qstep() in wuxia_vfx.wesl"
        );
    }
}
