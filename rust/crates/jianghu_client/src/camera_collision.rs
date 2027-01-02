//! Presentation-only camera clearance. Spring arms test a five-ray bundle
//! against nearby shapes. A recorded hero shot can query the same shapes
//! along its actual, unpadded line of sight without moving the camera.
use crate::{HORIZON_CHASE_EAVE_MARGIN_M, actors::m, world_render::hongqiao};
use bevy::prelude::*;

#[derive(Clone, Copy)]
enum Shape {
    Box(Vec3, Vec3),
    Sphere(Vec3, f32),
    Column(Vec2, f32, f32, f32),
}

impl Shape {
    fn contains(self, point: Vec3) -> bool {
        match self {
            Self::Box(lo, hi) => point.cmpge(lo).all() && point.cmple(hi).all(),
            Self::Sphere(center, r) => point.distance_squared(center) <= r * r,
            Self::Column(center, bottom, top, r) => {
                (bottom..=top).contains(&point.y) && point.xz().distance_squared(center) <= r * r
            }
        }
    }

    #[inline]
    fn entry(self, origin: Vec3, dir: Vec3, length: f32) -> Option<f32> {
        match self {
            Self::Box(lo, hi) => ray_aabb_enter_t(origin, dir, lo, hi, length),
            Self::Sphere(center, radius) => ray_sphere_enter_t(origin, dir, center, radius, length),
            Self::Column(center, bottom, top, radius) => {
                ray_vertical_cylinder_enter_t(origin, dir, center, bottom, top, radius, length)
            }
        }
    }
}

fn bridge_obstacles(
    scene: &jianghu_world::SettlementScene,
) -> impl Iterator<Item = (Shape, f32, &'static str)> + '_ {
    let arches = hongqiao::canopies().map(|(lo, hi)| (Shape::Box(lo, hi), 0.25, "HONGQIAO_ARCH"));
    let lamps = hongqiao::spans(scene).flat_map(|span| {
        let y = span.origin.y;
        span.lamps().map(|p| {
            (
                Shape::Column(p.xz(), y, y + hongqiao::POST_TOP, hongqiao::POST_RADIUS),
                0.30,
                "HONGQIAO_LAMP",
            )
        })
    });
    let feet = hongqiao::arch_feet().map(|(lo, hi)| (Shape::Box(lo, hi), 0.20, "HONGQIAO_FOOT"));
    arches.chain(lamps).chain(feet)
}

/// Testing the subject ray only detects physical obstructions represented
/// here. The capture pipeline still checks the projection and actual images.
pub(crate) fn bridge_blocker(
    scene: &jianghu_world::SettlementScene,
    eye: Vec3,
    subject: Vec3,
) -> Option<&'static str> {
    let ray = eye - subject;
    let dir = ray.normalize_or_zero();
    let length = ray.length();
    bridge_obstacles(scene).find_map(|(shape, _, code)| {
        (shape.contains(subject)
            || shape.contains(eye)
            || shape.entry(subject, dir, length).is_some())
        .then_some(code)
    })
}

/// The minimum chase arm can leave the lens inside the bridge. At both
/// entrances the posts, feet and roof overlap. An exit from just one solid
/// can still be inside another, or leave that solid between actor and lens.
/// Prefer a clear view, then the smallest shift. No frame history or repeated pushes.
fn clear_bridge_eye(scene: &jianghu_world::SettlementScene, focus: Vec3, eye: Vec3) -> Vec3 {
    const SKIN: f32 = 0.12;
    let occupied = |p| bridge_obstacles(scene).any(|(s, _, _)| s.contains(p));
    if !occupied(eye) {
        return eye;
    }
    let mut best = (true, f32::INFINITY);
    let mut safe = eye;
    // A high target can leave less than the normal 45 cm of headroom.
    // Keep the lens under the lintel instead of forcing it back into the roof.
    let ceiling = hongqiao::LINTEL_BOTTOM - SKIN;
    let lower_limit = eye.y.min(focus.y + 0.45).min(ceiling);
    let mut consider = |mut p: Vec3| {
        p.y = p.y.max(lower_limit);
        if p.distance_squared(focus) <= crate::ARCHVIZ_PERSP_NEAR_M.powi(2) || occupied(p) {
            return;
        }
        let rank = (
            bridge_blocker(scene, p, focus).is_some(),
            eye.distance_squared(p),
        );
        if rank < best {
            best = rank;
            safe = p;
        }
    };
    // At a junction the first surface facing the subject can require
    // movement on several axes. Retain the viewing angle in that case.
    let arm = eye - focus;
    let direction = arm.normalize_or_zero();
    let distance = arm.length();
    if focus.y < hongqiao::LINTEL_BOTTOM {
        // A near-vertical arm can hit the roof within the near plane.
        // Try the normal minimum arm along the lane before changing sides.
        let xz = focus.xz() + arm.xz().normalize_or(Vec2::Y) * crate::HORIZON_CHASE_MIN_ARM_M;
        consider(Vec3::new(xz.x, eye.y.min(ceiling), xz.y));
    }
    for (s, _, _) in bridge_obstacles(scene) {
        if let Some(hit) = s.entry(focus, direction, distance + SKIN)
            && hit > SKIN + crate::ARCHVIZ_PERSP_NEAR_M
        {
            consider(focus + direction * (hit - SKIN));
        }
        if !s.contains(eye) {
            continue;
        }
        let (lo, hi) = match s {
            Shape::Box(lo, hi) => (lo, hi),
            Shape::Column(c, bottom, top, r) => {
                consider(eye + column_escape(eye, focus, c, bottom, top, r));
                (
                    Vec3::new(c.x - r, bottom, c.y - r),
                    Vec3::new(c.x + r, top, c.y + r),
                )
            }
            Shape::Sphere(c, r) => (c - Vec3::splat(r), c + Vec3::splat(r)),
        };
        for axis in 0..3 {
            for plane in [lo[axis] - SKIN, hi[axis] + SKIN] {
                let mut p = eye;
                p[axis] = plane;
                consider(p);
            }
        }
    }
    safe
}

#[inline]
fn ray_aabb_enter_t(origin: Vec3, dir: Vec3, min_b: Vec3, max_b: Vec3, max_t: f32) -> Option<f32> {
    if origin.x >= min_b.x
        && origin.x <= max_b.x
        && origin.y >= min_b.y
        && origin.y <= max_b.y
        && origin.z >= min_b.z
        && origin.z <= max_b.z
    {
        return None;
    }
    let mut tmin = 0.0f32;
    let mut tmax = max_t;
    for (o, d, lo, hi) in [
        (origin.x, dir.x, min_b.x, max_b.x),
        (origin.y, dir.y, min_b.y, max_b.y),
        (origin.z, dir.z, min_b.z, max_b.z),
    ] {
        if d.abs() < 1e-6 {
            if o < lo || o > hi {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (lo - o) * inv;
            let mut t2 = (hi - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    (tmin > 0.0 && tmin < max_t).then_some(tmin)
}

#[inline]
fn ray_sphere_enter_t(
    origin: Vec3,
    dir: Vec3,
    center: Vec3,
    radius: f32,
    max_t: f32,
) -> Option<f32> {
    let oc = origin - center;
    let b = oc.dot(dir);
    let c = oc.length_squared() - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    let t0 = -b - s;
    let t1 = -b + s;
    if t0 > 0.0 && t0 < max_t {
        Some(t0)
    } else if t0 <= 0.0 && t1 > 0.0 {
        // Ray starts inside or eye lands inside canopy sphere — pull in to minimum arm
        Some(0.0)
    } else {
        None
    }
}

/// Wave-13 (`D1`): Ray-vs-capped-vertical-cylinder intersection (`min_y..=max_y`, radius `r` in XZ)
/// catching foreground bamboo culm stalks (`QINGHE_HERO_BAMBOO_GROVES` / `BambooClump`) and thick
/// roadside/courtyard tree trunks (`odyssey_03.png`, `odyssey_06.png`) at mounted Horizon Chase height.
#[inline]
fn ray_vertical_cylinder_enter_t(
    origin: Vec3,
    dir: Vec3,
    center_xz: Vec2,
    min_y: f32,
    max_y: f32,
    radius: f32,
    max_t: f32,
) -> Option<f32> {
    // Intersect the horizontal disk interval with the vertical slab.
    // Testing the curved wall alone misses a descending lens crossing a cap.
    let origin_xz = origin.xz() - center_xz;
    let mut enter = 0.0_f32;
    let mut leave = max_t;
    let a = dir.xz().length_squared();
    let c = origin_xz.length_squared() - radius * radius;
    if a > 1e-8 {
        let b = origin_xz.dot(dir.xz());
        let disc = b * b - a * c;
        if disc < 0. {
            return None;
        }
        let half = disc.sqrt();
        enter = enter.max((-b - half) / a);
        leave = leave.min((-b + half) / a);
    } else if c > 0. {
        return None;
    }
    if dir.y.abs() > 1e-6 {
        let t0 = (min_y - origin.y) / dir.y;
        let t1 = (max_y - origin.y) / dir.y;
        enter = enter.max(t0.min(t1));
        leave = leave.min(t0.max(t1));
    } else if !(min_y..=max_y).contains(&origin.y) {
        return None;
    }
    (enter <= leave && enter < max_t).then_some(enter)
}

/// Evaluates outdoor Horizon Chase spring-arm pull-in distance (`min_arm_m..=desired_len`) using a
/// 5-ray conical frustum whisker bundle (`center`, `±0.52 m` lat, `+0.38/-0.20 m` vert) against
/// `scene.buildings`, `scene.walls` (`h >= 1.5 m`), exterior `scene.macro_interiors`, `scene.stalls`,
/// street archways, `scene.trees`, `BambooClump` props, and Botaniq hero willows/bamboo (`V3`/`ODY-V11`).
///
/// Wave-11 (`P1.2`): Also computes a smooth lateral shoulder-slide offset (`-0.45..=+0.45 m`)
/// pushing away from a single-sided wall/bamboo/eave whisker hit toward the clearer side!
pub fn resolve_horizon_chase_spring_arm_and_slide(
    scene: &jianghu_world::SettlementScene,
    focus: Vec3,
    desired_eye: Vec3,
    min_arm_m: f32,
) -> (f32, f32) {
    let arm_vec = desired_eye - focus;
    let desired_len = arm_vec.length();
    if desired_len <= min_arm_m + 1e-4 {
        return (desired_len, 0.0);
    }
    let dir = arm_vec / desired_len;
    let right = dir.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(dir).normalize_or(Vec3::Y);

    // 5-ray frustum whisker bundle fanning from near-focus to camera plane (`ODY-V11`):
    // catches walls, eaves, willows & bamboo grazing the left/right/top/bottom 30% of the lens!
    let whisker_offsets = [
        Vec3::ZERO,
        right * 0.52,
        -right * 0.52,
        up * 0.38,
        -up * 0.20,
    ];
    let rays: [(Vec3, Vec3, f32); 5] = whisker_offsets.map(|off| {
        let orig = focus + off * 0.12;
        let end = desired_eye + off;
        let seg = end - orig;
        let len = seg.length().max(1e-4);
        (orig, seg / len, len)
    });

    let mut best_t = desired_len;
    let mut right_whisker_t = desired_len;
    let mut left_whisker_t = desired_len;
    let pad_xz = desired_len + 5.6;

    let mut sweep = |shape: Shape, clearance: f32| {
        for (ri, &(orig, rdir, rlen)) in rays.iter().enumerate() {
            let max_ray_t = rlen.min(desired_len + 0.85);
            if let Some(hit_t) = shape.entry(orig, rdir, max_ray_t) {
                let hit_pt = orig + rdir * hit_t;
                let proj_t = ((hit_pt - focus).dot(dir) - clearance).max(min_arm_m);
                best_t = best_t.min(proj_t);
                match ri {
                    1 => right_whisker_t = right_whisker_t.min(proj_t),
                    2 => left_whisker_t = left_whisker_t.min(proj_t),
                    _ => {}
                }
            }
        }
    };

    // 1. Core Hub building split AABBs (`Wave-12` Six Doors eave fix):
    //    (i) Solid Wall Core AABB (`±0.25 m`, `base_y..wall_top_y`) so an alley-hugging hero
    //        (e.g. `x = 20.49 m` beside `六扇门巡亭` `max_x = 19.50 m`) is NEVER inside the solid wall!
    //    (ii) Elevated Roof-Eave Canopy AABB (`±HORIZON_CHASE_EAVE_MARGIN_M`, `(wall_top_y - 0.55)..(ridge_top_y + 0.45)`)
    //        strictly ABOVE hero waist `focus.y`, so upward rays `focus -> eye` ALWAYS enter from
    //        outside and pull/slide cleanly away from overhanging Song soffit beams (`living_02`/`living_17`)!
    let eave = HORIZON_CHASE_EAVE_MARGIN_M;
    const WALL_CORE_PAD_M: f32 = 0.25;
    for b in &scene.buildings {
        let eave_min_x = m(b.min_x) - eave;
        let eave_max_x = m(b.max_x) + eave;
        let eave_min_z = m(b.min_z) - eave;
        let eave_max_z = m(b.max_z) + eave;
        if focus.x < eave_min_x - pad_xz
            || focus.x > eave_max_x + pad_xz
            || focus.z < eave_min_z - pad_xz
            || focus.z > eave_max_z + pad_xz
        {
            continue;
        }
        let base_y = m(scene.building_base_y_mm(b.id));
        let wall_top_y = base_y + m(b.wall_height_mm);
        let ridge_top_y = base_y + m(b.ridge_height_mm.max(b.wall_height_mm));
        // (i) Solid Wall Core AABB
        sweep(
            Shape::Box(
                Vec3::new(
                    m(b.min_x) - WALL_CORE_PAD_M,
                    base_y,
                    m(b.min_z) - WALL_CORE_PAD_M,
                ),
                Vec3::new(
                    m(b.max_x) + WALL_CORE_PAD_M,
                    wall_top_y,
                    m(b.max_z) + WALL_CORE_PAD_M,
                ),
            ),
            0.18,
        );
        // (ii) Elevated Roof-Eave Canopy AABB
        let eave_min_y = (wall_top_y - 0.55).max(base_y + 2.05);
        let eave_max_y = ridge_top_y + 0.45;
        sweep(
            Shape::Box(
                Vec3::new(eave_min_x, eave_min_y, eave_min_z),
                Vec3::new(eave_max_x, eave_max_y, eave_max_z),
            ),
            0.22,
        );
    }

    // 1b. Courtyard, garden, fortress & masonry walls (`height >= 1.2 m`, `ODY-V11` + `W25-3`)
    for w in &scene.walls {
        if w.height_mm < 1_200 {
            continue;
        }
        let min_x = m(w.min_x) - 0.30;
        let max_x = m(w.max_x) + 0.30;
        let min_z = m(w.min_z) - 0.30;
        let max_z = m(w.max_z) + 0.30;
        if focus.x < min_x - pad_xz
            || focus.x > max_x + pad_xz
            || focus.z < min_z - pad_xz
            || focus.z > max_z + pad_xz
        {
            continue;
        }
        let base_y = m(w.base_y_mm);
        let top_y = base_y + m(w.height_mm) + 0.25;
        sweep(
            Shape::Box(
                Vec3::new(min_x, base_y, min_z),
                Vec3::new(max_x, top_y, max_z),
            ),
            0.22,
        );
    }

    // 1c. Wave-25 (`W25-3`): Solid architectural columns (`scene.columns` — tavern & veranda red
    //     pillars, stall posts, pavilion colonnades) eliminating `V5` pillar camera clipping!
    for col in &scene.columns {
        if col.cutaway_front {
            continue;
        }
        let cx = m(col.x_mm);
        let cz = m(col.z_mm);
        if (cx - focus.x).abs() > pad_xz || (cz - focus.z).abs() > pad_xz {
            continue;
        }
        let base_y = m(col.base_y_mm);
        let top_y = base_y + m(col.height_mm).max(2.6);
        let rad = m(col.radius_mm).max(0.18) + 0.14;
        sweep(Shape::Column(Vec2::new(cx, cz), base_y, top_y, rad), 0.22);
    }

    // 2. Outer macro-city building exterior shells: split Wall Core + Elevated Roof-Eave Canopy
    for mi in &scene.macro_interiors {
        let eave_min_x = m(mi.footprint_min_x_mm) - eave;
        let eave_max_x = m(mi.footprint_max_x_mm) + eave;
        let eave_min_z = m(mi.footprint_min_z_mm) - eave;
        let eave_max_z = m(mi.footprint_max_z_mm) + eave;
        if focus.x < eave_min_x - pad_xz
            || focus.x > eave_max_x + pad_xz
            || focus.z < eave_min_z - pad_xz
            || focus.z > eave_max_z + pad_xz
        {
            continue;
        }
        let base_y = m(mi.base_elev_mm);
        sweep(
            Shape::Box(
                Vec3::new(
                    m(mi.footprint_min_x_mm) - WALL_CORE_PAD_M,
                    base_y,
                    m(mi.footprint_min_z_mm) - WALL_CORE_PAD_M,
                ),
                Vec3::new(
                    m(mi.footprint_max_x_mm) + WALL_CORE_PAD_M,
                    base_y + 3.40,
                    m(mi.footprint_max_z_mm) + WALL_CORE_PAD_M,
                ),
            ),
            0.18,
        );
        sweep(
            Shape::Box(
                Vec3::new(eave_min_x, base_y + 2.75, eave_min_z),
                Vec3::new(eave_max_x, base_y + 6.95, eave_max_z),
            ),
            0.22,
        );
    }

    // 2b. Market stalls (`scene.stalls`): Wave-25 (`W25-3`) sweeps BOTH lower counter/posts
    //     (`base_y..base_y + 1.85 m`) AND overhead canvas awning (`base_y + 1.75..3.85 m`).
    for st in &scene.stalls {
        let min_x = m(st.x_mm - st.half_w_mm) - 0.50;
        let max_x = m(st.x_mm + st.half_w_mm) + 0.50;
        let min_z = m(st.z_mm - st.half_d_mm) - 0.50;
        let max_z = m(st.z_mm + st.half_d_mm) + 0.50;
        if focus.x < min_x - pad_xz
            || focus.x > max_x + pad_xz
            || focus.z < min_z - pad_xz
            || focus.z > max_z + pad_xz
        {
            continue;
        }
        let base_y = m(scene.ground_height_mm(st.x_mm, st.z_mm));
        sweep(
            Shape::Box(
                Vec3::new(min_x + 0.20, base_y, min_z + 0.20),
                Vec3::new(max_x - 0.20, base_y + 1.85, max_z - 0.20),
            ),
            0.20,
        );
        sweep(
            Shape::Box(
                Vec3::new(min_x, base_y + 1.75, min_z),
                Vec3::new(max_x, base_y + 3.85, max_z),
            ),
            0.22,
        );
    }

    // 2c. Wave-25 (`W25-3`): Stepped watchtowers, canonical pagodas, rural farmhouses,
    //     wayside tea-sheds, macro civic annexes & vertical mountain cliff platforms!
    for (shape, clearance) in extended_architecture_obstacles(scene, focus, pad_xz) {
        sweep(shape, clearance);
    }

    for (shape, clearance, _) in bridge_obstacles(scene) {
        sweep(shape, clearance);
    }
    for (ax, az, half_w, half_d) in [
        (0.0f32, 162.8f32, 3.45f32, 1.35f32),
        (111.0f32, 95.8f32, 3.95f32, 1.55f32),
    ] {
        if (ax - focus.x).abs() > pad_xz + half_w || (az - focus.z).abs() > pad_xz + half_d {
            continue;
        }
        let base_y = m(scene.ground_height_mm((ax * 1000.0) as i32, (az * 1000.0) as i32));
        sweep(
            Shape::Box(
                Vec3::new(ax - half_w, base_y + 2.55, az - half_d),
                Vec3::new(ax + half_w, base_y + 7.20, az + half_d),
            ),
            0.25,
        );
    }

    // 3. Roadside & village tree canopy spheres + thick trunk cylinder (`ODY-V11` + Wave-13 `D1`)
    for tree in &scene.trees {
        let tx = m(tree.x_mm);
        let tz = m(tree.z_mm);
        if (tx - focus.x).abs() > pad_xz || (tz - focus.z).abs() > pad_xz {
            continue;
        }
        let sc = (tree.scale_bps as f32 * 0.0001).clamp(0.75, 1.55);
        let base_y = m(scene.ground_height_mm(tree.x_mm, tree.z_mm));
        sweep(
            Shape::Column(Vec2::new(tx, tz), base_y, base_y + 3.4 * sc, 0.78 * sc),
            0.25,
        );
        sweep(
            Shape::Sphere(Vec3::new(tx, base_y + 3.4 * sc, tz), 2.4 * sc),
            0.25,
        );
        sweep(
            Shape::Sphere(Vec3::new(tx, base_y + 2.05 * sc, tz), 2.20 * sc),
            0.25,
        );
        if tree.kind == jianghu_world::TreeKind::Willow {
            sweep(
                Shape::Sphere(Vec3::new(tx, base_y + 1.45 * sc, tz), 1.45 * sc),
                0.25,
            );
        }
    }

    // 3b. Dense `BambooClump` props (`scene.props`) full-height culm cylinder + crown (`ODY-V11` + `D1`)
    for prop in &scene.props {
        if prop.kind != jianghu_world::PropKind::BambooClump {
            continue;
        }
        let bx = m(prop.x_mm);
        let bz = m(prop.z_mm);
        if (bx - focus.x).abs() > pad_xz || (bz - focus.z).abs() > pad_xz {
            continue;
        }
        let base_y = m(scene.ground_height_mm(prop.x_mm, prop.z_mm));
        sweep(
            Shape::Column(Vec2::new(bx, bz), base_y, base_y + 5.2, 1.45),
            0.28,
        );
        sweep(Shape::Sphere(Vec3::new(bx, base_y + 1.6, bz), 1.35), 0.25);
        sweep(Shape::Sphere(Vec3::new(bx, base_y + 3.1, bz), 1.45), 0.25);
    }

    // 3c. Surviving Qinghe Botaniq hero weeping willows & bamboo groves (`ODY-V11` + Wave-13 `D1`)
    if focus.x.abs() <= 72.0 && focus.z.abs() <= 72.0 {
        for (bx, bz, sc, is_bamboo) in
            crate::botaniq_flora::qinghe_botaniq_camera_occluders(&scene.buildings)
        {
            if (bx - focus.x).abs() > pad_xz || (bz - focus.z).abs() > pad_xz {
                continue;
            }
            let base_y = m(scene.ground_height_mm((bx * 1000.0) as i32, (bz * 1000.0) as i32));
            if is_bamboo {
                sweep(
                    Shape::Column(Vec2::new(bx, bz), base_y, base_y + 6.5 * sc, 1.55 * sc),
                    0.30,
                );
                for (cy_off, rad) in [
                    (1.6 * sc, 1.75 * sc),
                    (3.2 * sc, 1.95 * sc),
                    (4.6 * sc, 1.95 * sc),
                ] {
                    sweep(Shape::Sphere(Vec3::new(bx, base_y + cy_off, bz), rad), 0.25);
                }
            } else {
                sweep(
                    Shape::Column(Vec2::new(bx, bz), base_y, base_y + 3.6 * sc, 1.05 * sc),
                    0.25,
                );
                for (cy_off, rad) in [
                    (1.35 * sc, 1.45 * sc),
                    (2.2 * sc, 2.05 * sc),
                    (3.4 * sc, 2.45 * sc),
                ] {
                    sweep(Shape::Sphere(Vec3::new(bx, base_y + cy_off, bz), rad), 0.25);
                }
            }
        }
    }

    // 3d. Wave-14 (`M122`, `odyssey_03`) + Wave-25 (`W25-3`): Solid roadside tea-kettle stoves,
    //     tea/stall tables, serving counters, parasols, carts, stone guardian lions, Boshan tripod
    //     braziers, palace lantern standards, wells, crates & Zhouqiao South Plaza stalls!
    for (center, bottom_y, top_y, radius) in roadside_market_prop_obstacles(scene, focus, pad_xz) {
        sweep(Shape::Column(center, bottom_y, top_y, radius), 0.25);
    }

    // 3e. Wave-25 (`W25-3`): Outer-region continent PCG trees/structures & Yangzhou grove trees
    //     preventing foreground tree trunks from blocking outer boss duels or overland rides!
    if focus.x.abs() > 260.0 || focus.z.abs() > 260.0 {
        for (shape, clearance) in outer_region_flora_and_structure_obstacles(scene, focus, pad_xz) {
            sweep(shape, clearance);
        }
    }

    // Smooth lateral shoulder slide (`-0.68..=+0.68 m`) away from asymmetric wall/bamboo/tree graze.
    let asym = left_whisker_t - right_whisker_t;
    let lateral_slide = if asym.abs() > 0.25 {
        let sign = if asym > 0.0 { -1.0 } else { 1.0 }; // right blocked -> slide left (-right)
        let mag = ((asym.abs() - 0.25) / desired_len.max(1.0)).clamp(0.0, 1.0) * 0.68;
        sign * mag
    } else {
        0.0
    };
    (best_t.clamp(min_arm_m, desired_len), lateral_slide)
}

/// Wave-14 (`M122`, `odyssey_03`): Qinghe Zhouqiao South Plaza roadside night-market stalls,
/// wok hearth, tasting table, guzheng stage, tea roaster, rouge atelier & canopy `(x, z, top_m, rad_m)`.
const ZHOUQIAO_SOUTH_PLAZA_PROPS: &[(f32, f32, f32, f32)] = &[
    (-9.2, 24.4, 2.35, 1.20), // glb_m44_wok_hearth beside TeaKettleStove (-8.6, 22.8)
    (-6.7, 25.0, 2.95, 1.65), // West glb_m39_night_market_stall
    (-1.7, 25.0, 2.95, 1.65), // East glb_m39_night_market_stall
    (-4.2, 24.4, 2.15, 1.35), // Zhouqiao outdoor tasting table + feast
    (-7.2, 26.6, 2.35, 1.30), // glb_m47_guzheng_stage
    (1.6, 24.4, 2.35, 1.15),  // glb_m48_tea_roaster
    (-0.2, 26.2, 2.65, 1.35), // glb_m47_rouge_atelier
    (0.5, 26.5, 3.10, 1.55),  // glb_market_parasol
];

/// Wave-25 (`W25-3`): Solid hero-landmark GLB props placed directly in `world_render.rs`
/// (Stone Guardian Lions across Bianjing/Windcliff/Suzhou/Emei/Quanzhou/Shaolin, Boshan Tripod
/// Braziers, Bianjing/Zhouqiao Palace Lantern Standards, Produce Handcarts, Dual-Wok Hearths &
/// Viceroy Vaults) `(x, base_y, z, height_m, radius_m)`.
const HERO_LANDMARK_PROP_OBSTACLES: &[(f32, f32, f32, f32, f32)] = &[
    // Bianjing Imperial Boulevard Fanlou Guardian Lions
    (105.8, 0.0, 104.2, 2.25, 0.95),
    (116.2, 0.0, 104.2, 2.25, 0.95),
    // Windcliff Iron Citadel forecourt Guardian Lions
    (-116.8, 0.0, -79.2, 2.25, 0.95),
    (-130.8, 0.0, -79.2, 2.25, 0.95),
    // Suzhou Zuixianlou Guardian Lions
    (-4.8, 0.0, 154.0, 2.25, 0.95),
    (4.8, 0.0, 154.0, 2.25, 0.95),
    // Emei Golden Summit Guardian Lions
    (196.2, 36.0, 125.0, 2.25, 0.95),
    (205.8, 36.0, 125.0, 2.25, 0.95),
    // Quanzhou Customs Hall Guardian Lions
    (48.2, 0.28, -159.4, 2.25, 0.95),
    (59.8, 0.28, -159.4, 2.25, 0.95),
    // Shaolin Mountain Gate & Tier-2 Summit Guardian Lions
    (-213.6, 0.04, -144.8, 2.25, 0.95),
    (-202.4, 0.04, -144.8, 2.25, 0.95),
    (-214.5, 26.02, -198.2, 2.25, 0.95),
    (-201.5, 26.02, -198.2, 2.25, 0.95),
    // Pierced Bronze Boshan Tripod Braziers
    (115.4, 0.0, 102.6, 2.05, 0.90),
    (-111.5, 7.4, 84.5, 2.05, 0.90),
    (-118.5, 7.4, 84.5, 2.05, 0.90),
    (-121.2, 0.0, -78.8, 2.05, 0.90),
    (-126.4, 0.0, -78.8, 2.05, 0.90),
    // Bianjing / Zhouqiao Carved Palace Lantern Standards
    (106.4, 0.0, 112.5, 3.20, 0.48),
    (115.6, 0.0, 112.5, 3.20, 0.48),
    (106.4, 0.0, 99.5, 3.20, 0.48),
    (115.6, 0.0, 99.5, 3.20, 0.48),
    (-0.2, 0.0, 22.8, 3.20, 0.48),
    (-8.2, 0.0, 22.8, 3.20, 0.48),
    // Outdoor Dual-Wok Hearth, Viceroy Vault & Song Produce Handcarts
    (116.4, 0.0, 108.8, 2.15, 1.15),
    (106.2, 0.0, 96.4, 2.35, 1.05),
    (107.0, 0.0, 107.6, 1.85, 1.05),
    (-2.0, 0.0, 21.8, 1.85, 1.05),
];

/// Wave-25 (`W25-3`): Indoor Qinghe Tavern 1F hero GLB props (`world_render.rs:2803, 2818`)
/// that must clear the indoor camera lens (`Dual-Wok Hearth` & `Viceroy Vault`).
const INDOOR_HERO_PROP_OBSTACLES: &[(f32, f32, f32, f32, f32)] =
    &[(-5.6, 0.0, -6.9, 2.15, 1.05), (1.0, 0.0, -7.4, 2.35, 1.00)];

/// Wave-25 (`W25-3`): Yangzhou Grand Canal grove trees (`wave2_render.rs:93-104`, centered at
/// `(2100.0, 650.0)`) so `Jiansheng` duel & overland cameras never embed in foreground trunks!
const YANGZHOU_GROVE_TREES: &[(f32, f32, f32)] = &[
    (2_100.0 - 12.2, 650.0 + 23.0, 1.56),
    (2_100.0 - 12.2, 650.0 + 0.5, 1.50),
    (2_100.0 - 12.2, 650.0 - 19.5, 1.54),
    (2_100.0 + 12.2, 650.0 + 24.0, 1.52),
    (2_100.0 + 12.2, 650.0 - 20.5, 1.58),
    (2_100.0 - 26.5, 650.0 + 15.0, 1.46),
    (2_100.0 - 26.5, 650.0 - 6.0, 1.44),
    (2_100.0 + 27.5, 650.0 + 18.0, 1.48),
    (2_100.0 + 27.5, 650.0 - 14.0, 1.52),
    (2_100.0 - 28.0, 650.0 - 24.0, 1.56),
];

/// Wave-25 (`W25-3`): Collects stepped `scene.watchtowers`, `CANONICAL_PAGODA_LANDMARKS`,
/// `scene.rural_farmhouses`, `scene.tea_sheds`, `scene.macro_civic_annexes`, and cliff-face
/// `scene.terrain_platforms` within `pad_xz` of `anchor`.
fn extended_architecture_obstacles(
    scene: &jianghu_world::SettlementScene,
    anchor: Vec3,
    pad_xz: f32,
) -> Vec<(Shape, f32)> {
    let mut out = Vec::new();
    const EAVE_PAD: f32 = 0.85;

    // Stepped watchtowers (`4` frustums + upper-tier Song eave overhangs)
    for wt in &scene.watchtowers {
        let wx = m(wt.x_mm);
        let wz = m(wt.z_mm);
        let max_hs = m(wt.half_span_mm) + EAVE_PAD;
        if (wx - anchor.x).abs() > pad_xz + max_hs || (wz - anchor.z).abs() > pad_xz + max_hs {
            continue;
        }
        let base_y = m(scene.ground_height_mm(wt.x_mm, wt.z_mm));
        for (tier_idx, (lo_mm, hi_mm, hs_mm)) in
            jianghu_world::watchtower_tier_frustums_mm(wt.half_span_mm)
                .into_iter()
                .enumerate()
        {
            let eave_ext = if tier_idx == 0 { 0.25 } else { EAVE_PAD };
            let hs = m(hs_mm) + eave_ext;
            out.push((
                Shape::Box(
                    Vec3::new(wx - hs, base_y + m(lo_mm), wz - hs),
                    Vec3::new(wx + hs, base_y + m(hi_mm) + 0.35, wz + hs),
                ),
                0.22,
            ));
        }
    }

    // All 6 canonical Song multi-tier pagodas (`Yellow Crane`, `Quanzhou`, `Shaolin`, `Iron Pagoda`)
    for pag in &jianghu_world::CANONICAL_PAGODA_LANDMARKS {
        let px = m(pag.center_x_mm);
        let pz = m(pag.center_z_mm);
        if (px - anchor.x).abs() > pad_xz + 13.0 || (pz - anchor.z).abs() > pad_xz + 13.0 {
            continue;
        }
        let base_y = m(pag.base_y_mm);
        let mut prev_h_m = 0.0_f32;
        for &(top_mm, hs_mm) in pag.tiers.iter().take(pag.tier_count as usize) {
            let top_m = m(top_mm);
            let hs = m(hs_mm) + EAVE_PAD;
            out.push((
                Shape::Box(
                    Vec3::new(px - hs, base_y + prev_h_m, pz - hs),
                    Vec3::new(px + hs, base_y + top_m + 0.35, pz + hs),
                ),
                0.24,
            ));
            prev_h_m = top_m;
        }
    }

    // Rural farmhouses (wall core + overhanging eaves)
    let farm_wall_h = m(jianghu_world::RURAL_FARMHOUSE_WALL_MM);
    for fh in &scene.rural_farmhouses {
        let fx = m(fh.x_mm);
        let fz = m(fh.z_mm);
        let hw = m(fh.width_mm) * 0.5;
        let hd = m(fh.depth_mm) * 0.5;
        if (fx - anchor.x).abs() > pad_xz + hw + EAVE_PAD
            || (fz - anchor.z).abs() > pad_xz + hd + EAVE_PAD
        {
            continue;
        }
        let base_y = m(scene.ground_height_mm(fh.x_mm, fh.z_mm));
        out.push((
            Shape::Box(
                Vec3::new(fx - hw - 0.22, base_y, fz - hd - 0.22),
                Vec3::new(fx + hw + 0.22, base_y + farm_wall_h, fz + hd + 0.22),
            ),
            0.18,
        ));
        out.push((
            Shape::Box(
                Vec3::new(
                    fx - hw - EAVE_PAD,
                    base_y + farm_wall_h - 0.45,
                    fz - hd - EAVE_PAD,
                ),
                Vec3::new(
                    fx + hw + EAVE_PAD,
                    base_y + farm_wall_h + 2.40,
                    fz + hd + EAVE_PAD,
                ),
            ),
            0.22,
        ));
    }

    // Wayside post-road tea-sheds (canopy + 4 corner posts)
    for ts in &scene.tea_sheds {
        let tx = m(ts.x_mm);
        let tz = m(ts.z_mm);
        let hw = m(ts.width_mm) * 0.5;
        let hd = m(ts.depth_mm) * 0.5;
        if (tx - anchor.x).abs() > pad_xz + hw + 0.8 || (tz - anchor.z).abs() > pad_xz + hd + 0.8 {
            continue;
        }
        let base_y = m(scene.ground_height_mm(ts.x_mm, ts.z_mm));
        out.push((
            Shape::Box(
                Vec3::new(tx - hw - 0.55, base_y + 2.15, tz - hd - 0.55),
                Vec3::new(tx + hw + 0.55, base_y + 4.10, tz + hd + 0.55),
            ),
            0.22,
        ));
        for sx in [-1.0_f32, 1.0] {
            for sz in [-1.0_f32, 1.0] {
                out.push((
                    Shape::Column(
                        Vec2::new(tx + sx * (hw - 0.2), tz + sz * (hd - 0.2)),
                        base_y,
                        base_y + 2.8,
                        0.24,
                    ),
                    0.18,
                ));
            }
        }
    }

    // Outer-city macro civic annexes (overhead eave roof + outer wall shell when focus is outside)
    for ax in &scene.macro_civic_annexes {
        let cx = m(ax.center_x_mm);
        let cz = m(ax.center_z_mm);
        let hw = m(ax.half_w_mm);
        let hd = m(ax.half_d_mm);
        if (cx - anchor.x).abs() > pad_xz + hw + EAVE_PAD
            || (cz - anchor.z).abs() > pad_xz + hd + EAVE_PAD
        {
            continue;
        }
        let base_y = m(ax.base_elev_mm);
        out.push((
            Shape::Box(
                Vec3::new(cx - hw - EAVE_PAD, base_y + 2.50, cz - hd - EAVE_PAD),
                Vec3::new(cx + hw + EAVE_PAD, base_y + 5.10, cz + hd + EAVE_PAD),
            ),
            0.22,
        ));
    }

    // Mountain cliff platforms (`is_mountain_cliff`) — prevents camera from sinking into cliff rock faces
    for plat in &scene.terrain_platforms {
        if !plat.is_mountain_cliff || plat.top_y_mm <= 1_500 {
            continue;
        }
        let min_x = m(plat.min_x);
        let max_x = m(plat.max_x);
        let min_z = m(plat.min_z);
        let max_z = m(plat.max_z);
        if anchor.x < min_x - pad_xz
            || anchor.x > max_x + pad_xz
            || anchor.z < min_z - pad_xz
            || anchor.z > max_z + pad_xz
        {
            continue;
        }
        let top_y = m(plat.top_y_mm) - 0.18;
        if top_y > 0.5 {
            out.push((
                Shape::Box(
                    Vec3::new(min_x, -2.0, min_z),
                    Vec3::new(max_x, top_y, max_z),
                ),
                0.24,
            ));
        }
    }

    out
}

/// Wave-25 (`W25-3`): Lightweight 4-slot thread-local cache of outer-continent PCG chunk trees
/// and structures so `resolve_horizon_chase_spring_arm_and_slide` & `resolve_safe_archviz_eye`
/// sweep foreground outer-region trunks at ~0.000 ms steady-state cost.
fn outer_region_flora_and_structure_obstacles(
    scene: &jianghu_world::SettlementScene,
    anchor: Vec3,
    pad_xz: f32,
) -> Vec<(Shape, f32)> {
    use std::cell::RefCell;

    type ChunkObstacleEntry = ((u64, i32, i32), Vec<(Shape, f32)>);

    thread_local! {
        static CHUNK_CACHE: RefCell<Vec<ChunkObstacleEntry>> =
            const { RefCell::new(Vec::new()) };
    }

    let mut out = Vec::new();
    // 1. Yangzhou canal grove trees (`wave2_render.rs` — directly around `Jiansheng` arena)
    if (anchor.x - 2_100.0).abs() <= 60.0 + pad_xz && (anchor.z - 650.0).abs() <= 60.0 + pad_xz {
        for &(tx, tz, sc) in YANGZHOU_GROVE_TREES {
            if (tx - anchor.x).abs() > pad_xz || (tz - anchor.z).abs() > pad_xz {
                continue;
            }
            let base_y = m(scene
                .terrain_height_at((tx * 1000.0) as i32, (tz * 1000.0) as i32, 8_000)
                .0);
            out.push((
                Shape::Column(Vec2::new(tx, tz), base_y, base_y + 3.8 * sc, 0.78 * sc),
                0.25,
            ));
            out.push((
                Shape::Sphere(Vec3::new(tx, base_y + 2.5 * sc, tz), 2.2 * sc),
                0.25,
            ));
        }
    }

    // 2. Continent PCG chunk trees & structure AABBs around `anchor`
    let chunk_m = jianghu_world::CONTINENT_CHUNK_M as f32;
    let cx0 = ((anchor.x - pad_xz) / chunk_m).floor() as i32;
    let cx1 = ((anchor.x + pad_xz) / chunk_m).floor() as i32;
    let cz0 = ((anchor.z - pad_xz) / chunk_m).floor() as i32;
    let cz1 = ((anchor.z + pad_xz) / chunk_m).floor() as i32;
    CHUNK_CACHE.with(|cache_cell| {
        let mut cache = cache_cell.borrow_mut();
        for cx in cx0..=cx1 {
            for cz in cz0..=cz1 {
                let key = (scene.seed, cx, cz);
                let idx = if let Some(pos) = cache.iter().position(|(k, _)| *k == key) {
                    pos
                } else {
                    let spec = jianghu_world::generate_song_continent_chunk(scene.seed, cx, cz);
                    let mut shapes =
                        Vec::with_capacity(spec.trees.len() * 2 + spec.structures.len());
                    for t in &spec.trees {
                        let sc = t.scale.clamp(0.75, 1.75);
                        shapes.push((
                            Shape::Column(
                                Vec2::new(t.x_m, t.z_m),
                                t.y_m,
                                t.y_m + 3.8 * sc,
                                0.72 * sc,
                            ),
                            0.25,
                        ));
                        shapes.push((
                            Shape::Sphere(Vec3::new(t.x_m, t.y_m + 2.6 * sc, t.z_m), 2.1 * sc),
                            0.25,
                        ));
                    }
                    for [min_x, max_x, min_z, max_z] in
                        jianghu_world::continent_chunk_structure_aabbs_mm(scene.seed, cx, cz)
                    {
                        let mid_x = (m(min_x) + m(max_x)) * 0.5;
                        let mid_z = (m(min_z) + m(max_z)) * 0.5;
                        let base_y = jianghu_world::sample_continent_ground_height_m(
                            scene.seed, mid_x, mid_z,
                        );
                        shapes.push((
                            Shape::Box(
                                Vec3::new(m(min_x) - 0.30, base_y, m(min_z) - 0.30),
                                Vec3::new(m(max_x) + 0.30, base_y + 4.80, m(max_z) + 0.30),
                            ),
                            0.22,
                        ));
                    }
                    if cache.len() >= 6 {
                        cache.remove(0);
                    }
                    cache.push((key, shapes));
                    cache.len() - 1
                };
                for &(shape, clearance) in &cache[idx].1 {
                    let near = match shape {
                        Shape::Column(c, _, _, r) => {
                            (c.x - anchor.x).abs() <= pad_xz + r
                                && (c.y - anchor.z).abs() <= pad_xz + r
                        }
                        Shape::Sphere(c, r) => {
                            (c.x - anchor.x).abs() <= pad_xz + r
                                && (c.z - anchor.z).abs() <= pad_xz + r
                        }
                        Shape::Box(lo, hi) => {
                            anchor.x >= lo.x - pad_xz
                                && anchor.x <= hi.x + pad_xz
                                && anchor.z >= lo.z - pad_xz
                                && anchor.z <= hi.z + pad_xz
                        }
                    };
                    if near {
                        out.push((shape, clearance));
                    }
                }
            }
        }
    });
    out
}

/// Wave-14 (`M122`, `odyssey_03`) + Wave-25 (`W25-3`): Collects solid ground-level exterior
/// roadside tea-stall, kettle-stove, serving-counter, market-table, parasol, cart, stone guardian
/// lion, bronze brazier, furnace, well, street lantern, crate, civic fixture, hero landmark prop,
/// and Zhouqiao plaza prop columns `(center_xz, bottom_y, top_y, radius_m)` within `pad_xz` of `anchor`.
fn roadside_market_prop_obstacles(
    scene: &jianghu_world::SettlementScene,
    anchor: Vec3,
    pad_xz: f32,
) -> Vec<(Vec2, f32, f32, f32)> {
    use jianghu_world::{PropKind, qinghe::layout};

    let mut out = Vec::new();
    for prop in &scene.props {
        if prop.is_destroyed || prop.building_id.is_some() || prop.floor_level != 0 {
            continue;
        }
        let (height_m, radius_m) = match prop.kind {
            PropKind::TeaKettleStove => (2.45f32, 1.25f32),
            PropKind::TeaTable
            | PropKind::StallTable
            | PropKind::ServingCounter
            | PropKind::BanquetTable => (
                2.05,
                (m(prop.kind.radius_mm()).max(0.70) + 0.35).clamp(1.00, 1.45),
            ),
            PropKind::MarketParasol => (3.10, 1.55),
            PropKind::MerchantCart => (2.25, 1.45),
            PropKind::StorytellerStage => (3.05, 1.85),
            PropKind::HerbDryingRack | PropKind::SilkLoom | PropKind::WeaponRack => (2.25, 1.15),
            // Wave-25 (`W25-3`): Stone guardian lions, braziers, bells, wells, lanterns, crates & civic fixtures!
            PropKind::StoneGuardianLion => (2.25, 0.95),
            PropKind::BronzeBrazier | PropKind::StoneStupaBrazier | PropKind::AlchemyFurnace => {
                (2.10, 0.85)
            }
            PropKind::BronzeBellStand => (2.85, 1.15),
            PropKind::StoneWell | PropKind::WaterCistern | PropKind::WatermillStone => (1.95, 1.05),
            PropKind::StoneLantern | PropKind::StreetLantern => (2.65, 0.45),
            PropKind::JadeDisplayPedestal | PropKind::IncenseCenser | PropKind::ForgeAnvil => {
                (1.85, 0.78)
            }
            PropKind::WineVat
            | PropKind::WineJar
            | PropKind::TimberCrate
            | PropKind::CargoBale
            | PropKind::GranarySackStack
            | PropKind::Haystack
            | PropKind::FirewoodStack
            | PropKind::PowderKeg => (1.65, 0.78),
            PropKind::ClothBoltRack
            | PropKind::ApothecaryCabinet
            | PropKind::ScrollBookshelf
            | PropKind::InkScreen => (2.25, 0.88),
            PropKind::TimberLatrineStall => (2.55, 1.15),
            PropKind::WarDrum | PropKind::TrainingDummy | PropKind::ArcheryTarget => (2.10, 0.75),
            _ => continue,
        };
        let px = m(prop.x_mm);
        let pz = m(prop.z_mm);
        if (px - anchor.x).abs() > pad_xz || (pz - anchor.z).abs() > pad_xz {
            continue;
        }
        let base_y = m(scene
            .terrain_height_at(
                prop.x_mm,
                prop.z_mm,
                ((anchor.y * 1000.0) as i32 + 6_000).max(5_000),
            )
            .0);
        out.push((Vec2::new(px, pz), base_y, base_y + height_m, radius_m));
    }

    for &(px, base_y, pz, height_m, rad) in HERO_LANDMARK_PROP_OBSTACLES {
        if (px - anchor.x).abs() > pad_xz || (pz - anchor.z).abs() > pad_xz {
            continue;
        }
        out.push((Vec2::new(px, pz), base_y, base_y + height_m, rad));
    }

    if anchor.x.abs() <= 40.0 && anchor.z.abs() <= 40.0 {
        for &(px, pz, top_h, rad) in ZHOUQIAO_SOUTH_PLAZA_PROPS {
            if (px - anchor.x).abs() > pad_xz || (pz - anchor.z).abs() > pad_xz {
                continue;
            }
            let base_y = m(scene.ground_height_mm((px * 1000.0) as i32, (pz * 1000.0) as i32));
            out.push((Vec2::new(px, pz), base_y, base_y + top_h, rad));
        }
        for &site in layout::PITCHES {
            if !matches!(
                site.piece,
                layout::Furnishing::Breakfast
                    | layout::Furnishing::Tea
                    | layout::Furnishing::Feast
                    | layout::Furnishing::Cosmetics
                    | layout::Furnishing::Roaster
                    | layout::Furnishing::Parasols
                    | layout::Furnishing::Produce
                    | layout::Furnishing::Silks
                    | layout::Furnishing::HerbChest
                    | layout::Furnishing::Loom
                    | layout::Furnishing::Dye
                    | layout::Furnishing::Wok
                    | layout::Furnishing::Tureen
                    | layout::Furnishing::KilnRack
                    | layout::Furnishing::Judges
                    | layout::Furnishing::Zither
                    | layout::Furnishing::Lathe
            ) {
                continue;
            }
            let fp = site.footprint();
            let px = m(fp.centre.0);
            let pz = m(fp.centre.1);
            if (px - anchor.x).abs() > pad_xz || (pz - anchor.z).abs() > pad_xz {
                continue;
            }
            let base_y = m(scene.ground_height_mm(fp.centre.0, fp.centre.1));
            let top_h = (m(site.height).max(1.85) + 0.30).min(3.15);
            let rad = m(fp.half.0).hypot(m(fp.half.1)).clamp(0.85, 1.55);
            out.push((Vec2::new(px, pz), base_y, base_y + top_h, rad));
        }
    }
    out
}

/// Minimum translation out of a finite column. A sideways push near the
/// crown can move the camera by a whole trunk radius when only a few
/// centimetres of lift would clear it. Never push down through the floor.
fn column_escape(eye: Vec3, focus: Vec3, center: Vec2, bottom: f32, top: f32, radius: f32) -> Vec3 {
    const SKIN: f32 = 0.12;
    if !(bottom..=top).contains(&eye.y) {
        return Vec3::ZERO;
    }
    let offset = eye.xz() - center;
    let side = radius - offset.length();
    if side <= 0. {
        return Vec3::ZERO;
    }
    let up = top - eye.y;
    let down = eye.y - bottom;
    if bottom - SKIN >= focus.y + 0.45 && down < side.min(up) {
        return -Vec3::Y * (down + SKIN);
    }
    if up < side {
        return Vec3::Y * (up + SKIN);
    }
    let outward = offset
        .try_normalize()
        .unwrap_or_else(|| (focus.xz() - center).normalize_or(Vec2::X));
    Vec3::new(outward.x, 0., outward.y) * (side + SKIN)
}

/// Wave-12 (`M120`): Fallback `eye_inside_eave_aabb` safety clamp ensuring an outdoor Horizon
/// Chase camera eye NEVER sits inside any building's overhanging Song roof-eave volume
/// (`living_02` / `living_17` Six Doors east-alley soffit clearance).
#[must_use]
pub fn clamp_horizon_chase_eye_below_eaves(
    scene: &jianghu_world::SettlementScene,
    focus: Vec3,
    mut eye: Vec3,
    mut look: Vec3,
) -> (Vec3, Vec3) {
    let eave = HORIZON_CHASE_EAVE_MARGIN_M;
    let clamp_against_canopy = |eye: &mut Vec3,
                                look: &mut Vec3,
                                min_x: f32,
                                max_x: f32,
                                min_z: f32,
                                max_z: f32,
                                eave_min_y: f32,
                                eave_max_y: f32| {
        if eye.x >= min_x
            && eye.x <= max_x
            && eye.z >= min_z
            && eye.z <= max_z
            && eye.y >= eave_min_y
            && eye.y <= eave_max_y
        {
            let target_y = (eave_min_y - 0.35).max(focus.y + 0.45);
            if target_y < eye.y {
                let drop = eye.y - target_y;
                eye.y = target_y;
                look.y -= drop * 0.45;
            }
        }
    };
    for b in &scene.buildings {
        let min_x = m(b.min_x) - eave;
        let max_x = m(b.max_x) + eave;
        let min_z = m(b.min_z) - eave;
        let max_z = m(b.max_z) + eave;
        if eye.x < min_x || eye.x > max_x || eye.z < min_z || eye.z > max_z {
            continue;
        }
        let base_y = m(scene.building_base_y_mm(b.id));
        let wall_top_y = base_y + m(b.wall_height_mm);
        let ridge_top_y = base_y + m(b.ridge_height_mm.max(b.wall_height_mm));
        let eave_min_y = (wall_top_y - 0.55).max(base_y + 2.05);
        let eave_max_y = ridge_top_y + 0.45;
        clamp_against_canopy(
            &mut eye, &mut look, min_x, max_x, min_z, max_z, eave_min_y, eave_max_y,
        );
    }
    for mi in &scene.macro_interiors {
        let min_x = m(mi.footprint_min_x_mm) - eave;
        let max_x = m(mi.footprint_max_x_mm) + eave;
        let min_z = m(mi.footprint_min_z_mm) - eave;
        let max_z = m(mi.footprint_max_z_mm) + eave;
        if eye.x < min_x || eye.x > max_x || eye.z < min_z || eye.z > max_z {
            continue;
        }
        let base_y = m(mi.base_elev_mm);
        clamp_against_canopy(
            &mut eye,
            &mut look,
            min_x,
            max_x,
            min_z,
            max_z,
            base_y + 2.75,
            base_y + 6.95,
        );
    }

    // Wave-13 (`D1`): Push final outdoor camera eye clear if it still lands inside a foreground
    // bamboo culm cylinder (`odyssey_03.png`) or low-hanging tree canopy (`odyssey_06.png`).
    let push_eye_clear_of_cylinder =
        |eye: &mut Vec3, look: &mut Vec3, cx: f32, cz: f32, min_y: f32, max_y: f32, rad: f32| {
            let shift = column_escape(*eye, focus, Vec2::new(cx, cz), min_y, max_y, rad);
            *eye += shift;
            *look += shift * 0.30;
        };
    if focus.x.abs() <= 72.0 && focus.z.abs() <= 72.0 {
        for (bx, bz, sc, is_bamboo) in
            crate::botaniq_flora::qinghe_botaniq_camera_occluders(&scene.buildings)
        {
            if (eye.x - bx).abs() > 3.5 || (eye.z - bz).abs() > 3.5 {
                continue;
            }
            let base_y = m(scene.ground_height_mm((bx * 1000.0) as i32, (bz * 1000.0) as i32));
            let (top_y, rad) = if is_bamboo {
                (base_y + 6.5 * sc, 1.60 * sc)
            } else {
                (base_y + 3.8 * sc, 1.15 * sc)
            };
            push_eye_clear_of_cylinder(&mut eye, &mut look, bx, bz, base_y, top_y, rad);
        }
    }
    for prop in &scene.props {
        if prop.kind != jianghu_world::PropKind::BambooClump {
            continue;
        }
        let bx = m(prop.x_mm);
        let bz = m(prop.z_mm);
        if (eye.x - bx).abs() > 3.0 || (eye.z - bz).abs() > 3.0 {
            continue;
        }
        let base_y = m(scene.ground_height_mm(prop.x_mm, prop.z_mm));
        push_eye_clear_of_cylinder(&mut eye, &mut look, bx, bz, base_y, base_y + 5.2, 1.50);
    }
    for tree in &scene.trees {
        let tx = m(tree.x_mm);
        let tz = m(tree.z_mm);
        if (eye.x - tx).abs() > 4.0 || (eye.z - tz).abs() > 4.0 {
            continue;
        }
        let sc = (tree.scale_bps as f32 * 0.0001).clamp(0.75, 1.55);
        let base_y = m(scene.ground_height_mm(tree.x_mm, tree.z_mm));
        push_eye_clear_of_cylinder(
            &mut eye,
            &mut look,
            tx,
            tz,
            base_y,
            base_y + 3.4 * sc,
            0.85 * sc,
        );
        let dist_xz = Vec2::new(eye.x - tx, eye.z - tz).length();
        let branch_lo = base_y + 1.60 * sc;
        let branch_hi = base_y + 3.60 * sc;
        if dist_xz < 2.25 * sc && eye.y >= branch_lo && eye.y <= branch_hi {
            let target_y = (branch_lo - 0.22).max(focus.y + 0.45);
            if target_y < eye.y {
                let drop = eye.y - target_y;
                eye.y = target_y;
                look.y -= drop * 0.40;
            }
        }
    }
    // Wave-25 (`W25-3`): Push final camera eye clear of solid `scene.columns` (red tavern & stall
    // pillars), watchtowers/pagodas/farmhouse eaves, and roadside/landmark props (stone lions, braziers)!
    for col in &scene.columns {
        if col.cutaway_front {
            continue;
        }
        let cx = m(col.x_mm);
        let cz = m(col.z_mm);
        if (eye.x - cx).abs() > 2.5 || (eye.z - cz).abs() > 2.5 {
            continue;
        }
        let base_y = m(col.base_y_mm);
        let top_y = base_y + m(col.height_mm).max(2.6);
        let rad = m(col.radius_mm).max(0.18) + 0.16;
        push_eye_clear_of_cylinder(&mut eye, &mut look, cx, cz, base_y, top_y, rad);
    }
    for (shape, _) in extended_architecture_obstacles(scene, eye, 4.0) {
        if let Shape::Box(lo, hi) = shape
            && shape.contains(eye)
        {
            if lo.y > focus.y + 1.2 {
                clamp_against_canopy(&mut eye, &mut look, lo.x, hi.x, lo.z, hi.z, lo.y, hi.y);
            } else {
                // Solid ground-level tower/cliff/farmhouse face: eject along shortest horizontal axis
                let dx_lo = (eye.x - lo.x).abs();
                let dx_hi = (hi.x - eye.x).abs();
                let dz_lo = (eye.z - lo.z).abs();
                let dz_hi = (hi.z - eye.z).abs();
                let min_d = dx_lo.min(dx_hi).min(dz_lo).min(dz_hi);
                let shift = if (min_d - dx_lo).abs() < 1e-4 {
                    Vec3::new(-(dx_lo + 0.22), 0.0, 0.0)
                } else if (min_d - dx_hi).abs() < 1e-4 {
                    Vec3::new(dx_hi + 0.22, 0.0, 0.0)
                } else if (min_d - dz_lo).abs() < 1e-4 {
                    Vec3::new(0.0, 0.0, -(dz_lo + 0.22))
                } else {
                    Vec3::new(0.0, 0.0, dz_hi + 0.22)
                };
                eye += shift;
                look += shift * 0.25;
            }
        }
    }
    if focus.x.abs() > 260.0 || focus.z.abs() > 260.0 {
        for (shape, _) in outer_region_flora_and_structure_obstacles(scene, eye, 4.0) {
            if let Shape::Column(c, min_y, max_y, rad) = shape {
                push_eye_clear_of_cylinder(&mut eye, &mut look, c.x, c.y, min_y, max_y, rad);
            }
        }
    }
    // Wave-14 (`M122`, `odyssey_03`) + Wave-25 (`W25-3`): Push final outdoor camera eye cleanly
    // clear of roadside tea-kettle stoves, tea/stall tables, serving counters, stone guardian
    // lions, Boshan braziers & Zhouqiao South Plaza stalls!
    for (center, bottom_y, top_y, rad) in roadside_market_prop_obstacles(scene, eye, 4.5) {
        push_eye_clear_of_cylinder(
            &mut eye, &mut look, center.x, center.y, bottom_y, top_y, rad,
        );
    }
    let safe = clear_bridge_eye(scene, focus, eye);
    (safe, look + (safe - eye) * Vec3::new(0.30, 0.45, 0.30))
}

/// Evaluates the spring-arm pullback distance (`m`) from the 5-ray conical frustum whisker bundle.
pub fn resolve_horizon_chase_spring_arm_m(
    scene: &jianghu_world::SettlementScene,
    focus: Vec3,
    desired_eye: Vec3,
    min_arm_m: f32,
) -> f32 {
    resolve_horizon_chase_spring_arm_and_slide(scene, focus, desired_eye, min_arm_m).0
}

/// Wave-25 (`W25-3`): Validates a lateral shoulder-slide position (`slid_eye = pre_slide_eye + slide`)
/// so asymmetric whisker slides in `main.rs` NEVER push the camera into an adjacent red pillar,
/// masonry wall, stall counter, stone lion, or tree trunk. Steps smoothly back toward `pre_slide_eye`
/// if blocked.
#[must_use]
pub fn validate_post_slide_eye(
    scene: &jianghu_world::SettlementScene,
    focus: Vec3,
    pre_slide_eye: Vec3,
    slid_eye: Vec3,
) -> Vec3 {
    let slide_delta = slid_eye - pre_slide_eye;
    if slide_delta.length_squared() < 1e-6 {
        return slid_eye;
    }
    let is_clear = |cand: Vec3| -> bool {
        let arm = cand - focus;
        let len = arm.length();
        if len < 0.40 {
            return false;
        }
        let (safe_t, _) =
            resolve_horizon_chase_spring_arm_and_slide(scene, focus, cand, 0.35_f32.min(len * 0.5));
        if safe_t < len - 0.14 {
            return false;
        }
        // Check direct point containment in columns, solid walls & landmark props
        for col in &scene.columns {
            if col.cutaway_front {
                continue;
            }
            let cx = m(col.x_mm);
            let cz = m(col.z_mm);
            let base_y = m(col.base_y_mm);
            let top_y = base_y + m(col.height_mm).max(2.6);
            let rad = m(col.radius_mm).max(0.18) + 0.18;
            if Shape::Column(Vec2::new(cx, cz), base_y, top_y, rad).contains(cand) {
                return false;
            }
        }
        for (center, bottom_y, top_y, rad) in roadside_market_prop_obstacles(scene, cand, 3.0) {
            if Shape::Column(center, bottom_y, top_y, rad + 0.08).contains(cand) {
                return false;
            }
        }
        true
    };
    for alpha in [1.0_f32, 0.65, 0.35, 0.0] {
        let cand = pre_slide_eye + slide_delta * alpha;
        if alpha == 0.0 || is_clear(cand) {
            return cand;
        }
    }
    pre_slide_eye
}

/// Wave-25 (`W25-3`): Indoor Horizon Chase camera obstacle sweep protecting against interior red
/// tavern columns (`scene.columns`), interior partition walls (`scene.walls`), indoor counters/tables/
/// screens/cabinets (`scene.props` with `building_id.is_some()`), and Qinghe Tavern 1F hero props
/// (`Dual-Wok Hearth` & `Viceroy Vault`).
#[must_use]
pub fn resolve_indoor_camera_clearance(
    scene: &jianghu_world::SettlementScene,
    focus: Vec3,
    desired_eye: Vec3,
    min_arm_m: f32,
) -> Vec3 {
    let arm = desired_eye - focus;
    let desired_len = arm.length();
    if desired_len <= 0.35 {
        return desired_eye;
    }
    let dir = arm / desired_len;
    let effective_min = min_arm_m.min(desired_len * 0.65).max(0.45);
    let mut best_t = desired_len;
    let pad_xz = desired_len + 2.5;

    let mut sweep_ray = |shape: Shape, clearance: f32| {
        if let Some(hit_t) = shape.entry(focus, dir, desired_len)
            && hit_t > 0.25
        {
            best_t = best_t.min((hit_t - clearance).max(effective_min));
        }
    };

    for col in &scene.columns {
        if col.cutaway_front {
            continue;
        }
        let cx = m(col.x_mm);
        let cz = m(col.z_mm);
        if (cx - focus.x).abs() > pad_xz || (cz - focus.z).abs() > pad_xz {
            continue;
        }
        let base_y = m(col.base_y_mm);
        let top_y = base_y + m(col.height_mm).max(2.6);
        let rad = m(col.radius_mm).max(0.18) + 0.14;
        sweep_ray(Shape::Column(Vec2::new(cx, cz), base_y, top_y, rad), 0.22);
    }

    for w in &scene.walls {
        if w.height_mm < 1_200 || w.cutaway_front {
            continue;
        }
        let min_x = m(w.min_x) - 0.18;
        let max_x = m(w.max_x) + 0.18;
        let min_z = m(w.min_z) - 0.18;
        let max_z = m(w.max_z) + 0.18;
        if focus.x < min_x - pad_xz
            || focus.x > max_x + pad_xz
            || focus.z < min_z - pad_xz
            || focus.z > max_z + pad_xz
        {
            continue;
        }
        let base_y = m(w.base_y_mm);
        let top_y = base_y + m(w.height_mm);
        sweep_ray(
            Shape::Box(
                Vec3::new(min_x, base_y, min_z),
                Vec3::new(max_x, top_y, max_z),
            ),
            0.22,
        );
    }

    for prop in &scene.props {
        if prop.is_destroyed || prop.building_id.is_none() {
            continue;
        }
        let px = m(prop.x_mm);
        let pz = m(prop.z_mm);
        if (px - focus.x).abs() > pad_xz || (pz - focus.z).abs() > pad_xz {
            continue;
        }
        let rad = (m(prop.kind.radius_mm()).max(0.32) + 0.16).clamp(0.45, 1.05);
        let base_y = m(prop.floor_level as i32 * 3_500);
        let top_y = base_y + 1.85;
        sweep_ray(Shape::Column(Vec2::new(px, pz), base_y, top_y, rad), 0.20);
    }

    for &(px, base_y, pz, h, rad) in INDOOR_HERO_PROP_OBSTACLES {
        if (px - focus.x).abs() > pad_xz || (pz - focus.z).abs() > pad_xz {
            continue;
        }
        sweep_ray(
            Shape::Column(Vec2::new(px, pz), base_y, base_y + h, rad),
            0.22,
        );
    }

    let mut eye = focus + dir * best_t;
    for col in &scene.columns {
        if col.cutaway_front {
            continue;
        }
        let cx = m(col.x_mm);
        let cz = m(col.z_mm);
        if (eye.x - cx).abs() > 2.0 || (eye.z - cz).abs() > 2.0 {
            continue;
        }
        let base_y = m(col.base_y_mm);
        let top_y = base_y + m(col.height_mm).max(2.6);
        let rad = m(col.radius_mm).max(0.18) + 0.18;
        eye += column_escape(eye, focus, Vec2::new(cx, cz), base_y, top_y, rad);
    }
    for &(px, base_y, pz, h, rad) in INDOOR_HERO_PROP_OBSTACLES {
        if (eye.x - px).abs() > 2.5 || (eye.z - pz).abs() > 2.5 {
            continue;
        }
        eye += column_escape(eye, focus, Vec2::new(px, pz), base_y, base_y + h, rad);
    }
    eye
}

/// Wave-25 Pass-2 (`P2-2`): Hard minimum camera-to-focus clearance (`m`) for gameplay & action
/// `archviz_pose` shots (`desired_len >= 1.65 m`) so pillar/wall/stall sweeps NEVER jam the
/// lens `15–20 cm` into the Hero's belly, belt, or back (`loco 23.75s`, `bs 6.75s`, `sv 20.0s`).
pub const MIN_ARCHVIZ_HERO_CLEARANCE_M: f32 = 1.65;

/// Evaluates the closest unobstructed distance (`m`) from `focus` toward `target_eye` across both
/// analytic architectural obstacles and the optional exact `TriangleBvh`.
fn probe_archviz_ray_clear_t(
    scene: &jianghu_world::SettlementScene,
    bvh: Option<&jianghu_world::TriangleBvh>,
    focus: Vec3,
    target_eye: Vec3,
    min_probe_m: f32,
) -> (f32, f32) {
    let arm = target_eye - focus;
    let target_len = arm.length();
    if target_len <= 0.35 {
        return (target_len, 0.0);
    }
    let dir = arm / target_len;
    let (mut safe_t, lateral_slide) =
        resolve_horizon_chase_spring_arm_and_slide(scene, focus, target_eye, min_probe_m);

    if let Some(tri_bvh) = bvh
        && target_len > 1.35
    {
        let right = dir.cross(Vec3::Y).normalize_or(Vec3::X);
        let floor_cut_y = focus.y.min(target_eye.y) - 0.35;
        for lat in [0.0_f32, 0.28, -0.28] {
            let start = focus + dir * 0.45 + right * (lat * 0.25);
            let target = target_eye + right * lat;
            let seg = target - start;
            let seg_len = seg.length();
            if seg_len <= 0.25 {
                continue;
            }
            let rdir = seg / seg_len;
            if let Some((hit_t, _)) = tri_bvh.raycast(
                jianghu_world::ZeroClipVec3::new(start.x, start.y, start.z),
                jianghu_world::ZeroClipVec3::new(rdir.x, rdir.y, rdir.z),
                seg_len,
            ) {
                let hit_pt = start + rdir * hit_t;
                if hit_pt.y > floor_cut_y {
                    let proj = ((hit_pt - focus).dot(dir) - 0.24).max(min_probe_m);
                    safe_t = safe_t.min(proj);
                }
            }
        }
    }
    (safe_t, lateral_slide)
}

/// Wave-25 (`W25-3` + Pass-2 `P2-2`): Universal ArchViz / Showcase camera anti-clipping resolver
/// wired on `rig.archviz_pose` in `main.rs`. Eliminates ALL showcase wall, red pillar, banner,
/// stall, watchtower, stone lion, eave, foreground tree trunk & terrain-sink clips (`V1–V8`), and
/// orbits/elevates smoothly clear of close occluders so gameplay shots NEVER jam `15–20 cm` into
/// Hero's body (`>= MIN_ARCHVIZ_HERO_CLEARANCE_M`), while preserving bit-exact 1:1 portraits!
#[must_use]
pub fn resolve_safe_archviz_eye(
    scene: &jianghu_world::SettlementScene,
    bvh: Option<&jianghu_world::TriangleBvh>,
    focus: Vec3,
    desired_eye: Vec3,
    min_arm_m: f32,
) -> Vec3 {
    let arm = desired_eye - focus;
    let desired_len = arm.length();
    if desired_len <= 0.35 || !desired_eye.is_finite() || !focus.is_finite() {
        return desired_eye;
    }

    let clamp_eye_above_ground = |mut p: Vec3| -> Vec3 {
        let ref_y_mm = ((p.y * 1000.0) as i32 + 12_000).max(5_000);
        let ground_m = m(scene
            .terrain_height_at((p.x * 1000.0) as i32, (p.z * 1000.0) as i32, ref_y_mm)
            .0);
        if p.y < ground_m + 0.42 {
            p.y = ground_m + 0.42;
        }
        p
    };

    // 1. High aerial / panoramic vistas (`> 18 m` or `> 7.5 m` above look target): never pull the
    //    camera down to street level over mid-ground rooftops, only ensure the lens itself is not
    //    embedded inside a solid roof/cliff/ground volume.
    if desired_len > 18.0 || (desired_eye.y - focus.y) > 7.5 {
        let (eye, _) = clamp_horizon_chase_eye_below_eaves(scene, focus, desired_eye, focus);
        return clamp_eye_above_ground(eye);
    }

    // 2. Deliberate architectural cutaway shots: if `focus` sits inside a building footprint while
    //    `desired_eye` sits outside that same building, respect the cutaway view and only enforce
    //    eye containment + terrain clearance (do not pull through the cutaway front wall!).
    let focus_inside_cutaway_bldg = scene.buildings.iter().any(|b| {
        let f_in = focus.x >= m(b.min_x)
            && focus.x <= m(b.max_x)
            && focus.z >= m(b.min_z)
            && focus.z <= m(b.max_z);
        let e_out = desired_eye.x < m(b.min_x) - 0.15
            || desired_eye.x > m(b.max_x) + 0.15
            || desired_eye.z < m(b.min_z) - 0.15
            || desired_eye.z > m(b.max_z) + 0.15;
        f_in && e_out
    });
    if focus_inside_cutaway_bldg {
        let (eye, _) = clamp_horizon_chase_eye_below_eaves(scene, focus, desired_eye, focus);
        return clamp_eye_above_ground(eye);
    }

    let dir = arm / desired_len;
    let is_close_portrait = desired_len < MIN_ARCHVIZ_HERO_CLEARANCE_M;
    // Close-up 1:1 portraits (`desired_len < 1.65 m`) preserve exact framing unless physically blocked;
    // gameplay/action shots (`desired_len >= 1.65 m`) enforce `MIN_ARCHVIZ_HERO_CLEARANCE_M` so the
    // camera NEVER pulls straight into Hero's belly, belt, or back!
    let effective_min = if is_close_portrait {
        min_arm_m.min(desired_len * 0.72).max(0.45)
    } else {
        min_arm_m.max(MIN_ARCHVIZ_HERO_CLEARANCE_M).min(desired_len)
    };
    let probe_min = 0.45_f32.min(effective_min);
    let (raw_safe_t, lateral_slide) =
        probe_archviz_ray_clear_t(scene, bvh, focus, desired_eye, probe_min);

    let direct_safe_t = raw_safe_t.max(effective_min);
    let pre_slide_eye = focus + dir * direct_safe_t;
    let mut eye = if lateral_slide.abs() > 1e-4 && raw_safe_t < desired_len - 0.05 {
        let right = dir.cross(Vec3::Y).normalize_or(Vec3::X);
        validate_post_slide_eye(
            scene,
            focus,
            pre_slide_eye,
            pre_slide_eye + right * lateral_slide,
        )
    } else {
        pre_slide_eye
    };
    let (eave_safe_eye, _) = clamp_horizon_chase_eye_below_eaves(scene, focus, eye, focus);
    eye = clamp_eye_above_ground(eave_safe_eye);

    // 3. Wave-25 Pass-2 (`P2-2`): When a gameplay/action camera ray hits an occluder closer than
    //    `MIN_ARCHVIZ_HERO_CLEARANCE_M + 0.15 m` (or eave clamping pushed the lens closer than
    //    `MIN_ARCHVIZ_HERO_CLEARANCE_M`), deterministically search lateral orbits (`±22°..±160°`)
    //    and elevation lifts (`+0.55..+1.55 m`) around `focus` to find an unobstructed vantage at
    //    `>= MIN_ARCHVIZ_HERO_CLEARANCE_M` instead of jamming into Hero's torso!
    if !is_close_portrait
        && (raw_safe_t < MIN_ARCHVIZ_HERO_CLEARANCE_M + 0.15
            || eye.distance(focus) < MIN_ARCHVIZ_HERO_CLEARANCE_M)
    {
        let base_horiz = Vec3::new(arm.x, 0.0, arm.z);
        let horiz_len = base_horiz.length().max(0.65);
        let horiz_dir = if base_horiz.length_squared() > 1e-4 {
            base_horiz / base_horiz.length()
        } else {
            Vec3::Z
        };
        let base_dy = arm.y;
        let search_r_primary = horiz_len.clamp(1.75, 3.35);
        let search_r_inner = (horiz_len * 0.80).clamp(1.70, search_r_primary);

        let mut best_cand: Option<(f32, Vec3)> = None;
        let mut try_candidate = |yaw_deg: f32, dy_add: f32, r_xz: f32| -> Option<Vec3> {
            let rot = Quat::from_rotation_y(yaw_deg.to_radians());
            let cand_horiz = rot * horiz_dir * r_xz;
            let cand_raw = clamp_eye_above_ground(Vec3::new(
                focus.x + cand_horiz.x,
                focus.y + base_dy + dy_add,
                focus.z + cand_horiz.z,
            ));
            let cand_len = cand_raw.distance(focus);
            if cand_len < MIN_ARCHVIZ_HERO_CLEARANCE_M {
                return None;
            }
            let (cand_t, _) = probe_archviz_ray_clear_t(scene, bvh, focus, cand_raw, 0.45);
            let (cand_clamped, _) =
                clamp_horizon_chase_eye_below_eaves(scene, focus, cand_raw, focus);
            let cand_final = clamp_eye_above_ground(cand_clamped);
            let final_dist = cand_final.distance(focus);
            let clamp_shift = cand_final.distance(cand_raw);
            let is_clean = cand_t >= cand_len - 0.14
                && clamp_shift < 0.28
                && final_dist >= MIN_ARCHVIZ_HERO_CLEARANCE_M;
            if is_clean {
                return Some(cand_final);
            }
            if final_dist >= MIN_ARCHVIZ_HERO_CLEARANCE_M {
                // Score fallback by unobstructed clearance minus small angular/elevation deviation.
                let dev_penalty = yaw_deg.abs() * 0.004 + dy_add.abs() * 0.12 + clamp_shift * 0.8;
                let score = cand_t.min(final_dist) - dev_penalty;
                if best_cand.is_none_or(|(best_s, _)| score > best_s) {
                    best_cand = Some((score, cand_final));
                }
            }
            None
        };

        // Pass A: Pure elevation lifts first (preserves horizontal framing over low walls/stalls)
        for dy_add in [0.55_f32, 1.05, 1.55] {
            if let Some(found) = try_candidate(0.0, dy_add, search_r_primary) {
                return found;
            }
        }
        // Pass B: Symmetric lateral orbits with subtle elevation options (smallest angle first!)
        const YAW_CANDIDATES_DEG: [f32; 14] = [
            22.0, -22.0, 38.0, -38.0, 55.0, -55.0, 75.0, -75.0, 100.0, -100.0, 130.0, -130.0,
            160.0, -160.0,
        ];
        for &dy_add in &[0.0_f32, 0.55, 1.15] {
            for &r_xz in &[search_r_primary, search_r_inner] {
                for &yaw_deg in &YAW_CANDIDATES_DEG {
                    if let Some(found) = try_candidate(yaw_deg, dy_add, r_xz) {
                        return found;
                    }
                }
            }
        }
        if let Some((_, fallback_eye)) = best_cand {
            return fallback_eye;
        }
        // Last-resort safety net: elevate smoothly at >= MIN_ARCHVIZ_HERO_CLEARANCE_M.
        let safe_dir = Vec3::new(arm.x, arm.y.max(1.25), arm.z).normalize_or(Vec3::Y);
        return clamp_eye_above_ground(focus + safe_dir * MIN_ARCHVIZ_HERO_CLEARANCE_M);
    }

    eye
}

#[cfg(test)]
mod tests {
    use super::*;
    use hongqiao::{POST_RADIUS, spans};

    #[test]
    fn each_arch_has_two_solid_feet_and_an_open_lane() {
        let world =
            jianghu_sim::SimWorld::new(42, 128, 16, &jianghu_core::ContentRegistry::default());
        for (lo, hi) in hongqiao::canopies() {
            let center = ((lo + hi) * 0.5).with_y(1.5);
            let visible = |p: Vec3| bridge_blocker(&world.scene, p + Vec3::Z, p - Vec3::Z);
            assert_eq!(visible(center), None);
            for side in [-1., 1.] {
                assert_eq!(
                    visible(center + Vec3::X * side * 1.90),
                    Some("HONGQIAO_FOOT")
                );
            }
            assert_eq!(visible(center.with_y(6.)), None);
        }
    }

    #[test]
    fn bridge_exit_is_clear_and_stable_through_overlapping_post_foot_and_roof() {
        let world =
            jianghu_sim::SimWorld::new(42, 128, 16, &jianghu_core::ContentRegistry::default());
        let scene = &world.scene;
        let mut overlaps = 0;
        for focus in hongqiao::canopies().flat_map(|(lo, hi)| {
            [1.35, 1.85, 2.0, 2.13, 2.30, 2.50].map(|y| ((lo + hi) * 0.5).with_y(y))
        }) {
            assert_eq!(clear_bridge_eye(scene, focus, focus), focus);
            for x in -15..=15 {
                for z in -4..=4 {
                    for y in [1.92, 2.67, 3.25, 5.32] {
                        let eye = focus.with_y(y) + Vec3::new(x as f32 * 0.2, 0., z as f32 * 0.2);
                        let inside = bridge_obstacles(scene)
                            .filter(|(s, _, _)| s.contains(eye))
                            .count();
                        let safe = clear_bridge_eye(scene, focus, eye);
                        if inside == 0 {
                            assert_eq!(safe, eye);
                            continue;
                        }
                        overlaps += usize::from(inside == 3);
                        assert_eq!(
                            bridge_blocker(scene, safe, focus),
                            None,
                            "{eye:?} -> {safe:?}"
                        );
                        assert_eq!(clear_bridge_eye(scene, focus, safe), safe);
                        assert!(safe.distance(focus) > crate::ARCHVIZ_PERSP_NEAR_M);
                    }
                }
            }
        }
        assert!(overlaps > 0);
    }

    #[test]
    fn column_uses_the_nearest_permitted_exit_even_on_its_axis() {
        let focus = Vec3::new(2., 1., 0.);
        let escape = |eye, base| column_escape(eye, focus, Vec2::ZERO, base, 3., 0.8);
        assert!(escape(Vec3::Y * 2.97, 0.).distance(Vec3::Y * 0.15) < 1e-5);
        assert!(escape(Vec3::Y * 2.03, 2.).distance(-Vec3::Y * 0.15) < 1e-5);
        assert!(escape(Vec3::Y * 0.02, 0.).distance(Vec3::X * 0.92) < 1e-5);
        assert!(escape(Vec3::new(0., 2.9, -0.78), 0.).distance(-Vec3::Z * 0.14) < 1e-5);
        assert_eq!(escape(Vec3::X, 0.), Vec3::ZERO);
        assert_eq!(escape(Vec3::Y * 3.01, 0.), Vec3::ZERO);
    }

    #[test]
    fn live_chase_and_observer_agree_at_the_lamp_below_the_lintel() {
        let world =
            jianghu_sim::SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        let span = spans(&world.scene).next().unwrap();
        let post = span.lamps()[0].with_y(1.9);
        let focus = post + Vec3::X * 2.56;
        let eye = post - Vec3::X * 1.1;
        assert_eq!(
            bridge_blocker(&world.scene, eye, focus),
            Some("HONGQIAO_LAMP")
        );
        let arm = crate::resolve_horizon_chase_spring_arm_m(&world.scene, focus, eye, 0.85);
        assert!(arm < focus.distance(post) - POST_RADIUS);
        let pulled_in = focus + (eye - focus).normalize() * arm;
        assert_eq!(bridge_blocker(&world.scene, pulled_in, focus), None);
        let (safe, _) = clamp_horizon_chase_eye_below_eaves(&world.scene, focus, post, focus);
        assert!(safe.xz().distance(post.xz()) > POST_RADIUS);
        // A traveller can still look down the open lane under the arch.
        assert_eq!(
            bridge_blocker(&world.scene, focus - Vec3::Z * 1.5, focus),
            None
        );
    }

    #[test]
    fn camera_segments_hit_finite_caps_but_miss_above_or_beyond_the_post() {
        let hit = |o, d, len| ray_vertical_cylinder_enter_t(o, d, Vec2::ZERO, 0., 3., 0.5, len);
        assert_eq!(hit(Vec3::Y * 4., -Vec3::Y, 2.), Some(1.));
        assert_eq!(hit(-Vec3::Y, Vec3::Y, 2.), Some(1.));
        assert_eq!(hit(Vec3::Y * 4., -Vec3::Y, 0.9), None);
        assert_eq!(hit(Vec3::Y * 4., Vec3::X, 2.), None);
        assert_eq!(hit(Vec3::X, -Vec3::X, 2.), Some(0.5));
        assert_eq!(hit(Vec3::Y, Vec3::X, 2.), Some(0.));
    }

    #[test]
    fn w14_odyssey03_roadside_tea_stall_and_kettle_push_camera_eye_clear() {
        let world =
            jianghu_sim::SimWorld::new(42, 128, 16, &jianghu_core::ContentRegistry::default());
        let scene = &world.scene;

        // 1. Exact `odyssey_03.png` Qinghe South Bank `PropKind::TeaKettleStove` at `(-8.6, 22.8)`:
        //    mounted focus near warhorse `(-10.4, 24.2)` with desired chase eye landing inside the kettle!
        let kettle_xz = Vec2::new(-8.6, 22.8);
        let focus = Vec3::new(-10.4, 1.55, 24.2);
        let inside_kettle_eye = Vec3::new(-8.35, 1.85, 22.65);

        let (arm_m, _slide) =
            resolve_horizon_chase_spring_arm_and_slide(scene, focus, inside_kettle_eye, 0.85);
        let desired_len = focus.distance(inside_kettle_eye);
        assert!(
            arm_m < desired_len - 0.35,
            "spring arm must pull clear before entering TeaKettleStove (-8.6, 22.8): arm={arm_m:.3} vs desired={desired_len:.3}"
        );

        let (safe_eye, _) =
            clamp_horizon_chase_eye_below_eaves(scene, focus, inside_kettle_eye, focus);
        let kettle_dist_xz = safe_eye.xz().distance(kettle_xz);
        assert!(
            kettle_dist_xz >= 1.25 || safe_eye.y > 2.45,
            "eye push-clear must eject lens outside TeaKettleStove (-8.6, 22.8): safe={safe_eye:?}, dist_xz={kettle_dist_xz:.3}"
        );

        // 2. Adjacent Zhouqiao Night Market stall at `(-6.7, 25.0)` also ejects clipping chase eye cleanly.
        let stall_xz = Vec2::new(-6.7, 25.0);
        let inside_stall_eye = Vec3::new(-6.9, 1.95, 24.7);
        let (safe_stall_eye, _) =
            clamp_horizon_chase_eye_below_eaves(scene, focus, inside_stall_eye, focus);
        let stall_dist_xz = safe_stall_eye.xz().distance(stall_xz);
        assert!(
            stall_dist_xz >= 1.65 || safe_stall_eye.y > 2.95,
            "eye push-clear must eject lens outside Zhouqiao stall (-6.7, 25.0): safe={safe_stall_eye:?}, dist_xz={stall_dist_xz:.3}"
        );
    }

    #[test]
    fn w25_camera_collision_sweeps_columns_stone_lions_pagodas_and_archviz_pose() {
        let world =
            jianghu_sim::SimWorld::new(42, 128, 16, &jianghu_core::ContentRegistry::default());
        let scene = &world.scene;

        // 1. Solid architectural column (`scene.columns`) pulls chase arm & clears indoor camera
        let col = scene
            .columns
            .iter()
            .find(|c| !c.cutaway_front)
            .expect("Qinghe scene has non-cutaway columns");
        let cx = m(col.x_mm);
        let cz = m(col.z_mm);
        let cy = m(col.base_y_mm) + 1.4;
        let col_focus = Vec3::new(cx - 1.8, cy, cz);
        let behind_col_eye = Vec3::new(cx + 1.4, cy, cz);
        let arm = resolve_horizon_chase_spring_arm_m(scene, col_focus, behind_col_eye, 0.65);
        assert!(
            arm < col_focus.distance(behind_col_eye) - 0.5,
            "spring arm must pull clear before red pillar at ({cx:.2}, {cz:.2}): arm={arm:.3}"
        );
        let indoor_eye = resolve_indoor_camera_clearance(scene, col_focus, behind_col_eye, 0.65);
        assert!(
            indoor_eye.x < cx - 0.05,
            "indoor clearance must keep camera on subject side of pillar: {indoor_eye:?} vs col_x={cx:.2}"
        );

        // 2. Post-slide validation must reject sliding into an adjacent column
        let pre_slide = Vec3::new(cx - 0.85, cy, cz - 1.2);
        let into_col = Vec3::new(cx, cy, cz);
        let validated = validate_post_slide_eye(
            scene,
            Vec3::new(cx - 2.0, cy, cz - 1.2),
            pre_slide,
            into_col,
        );
        assert!(
            validated.xz().distance(Vec2::new(cx, cz)) > 0.25,
            "validate_post_slide_eye must reject sliding into pillar: {validated:?}"
        );

        // 3. Stone Guardian Lion (`V5 24.67s`, Bianjing Fanlou at `(105.8, 0.0, 104.2)`) ejects eye
        let lion_xz = Vec2::new(105.8, 104.2);
        let lion_focus = Vec3::new(108.5, 1.4, 104.2);
        let inside_lion = Vec3::new(105.8, 1.3, 104.2);
        let (safe_lion, _) =
            clamp_horizon_chase_eye_below_eaves(scene, lion_focus, inside_lion, lion_focus);
        assert!(
            safe_lion.xz().distance(lion_xz) >= 0.90 || safe_lion.y > 2.25,
            "Stone Guardian Lion must eject embedded lens: {safe_lion:?}"
        );

        // 4. Canonical Pagoda (`CANONICAL_PAGODA_LANDMARKS` Yellow Crane Tower) blocks embedded lens
        let pag = &jianghu_world::CANONICAL_PAGODA_LANDMARKS[1];
        let px = m(pag.center_x_mm);
        let pz = m(pag.center_z_mm);
        let py = m(pag.base_y_mm) + 2.0;
        let pag_focus = Vec3::new(px + 14.0, py, pz);
        let inside_pag = Vec3::new(px + 2.0, py, pz);
        let safe_pag = resolve_safe_archviz_eye(scene, None, pag_focus, inside_pag, 0.78);
        assert!(
            safe_pag.x > px + 8.0,
            "resolve_safe_archviz_eye must pull clear of Yellow Crane pagoda: {safe_pag:?}"
        );

        // 5. `resolve_safe_archviz_eye` preserves unobstructed close 1:1 portraits bit-exact & lifts underground eyes
        let portrait_focus = Vec3::new(2.4, 1.65, 8.0);
        let portrait_eye = Vec3::new(2.4, 1.65, 9.15);
        let safe_portrait =
            resolve_safe_archviz_eye(scene, None, portrait_focus, portrait_eye, 0.78);
        assert!(
            safe_portrait.distance(portrait_eye) < 1e-3,
            "clean 1:1 portrait must stay bit-exact: {safe_portrait:?} vs {portrait_eye:?}"
        );
        let underground_eye = Vec3::new(2.4, -1.5, 9.15);
        let lifted = resolve_safe_archviz_eye(scene, None, portrait_focus, underground_eye, 0.78);
        assert!(
            lifted.y >= 0.40,
            "resolve_safe_archviz_eye must lift underground eye above terrain floor: {lifted:?}"
        );
    }

    #[test]
    fn w25p2_camera_archviz_orbits_clear_of_pillars_and_never_jams_inside_hero() {
        let world =
            jianghu_sim::SimWorld::new(42, 128, 16, &jianghu_core::ContentRegistry::default());
        let scene = &world.scene;

        // 1. Tavern doorway / North-Arcade pillar directly 0.90 m behind Hero (`loco 23.75s` & `bs 6.75s`):
        //    previously pulled `safe_t` all the way down to `0.78 m` (jamming lens 15-20 cm into Hero's belly/back!).
        let col = scene
            .columns
            .iter()
            .find(|c| !c.cutaway_front)
            .expect("Qinghe scene has non-cutaway columns");
        let cx = m(col.x_mm);
        let cz = m(col.z_mm);
        let cy = m(col.base_y_mm) + 1.15;
        let focus = Vec3::new(cx, cy, cz + 0.95);
        let desired_behind_pillar = Vec3::new(cx, cy + 0.55, cz - 1.85);
        let safe = resolve_safe_archviz_eye(scene, None, focus, desired_behind_pillar, 0.78);
        let dist = safe.distance(focus);
        assert!(
            dist >= MIN_ARCHVIZ_HERO_CLEARANCE_M - 1e-3,
            "P2-2: pillar-blocked gameplay archviz_pose must NEVER jam inside Hero (<{MIN_ARCHVIZ_HERO_CLEARANCE_M} m): dist={dist:.3} safe={safe:?}"
        );
        assert!(
            safe.xz().distance(Vec2::new(cx, cz)) > m(col.radius_mm).max(0.18),
            "P2-2: escaped archviz eye must stay clear of column center: safe={safe:?}, col=({cx:.2},{cz:.2})"
        );

        // 2. Hongqiao bridge lamp post directly behind Hero (`sota_vfx 20.00s`):
        let span = spans(scene).next().expect("Hongqiao span exists");
        let post = span.lamps()[0].with_y(1.85);
        let bridge_focus = post + Vec3::X * 0.90;
        let bridge_desired = post - Vec3::X * 1.85 + Vec3::Y * 0.45;
        let bridge_safe = resolve_safe_archviz_eye(scene, None, bridge_focus, bridge_desired, 0.78);
        let bridge_dist = bridge_safe.distance(bridge_focus);
        assert!(
            bridge_dist >= MIN_ARCHVIZ_HERO_CLEARANCE_M - 1e-3,
            "P2-2: bridge-lamp-blocked archviz_pose must orbit clear at >= {MIN_ARCHVIZ_HERO_CLEARANCE_M} m: dist={bridge_dist:.3} safe={bridge_safe:?}"
        );
        assert_eq!(
            bridge_blocker(scene, bridge_safe, bridge_focus),
            None,
            "P2-2: escaped bridge eye must have unobstructed LOS to Hero: {bridge_safe:?}"
        );
    }
}
