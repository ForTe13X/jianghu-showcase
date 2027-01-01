//! Low tracking shots can reach a bridge footing several metres before the hero.
use super::{hongqiao, soft_limit, swing};
use bevy::prelude::Vec3;

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * t * (10. - t * (15. - 6. * t))
}

pub(super) fn clear_feet(eye: Vec3, look: Vec3, hero: Vec3) -> Vec3 {
    const SKIN: f32 = 0.12;
    let dz = eye.z - look.z;
    let side = dz.signum();
    // A centered shot has no preferred side. Retract along the original
    // axis there, blending into the constant-radius arc for lateral shots.
    let lateral = smooth((eye.x - look.x).abs() / 0.5);
    let arc = |z| {
        let mut p = swing(eye, look, z);
        p.x = eye.x + lateral * (p.x - eye.x);
        p
    };
    let mut pull = 0.0_f32;
    for (lo, hi) in hongqiao::arch_feet() {
        let face = if dz > 0. { lo.z } else { hi.z };
        let limit = side * (face - look.z) - SKIN;
        if limit <= 0. || side * (face - hero.z) <= 0. {
            continue;
        }
        let Some(safe) = soft_limit(dz.abs(), limit) else {
            continue;
        };
        // Include the whole swing in the clearance test. Checking only the
        // requested lens lets a partial swing carry it back through a post.
        let swung = arc(look.z + side * safe);
        let min_x = hero.x.min(eye.x).min(swung.x);
        let max_x = hero.x.max(eye.x).max(swung.x);
        let gap = (lo.x - max_x)
            .max(min_x - hi.x)
            .max(lo.y - eye.y.max(look.y))
            .max(eye.y.min(look.y) - hi.y);
        let weight = 1. - smooth((gap - SKIN) / 0.90);
        pull = pull.max(weight * (dz.abs() - safe));
    }
    if pull == 0. {
        return eye;
    }
    arc(eye.z - side * pull)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centered_view_does_not_flip_or_steer_a_clear_lane() {
        let (lo, hi) = hongqiao::arch_feet().next().unwrap();
        let hero = Vec3::new((lo.x + hi.x) * 0.5, 0., lo.z - 3.25);
        let aim = hero + Vec3::Y * 1.4;
        let eye = hero + Vec3::new(0., 2., 3.5);
        let centered = clear_feet(eye, aim, hero);
        assert_eq!(centered.x, eye.x);
        assert!(centered.z < lo.z);
        let mut last = centered;
        for i in 1..=500 {
            let offset = Vec3::X * (i as f32 * 0.001);
            let left = clear_feet(eye - offset, aim, hero);
            let right = clear_feet(eye + offset, aim, hero);
            assert!((left.x + right.x - 2. * aim.x).abs() < 1e-5);
            assert!(left.distance(last) < 0.008);
            last = left;
        }
        let (next_lo, next_hi) = hongqiao::arch_feet().nth(1).unwrap();
        let lane = Vec3::X * ((next_lo.x + next_hi.x) * 0.5 - hero.x) * 0.5;
        assert_eq!(clear_feet(eye + lane, aim + lane, hero + lane), eye + lane);
        assert_eq!(clear_feet(eye, aim, hero), centered);
    }
}
