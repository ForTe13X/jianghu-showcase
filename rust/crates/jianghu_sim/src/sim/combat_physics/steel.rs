//! Resolve steel contacts from the final weapon geometry. A swept hit
//! locates the impact for recoil and feedback. Its depth at first contact
//! cannot measure overlap at the end of the tick.

use super::*;
pub(super) mod architecture;
pub(super) mod grip;
pub(super) mod sweep;
use sweep::overlap;

type Point = [i32; 3];
type Edge = (Point, Point);
const PAIRS: [(usize, usize); 3] = [(0, 0), (0, 1), (1, 0)];

#[derive(Clone, Copy, Default)]
struct Steel {
    edges: [Edge; 2],
    radii: [i32; 2],
}

/// Velocity of a material point on the swept line. A turning sword
/// moves at its tip even when the grip stays fixed. Use the actual guard
/// station here before collapsing the leverage coordinate to the grip.
fn station_speed(start: Edge, end: Edge, station_bps: i32) -> Point {
    let a = vec_sub(end.0, start.0);
    let b = vec_sub(end.1, start.1);
    let t = i64::from(station_bps);
    std::array::from_fn(|i| {
        let v = i64::from(a[i]) * (10_000 - t) + i64::from(b[i]) * t;
        ((v * 60) / 10_000) as i32
    })
}

impl Steel {
    fn pose(body: &RigidBody6D, p: WeaponPhysicsProfile) -> Self {
        let hilt = body.pos_mm;
        let tip = quat_rotate_vec(body.quat_q30, [0, p.blade_len_mm, 0]);
        let half = quat_rotate_vec(body.quat_q30, [p.crossguard_half_mm, 0, 0]);
        Self {
            edges: [
                (hilt, vec_add(hilt, tip)),
                (vec_sub(hilt, half), vec_add(hilt, half)),
            ],
            radii: [p.blade_radius_mm, CROSSGUARD_RADIUS_MM],
        }
    }

    fn published(d: &DuelistCombatSnapshot) -> Self {
        let prof = WeaponPhysicsProfile::for_weapon(d.weapon);
        Self {
            edges: [
                (d.blade_hilt_mm, d.blade_tip_mm),
                (d.crossguard_l_mm, d.crossguard_r_mm),
            ],
            radii: [prof.blade_radius_mm, CROSSGUARD_RADIUS_MM],
        }
    }

    fn translate(&mut self, delta: Point) {
        for (a, b) in &mut self.edges {
            *a = vec_add(*a, delta);
            *b = vec_add(*b, delta);
        }
    }

    fn first_hit(self, start: Self, other: Self, other_start: Self) -> Option<(CcdHit, Point)> {
        let mut first: Option<(CcdHit, Point)> = None;
        for (a, b) in PAIRS {
            let radius = self.radii[a] + other.radii[b];
            let (a0, a1) = start.edges[a];
            let (a2, a3) = self.edges[a];
            let (b0, b1) = other_start.edges[b];
            let (b2, b3) = other.edges[b];
            if let Some(mut hit) = swept_segment_ccd_4x(a0, a1, a2, a3, b0, b1, b2, b3, radius)
                && first.is_none_or(|(prior, _)| hit.toi_q16 < prior.toi_q16)
            {
                let velocity = vec_sub(
                    station_speed(start.edges[a], self.edges[a], hit.s_a_bps),
                    station_speed(other_start.edges[b], other.edges[b], hit.s_b_bps),
                );
                // On a guard the contact is at the grip, regardless of
                // where it falls along the width of the quillons.
                if a == 1 {
                    hit.s_a_bps = 0;
                }
                if b == 1 {
                    hit.s_b_bps = 0;
                }
                first = Some((hit, velocity));
            }
        }
        first
    }

    fn overlap(self, other: Self, a: usize, b: usize) -> Option<Overlap> {
        let radius = self.radii[a] + other.radii[b];
        let (p, q) = self.edges[a];
        let (x, y) = other.edges[b];
        if separated([p, q], [x, y], radius) {
            return None;
        }
        overlap((p, q), (x, y), radius)
    }

    /// A guard can push against its own blade's correction indefinitely.
    /// In this rare case move only the opponent, along the common blade
    /// normal. Try both sides so a narrow gap need not cause a long jump.
    fn clearance(self, other: Self) -> Point {
        let dir = |edge: Edge| vec_sub(edge.1, edge.0);
        let axis = crossing_normal(dir(self.edges[0]), dir(other.edges[0]));
        [axis, axis.map(|v| -v)]
            .map(|n| self.clear_along(other, n))
            .into_iter()
            .min_by_key(|&v| vec_dot_i64(v, v))
            .unwrap()
    }

    fn clear_along(self, other: Self, n: Point) -> Point {
        let len = isqrt_u128(vec_dot_i64(n, n) as u128) as i64;
        // For every tested pair put the entire second capsule past the
        // first on n. len+1 bounds the true norm. One extra millimetre
        // covers final component rounding (at most sqrt(3)/2 mm).
        let mut support = 0;
        for (a, b) in PAIRS {
            let (p, q) = self.edges[a];
            let (s, t) = other.edges[b];
            let radius = self.radii[a] + other.radii[b] + 1;
            let gap =
                vec_dot_i64(n, p).max(vec_dot_i64(n, q)) - vec_dot_i64(n, s).min(vec_dot_i64(n, t));
            support = support.max(gap + i64::from(radius) * (len + 1));
        }
        let shift = |step: i64| {
            n.map(|v| {
                let v = i64::from(v);
                ((v * step + v.signum() * (len / 2)) / len) as i32
            })
        };
        let mut far = (support + len - 1) / len;
        // Keep a proven clear endpoint. The union of the three blocked
        // intervals need not be connected, so recheck every shorter move.
        let mut near = 0;
        while far - near > 1 {
            let middle = (near + far) / 2;
            let mut candidate = other;
            candidate.translate(shift(middle));
            if self.residual_um(candidate) == 0 {
                far = middle;
            } else {
                near = middle;
            }
        }
        shift(far)
    }
    fn residual_um(self, other: Self) -> i32 {
        PAIRS
            .into_iter()
            .filter_map(|(a, b)| self.overlap(other, a, b))
            .map(|o| o.depth_um)
            .max()
            .unwrap_or(0)
    }
}

#[inline]
fn separated<const N: usize>(a: [Point; N], b: [Point; N], radius: i32) -> bool {
    for k in 0..3 {
        let (mut a0, mut a1) = (a[0][k], a[0][k]);
        let (mut b0, mut b1) = (b[0][k], b[0][k]);
        for j in 1..N {
            a0 = a0.min(a[j][k]);
            a1 = a1.max(a[j][k]);
            b0 = b0.min(b[j][k]);
            b1 = b1.max(b[j][k]);
        }
        if a0 > b1.saturating_add(radius) || b0 > a1.saturating_add(radius) {
            return true;
        }
    }
    false
}

#[derive(Clone, Copy)]
struct Overlap {
    normal_q16: Point,
    depth_um: i32,
    s_a_bps: i32,
    s_b_bps: i32,
    point_mm: Point,
}

fn unit(v: [i64; 3]) -> Point {
    let len = isqrt_u128(
        v.into_iter()
            .map(|x| i128::from(x).unsigned_abs().pow(2))
            .sum(),
    ) as i128;
    debug_assert!(len > 0);
    v.map(|x| (i128::from(x) * i128::from(Q16_ONE) / len.max(1)) as i32)
}

/// Center lines intersect. For parallel blades choose a perpendicular to
/// their common axis. Pushing along the shaft would leave them coincident.
fn crossing_normal(a: Point, b: Point) -> Point {
    let mut cr = vec_cross_i64(a, b);
    if cr == [0; 3] {
        let d = if a == [0; 3] { b } else { a };
        if d == [0; 3] {
            return [0, Q16_ONE, 0];
        }
        let mut axis = [0; 3];
        let k = (0..3).min_by_key(|&k| d[k].abs()).unwrap();
        axis[k] = 1;
        cr = vec_cross_i64(d, axis);
    }
    unit(cr.map(|x| x * 65_536))
}

impl Overlap {
    fn correction(self) -> Point {
        // Round once for the pair. A shared integer split must add back
        // up to the full displacement, including for oblique normals.
        let step = (self.depth_um + 999) / 1_000 + 1;
        self.normal_q16
            .map(|n| (n * step + n.signum() * Q16_ONE / 2) / Q16_ONE)
    }
}
impl Steel {
    /// A correction against a different opponent can move the hero
    /// into this one. This new contact belongs to the solved endpoint.
    fn end_hit(self, other: Self) -> Option<CcdHit> {
        for (a, b) in PAIRS {
            if let Some(o) = self.overlap(other, a, b) {
                return Some(CcdHit {
                    toi_q16: Q16_ONE,
                    s_a_bps: if a == 1 { 0 } else { o.s_a_bps },
                    s_b_bps: if b == 1 { 0 } else { o.s_b_bps },
                    point_mm: o.point_mm,
                    normal_q16: o.normal_q16,
                    penetration_um: o.depth_um,
                });
            }
        }
        None
    }
}

fn separate_weapons(
    now: &mut [Steel],
    hits: &mut [Option<CcdHit>],
    can_sweep: impl Fn(usize) -> bool,
) {
    debug_assert_eq!(now.len(), hits.len());
    // Share the first correction. Then hold the common hero hilt
    // fixed so a later opponent cannot reopen a resolved pair.
    // A new blade can require clearance but has no incoming motion
    // from which to infer a parry, a recoil or an acoustic event.
    let initial = now[0].edges[0].0;
    for pass in 0..AVBD_ITERS {
        let mut changed = false;
        for d in 1..now.len() {
            let active = can_sweep(d);
            if active && hits[d].is_none() {
                if now[0].edges[0].0 == initial {
                    continue;
                }
                hits[d] = now[0].end_hit(now[d]);
                if hits[d].is_none() {
                    continue;
                }
            }
            let mut moved = false;
            for (a, b) in PAIRS {
                let Some(o) = now[0].overlap(now[d], a, b) else {
                    continue;
                };
                let push = o.correction();
                let share = if active && pass == 0 {
                    push.map(|n| n / 2)
                } else {
                    [0; 3]
                };
                now[0].translate(share);
                now[d].translate(vec_sub(share, push));
                moved = true;
            }
            changed |= moved;
            if moved && pass + 1 == AVBD_ITERS && now[0].residual_um(now[d]) > 0 {
                let delta = now[0].clearance(now[d]);
                now[d].translate(delta);
            }
        }
        if !changed {
            break;
        }
    }
}

pub(super) fn classify(v_rel: Point, n: Point, leverage: i32) -> ParryOutcomeKind {
    if leverage >= 11_500 {
        return ParryOutcomeKind::CleanDeflect;
    }
    // Subtract the signed normal velocity before taking magnitudes.
    // Flipping the normal cannot turn a head-on bind into a slide.
    let vn = vec_dot_i64(v_rel, n) / i64::from(Q16_ONE);
    let tangent = vec_sub(v_rel, vec_scale_div(n, vn, i64::from(Q16_ONE)));
    if i64::from(vec_len_mm(tangent)) * 10_000 <= STEEL_MU_BPS * vn.abs().max(250) {
        ParryOutcomeKind::ParryBind
    } else {
        ParryOutcomeKind::ParrySlide
    }
}

impl SimCombatPhysicsSnapshot {
    /// The global impact is a cue for the camera and audio. Only the
    /// fighter whose steel made contact can lose an incoming attack.
    pub(in crate::sim) fn deflects_agent(&self, idx: usize) -> bool {
        self.enabled
            && self.bind_active
            && self.duelists[..usize::from(self.active_duelist_count)]
                .iter()
                .skip(1)
                .any(|d| {
                    d.active
                        && d.agent_idx == idx as i32
                        && d.in_bind
                        && d.parry_outcome != ParryOutcomeKind::None
                })
    }
}

impl CombatPhysicsV2State {
    pub(super) fn steel_contacts(&mut self, targets: &[DuelistTargetPose], motion: &[Motion]) {
        let snap = &mut self.snapshot;
        snap.bind_active = false;
        snap.bind_point_mm = [0; 3];
        snap.parry_outcome = ParryOutcomeKind::None;
        snap.blade_penetration_um = 0;
        for d in &mut snap.duelists {
            d.in_bind = false;
            d.parry_outcome = ParryOutcomeKind::None;
            d.bind_leverage_bps = 10_000;
        }
        self.contacts.fill(BindContactState::default());
        if targets.len() < 2 {
            return;
        }
        let mut now = [Steel::default(); MAX_ACTIVE_DUELISTS];
        let mut hits = [None; MAX_ACTIVE_DUELISTS];
        // Contacts created solely by a separation pass have no incoming
        // sweep. Never convert a positional correction into a strike.
        let mut approach = [[0; 3]; MAX_ACTIVE_DUELISTS];
        let can_sweep = |d: usize| motion[0] == Motion::Continue && motion[d] == Motion::Continue;
        let before = Steel::published(&snap.duelists[0]);
        for (d, tgt) in targets.iter().enumerate() {
            let prof = WeaponPhysicsProfile::for_weapon(tgt.weapon);
            now[d] = Steel::pose(&self.bodies[d * BODIES_PER_DUELIST + BODY_WEAPON], prof);
            if d != 0
                && can_sweep(d)
                && let Some((hit, relative)) =
                    now[0].first_hit(before, now[d], Steel::published(&snap.duelists[d]))
            {
                hits[d] = Some(hit);
                approach[d] = relative;
            }
        }

        separate_weapons(
            &mut now[..targets.len()],
            &mut hits[..targets.len()],
            can_sweep,
        );

        let hero = &mut self.bodies[BODY_WEAPON];
        hero.pos_mm = now[0].edges[0].0;
        let profile = WeaponPhysicsProfile::for_weapon(targets[0].weapon);
        let mut first = i32::MAX;
        for d in 1..targets.len() {
            let other = &mut self.bodies[d * BODIES_PER_DUELIST + BODY_WEAPON];
            other.pos_mm = now[d].edges[0].0;
            let depth = now[0].residual_um(now[d]);
            snap.blade_penetration_um = snap.blade_penetration_um.max(depth);
            let Some(hit) = hits[d] else {
                continue;
            };
            let prof = WeaponPhysicsProfile::for_weapon(targets[d].weapon);
            let leverage = bind_leverage_ratio_bps(
                hit.s_a_bps,
                profile.blade_len_mm,
                hit.s_b_bps,
                prof.blade_len_mm,
            );
            let n = unit(hit.normal_q16.map(i64::from));
            let result = classify(approach[d], n, leverage);
            let impulse = vec_scale_div(n, 1_800, i64::from(Q16_ONE));
            other.relative_mm_s = vec_sub(other.relative_mm_s, impulse);
            let hero = &mut self.bodies[BODY_WEAPON];
            hero.relative_mm_s = vec_add(hero.relative_mm_s, impulse);

            let c = &mut self.contacts[d - 1];
            c.active = true;
            c.other_agent = targets[d].agent_idx;
            c.toi_q16 = hit.toi_q16;
            c.s_a_bps = hit.s_a_bps;
            c.s_b_bps = hit.s_b_bps;
            c.normal_q16 = n;
            c.point_mm = hit.point_mm;
            c.residual_pen_um = depth;
            c.parry_outcome = result;
            snap.duelists[d].in_bind = true;
            snap.duelists[d].parry_outcome = result;
            snap.duelists[d].bind_leverage_bps = bind_leverage_ratio_bps(
                hit.s_b_bps,
                prof.blade_len_mm,
                hit.s_a_bps,
                profile.blade_len_mm,
            ) as u16;
            snap.bind_events_total = snap.bind_events_total.saturating_add(1);
            if hit.toi_q16 < first {
                first = hit.toi_q16;
                snap.bind_active = true;
                snap.bind_point_mm = hit.point_mm;
                snap.parry_outcome = result;
                snap.duelists[0].in_bind = true;
                snap.duelists[0].bind_leverage_bps = leverage as u16;
                snap.duelists[0].parry_outcome = result;
            }
        }
        self.max_penetration_um = self.max_penetration_um.max(snap.blade_penetration_um);
    }
}

#[cfg(test)]
mod tests;
