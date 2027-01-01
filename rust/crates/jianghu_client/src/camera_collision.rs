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

    // 1b. Courtyard, garden, fortress & masonry walls (`height >= 1.5 m`, `ODY-V11`)
    for w in &scene.walls {
        if w.height_mm < 1_500 {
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

    // 2b. Market stall awnings (`scene.stalls`, overhead canvas canopies `base_y + 1.75..3.85 m`)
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
                Vec3::new(min_x, base_y + 1.75, min_z),
                Vec3::new(max_x, base_y + 3.85, max_z),
            ),
            0.22,
        );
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

    // 3d. Wave-14 (`M122`, `odyssey_03`): Solid roadside tea-kettle stoves, tea/stall tables,
    //     serving counters, parasols, carts & Qinghe Zhouqiao South Plaza stalls so foreground
    //     teapot handles & market wares never clip the Horizon Chase lens!
    for (center, bottom_y, top_y, radius) in roadside_market_prop_obstacles(scene, focus, pad_xz) {
        sweep(Shape::Column(center, bottom_y, top_y, radius), 0.25);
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

/// Wave-14 (`M122`, `odyssey_03`): Collects solid ground-level exterior roadside tea-stall,
/// kettle-stove, serving-counter, market-table, parasol, cart, and Zhouqiao plaza prop columns
/// `(center_xz, bottom_y, top_y, radius_m)` within `pad_xz` of `anchor`.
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
            _ => continue,
        };
        let px = m(prop.x_mm);
        let pz = m(prop.z_mm);
        if (px - anchor.x).abs() > pad_xz || (pz - anchor.z).abs() > pad_xz {
            continue;
        }
        let base_y = m(scene.ground_height_mm(prop.x_mm, prop.z_mm));
        out.push((Vec2::new(px, pz), base_y, base_y + height_m, radius_m));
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
    let mut clamp_against_canopy =
        |min_x: f32, max_x: f32, min_z: f32, max_z: f32, eave_min_y: f32, eave_max_y: f32| {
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
        clamp_against_canopy(min_x, max_x, min_z, max_z, eave_min_y, eave_max_y);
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
        clamp_against_canopy(min_x, max_x, min_z, max_z, base_y + 2.75, base_y + 6.95);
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
    // Wave-14 (`M122`, `odyssey_03`): Push final outdoor camera eye cleanly clear of roadside
    // tea-kettle stoves, tea/stall tables, serving counters & Zhouqiao South Plaza stalls so
    // close-up porcelain teapot handles & market props never clip the corner of the lens!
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
}
