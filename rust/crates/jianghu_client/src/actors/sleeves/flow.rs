//! Secondary motion on the traveller's two locks. The sculpt supplies the
//! three bends. A single damped displacement follows the actual head pose.
use bevy::{prelude::*, transform::helper::TransformHelper};

pub(crate) const NODE: &str = "song_hero_xingzhe_27j_Topknot";

#[derive(Component)]
pub(crate) struct Ties {
    pub(super) head: Entity,
    pub(super) swing: Swing,
}

#[derive(Default)]
pub(super) struct Swing {
    previous: Option<Vec3>,
    speed: Option<Vec3>,
    offset: Vec3,
    drift: Vec3,
}

impl Swing {
    fn sample(&mut self, point: Vec3, facing: Quat, dt: f32) -> [f32; 3] {
        let previous = self.previous.replace(point);
        if !point.is_finite()
            || !facing.is_normalized()
            || !dt.is_finite()
            || !(0.001..=0.125).contains(&dt)
        {
            *self = Self::default();
            return [0.; 3];
        }
        let Some(p) = previous else { return [0.; 3] };
        let speed = (point - p) / dt;
        if speed.length_squared() > 9.5 * 9.5 {
            *self = Self {
                previous: Some(point),
                ..default()
            };
            return [0.; 3];
        }

        // Change in anchor velocity is an impulse. Uniform motion only
        // contributes a small quadratic drag. Keep inertia in world space
        // until projecting it onto the basis of this particular head.
        let old = self.speed.replace(speed).unwrap_or(speed);
        let drag = (-0.00125 * speed.length() * speed).clamp_length_max(0.016);
        let relative = self.offset - drag;
        let velocity = self.drift - (speed - old).clamp_length_max(2.1) * 0.54;

        // Exact underdamped solution for a constant drag over the sample.
        const LOSS: f32 = 12.5;
        const FREQ: f32 = 11.;
        let (s, c) = (dt * FREQ).sin_cos();
        let e = (-LOSS * dt).exp();
        let u = s / FREQ;
        self.offset = drag + e * ((c + LOSS * u) * relative + u * velocity);
        self.drift = e * ((c - LOSS * u) * velocity - (LOSS * LOSS + FREQ * FREQ) * u * relative);

        let motion = facing.inverse() * self.offset;
        let lateral = motion.x / 0.036;
        let lift = (-motion.z / 0.024).max(0.);
        // Convex combinations only. Both fitted ends and the shared
        // crown stay within the envelope tested by the wardrobe check.
        let amount = (lateral.abs() + lift).max(1.);
        [
            (-lateral).max(0.) / amount,
            lateral.max(0.) / amount,
            lift / amount,
        ]
    }
}

pub(crate) fn follow(
    dt: Option<Res<crate::FrameSimDelta>>,
    helper: TransformHelper,
    mut parts: Query<(&mut Ties, &mut MorphWeights)>,
) {
    let Some(dt) = dt.as_deref() else { return };
    // A present between samples must retain the exact preceding weights.
    if dt.seconds == 0. {
        return;
    }
    for (mut ties, mut morph) in &mut parts {
        if morph.weights().len() != 3 {
            continue;
        }
        let values = if let Ok(head) = helper.compute_global_transform(ties.head) {
            let point = head.transform_point(Vec3::new(0., 0.091, -0.19));
            ties.swing.sample(point, head.rotation(), dt.seconds)
        } else {
            ties.swing = Swing::default();
            [0.; 3]
        };
        if morph.weights() != values {
            morph.weights_mut().copy_from_slice(&values);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(fps: u32, side: f32) -> [f32; 2] {
        let mut s = Swing::default();
        let mut limits = [0_f32; 2];
        let dt = 1. / fps as f32;
        for n in 0..=fps * 2 {
            let a = std::f32::consts::TAU * (n as f32 * dt).min(0.5);
            let x = side * (1. - a.cos()) * 0.185;
            let [l, r, lift] = s.sample(Vec3::X * x, Quat::IDENTITY, dt);
            assert!(l >= 0. && r >= 0. && l * r == 0. && l + r + lift <= 1.00001);
            limits[0] = limits[0].max(l);
            limits[1] = limits[1].max(r);
            if n == fps * 2 {
                assert!(l + r + lift < 0.0001);
            }
        }
        limits
    }

    #[test]
    fn trailing_hair_lags_then_returns_without_a_loop_at_eight_rates() {
        for fps in [20, 24, 30, 50, 60, 72, 90, 120] {
            let [left, right] = turn(fps, 1.);
            let [other_left, other_right] = turn(fps, -1.);
            for impulse in [left, right] {
                assert!((0.26..0.33).contains(&impulse));
            }
            assert_eq!([left, right], [other_right, other_left]);
        }
    }

    #[test]
    fn trailing_hair_keeps_one_envelope_and_resets_after_a_cut() {
        let mut s = Swing::default();
        let point = Vec3::new(1850., 2., 2200.);
        let dt = 1. / 60.;
        let at = |i: f32| point + Vec3::new(i * 0.063, 0., i * 0.08);
        for i in 0..=8 {
            let [a, b, c] = s.sample(at(i as f32), Quat::IDENTITY, dt);
            assert!((0.0..=1.00001).contains(&(a + b + c)));
            if i == 8 {
                assert!(a > 0. && c > 0.);
            }
        }
        for p in [Vec3::ZERO, Vec3::NAN, point, point] {
            assert_eq!(s.sample(p, Quat::IDENTITY, dt), [0.; 3]);
        }
    }

    #[test]
    fn a_second_present_holds_the_same_locks_and_preserves_the_face() {
        let mut app = App::new();
        app.add_systems(PostUpdate, follow);
        app.insert_resource(crate::FrameSimDelta {
            seconds: 1. / 60.,
            move_requested: false,
        });
        let head = app.world_mut().spawn(Transform::IDENTITY).id();
        let locks = app
            .world_mut()
            .spawn((
                Ties {
                    head,
                    swing: default(),
                },
                MorphWeights::new(vec![0.; 3], None).unwrap(),
            ))
            .id();
        let face = app
            .world_mut()
            .spawn(MorphWeights::new(vec![0.4; 11], None).unwrap())
            .id();
        app.update();
        app.update();
        app.world_mut().get_mut::<Transform>(head).unwrap().rotation = Quat::from_rotation_y(0.23);
        app.update();
        let sample = |app: &App| {
            app.world()
                .get::<MorphWeights>(locks)
                .unwrap()
                .weights()
                .to_vec()
        };
        let first = sample(&app);
        assert!(first[1] > 0.);
        app.world_mut()
            .resource_mut::<crate::FrameSimDelta>()
            .seconds = 0.;
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(first, sample(&app));
        assert_eq!(
            app.world().get::<MorphWeights>(face).unwrap().weights(),
            [0.4; 11]
        );
    }
}
