//! Continuous, open-boundary swept circles for the Qinghe arcade.
//!
//! A walk is a chord between two integer centres. Check the entire chord,
//! including the rounded corners of a dilated rectangle. Ground recovery
//! is separate for initial placement, old saves and landings. No render
//! assets, frame time or physics queries enter this calculation.
use super::{Footprint, layout::*};
use crate::settlement::{PropDef, PropKind, SettlementScene};
use jianghu_core::isqrt_u64;

type Point = (i32, i32);
fn difference(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}
fn dot(a: Point, b: Point) -> i64 {
    i64::from(a.0) * i64::from(b.0) + i64::from(a.1) * i64::from(b.1)
}
fn cross(a: Point, b: Point) -> i64 {
    i64::from(a.0) * i64::from(b.1) - i64::from(a.1) * i64::from(b.0)
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Body {
    pub(crate) feet: Footprint,
    pub(crate) round: i32,
    pub(crate) bottom: i32,
    pub(crate) top: i32,
    pub(crate) prop: Option<usize>,
}

impl Body {
    fn slab(feet: Footprint, top: i32) -> Self {
        Self {
            feet,
            round: 0,
            bottom: 0,
            top,
            prop: None,
        }
    }
    fn box_at(centre: Point, hw: i32, hd: i32, top: i32) -> Self {
        Self::slab(
            Footprint {
                centre,
                half: (hw, hd),
            },
            top,
        )
    }
    fn post(centre: Point, r: i32, top: i32) -> Self {
        Self {
            round: r,
            ..Self::box_at(centre, 0, 0, top)
        }
    }
    fn normal(&self, p: Point) -> Point {
        let (x, z) = difference(p, self.feet.centre);
        let (w, d) = self.feet.half;
        (x - x.clamp(-w, w), z - z.clamp(-d, d))
    }
    fn overlaps(&self, p: Point, r: i32) -> bool {
        // Distance to a closed box is zero in its interior as well as
        // on its edge. A point probe distinguishes those two cases.
        if self.round == 0 && r == 0 {
            let (x, z) = difference(p, self.feet.centre);
            return x.abs() < self.feet.half.0 && z.abs() < self.feet.half.1;
        }
        let n = self.normal(p);
        dot(n, n) < i64::from(r + self.round).pow(2)
    }

    fn blocks(&self, a: Point, b: Point, r: i32) -> bool {
        let (x, z) = self.feet.centre;
        let (w, d) = self.feet.half;
        let reach = r + self.round;
        if a.0.max(b.0) <= x - w - reach
            || a.0.min(b.0) >= x + w + reach
            || a.1.max(b.1) <= z - d - reach
            || a.1.min(b.1) >= z + d + reach
        {
            return false;
        }
        if self.overlaps(a, r) || self.overlaps(b, r) {
            return true;
        }
        if a == b {
            return false;
        }
        let v = difference(b, a);
        let len2 = dot(v, v);
        let c = difference((x, z), a);
        let projected_half =
            i64::from(v.0.abs()) * i64::from(d) + i64::from(v.1.abs()) * i64::from(w);
        // The axis tests above already rejected edge tangents. A point
        // grazing a single corner is also outside the open rectangle.
        if reach == 0 {
            return w > 0 && d > 0 && cross(v, c).abs() < projected_half;
        }
        // The undilated box intersects the segment iff none of the two
        // world axes or the chord normal separates their projections.
        if a.0.max(b.0) >= x - w
            && a.0.min(b.0) <= x + w
            && a.1.max(b.1) >= z - d
            && a.1.min(b.1) <= z + d
            && cross(v, c).abs() <= projected_half
        {
            return true;
        }
        // Otherwise a closest pair contains either an endpoint (above) or
        // a corner. Do the final squared comparison wide even for long dashes.
        for (sx, sz) in [(-w, -d), (-w, d), (w, d), (w, -d)] {
            let t = (c.0 + sx, c.1 + sz);
            let along = dot(t, v);
            if along > 0
                && along < len2
                && i128::from(cross(v, t)).pow(2) < i128::from(reach).pow(2) * i128::from(len2)
            {
                return true;
            }
        }
        false
    }
    // For a convex body the distance to its boundary, signed positive
    // outside, cannot decrease along a ray whose initial slope is >= 0.
    // Inside a box the closest face matters, not the centre-to-point ray.
    fn leaves(&self, p: Point, step: Point) -> bool {
        let n = self.normal(p);
        if n != (0, 0) {
            return dot(n, step) >= 0;
        }
        let (x, z) = difference(p, self.feet.centre);
        let (w, d) = self.feet.half;
        let (a, b) = (w - x.abs(), d - z.abs());
        (a <= b && x.signum() * step.0 >= 0) || (b <= a && z.signum() * step.1 >= 0)
    }

    fn outside(&self, p: Point, r: i32) -> Point {
        let (dx, dz) = self.normal(p);
        let reach = r + self.round;
        if (dx, dz) == (0, 0) {
            let (x, z) = self.feet.centre;
            let (w, d) = self.feet.half;
            let (ox, oz) = difference(p, (x, z));
            // Deterministic even at the exact centre of a circular prop.
            if w - ox.abs() < d - oz.abs() {
                return (if ox < 0 { x - w - reach } else { x + w + reach }, p.1);
            }
            return (p.0, if oz < 0 { z - d - reach } else { z + d + reach });
        }
        let len = isqrt_u64(dot((dx, dz), (dx, dz)) as u64) as i32;
        let outward = |v: i32| v.signum() * (v.abs() * (reach - len) + len - 1) / len;
        (p.0 + outward(dx), p.1 + outward(dz))
    }
}

// Most market queries move only a few centimetres. Index the street
// along its long axis once, retaining the authored order in every strip.
// The padding covers a foot radius and the complete short step.
const STRIP_WIDTH: i32 = 2_000;
const PAD: i32 = 1_000;
const WEST: i32 = -17_500;
const EAST: i32 = 28_500;

#[derive(Clone, Debug, Default)]
pub(crate) struct StreetGeometry {
    bodies: Vec<Body>,
    strips: Vec<Vec<usize>>,
}

impl StreetGeometry {
    fn from_bodies(bodies: Vec<Body>) -> Self {
        let mut strips = vec![Vec::new(); ((EAST - WEST) / STRIP_WIDTH + 1) as usize];
        for (idx, body) in bodies.iter().enumerate() {
            let x = body.feet.centre.0 - WEST;
            let span = body.feet.half.0 + body.round + PAD;
            let lo = (x - span).div_euclid(STRIP_WIDTH).max(0);
            let hi = (x + span)
                .div_euclid(STRIP_WIDTH)
                .min(strips.len() as i32 - 1);
            for k in lo..=hi {
                strips[k as usize].push(idx);
            }
        }
        Self { bodies, strips }
    }

    fn short_step(&self, a: Point, b: Point, radius: i32) -> Option<&[usize]> {
        if !(0..=PAD).contains(&radius) || a.0.abs_diff(b.0) > (PAD - radius) as u32 {
            return None;
        }
        let cell = a.0.checked_sub(WEST)?.div_euclid(STRIP_WIDTH);
        self.strips.get(cell as usize).map(Vec::as_slice)
    }
}

// Bounds of the authored shopping street. Include the full span of the east
// freight cart and the quay. Avoid testing other towns against this collection.
pub fn on_market(x: i32, z: i32) -> bool {
    (WEST..=EAST).contains(&x) && (400..=12_800).contains(&z)
}

impl StreetGeometry {
    // The urban audit sees the full extents of authored furnishings
    // and posts, including fixtures that do not have a PropDef.
    pub(crate) fn crossing_strip(
        &self,
        low: i32,
        high: i32,
    ) -> impl Iterator<Item = (Point, Option<usize>)> + '_ {
        self.bodies.iter().filter_map(move |body| {
            let (_, z) = body.feet.centre;
            let depth = body.feet.half.1 + body.round;
            (z + depth > low && z - depth < high).then_some((body.feet.centre, body.prop))
        })
    }

    pub(crate) fn owns(p: &PropDef) -> bool {
        p.building_id.is_none()
            && p.floor_level == 0
            && p.kind.is_solid()
            && (-16_000..=26_000).contains(&p.x_mm)
            && (1_000..=11_800).contains(&p.z_mm)
            && p.y_mm < 400
    }

    pub(crate) fn compile(scene: &SettlementScene) -> Self {
        let mut bodies = Vec::with_capacity(104);
        for (foot, height) in
            super::SOLIDS
                .into_iter()
                .zip([super::CASE_TOP, 2570, 2290, 2930, 1380])
        {
            bodies.push(Body::slab(foot, height));
        }
        for p in PITCHES {
            let base = p.footprint();
            if p.piece == Furnishing::GateLamp {
                // Keep the walkable space under the shade. The finial
                // above it occupies only the pole's footprint again.
                bodies.push(Body::slab(base, LAMP_EAVE));
                bodies.push(Body {
                    bottom: LAMP_EAVE,
                    ..Body::box_at(base.centre, 825, 552, LAMP_CAP)
                });
                bodies.push(Body {
                    bottom: LAMP_CAP,
                    ..Body::slab(base, p.height)
                });
            } else {
                bodies.push(Body::slab(base, p.height));
            }
        }
        for foot in ARCH_FEET {
            bodies.push(Body::slab(foot, 5160));
        }
        // Partition each rigid assembly vertically. No overlapping bodies
        // at the joint, no shadow of a high crossbar on the footway.
        for mast in CLOTH_MASTS {
            let (x, z) = mast.foot;
            let low = ClothMast::BAR_Y - ClothMast::BAR_RADIUS;
            let high = ClothMast::BAR_Y + ClothMast::BAR_RADIUS;
            let left = (mast.bar_x() - ClothMast::BAR_HALF).min(-ClothMast::RADIUS);
            let right = mast.bar_x() + ClothMast::BAR_HALF;
            bodies.push(Body::post(mast.foot, ClothMast::RADIUS, low));
            bodies.push(Body {
                bottom: low,
                ..Body::box_at(
                    (x + (left + right) / 2, z),
                    (right - left + 1) / 2,
                    ClothMast::RADIUS,
                    high,
                )
            });
            bodies.push(Body {
                bottom: high,
                ..Body::post(
                    mast.foot,
                    ClothMast::FINIAL_RADIUS,
                    ClothMast::FINIAL_Y + ClothMast::FINIAL_RADIUS,
                )
            });
        }
        for (x, z) in [WINE_FLAG, BREAKFAST_FLAG, TEA_FLAG] {
            bodies.push(Body::post((x, z - FLAG_OFFSET), 42, 3000));
        }
        bodies.push(Body {
            bottom: PLAQUE_BOTTOM,
            ..Body::slab(TEA_SIGN, PLAQUE_TOP)
        });
        for bracket in tea_brackets() {
            bodies.push(Body {
                bottom: TEA_ARM_BOTTOM,
                ..Body::slab(bracket, TEA_BRACE_TOP)
            });
        }
        for s in &scene.stalls {
            if !SettlementScene::has_market_posts(s.x_mm, s.z_mm) {
                continue;
            }
            for (foot, height) in stall_supports(s) {
                bodies.push(Body::post(foot.centre, foot.half.0, height));
            }
            for span in stall_awning(s) {
                bodies.push(Body {
                    bottom: span.bottom,
                    ..Body::slab(span.feet, span.north.max(span.south))
                });
            }
        }
        for t in &scene.trees {
            if on_market(t.x_mm, t.z_mm) {
                bodies.push(Body::post((t.x_mm, t.z_mm), t.scale_bps * 32 / 1000, 4100));
            }
        }
        for l in &scene.promenade_lamps {
            if on_market(l.x_mm, l.z_mm) {
                bodies.push(Body::post((l.x_mm, l.z_mm), 300, 3150));
            }
        }
        for (index, p) in scene
            .props
            .iter()
            .enumerate()
            .filter(|(_, p)| Self::owns(p))
        {
            use PropKind::*;
            let centre = (p.x_mm, p.z_mm);
            let mut b = match p.kind {
                WineJar => Body::post(centre, 300, 643),
                WineVat => Body::post(centre, 442, 1004),
                WaterCistern => Body::post(centre, 770, 1220),
                BronzeBrazier => Body::post(centre, 500, 1010),
                // The 1.14 scale applies to the base and roof too.
                StoneWell => Body::post(centre, 1118, 3414),
                StreetLantern => Body::post(centre, 85, 3000),
                WoodBench => Body::box_at(centre, 525, 170, 485),
                StallTable => Body::box_at(centre, 1175, 525, 925),
                TimberCrate => Body::box_at(centre, 470, 332, 828),
                CargoBale => Body::box_at(centre, 480, 400, 780),
                MerchantCart if p.yaw_u16 == 0 => {
                    Body::slab(super::cart_floor(centre), super::CART_HEIGHT)
                }
                _ => Body::post(centre, p.kind.radius_mm(), 1650),
            };
            b.prop = Some(index);
            b.top += p.y_mm;
            bodies.push(b);
        }
        Self::from_bodies(bodies)
    }
}

// Clip to the last clear centre on the input chord (not the far side of
// the obstacle). At most one pass per bit of displacement, only on a hit.
fn clip(a: Point, b: Point, mut blocked: impl FnMut(Point) -> bool) -> Point {
    let d = difference(b, a);
    let steps = i64::from(d.0.abs().max(d.1.abs())).max(1);
    let at = |t: i64| {
        (
            a.0 + (i64::from(d.0) * t / steps) as i32,
            a.1 + (i64::from(d.1) * t / steps) as i32,
        )
    };
    let (mut lo, mut hi) = (0, steps);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if blocked(at(mid)) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    at(lo)
}

impl SettlementScene {
    pub(crate) fn has_market_posts(x: i32, z: i32) -> bool {
        on_market(x, z) && x <= 26_000
    }

    /// Immutable sections of the same street used for navigation. Keep the
    /// offset wheels, shaft, lintel and pole heights even outside walking reach.
    pub(crate) fn standing_market_bodies(&self) -> impl Iterator<Item = &Body> {
        self.market
            .bodies
            .iter()
            .filter(|b| !b.prop.is_some_and(|i| self.props[i].is_destroyed))
    }

    fn market_hit(&self, a: Point, b: Point, r: i32, feet: i32) -> Option<&Body> {
        let ceiling = 5160.max(ClothMast::FINIAL_Y + ClothMast::FINIAL_RADIUS);
        if !(-1_900..=ceiling).contains(&feet)
            || a.0.max(b.0) < WEST - r
            || a.0.min(b.0) > EAST + r
            || a.1.max(b.1) < 400 - r
            || a.1.min(b.1) > 12_800 + r
        {
            return None;
        }
        let blocks = |o: &&Body| {
            feet < o.top
                && feet + 1_840 > o.bottom
                && o.blocks(a, b, r)
                && !o.prop.is_some_and(|i| self.props[i].is_destroyed)
        };
        if let Some(ids) = self.market.short_step(a, b, r) {
            ids.iter().map(|&i| &self.market.bodies[i]).find(blocks)
        } else {
            self.market.bodies.iter().find(blocks)
        }
    }

    /// True for a whole walkable segment, including its endpoints.
    pub fn market_clear(&self, a: Point, b: Point, r: i32, feet: i32) -> bool {
        self.market_hit(a, b, r, feet).is_none()
    }

    pub(crate) fn recover_market_position(&self, x: &mut i32, z: &mut i32, r: i32, feet: i32) {
        let initial = (*x, *z);
        let mut at = initial;
        for _ in 0..6 {
            let Some(hit) = self.market_hit(at, at, r, feet) else {
                (*x, *z) = at;
                return;
            };
            at = hit.outside(at, r);
        }
        // Only when an old position is trapped between two adjoining
        // solids. A bounded search avoids oscillation between their edges.
        for radius in (100..=3600).step_by(100) {
            for (sx, sz) in [
                (0, 1),
                (1, 0),
                (-1, 0),
                (0, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
                (-1, -1),
            ] {
                let candidate = (initial.0 + sx * radius, initial.1 + sz * radius);
                if self.market_clear(candidate, candidate, r, feet) {
                    (*x, *z) = candidate;
                    return;
                }
            }
        }
    }

    /// Escape test for restoring an invalid starting footprint. Only
    /// bodies already containing the walker may be left, and only on
    /// their near side. Ordinary moves must still use market_clear.
    fn market_exit_clear(&self, from: Point, to: Point, radius: i32) -> bool {
        let step = difference(to, from);
        if dot(step, step) > 3600 * 3600 || step == (0, 0) {
            return false;
        }
        let mut leaving = false;
        for body in &self.market.bodies {
            if body.top <= 0
                || body.bottom >= 1840
                || body.prop.is_some_and(|i| self.props[i].is_destroyed)
                || !body.blocks(from, to, radius)
            {
                continue;
            }
            if !body.overlaps(from, radius) || body.overlaps(to, radius) {
                return false;
            }
            if !body.leaves(from, step) {
                return false;
            }
            leaving = true;
        }
        leaving
    }

    /// If a pedestrian already occupies a restored display, find a
    /// ground-level exit. Check the same scenery and neighbours as a
    /// normal reservation. The caller owns the moving footprints.
    pub fn market_reentry(
        &self,
        from: Point,
        r: i32,
        free: impl Fn(Point) -> bool,
    ) -> Option<Point> {
        if self.market_clear(from, from, r, 0) {
            return None;
        }
        let accept = |at: Point| {
            if !self.market_exit_clear(from, at, r) || !free(at) {
                return false;
            }
            let mut checked = at;
            self.resolve_circle_collision(&mut checked.0, &mut checked.1, r, false);
            checked == at
        };
        let nearest = self.market_step(from, from, r, 0);
        if accept(nearest) {
            return Some(nearest);
        }
        // If someone is already standing at the geometric exit, look
        // for another opening in the same bay. At most 128 candidates.
        for distance in 1..=16 {
            for (dx, dz) in [
                (0, 225),
                (225, 0),
                (0, -225),
                (-225, 0),
                (159, 159),
                (-159, 159),
                (-159, -159),
                (159, -159),
            ] {
                let at = (from.0 + distance * dx, from.1 + distance * dz);
                if accept(at) {
                    return Some(at);
                }
            }
        }
        None
    }

    /// Constrain a proposed move. On impact, retain the tangential component
    /// if that chord is also clear. A slide cannot cut a second corner.
    pub fn market_step(&self, from: Point, to: Point, r: i32, feet: i32) -> Point {
        if self.market_clear(from, to, r, feet) {
            return to;
        }
        if !self.market_clear(from, from, r, feet) {
            let mut p = from;
            self.recover_market_position(&mut p.0, &mut p.1, r, feet);
            return p;
        }
        let mut hit = None;
        let stop = clip(from, to, |p| {
            if let Some(body) = self.market_hit(from, p, r, feet) {
                hit = Some(body);
                true
            } else {
                false
            }
        });
        let body = hit
            .or_else(|| self.market_hit(from, to, r, feet))
            .expect("blocked chord");
        let n = body.normal(stop);
        let rem = difference(to, stop);
        let into = dot(rem, n);
        if into >= 0 {
            return stop;
        }
        let len2 = dot(n, n);
        let tangent = |x: i32, axis: i32| x - (i64::from(axis) * into).div_euclid(len2) as i32;
        let slide = (tangent(to.0, n.0), tangent(to.1, n.1));
        if self.market_clear(from, slide, r, feet) {
            return slide;
        }
        let other = clip(from, slide, |p| !self.market_clear(from, p, r, feet));
        if dot(difference(other, from), difference(to, from))
            > dot(difference(stop, from), difference(to, from))
        {
            other
        } else {
            stop
        }
    }

    /// Cut back a path against the whole group at once. Rounding a
    /// shortened integer chord changes its angle, so every tested
    /// endpoint must clear both scenery and *all* earlier reservations.
    pub fn market_passage(
        &self,
        from: Point,
        to: Point,
        r: i32,
        feet: i32,
        free: impl Fn(Point) -> bool,
    ) -> Point {
        let to = self.market_step(from, to, r, feet);
        if from == to || free(to) {
            return to;
        }
        let blocked = |p| !free(p) || !self.market_clear(from, p, r, feet);
        let stop = clip(from, to, blocked);
        // A glancing contact can be a single millimetre short of
        // tangency. Do not wait forever for someone who cannot yield.
        // Project the unspent part of the step onto progressively
        // steeper slopes on either side. Integer pairs approximate
        // (cos² angle, sin angle * cos angle) in units of 1/1024.
        let (x, z) = difference(to, stop);
        let (x, z) = (i64::from(x), i64::from(z));
        let progress = difference(to, from);
        let limit = dot(progress, progress);
        for (forward, turn) in [(1020, 64), (985, 194), (874, 362), (691, 479)] {
            for side in [-turn, turn] {
                let p = (
                    stop.0 + ((x * forward - z * side) / 1024) as i32,
                    stop.1 + ((z * forward + x * side) / 1024) as i32,
                );
                let step = difference(p, from);
                if dot(difference(p, stop), progress) > 0 && dot(step, step) <= limit && !blocked(p)
                {
                    return p;
                }
            }
        }
        stop
    }

    /// Highest horizontal surface newly met by descending at the start
    /// of a step. An ordinary landing is not an embedded spawn. The caller
    /// can keep the feet on the solid until there is room to step off it.
    pub fn market_landing(&self, start: Point, r: i32, previous: i32, next: i32) -> Option<i32> {
        if next >= previous || !super::in_traffic_corridor(start, start, r) {
            return None;
        }
        self.market
            .bodies
            .iter()
            .filter(|o| {
                next < o.top
                    && o.top <= previous
                    && !o.prop.is_some_and(|i| self.props[i].is_destroyed)
                    && o.blocks(start, start, r)
            })
            .map(|o| o.top)
            .max()
    }

    /// Clamp an ascent under suspended fittings at the first head contact.
    /// A walker already above the fitting can fly over it.
    pub fn market_headroom(&self, a: Point, b: Point, r: i32, feet: i32, top: i32) -> i32 {
        if top <= feet || top + 1840 <= PLAQUE_BOTTOM.min(LAMP_EAVE) {
            return top;
        }
        self.market
            .bodies
            .iter()
            .filter(|o| o.bottom >= feet + 1840 && o.bottom < top + 1840 && o.blocks(a, b, r))
            .fold(top, |y, o| y.min(o.bottom - 1840))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people_clear;
    use crate::qinghe::{CUSTOMER, EXIT_X, STREET_Z, TABLE, WORK, WORK_Z};
    use jianghu_core::RngService;

    fn town() -> SettlementScene {
        SettlementScene::build_qinghe(&mut RngService::new(42))
    }

    #[test]
    fn qinghe_recovery_at_all_display_centres_respects_neighbouring_displays() {
        let scene = town();
        for p in PITCHES {
            let at = p.footprint().centre;
            for r in [360, 400] {
                let exit = scene
                    .market_reentry(at, r, |_| true)
                    .unwrap_or_else(|| panic!("no exit from {at:?} for radius {r}"));
                assert_ne!(at, exit);
                assert!(scene.market_clear(exit, exit, r, 0));
                for body in &scene.market.bodies {
                    if body.top > 0
                        && body.bottom < 1840
                        && !body.overlaps(at, r)
                        && !body.prop.is_some_and(|i| scene.props[i].is_destroyed)
                    {
                        assert!(
                            !body.blocks(at, exit, r),
                            "{at:?} to {exit:?} crosses {body:?}"
                        );
                    }
                }
                // The repaired endpoint is a normal origin on the next step.
                assert!(scene.market_reentry(exit, r, |_| true).is_none());
                assert!(!scene.market_clear(exit, at, r, 0));
            }
        }
    }

    #[test]
    fn qinghe_recovery_does_not_authorize_crossing_a_second_object() {
        let mut scene = town();
        let at = (18_600, 7450);
        let r = 360;
        let test = Body::box_at(at, 600, 670, 1200);
        let rail = Body::box_at((at.0 + 1690, at.1), 22, 720, 1210);
        scene.market = StreetGeometry::from_bodies(vec![test, rail]);
        let left = (at.0 - 960, at.1);
        let beyond = (at.0 + 2600, at.1);
        assert!(scene.market_exit_clear(at, left, r));
        assert!(!scene.market_exit_clear(at, beyond, r));
        assert!(!scene.market_exit_clear((at.0 + 821, at.1), left, r));
        assert!(!scene.market_exit_clear(left, beyond, r));
        let near_edge = (at.0 + 450, at.1 + 420);
        let deeper = (at.0 - 550, at.1 + 2020);
        assert!(!scene.market_exit_clear(near_edge, deeper, r));
        assert!(scene.market_exit_clear(near_edge, (near_edge.0, deeper.1), r));
        assert!(scene.market_reentry(left, r, |_| true).is_none());
        assert!(scene.market_reentry(at, r, |_| false).is_none());
        // The legacy condition does not make the original outside
        // chord legal even after an exit has been found.
        assert!(!scene.market_clear(at, left, r, 0));
    }

    #[test]
    fn qinghe_awnings_stop_a_rising_head_without_blocking_the_street() {
        let s = town();
        let mut checked = 0;
        for st in &s.stalls {
            if !SettlementScene::has_market_posts(st.x_mm, st.z_mm) {
                continue;
            }
            checked += 1;
            let spans = stall_awning(st);
            for (i, row) in spans.iter().enumerate() {
                assert!(row.bottom >= 2260 && row.bottom < row.south && row.south < row.north);
                if i > 0 {
                    let prev = spans[i - 1];
                    assert_eq!(prev.south, row.north);
                    assert_eq!(
                        prev.feet.centre.1 + prev.feet.half.1,
                        row.feet.centre.1 - row.feet.half.1
                    );
                }
                // Test the ceiling even when someone has removed the
                // counter or the start lies over a destructible prop.
                let p = row.feet.centre;
                let room = row.bottom - 1840;
                assert_eq!(s.market_headroom(p, p, 0, 0, 1550), room);
                assert_eq!(s.market_landing(p, 0, 3220, 2050), Some(row.north));
            }
            let lip = spans.last().unwrap();
            // A straight approach to the wine jars and the tea benches
            // must still stop. Use the open side of each stall to test
            // headroom independently of those obstructions.
            let z = lip.feet.centre.1 + lip.feet.half.1 + 205;
            let x = match st.x_mm {
                2_600 => 4_000,
                -10_400 => -12_165,
                x => x,
            };
            if x != st.x_mm {
                assert!(!s.market_clear((st.x_mm, STREET_Z), (st.x_mm, z), 400, 0));
            }
            let p = (x, z);
            let street = (x, STREET_Z);
            let room = lip.bottom - 1840;
            for (a, b) in [(p, street), (street, p)] {
                assert!(s.market_clear(a, b, 400, 0), "{p:?}");
                assert_eq!(s.market_headroom(a, b, 400, 0, 940), room);
                assert!(s.market_clear(a, b, 400, room));
                assert!(!s.market_clear(a, b, 400, room + 1));
            }
            assert_eq!(s.market_headroom(street, street, 400, 0, 940), 940);
        }
        assert_eq!(checked, 3);
    }

    #[test]
    fn qinghe_hung_plaque_clears_shoppers_and_stops_a_jump() {
        let s = town();
        let a = TEA_SIGN.centre;
        let stall = s.stalls.iter().find(|stall| stall.x_mm == a.0).unwrap();
        let [_, _, left, right] = stall_posts(stall);
        assert!(left.centre.0 < a.0 - TEA_SIGN.half.0 && right.centre.0 > a.0 + TEA_SIGN.half.0);
        assert_eq!(left.centre.1 + 556, a.1);
        // The benches still reserve their ends beneath the back edge.
        let bench = s.market_hit(a, a, 400, 0).unwrap().prop.unwrap();
        assert_eq!(s.props[bench].kind, PropKind::WoodBench);
        // At the front lip the walker clears both benches, with the
        // crown still directly under the sign on ascent.
        let a = (a.0, a.1 + 155);
        assert!(s.market_clear(a, a, 400, 0));
        let room = PLAQUE_BOTTOM - 1840;
        assert_eq!(s.market_headroom(a, a, 400, room - 5, room + 75), room);
        assert!(s.market_clear(a, a, 400, room));
        assert!(!s.market_clear(a, a, 400, room + 1));
        assert_eq!(s.market_headroom(a, a, 400, PLAQUE_TOP, 3710), 3710);
        assert!(s.market_clear(a, a, 400, PLAQUE_TOP));
    }

    #[test]
    fn qinghe_shoulder_contact_slides_without_walking_through_a_person() {
        let scene = town();
        let (x, z) = super::super::WINE_POSTS[0];
        for direction in [-1, 1] {
            let mut p = (x - direction * 39, z + 759);
            for _ in 0..6 {
                let step = (p.0 + direction * 37, p.1);
                let free = |q| people_clear(p, q, (x, z), (x, z), 760);
                let next = scene.market_passage(p, step, 400, 0, free);
                assert!(free(next) && scene.market_clear(p, next, 400, 0));
                let a = difference(next, p);
                assert!(dot(a, a) <= 37 * 37);
                p = next;
            }
            assert!(
                (p.0 - x) * direction > 100,
                "failed to round shoulder {p:?}"
            );
            assert!((760..=780).contains(&(p.1 - z)));
        }
        let at = (x, z + 760);
        let direct = scene.market_passage(at, (x, z + 647), 400, 0, |p| {
            people_clear(at, p, (x, z), (x, z), 760)
        });
        assert_eq!(direct, at);
    }

    #[test]
    fn qinghe_rounding_at_two_tangents_is_independent_of_people_order() {
        let s = town();
        let from = (15476, 8493);
        let to = (15436, 8523);
        let first = (15_000, 7900);
        let second = (14_847, 8964);
        assert!(people_clear(from, to, first, first, 760));
        // Clipping only against the second would give (15455,8508),
        // which rounds inside the first person's tangent.
        assert!(!people_clear(from, (15455, 8508), first, first, 760));
        let solve = |group: [Point; 2]| {
            s.market_passage(from, to, 400, 0, |end| {
                group
                    .into_iter()
                    .all(|p| people_clear(from, end, p, p, 760))
            })
        };
        let end = solve([first, second]);
        assert_eq!(end, solve([second, first]));
        assert_ne!(end, from);
        assert_ne!(end, to);
        assert!(s.market_clear(from, end, 400, 0));
        for p in [first, second] {
            assert!(people_clear(from, end, p, p, 760));
        }
    }

    #[test]
    fn qinghe_point_probes_stop_inside_a_box_and_pass_its_exact_edge() {
        let b = Body::box_at((400, 200), 100, 100, 2400);
        assert!(b.overlaps((400, 200), 0));
        assert!(!b.overlaps((300, 200), 0));
        assert!(b.blocks((400, 200), (400, 200), 0));
        assert!(b.blocks((200, 200), (600, 200), 0));
        assert!(!b.blocks((200, 300), (600, 300), 0));
        // x+z=400 touches only the top-left corner.
        assert!(!b.blocks((200, 200), (400, 0), 0));
        assert!(b.blocks((201, 200), (401, 0), 0));
        assert!(b.blocks((200, 200), (400, 0), 1));
    }

    #[test]
    fn qinghe_cloth_masts_block_chords_without_blocking_the_tea_lane() {
        let s = town();
        for mast in CLOTH_MASTS {
            let (x, z) = mast.foot;
            for r in [0, 360, 400] {
                let reach = ClothMast::RADIUS + r;
                let west = (x - reach - 420, z);
                let east = (x + reach + 420, z);
                assert!(!s.market_clear(mast.foot, mast.foot, r, 0));
                let post = s
                    .market
                    .bodies
                    .iter()
                    .find(|b| b.feet.centre == mast.foot && b.bottom == 0)
                    .expect("unregistered cloth mast");
                assert_eq!(post.round, ClothMast::RADIUS);
                for (a, b) in [(west, east), (east, west)] {
                    assert!(post.blocks(a, b, r));
                    assert!(!post.blocks((a.0, z + reach), (b.0, z + reach), r));
                    assert!(post.blocks((a.0, z + reach - 1), (b.0, z + reach - 1), r));
                }
            }
            let out = (x + mast.bar_x() + 400, z);
            let cap = ClothMast::BAR_Y - ClothMast::BAR_RADIUS;
            assert_eq!(
                s.market_headroom(out, out, 0, cap - 1840 - 20, cap - 1840 + 20),
                cap - 1840
            );
            let crown = ClothMast::FINIAL_Y + ClothMast::FINIAL_RADIUS;
            assert!(!s.market_clear(mast.foot, mast.foot, 0, crown - 1));
            assert!(s.market_clear(mast.foot, mast.foot, 0, crown));
        }
        // The old third mast (12.730, 7.071) cut directly across
        // frames 171–177. Both walking directions and the sprint from
        // the recorded study stay in the same clear street.
        for z in [7071, 7310, 7343] {
            for (a, b) in [(11100, 17100), (17100, 11100)] {
                assert!(s.market_clear((a, z), (b, z), 400, 0));
            }
        }
    }

    #[test]
    fn qinghe_arterial_check_sees_the_edges_of_stalls_between_both_kerbs() {
        let s = town();
        let blocked: Vec<_> = s.market.crossing_strip(6500, 9900).collect();
        assert!(blocked.is_empty(), "{blocked:?}");
        assert!(s.market_clear((-34_000, 8200), (34_000, 8200), 1700, 0));
        // A footprint can foul the lane with both its centre and every
        // PropDef clear. A tangent to the kerb remains legal.
        let sample = StreetGeometry::from_bodies(vec![
            Body::box_at((0, 10_210), 340, 340, 4008),
            Body::box_at((0, 10_240), 340, 340, 4008),
            Body::post((0, 6351), 150, 2000),
            Body::post((0, 6350), 150, 2000),
        ]);
        assert_eq!(sample.crossing_strip(6500, 9900).count(), 2);
    }

    #[test]
    fn qinghe_lantern_overhang_allows_walking_and_limits_ascent() {
        let s = town();
        let lamp = PITCHES
            .iter()
            .find(|p| p.piece == Furnishing::GateLamp && p.feet.centre.0 > -2_000)
            .unwrap();
        let p = (lamp.feet.centre.0 + 830, lamp.feet.centre.1);
        assert!(s.market_clear(p, p, 400, 0));
        assert_eq!(s.market_headroom(p, p, 400, 0, 360), 230);
        assert!(s.market_clear(p, p, 400, 230));
        assert!(!s.market_clear(p, p, 400, 231));
        assert_eq!(s.market_landing(p, 400, 3720, 3650), Some(LAMP_CAP));
        assert!(s.market_clear(p, p, 400, LAMP_CAP));
    }

    #[test]
    fn qinghe_survey_leaves_each_stand_room_for_its_own_base() {
        let s = town();
        let mut bad = 0;
        for (i, a) in s.market.bodies.iter().enumerate() {
            for b in &s.market.bodies[..i] {
                if a.bottom >= b.top || b.bottom >= a.top {
                    continue;
                }
                let (x, z) = difference(a.feet.centre, b.feet.centre);
                let (w, d) = (a.feet.half.0 + b.feet.half.0, a.feet.half.1 + b.feet.half.1);
                let n = ((x.abs() - w).max(0), (z.abs() - d).max(0));
                if (x.abs() < w && z.abs() < d) || dot(n, n) < i64::from(a.round + b.round).pow(2) {
                    eprintln!("occupied twice {:?} {:?}", a.feet.centre, b.feet.centre);
                    bad += 1;
                }
            }
        }
        assert_eq!(bad, 0);
    }

    #[test]
    fn qinghe_every_street_body_blocks_a_chord_but_accepts_tangency() {
        let s = town();
        assert!(s.market.bodies.len() > 75);
        for b in &s.market.bodies {
            let (x, z) = b.feet.centre;
            let margin = b.feet.half.1 + b.round + 400;
            let start = (x, z - margin - 1000);
            let end = (x, z + margin + 1000);
            assert!(b.blocks(start, end, 400), "{b:?}");
            assert!(b.blocks(end, start, 400), "{b:?}");
            assert!(!b.blocks((x - 2500, z - margin), (x + 2500, z - margin), 400));
            assert!(b.blocks((x - 2500, z - margin + 1), (x + 2500, z - margin + 1), 400));
            assert!(!b.overlaps(b.outside((x, z), 400), 400));
            if b.bottom == 0 && s.market_clear(start, start, 400, 0) {
                let clipped = s.market_step(start, end, 400, 0);
                assert_ne!(clipped, end, "{b:?}");
                assert!(s.market_clear(start, clipped, 400, 0), "{b:?}");
            }
        }
    }

    #[test]
    fn qinghe_long_street_bridge_customer_and_staff_paths_stay_connected() {
        let s = town();
        for z in [STREET_Z, 7340, 8240, 9060] {
            assert!(s.market_clear((-14700, z), (24300, z), 400, 0), "lane {z}");
        }
        for x in [-5150, -4400, -3650] {
            assert!(s.market_clear((x, 6450), (x, 12100), 400, 0), "bridge {x}");
        }
        for x in [
            super::super::cross_street(-1),
            super::super::cross_street(1),
        ] {
            // Past the awnings the waypoints continue between building
            // walls. Neither system may push a walker off this line.

            for radius in [360, 400, 500] {
                assert!(
                    s.market_clear((x, 9060), (x, 400), radius, 0),
                    "cross street {x} radius {radius}"
                );
                for z in (-13_510..=9_060).step_by(35) {
                    let mut p = (x, z);
                    s.resolve_circle_collision(&mut p.0, &mut p.1, radius, false);
                    assert_eq!(p, (x, z), "cross street {x} at {z} radius {radius}");
                }
            }
        }
        assert!(s.market_clear((CUSTOMER.0, 9060), CUSTOMER, 400, 0));
        assert!(s.market_clear(WORK, (EXIT_X, WORK_Z), 360, 0));
        assert!(s.market_clear((EXIT_X, WORK_Z), (EXIT_X, STREET_Z), 360, 0));
        let to = (CUSTOMER.0, 3000);
        let z = TABLE.centre.1 + TABLE.half.1 + 400;
        assert_eq!(s.market_step(CUSTOMER, to, 400, 0), (CUSTOMER.0, z));
        assert_eq!(
            s.market_step(CUSTOMER, (CUSTOMER.0 + 234, 5200), 400, 0),
            (CUSTOMER.0 + 234, z)
        );
        assert!(s.market_clear(CUSTOMER, to, 400, 3450));
    }

    #[test]
    fn qinghe_a_sprint_cannot_skip_the_screen_pottery_or_thin_posts() {
        let s = town();
        for name in [Furnishing::KilnRack, Furnishing::Judges] {
            let p = PITCHES.iter().find(|p| p.piece == name).unwrap();
            let (x, z) = p.feet.centre;
            let edge = z - p.feet.half.1 - 400;
            for feet in [0, 60, 1100, p.height - 1] {
                assert_eq!(s.market_step((x, 8780), (x, 11630), 400, feet), (x, edge));
            }
            assert!(s.market_clear((x, 8780), (x, 11590), 400, p.height));
        }
        let x = BREAKFAST_FLAG.0;
        let z = BREAKFAST_FLAG.1 - FLAG_OFFSET;
        let from = (x, 7080);
        let to = (x, 4310);
        assert_eq!(s.market_step(from, to, 400, 0), (x, z + 442));
    }

    #[test]
    fn qinghe_well_blocks_the_plinth_before_the_winch() {
        let s = town();
        let p = s
            .props
            .iter()
            .find(|p| p.kind == PropKind::StoneWell && on_market(p.x_mm, p.z_mm))
            .unwrap();
        let x = p.x_mm;
        let z = p.z_mm;
        // The high roof overhangs the post. The low plinth spans
        // 1.96 m before scaling, much wider than the stone rim.
        let limit = x + (980 * 114 + 99) / 100 + 400;
        let stopped = s.market_step((x + 1700, z), (x, z), 400, 0);
        assert_eq!(stopped, (limit, z));
        assert!(!s.market_clear((x, z), (x, z), 400, 3433));
        assert!(s.market_clear((x, z), (x, z), 400, 3434));
    }

    #[test]
    fn indexed_market_steps_keep_the_first_solid_and_long_chords_use_the_full_street() {
        let mut scene = town();
        let mut indexed = 0;
        let mut hits = 0;
        for damaged in [false, true] {
            if damaged {
                for prop in scene.props.iter_mut().step_by(3) {
                    prop.is_destroyed = true;
                }
            }
            for i in 0..8192 {
                let x = WEST + (i * 2389) % (EAST - WEST + 1);
                let z = 400 + (i * 829) % 12401;
                let a = (x, z);
                let dx = [0, 26, -89, 300, -600, 601, 1900, -21000][i as usize % 8];
                let b = (x + dx, z + ((i * 37) % 384) - 192);
                let r = [0, 360, 400, 500, 1100][i as usize % 5];
                let feet = [0, 840, 1800, 2800][i as usize / 5 % 4];
                let direct = scene.market.bodies.iter().find(|o| {
                    feet < o.top
                        && feet + 1840 > o.bottom
                        && o.blocks(a, b, r)
                        && !o.prop.is_some_and(|j| scene.props[j].is_destroyed)
                });
                let hit = scene.market_hit(a, b, r, feet);
                assert_eq!(
                    hit.map(std::ptr::from_ref),
                    direct.map(std::ptr::from_ref),
                    "{a:?} {b:?} {r}"
                );
                if scene.market.short_step(a, b, r).is_some() {
                    indexed += 1;
                    hits += usize::from(hit.is_some());
                }
            }
        }
        assert!(indexed > 7000 && hits > 100);
        assert!(
            scene
                .market
                .short_step((0, 7000), (14000, 7100), 400)
                .is_none()
        );
        assert!(
            scene
                .market
                .short_step((0, 7000), (0, 7000), 1200)
                .is_none()
        );
    }

    #[test]
    fn qinghe_a_broken_jar_releases_only_its_own_space() {
        let mut s = town();
        let centre = (2405, 5390);
        let jar = s
            .props
            .iter_mut()
            .find(|p| (p.x_mm, p.z_mm) == centre)
            .unwrap();
        assert_eq!(jar.kind, PropKind::WineJar);
        let i = usize::from(jar.id);
        let from = (centre.0, 7100);
        assert_eq!(s.market_step(from, centre, 400, 0), (centre.0, 6090));
        s.props[i].is_destroyed = true;
        assert_eq!(s.market_step(from, centre, 400, 0), centre);
        assert!(!s.market_clear(from, (3210, 5390), 400, 0));
    }
}
