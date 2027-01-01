use super::*;

const ARM: f32 = crate::HORIZON_CHASE_INDOOR_MIN_HORIZ_M;

#[test]
fn clamped_arm_intersects_the_tangent_and_uses_the_previous_shoulder() {
    let hero = HeroView::default();
    let lo = Vec3::new(-0.5, 1., -1.9);
    let hi = Vec3::new(0.1, 2., 1.9);
    for z in [-1.9, 1.9] {
        let last = Some(Vec3::new(0., 1.8, z));
        let out = hero.room_eye(Vec3::new(-3., 4., 0.), last, lo, hi);
        assert!((out.x - lo.x).abs() < 1e-5 && out.z * z > 0.);
        assert!((out.xz().length() - ARM).abs() < 1e-5);
        assert!(out.cmpge(lo).all() && out.cmple(hi).all());
    }
}

#[test]
fn room_projection_uses_the_available_space_even_in_thin_rooms() {
    let hero = HeroView {
        sole: Vec3::new(10., 0., -6.),
        eye: None,
    };
    let p = hero.sole;
    for x in [0.11, 0.4, 1., 2.] {
        for z in [0.06, 0.73, 1.8, 2.3] {
            let lo = p + Vec3::new(-x, 0.87, -z);
            let hi = p + Vec3::new(0.75 * x, 2.2, 0.83 * z);
            let reach = (p - lo).xz().length().min(ARM);
            for i in 0..32 {
                let (s, c) = (i as f32 * std::f32::consts::TAU / 32.).sin_cos();
                let desired = p + Vec3::new(c, 1.57, s) * 0.5;
                let e = hero.room_eye(desired, None, lo, hi);
                assert!(e.cmpge(lo).all() && e.cmple(hi).all());
                assert!(
                    e.xz().distance(p.xz()) >= reach - 1e-5,
                    "{e:?} {lo:?} {hi:?}"
                );
            }
        }
    }
}

#[test]
fn passing_an_entry_does_not_force_the_camera_into_the_next_room() {
    let lo = Vec3::new(0., 0.9, 0.);
    let hi = Vec3::new(5., 2.4, 6.);
    let eye = Vec3::new(-1.9, 1.7, 1.);
    let look = eye + Vec3::Z * 30.;
    for (x, expected) in [
        (-2., -2.),
        (-1.5, eye.x),
        (-0.95, -1.425),
        (-0.3, -0.3),
        (0.01, 0.),
    ] {
        let hero = HeroView {
            sole: Vec3::new(x, 0., 3.),
            eye: None,
        };
        let (_, min, max) = hero.doorway(eye, look, None, lo, hi);
        assert!((min.x - expected).abs() < 1e-6, "{x}: {min:?}");
        if x <= -1.5 {
            assert!(min.x <= eye.x && min.x <= x);
        }
        assert_eq!(min.yz(), lo.yz());
        assert_eq!(max, hi);
    }
}

#[test]
fn smoothing_cannot_cut_across_the_player_and_a_cut_discards_the_old_room() {
    let eye = Vec3::new(-2., 1.7, 0.);
    let last = Vec3::new(2., 1.7, 0.);
    let hero = ChaseFocus::Follow(HeroView::default());
    let look = eye + Vec3::X * 15.;
    let mut delta = last - eye;
    let shot = ChaseFrame {
        previous: Some(last),
        room: Some((Vec3::splat(-3.), Vec3::splat(3.))),
        dt: 2.0_f32.ln() / 14.,
    };
    let (e, _, _) = shot.compose(eye, look, 58., hero, &mut delta);
    assert!((e.xz().length() - ARM).abs() < 1e-5);
    assert!((eye + delta).distance(e) < 1e-5);
    let cut = ChaseFrame {
        previous: None,
        room: None,
        dt: 0.,
    };
    assert_eq!(cut.compose(eye, look, 52., hero, &mut delta).0, eye);
    assert_eq!(delta, Vec3::ZERO);
}

#[test]
fn explicit_target_keeps_its_axis_and_lens() {
    let aim = ChaseFocus::Target {
        at: Vec3::new(1., 0., 4.),
        heading: Vec2::X,
    };
    let eye = Vec3::new(0.1, 1.6, 3.);
    let look = eye + Vec3::X * 18.;
    let frame = ChaseFrame {
        previous: None,
        room: None,
        dt: 1. / 60.,
    };
    let mut offset = Vec3::splat(100.);
    assert_eq!(
        frame.compose(eye, look, 52., aim, &mut offset),
        (eye, look, 52.)
    );
    let room = (Vec3::new(-1., 0., -2.), Vec3::new(4., 2.4, 2.));
    let frame = ChaseFrame {
        previous: None,
        room: Some(room),
        dt: 1. / 60.,
    };
    let (e, aim, fov) = frame.compose(eye, look, 52., aim, &mut offset);
    assert_eq!(e.z, 2.);
    assert!(aim.x > e.x && (aim - e).length() > 11.99);
    assert_eq!(fov, 52.);
}

#[test]
fn follow_axis_handles_a_blocked_turn_and_a_degenerate_heading() {
    let eye = Vec3::new(0., 1.7, 2.);
    let hero = HeroView {
        eye: Some(eye),
        ..Default::default()
    };
    for look in [eye, eye + Vec3::Y] {
        assert_eq!(hero.follow_lens(look, 52.), (look, 52.));
    }
    for i in -18_i32..=18 {
        let (s, c) = (i as f32 * 10.).to_radians().sin_cos();
        let from = eye + Vec3::new(s, 0., -c) * 12.;
        let (to, fov) = hero.follow_lens(from, 52.);
        let ray = to - eye;
        let yaw = ray.x.atan2(-ray.z).to_degrees().abs();
        assert!(yaw < 11.001 && (ray.length() - 12.).abs() < 0.001);
        if i.abs() <= 1 {
            assert!((yaw - i.abs() as f32 * 10.).abs() < 0.001);
        }
        assert!((52.0..=68.001).contains(&fov));
    }
}

#[test]
fn under_the_eaves_the_near_torso_and_crown_stay_on_screen() {
    // Positions relative to the standing foot in the narrow lane.
    let eye = Vec3::new(-0.929, 1.35, -0.272);
    let hero = HeroView {
        eye: Some(eye),
        ..Default::default()
    };
    let (look, fov) = hero.follow_lens(eye + Vec3::new(47.64, 2.767, 0.093), 52.);
    let ray = (look - eye).normalize();
    let up = ray.cross(Vec3::Y).normalize().cross(ray);
    let slope = (0.5 * fov.to_radians()).tan();
    assert!((52.0..=68.001).contains(&fov));
    for y in [0.868, 1.69, 1.85] {
        for x in [-0.196, 0.064] {
            for z in [-0.125, 0.135] {
                let to = Vec3::new(x, y, z) - eye;
                assert!(to.dot(up).abs() < slope * to.dot(ray));
            }
        }
    }
}
