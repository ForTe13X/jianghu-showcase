//! Integer blade sweep against the local scene. A wall has three
//! dimensions. A post is its finite vertical axis with a radius.
//! Both share one test and the time grid used for blade contacts.

use super::*;

const Q: i64 = sweep::CLOCK as i64;
type Wide = [i64; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Impact {
    when: i32,
    point: Point,
    normal: Point,
}

#[derive(Clone, Copy)]
struct Bounds {
    lo: Point,
    hi: Point,
}

#[derive(Clone, Copy)]
struct Path {
    source: Edge,
    target: Edge,
    envelope: Bounds,
    radius: i32,
}

#[derive(Debug)]
struct Nearest {
    touches: bool,
    along: Wide,
    gap: Wide,
}

impl Bounds {
    fn overlaps(self, other: Self, pad: i32) -> bool {
        (0..3).all(|k| {
            self.hi[k].saturating_add(pad) >= other.lo[k]
                && other.hi[k].saturating_add(pad) >= self.lo[k]
        })
    }
}

// Minimize squared distance from hilt + t * blade to an axis-aligned
// box. Reflect the axes so the edge moves toward larger coordinates.
// The derivative is continuous, nondecreasing and linear between face
// crossings. Its sign at each crossing selects the active coordinates.
fn nearest(hilt: Wide, tip: Wide, lo: Wide, hi: Wide, r: i64) -> Nearest {
    let sign: Wide = std::array::from_fn(|k| if tip[k] < hilt[k] { -1 } else { 1 });
    let d: Wide = std::array::from_fn(|k| sign[k] * (tip[k] - hilt[k]));
    let a: Wide = std::array::from_fn(|k| {
        if sign[k] == 1 {
            lo[k] - hilt[k]
        } else {
            hilt[k] - hi[k]
        }
    });
    let b: Wide = std::array::from_fn(|k| {
        if sign[k] == 1 {
            hi[k] - hilt[k]
        } else {
            hilt[k] - lo[k]
        }
    });
    let residual = |k: usize, p: i128, q: i128| {
        let x = p * i128::from(d[k]);
        x - x.clamp(q * i128::from(a[k]), q * i128::from(b[k]))
    };
    let gradient = |p: i128, q: i128| {
        (0..3)
            .map(|k| i128::from(d[k]) * residual(k, p, q))
            .sum::<i128>()
    };
    let point = |p: i128, q: i128, touches: bool| Nearest {
        touches,
        along: std::array::from_fn(|i| sign[i] * ((p * i128::from(d[i])) / q) as i64),
        gap: std::array::from_fn(|i| sign[i] * (residual(i, p, q) / q) as i64),
    };
    // Test endpoint minima directly.
    let at = |p: i64| {
        let (n, m) = (i128::from(p), 1);
        let sq = (0..3).map(|i| residual(i, n, m).pow(2)).sum::<i128>();
        point(n, m, sq <= (i128::from(r) * m).pow(2))
    };
    if gradient(0, 1) >= 0 {
        return at(0);
    }
    if gradient(1, 1) < 0 {
        return at(1);
    }
    let (mut aa, mut ab, mut bb) = (0i128, 0i128, 0i128);
    for k in 0..3 {
        let v = d[k];
        let side = |limit: i64| {
            if limit <= 0 {
                -1
            } else if limit >= v {
                1
            } else {
                gradient(i128::from(limit), i128::from(v)).signum()
            }
        };
        let bound = if v == 0 {
            0.clamp(a[k], b[k])
        } else {
            let lower = side(a[k]);
            let upper = side(b[k]);
            // At a crossing with zero slope use the interval on its
            // left. A whole span may graze a face at once. Keep the
            // first such station from the hilt.
            if lower >= 0 {
                a[k]
            } else if upper < 0 {
                b[k]
            } else {
                continue;
            }
        };
        aa += i128::from(v) * i128::from(v);
        ab += i128::from(v) * i128::from(bound);
        bb += i128::from(bound) * i128::from(bound);
    }
    // At the interior minimum t = ab / aa. Avoid squaring a
    // coordinate whose denominator is already a squared length.
    debug_assert!(ab > 0 && ab <= aa);
    point(ab, aa, (bb - i128::from(r).pow(2)) * aa <= ab * ab)
}

impl Path {
    fn new(source: Edge, target: Edge, radius: i32) -> Self {
        let edges = [source.0, source.1, target.0, target.1];
        let envelope = Bounds {
            lo: std::array::from_fn(|i| edges.map(|p| p[i]).into_iter().min().unwrap()),
            hi: std::array::from_fn(|i| edges.map(|p| p[i]).into_iter().max().unwrap()),
        };
        Self {
            source,
            target,
            envelope,
            radius,
        }
    }

    fn at(&self, t: i32) -> (Wide, Wide) {
        let time = i64::from(t);
        let lerp = |x: Point, y: Point| {
            std::array::from_fn(|i| i64::from(x[i]) * (Q - time) + i64::from(y[i]) * time)
        };
        (
            lerp(self.source.0, self.target.0),
            lerp(self.source.1, self.target.1),
        )
    }

    fn impact(&self, b: Bounds, extra: i32) -> Option<Impact> {
        let radius = self.radius.saturating_add(extra);
        if !self.envelope.overlaps(b, radius) {
            return None;
        }
        let low = b.lo.map(|v| i64::from(v) * Q);
        let high = b.hi.map(|v| i64::from(v) * Q);
        let mut when = 0;
        loop {
            let (hilt, tip) = self.at(when);
            let sample = nearest(hilt, tip, low, high, i64::from(radius) * Q);
            let n = sample.gap;
            if sample.touches {
                // Round the reported contact into the padded surface.
                // For a point already inside, use the nearest face.
                let mut point: Point = std::array::from_fn(|i| {
                    (hilt[i] + sample.along[i] + Q / 2).div_euclid(Q) as i32
                });
                let surface: Point = std::array::from_fn(|i| point[i].clamp(b.lo[i], b.hi[i]));
                // A rounded corner may put the integer witness outside
                // the radius. Only then truncate the offset towards it.
                let gap = (0..3)
                    .map(|i| (i128::from(point[i]) - i128::from(surface[i])).pow(2))
                    .sum::<i128>();
                if gap > i128::from(radius).pow(2) {
                    point = std::array::from_fn(|i| surface[i] + (n[i] / Q) as i32);
                }
                let normal = if n == [0; 3] {
                    b.outward(surface)
                } else {
                    unit(n.map(|x| x * i64::from(Q16_ONE)))
                };
                return Some(Impact {
                    when,
                    point,
                    normal,
                });
            }
            if when == sweep::CLOCK || self.source == self.target {
                return None;
            }
            if n == [0; 3] {
                when += 1;
                continue;
            }
            let normal = unit(n.map(|x| x * i64::from(Q16_ONE)));
            // The corner farthest along the normal supports the whole
            // box, even when the next closest feature is a different face.
            let project = |p: Point| {
                (0..3)
                    .map(|i| {
                        let corner = if normal[i] < 0 { b.lo[i] } else { b.hi[i] };
                        (i64::from(p[i]) - i64::from(corner)) * i64::from(normal[i])
                    })
                    .sum::<i64>()
            };
            let ends = |(p, q): Edge| [project(p), project(q)];
            when = sweep::advance(ends(self.source), ends(self.target), normal, radius, when)?;
        }
    }
}

impl Bounds {
    fn outward(self, p: Point) -> Point {
        let mut distance = i64::MAX;
        let mut result = [0; 3];
        for k in 0..3 {
            for (bound, direction) in [(self.lo[k], -Q16_ONE), (self.hi[k], Q16_ONE)] {
                let d = (i64::from(p[k]) - i64::from(bound)).abs();
                if d < distance {
                    distance = d;
                    result = [0; 3];
                    result[k] = direction;
                }
            }
        }
        result
    }
}

/// Live architecture is selected by the fighter's floor. Compare all
/// candidates on one clock, with geometry breaking ties in a stable
/// order. Collecting a fixed number of nearby columns can omit the one
/// that actually touches the blade.
pub(in crate::sim::combat_physics) fn strike(
    world: &SimWorld,
    prior: Edge,
    hero: &DuelistCombatSnapshot,
) -> Option<(Point, Point)> {
    let floor = world.player.floor_level;
    let profile = WeaponPhysicsProfile::for_weapon(hero.weapon);
    let path = Path::new(
        prior,
        (hero.blade_hilt_mm, hero.blade_tip_mm),
        profile.blade_radius_mm,
    );
    let mut first = None;
    let mut offer = |lo: Point, hi: Point, r: i32| {
        if let Some(hit) = path.impact(Bounds { lo, hi }, r)
            && first.is_none_or(|old| hit < old)
        {
            first = Some(hit);
        }
    };
    for wall in &world.scene.walls {
        if wall.floor_level == floor && !wall.is_stone_parapet && wall.height_mm > 0 {
            offer(
                [wall.min_x, wall.base_y_mm, wall.min_z],
                [
                    wall.max_x,
                    wall.base_y_mm.saturating_add(wall.height_mm),
                    wall.max_z,
                ],
                0,
            );
        }
    }
    if floor == 0
        && world.player.is_indoors
        && world.active_region == WorldRegionId::QingheTown
        && let Some(inn) = world.scene.buildings.iter().find(|b| b.id == 0)
    {
        // These fixtures only define occupied footprints. Keep them
        // solid through the first storey until they have authored tops.
        for item in crate::sim::QINGHE_TAVERN_1F_SOLID_FIXTURES {
            offer(
                [item.min_x_mm, 0, item.min_z_mm],
                [item.max_x_mm, inn.wall_height_mm, item.max_z_mm],
                0,
            );
        }
    }
    for post in &world.scene.columns {
        if post.floor_level == floor && post.radius_mm > 0 && post.height_mm > 0 {
            offer(
                [post.x_mm, post.base_y_mm, post.z_mm],
                [
                    post.x_mm,
                    post.base_y_mm.saturating_add(post.height_mm),
                    post.z_mm,
                ],
                post.radius_mm,
            );
        }
    }
    if world.player.is_indoors
        && matches!(
            hero.weapon,
            WeaponClass::Dadao | WeaponClass::Qiang | WeaponClass::Tiegon
        )
    {
        for p in &world.scene.props {
            if p.floor_level == floor
                && !p.is_destroyed
                && matches!(
                    p.kind,
                    PropKind::BronzeBrazier
                        | PropKind::StoneGuardianLion
                        | PropKind::StoneLantern
                        | PropKind::BronzeBellStand
                        | PropKind::ForgeAnvil
                )
            {
                // Preserve the heavy weapon envelope for standing stone and bronze.
                offer(
                    [p.x_mm, p.y_mm, p.z_mm],
                    [p.x_mm, p.y_mm.saturating_add(1900), p.z_mm],
                    p.kind.radius_mm().max(260),
                );
            }
        }
    }
    first.map(|v| (v.point, v.normal))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn block(lo: Point, hi: Point) -> Bounds {
        Bounds { lo, hi }
    }
    #[test]
    fn thin_wall_between_quarter_steps_stops_the_whole_edge() {
        let path = Path::new(
            ([0, 1200, 0], [0, 1200, 1200]),
            ([768, 1200, 0], [768, 1200, 1200]),
            12,
        );
        // The first contact is 1/8 of the step, within the first
        // quarter of the blade. All five quarter times are clear.
        let box1 = block([108, 1100, 157], [110, 1300, 163]);
        let hit = path.impact(box1, 0).unwrap();
        assert_eq!(hit.when, 512);
        assert_eq!(hit.point[0], 96);
        assert!((157..=163).contains(&hit.point[2]));
        assert_eq!(hit.normal, [-Q16_ONE, 0, 0]);
        let back = Path::new(path.target, path.source, 12)
            .impact(box1, 0)
            .unwrap();
        assert_eq!(back.when, 3446);
        assert_eq!(back.normal, [Q16_ONE, 0, 0]);
    }
    #[test]
    fn no_square_corners_and_no_unbounded_cylinders() {
        let box1 = block([0, 0, 0], [500, 600, 400]);
        let post = block([0, 2600, 0], [0, 5200, 0]);
        let at = |p: Point| Path::new((p, p), (p, p), 5);
        assert!(at([-4, 75, -4]).impact(box1, 0).is_none());
        let hit = at([-3, 75, -4]).impact(box1, 0).unwrap();
        assert_eq!(hit.when, 0);
        assert_eq!(hit.normal, [-39321, 0, -52428]);
        assert_eq!(hit.point, [-3, 75, -4]);
        assert!(at([0, 1600, 0]).impact(post, 175).is_none());
        assert!(at([0, 5381, 0]).impact(post, 175).is_none());
        assert_eq!(
            at([0, 2420, 0]).impact(post, 175).unwrap().normal,
            [0, -Q16_ONE, 0]
        );
        assert!(at([0, 5380, 0]).impact(post, 175).is_some());
        let fixed = at([130, 575, 100]).impact(box1, 0).unwrap();
        assert_eq!(fixed.normal, [0, Q16_ONE, 0]);
    }
    #[test]
    fn rotating_point_contact_and_far_origins_keep_the_same_clock() {
        for offset in [0, 2_000_000_000, -2_000_000_000] {
            let at = |x, z| [offset + x, 1250, offset + z];
            let edge = Path::new((at(0, 0), at(0, 1024)), (at(0, 0), at(1024, 0)), 0);
            let mark = at(124, 388);
            let hit = edge.impact(block(mark, mark), 0).unwrap();
            assert_eq!((hit.when, hit.point), (992, mark));
            let end = at(1024, 0);
            assert_eq!(edge.impact(block(end, end), 0).unwrap().when, sweep::CLOCK);
            assert!(edge.impact(block(at(881, 201), at(900, 256)), 0).is_none());
        }
    }
    #[test]
    fn sliding_along_a_wall_cannot_hide_a_graze_at_the_far_end() {
        let q = ([0, 1000, 0], [0, 1200, 0]);
        let y = ([0, 1900, 1024], [0, 2100, 1024]);
        let box1 = block([20, 1675, 760], [40, 1900, 1050]);
        let got = Path::new(q, y, 20).impact(box1, 0).unwrap();
        assert_eq!(got.when, 3040);
        assert_eq!(got.point, [0, 1675, 760]);
        assert_eq!(got.normal, [-Q16_ONE, 0, 0]);
    }
}

#[cfg(test)]
mod scene_tests {
    use super::*;
    fn room() -> SimWorld {
        let mut world = SimWorld::new(42, 128, 32, &jianghu_core::ContentRegistry::default());
        world.scene.props.clear();
        world.player.floor_level = 0;
        world.player.is_indoors = false;
        world
    }
    const PREV: Edge = ([0, 1100, 0], [0, 1100, 990]);
    fn sword() -> DuelistCombatSnapshot {
        DuelistCombatSnapshot {
            active: true,
            agent_idx: -1,
            weapon: WeaponClass::Jian,
            blade_hilt_mm: [1000, 1100, 0],
            blade_tip_mm: [1000, 1100, 990],
            ..Default::default()
        }
    }
    #[test]
    fn the_seventeenth_column_hits_before_a_later_wall_in_either_order() {
        let mut w = room();
        let mut post = w.scene.columns[0].clone();
        post.floor_level = 0;
        post.base_y_mm = 0;
        post.height_mm = 2600;
        post.radius_mm = 60;
        post.x_mm = 350;
        post.z_mm = 1400;
        w.scene.columns = vec![post.clone(); 16];
        post.z_mm = 300;
        w.scene.columns.push(post);
        let mut wall = w.scene.walls[0].clone();
        wall.floor_level = 0;
        wall.is_stone_parapet = false;
        wall.height_mm = 2000;
        wall.base_y_mm = 0;
        wall.min_x = 640;
        wall.max_x = 755;
        wall.min_z = 0;
        wall.max_z = 1500;
        w.scene.walls = vec![wall];
        let radius = WeaponPhysicsProfile::for_weapon(WeaponClass::Jian).blade_radius_mm;
        let check = |w: &SimWorld, center: i32| {
            let (p, n) = strike(w, PREV, &sword()).unwrap();
            assert_eq!(p[0], center - radius);
            assert_eq!(n, [-Q16_ONE, 0, 0]);
        };
        check(&w, 290);
        w.scene.columns.reverse();
        check(&w, 290);
        w.scene.columns[0].base_y_mm = 1900;
        check(&w, 640);
        w.scene.walls[0].height_mm = 790;
        assert!(strike(&w, PREV, &sword()).is_none());
        w.scene.walls[0].height_mm = 1800;
        w.scene.walls[0].floor_level = 1;
        assert!(strike(&w, PREV, &sword()).is_none());
        w.player.floor_level = 1;
        check(&w, 640);
        w.scene.walls[0].is_stone_parapet = true;
        assert!(strike(&w, PREV, &sword()).is_none());
    }

    #[test]
    fn heavy_fixture_rules_require_an_intact_piece_and_a_wide_indoor_blade() {
        let mut w = SimWorld::new(42, 128, 32, &jianghu_core::ContentRegistry::default());
        w.player.floor_level = 0;
        w.scene.walls.clear();
        w.scene.columns.clear();
        w.scene.props.truncate(1);
        let prop = &mut w.scene.props[0];
        prop.kind = PropKind::ForgeAnvil;
        prop.x_mm = 700;
        prop.y_mm = 0;
        prop.z_mm = 505;
        prop.is_destroyed = false;
        prop.floor_level = 0;
        let mut blade = sword();
        w.player.is_indoors = true;
        assert!(strike(&w, PREV, &blade).is_none());
        blade.weapon = WeaponClass::Dadao;
        assert!(strike(&w, PREV, &blade).is_some());
        w.player.is_indoors = false;
        assert!(strike(&w, PREV, &blade).is_none());
        w.player.is_indoors = true;
        w.scene.props[0].is_destroyed = true;
        assert!(strike(&w, PREV, &blade).is_none());
    }
}
