//! A contact can enter and leave between two samples without a sign
//! change. Parallel blades are the most common example. Retain the
//! fractional closest points and advance along a separating plane.

use super::*;

const SCALE: i64 = 100_000_000;
pub(super) const CLOCK: i32 = 4096; // 1/4096 of a 60 Hz simulation step

#[derive(Clone, Copy, PartialEq)]
struct Relative {
    u: Point, // first blade
    v: Point, // second blade
    w: Point, // first grip relative to second
}

impl Relative {
    fn new((p, q): Edge, (x, y): Edge) -> Self {
        Self {
            u: vec_sub(q, p),
            v: vec_sub(y, x),
            w: vec_sub(p, x),
        }
    }

    fn at(self, end: Self, t: i32) -> Self {
        // Work relative to the grips, so a long journey across the map
        // cannot reduce precision. Slot changes and teleports skip CCD.
        let advance = |a: Point, b: Point| {
            std::array::from_fn(|i| {
                a[i].saturating_mul(CLOCK - t)
                    .saturating_add(b[i].saturating_mul(t))
            })
        };
        Self {
            u: advance(self.u, end.u),
            v: advance(self.v, end.v),
            w: advance(self.w, end.w),
        }
    }

    fn sample(self) -> Gap {
        let (s, t) = closest_parameters::<{ SCALE as i128 }>(self.u, self.v, self.w);
        let delta = std::array::from_fn(|k| {
            i64::from(self.w[k]) * SCALE + i64::from(self.u[k]) * i64::from(s)
                - i64::from(self.v[k]) * i64::from(t)
        });
        let sq = delta
            .iter()
            .map(|&v| u128::from(v.unsigned_abs()).pow(2))
            .sum();
        Gap { s, t, delta, sq }
    }

    // When a closest point lands between representable fractions an
    // exact tangent can round just outside. Test the four boundary
    // features in integer coordinates, then the two open segments.
    fn touches(self, radius: i64) -> bool {
        let dot = |x, y| i128::from(vec_dot_i64(x, y));
        let sq = i128::from(radius).pow(2);
        let point_segment = |at: Point, edge: Point| {
            let excess = dot(at, at) - sq;
            if excess <= 0 {
                return true;
            }
            let along = dot(at, edge);
            if along <= 0 {
                return false;
            }
            let len = dot(edge, edge);
            if along >= len {
                excess + len <= 2 * along
            } else {
                excess * len <= along * along
            }
        };
        let Self { u, v, w } = self;
        if point_segment(w, v)
            || point_segment(vec_add(w, u), v)
            || point_segment(vec_sub([0; 3], w), u)
            || point_segment(vec_sub(v, w), u)
        {
            return true;
        }
        let a = dot(u, u);
        let b = dot(u, v);
        let c = dot(v, v);
        let d = dot(u, w);
        let e = dot(v, w);
        let determinant = a * c - b * b;
        let s = b * e - c * d;
        let t = a * e - b * d;
        if s <= 0 || s >= determinant || t <= 0 || t >= determinant {
            return false;
        }
        // Compare the scalar triple product with radius * |u x v|.
        // Remove its large integer part before squaring the remainder.
        let n = vec_cross_i64(u, v);
        let triple = (0..3)
            .map(|i| i128::from(n[i]) * i128::from(w[i]))
            .sum::<i128>()
            .unsigned_abs();
        let norm = determinant as u128;
        let floor = isqrt_u128(norm);
        let base = floor * radius as u128;
        if triple <= base {
            return true;
        }
        if triple >= base + radius as u128 {
            return false;
        }
        (triple - base) * (triple + base) <= (norm - floor * floor) * sq as u128
    }

    fn projections(self, normal: Point) -> [i64; 4] {
        let w = vec_dot_i64(self.w, normal);
        let u = vec_dot_i64(self.u, normal);
        let v = vec_dot_i64(self.v, normal);
        [w, w + u, w - v, w + u - v]
    }

    /// At every time in the sweep, the difference between any two points
    /// on the blades lies in the convex hull of four endpoint differences.
    /// Every endpoint projection varies linearly in time. Nothing can hit
    /// before at least one of these projections crosses the support plane.
    fn next(self, end: Self, normal: Point, radius: i32, now: i32) -> Option<i32> {
        advance(
            self.projections(normal),
            end.projections(normal),
            normal,
            radius,
            now,
        )
    }
}

/// First grid instant at which any endpoint projection can reach
/// the support plane. Round the support distance outwards.
pub(super) fn advance<const N: usize>(
    start: [i64; N],
    finish: [i64; N],
    normal: Point,
    radius: i32,
    now: i32,
) -> Option<i32> {
    let norm_sq = vec_dot_i64(normal, normal) as u128;
    let sq = norm_sq * (radius as u128).pow(2);
    let floor = isqrt_u128(sq);
    let support = (floor + u128::from(floor * floor < sq)) as i64;
    let mut next = CLOCK + 1;
    for (a, b) in start.into_iter().zip(finish) {
        let start = a - support;
        let stop = b - support;
        if start * i64::from(CLOCK - now) + stop * i64::from(now) <= 0 {
            return Some(now + 1);
        }
        if stop <= 0 {
            let time = 1 + (start * i64::from(CLOCK) - 1) / (start - stop);
            next = next.min(time as i32);
        }
    }
    (next <= CLOCK).then_some(next.max(now + 1))
}

struct Gap {
    s: i32,
    t: i32,
    delta: [i64; 3],
    sq: u128,
}

impl Gap {
    fn contact(&self, relative: Relative, p: Point, x: Point, radius: i32, clock: i32) -> Overlap {
        let length = isqrt_u128(self.sq);
        let units = SCALE as u128 * clock as u128;
        let depth_um = radius * 1000 - (length / (units / 1000)) as i32;
        let normal_q16 = if length < units / 100_000 {
            crossing_normal(relative.u.map(|v| v / clock), relative.v.map(|v| v / clock))
        } else {
            self.delta
                .map(|x| (i128::from(x) * i128::from(Q16_ONE) / length as i128) as i32)
        };
        let ca = vec_add(
            p,
            vec_scale_div(relative.u, i64::from(self.s), SCALE * i64::from(clock)),
        );
        let cb = vec_add(
            x,
            vec_scale_div(relative.v, i64::from(self.t), SCALE * i64::from(clock)),
        );
        Overlap {
            normal_q16,
            depth_um,
            s_a_bps: self.s / (SCALE / 10_000) as i32,
            s_b_bps: self.t / (SCALE / 10_000) as i32,
            point_mm: vec_add(ca, vec_sub(cb, ca).map(|d| d / 2)),
        }
    }
}

pub(super) fn overlap(a: Edge, b: Edge, radius: i32) -> Option<Overlap> {
    let pair = Relative::new(a, b);
    let gap = pair.sample();
    let max = radius as u128 * SCALE as u128;
    (gap.sq < max * max).then(|| gap.contact(pair, a.0, b.0, radius, 1))
}

pub(in crate::sim::combat_physics) fn hit(
    a: Edge,
    c: Edge,
    b: Edge,
    d: Edge,
    radius: i32,
) -> Option<CcdHit> {
    if radius < 0 || separated([a.0, a.1, c.0, c.1], [b.0, b.1, d.0, d.1], radius) {
        return None;
    }
    let from = Relative::new(a, b);
    let to = Relative::new(c, d);
    let limit = radius as u128 * SCALE as u128 * CLOCK as u128;
    let at_hit = |when: i32, offset: Relative, dist: Gap| {
        let toi = when * (Q16_ONE / CLOCK);
        let p = vec_lerp_q16(a.0, c.0, toi);
        let x = vec_lerp_q16(b.0, d.0, toi);
        let o = dist.contact(offset, p, x, radius, CLOCK);
        CcdHit {
            toi_q16: toi,
            s_a_bps: o.s_a_bps,
            s_b_bps: o.s_b_bps,
            point_mm: o.point_mm,
            normal_q16: o.normal_q16,
            penetration_um: o.depth_um,
        }
    };
    let contact = |at: Relative, gap: &Gap| {
        // Fractions are quantized only after solving the closest pair.
        // Use the exact predicate within the rounding envelope, never a
        // larger collision radius. This includes resting tangencies.
        let r = i64::from(radius) * i64::from(CLOCK);
        let round = 2 * at
            .u
            .into_iter()
            .chain(at.v)
            .map(i32::unsigned_abs)
            .map(u128::from)
            .sum::<u128>();
        gap.sq <= limit * limit || (gap.sq <= (limit + round).pow(2) && at.touches(r))
    };
    let mut time = 0;
    // Each advance rules out the skipped instants. Near a grazing
    // pass it may certify only one. Never discard the rest of a
    // quarter merely because a fixed number of advances elapsed.
    for quarter in 1..=CCD_SUBSTEPS {
        let end = quarter as i32 * (CLOCK / CCD_SUBSTEPS as i32);
        while time < end {
            let at = from.at(to, time);
            let distance = at.sample();
            if contact(at, &distance) {
                return Some(at_hit(time, at, distance));
            }
            if from == to {
                return None;
            }
            let normal = distance.delta.map(|v| (v / SCALE) as i32);
            time = from.next(to, normal, radius, time)?.min(end);
        }
    }
    let at = from.at(to, CLOCK);
    let gap = at.sample();
    contact(at, &gap).then(|| at_hit(CLOCK, at, gap))
}
