//! Decelerating out of a stride. Conserve the supporting foot through
//! the clip blend, bring the free one in first, then square the stance.
use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct Contact {
    pub pivot: Vec2,
    pub axis: Vec3,
    pub lift: f32,
    pub end: usize,
}

impl Contact {
    pub(super) fn at(sole: [Vec3; 2], floor: Floor, clearance: f32) -> Option<Self> {
        let [a, b] = sole;
        let end = usize::from(floor.gap(a)? >= floor.gap(b)?);
        Some(Self {
            pivot: sole[end].xz(),
            axis: (b - a).try_normalize()?,
            lift: clearance,
            end,
        })
    }

    fn settle(self, target: Self, t: f32) -> Self {
        if t <= 0. {
            return self;
        }
        if t >= 1. {
            return target;
        }
        let p = ease(t);
        let from = self.axis.xz().normalize_or(Vec2::Y);
        let to = target.axis.xz().normalize_or(from);
        let angle = from.angle_to(to);
        let heading = Vec2::from_angle(p * angle).rotate(from);
        let y = self.axis.y + p * (target.axis.y - self.axis.y);
        let run = (1. - y * y).max(0.).sqrt() * heading;
        let distance = self.pivot.distance(target.pivot) + 0.12 * angle.abs();
        // Even the final half-step clears the paving. Keep the foot
        // still when the goal and the present footprint already agree.
        let lift = self.lift * (1. - p)
            + target.lift * p
            + 4. * t * (1. - t) * (distance * 0.26).min(0.062);
        Self {
            pivot: self.pivot.lerp(target.pivot, p),
            axis: Vec3::new(run.x, y, run.y),
            lift,
            end: self.end,
        }
    }
}

struct Gather {
    elapsed: f32,
    start: [Contact; 2],
    goal: [Contact; 2],
    first: usize,
    centre: Vec2,
    facing: Vec2,
}

impl Gather {
    const STEP: f32 = 0.147;
    // Leave enough time for both soles to carry weight across the
    // changeover even in a 20 Hz sampled turn.
    const TOGETHER: f32 = 0.052;

    // A resident can enter the view while standing and turn before
    // walking. Acquire the existing stance without imposing a new one.
    fn at_rest(stance: [Contact; 2], centre: Vec2, facing: Vec2) -> Self {
        let start = stance.map(|c| Contact { lift: 0., ..c });
        Self {
            elapsed: 0.4,
            start,
            goal: start,
            first: 0,
            centre,
            facing,
        }
    }

    fn new(
        start: [Contact; 2],
        centre: Vec2,
        facing: Vec2,
        floor: Floor,
        lengths: [f32; 2],
    ) -> Option<Self> {
        let mut goal = start;
        let mut priority = [0.; 2];
        for (side, foot) in goal.iter_mut().enumerate() {
            let sign = if side == 0 { 1. } else { -1. };
            let across = Vec2::new(facing.y, -facing.x) * sign;
            let heading = (facing + across * 0.07).normalize();
            let mid = centre + across * 0.16 + facing * (0.026 + sign * 0.042);
            let tilt = floor.tilt(mid.x, (1000. * mid.y).round() as i32);
            let axis = tilt * Vec3::new(heading.x, 0., heading.y);
            let half = (foot.end as f32 - 0.5) * lengths[side];
            let pivot = mid + axis.xz() * half;
            for s in [-0.5, 0.5] {
                let point = mid + s * lengths[side] * axis.xz();
                floor.gap(Vec3::new(point.x, 0., point.y))?;
            }
            let d = foot.pivot.distance(pivot);
            // Move an already lifted boot first, then the more extended one.
            priority[side] = 10. * foot.lift + if foot.lift > 0.01 { 1. } else { 0. } + d;
            if d > 0.042 || foot.axis.dot(axis) < 0.975 || foot.lift > 0. {
                *foot = Contact {
                    pivot,
                    axis,
                    lift: 0.,
                    end: foot.end,
                };
            }
        }
        Some(Self {
            start,
            goal,
            centre,
            facing,
            elapsed: 0.,
            first: usize::from(priority[1] > priority[0]),
        })
    }

    fn sample(&self) -> [Contact; 2] {
        std::array::from_fn(|i| {
            let start = if self.first == i {
                0.
            } else {
                Self::STEP + Self::TOGETHER
            };
            self.start[i].settle(self.goal[i], (self.elapsed - start) / Self::STEP)
        })
    }
}

// Walk and run enter HM08 on left support. The incoming foot must first
// leave its old footprint. Hold the other one through the weight shift.
// At a sprint the push-off is shorter, followed by a brief flight.
#[derive(Clone, Copy)]
pub(super) struct Swing {
    start: Contact,
    time: f32,
}

impl Swing {
    pub(super) fn sample(self, mut next: Contact, length: f32) -> Contact {
        let from = self.start;
        if from.end != next.end {
            // Express both poses about the same boot landmark. Keep the
            // original pivot until weight has actually left the foot.
            let d = from.end as f32 - next.end as f32;
            next.pivot += d * length * next.axis.xz();
            next.end = from.end;
        }
        from.settle(next, self.time)
    }
}

struct Push {
    start: [Contact; 2],
    elapsed: f32,
    landing: f32,
    release: f32,
    touch_down: f32,
}

impl Push {
    fn new(start: [Contact; 2], speed: f32) -> Self {
        // A walk has no flight phase. At a run the support leaves
        // earlier so that the hip does not pass beyond leg reach.
        let landing = (0.34 / speed).clamp(0.089, 0.153);
        let release = if speed < 2.75 {
            landing
        } else {
            (0.26 / speed).clamp(0.037, landing)
        };
        Self {
            start,
            elapsed: 0.,
            landing,
            release,
            // A walking request can interrupt a turn with the rear
            // foot aloft. Finish that step before transferring weight.
            touch_down: if speed < 2.75 && start[1].lift > 0. && start[0].lift < 0.008 {
                (start[1].lift * 1.12).clamp(0.028, 0.074)
            } else {
                0.
            },
        }
    }

    fn advance(&mut self, dt: f32, plants: &mut [Plant; 2]) -> bool {
        self.elapsed += dt;
        let mut start = self.start;
        if self.touch_down > 0. {
            start[1].lift *= 1. - ease(self.elapsed / self.touch_down);
            start[0].lift = 0.;
        }
        let swing_time = self.elapsed - self.touch_down;
        let times = [
            swing_time / self.landing,
            (swing_time - self.release) / (self.landing * 0.82),
        ];
        for (i, t) in times.into_iter().enumerate() {
            if t < 1. {
                plants[i].swing = Some(Swing {
                    start: start[i],
                    time: t,
                });
            }
        }
        times.into_iter().any(|t| t < 1.)
    }
}

// The passenger turns from the gangway to face the bow before sailing.
// Preserve the last contacts through the turn, then keep the same two
// footprints in the skiff's frame even while it rolls and changes yaw.
struct Aboard {
    gather: Gather,
    centre: Vec3,
    orientation: Quat,
}

impl Aboard {
    fn place(&mut self, centre: Vec3, orientation: Quat, dt: f32, plants: &mut [Plant; 2]) {
        self.gather.elapsed = (self.gather.elapsed + dt).min(0.4);
        let rot = orientation * self.orientation.inverse();
        let up = self.orientation * Vec3::Y;
        for (p, mut contact) in plants.iter_mut().zip(self.gather.sample()) {
            let off = contact.pivot - self.centre.xz();
            let h = -off.dot(up.xz()) / up.y;
            contact.pivot = (centre + rot * Vec3::new(off.x, h, off.y)).xz();
            contact.axis = rot * contact.axis;
            p.settle = Some(contact);
        }
    }
}

#[derive(Default)]
pub(super) struct Landing {
    push: Option<Push>,
    aboard: Option<Aboard>,
    stop: Option<Gather>,
    moving: bool,
}

impl Landing {
    pub(super) fn prepare(
        &mut self,
        travel: &Travel,
        floor: Floor,
        forward: Vec3,
        origin: Vec3,
        lengths: [f32; 2],
        plants: &mut [Plant; 2],
    ) -> bool {
        for p in plants.iter_mut() {
            p.settle = None;
            p.swing = None;
        }
        if travel.warped {
            *self = Self::default();
            *plants = [Plant::default(); 2];
            return false;
        }
        let last = match plants.map(|p| p.last) {
            [Some(a), Some(b)] => Some([a, b]),
            _ => None,
        };
        if let Floor::Sailing {
            centre,
            orientation,
        } = floor
        {
            self.stop = None;
            self.moving = false;
            self.push = None;
            if self.aboard.is_none()
                && let Some(stance) = last
                && let Some(gather) = Gather::new(
                    stance,
                    centre.xz(),
                    (orientation * Vec3::NEG_Z).xz().normalize_or(Vec2::X),
                    floor,
                    lengths,
                )
            {
                self.aboard = Some(Aboard {
                    gather,
                    centre,
                    orientation,
                });
            }
            if let Some(board) = &mut self.aboard {
                board.place(centre, orientation, travel.dt, plants);
                return true;
            }
            return false;
        }
        if travel.moving() {
            if !self.moving
                && let Some(stance) = last
            {
                self.push = Some(Push::new(stance, travel.speed));
            }
            self.stop = None;
            self.aboard = None;
            self.moving = true;
            if let Some(ref mut p) = self.push
                && !p.advance(travel.dt, plants)
            {
                self.push = None;
            }
            return false;
        }
        self.push = None;
        // Leave can be requested while the ramp folds down. On the
        // change of support the berth is still, even for a single tick.
        if self.aboard.is_some() {
            for p in plants.iter_mut() {
                p.settle = p.last;
            }
            return true;
        }
        if matches!(floor, Floor::Gangway) {
            *self = Self::default();
            return false;
        }
        let facing = forward.xz().normalize_or(Vec2::Y);
        let centre = origin.xz();
        if let (Some(stop), Some(stance)) = (&self.stop, last) {
            let rotated = stop.facing.dot(facing) < 0.98;
            if stop.centre.distance_squared(centre) > 0.048_f32.powi(2)
                || (rotated && stop.elapsed >= Gather::STEP)
            {
                self.stop = Gather::new(stance, centre, facing, floor, lengths);
            }
        } else if let Some(stance) = last {
            if self.moving {
                self.stop = Gather::new(stance, centre, facing, floor, lengths);
            } else if stance.iter().all(|c| c.lift < 0.012) {
                self.stop = Some(Gather::at_rest(stance, centre, facing));
            }
        }
        self.moving = false;
        let Some(stop) = &mut self.stop else {
            return false;
        };
        stop.elapsed = (stop.elapsed + travel.dt).min(0.4);
        for (plant, rest) in plants.iter_mut().zip(stop.sample()) {
            plant.settle = Some(rest);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_stationary_turn_bears_on_one_boot_instead_of_spinning_both() {
        for hz in [20, 24, 30, 48, 60, 90, 120] {
            let mut stance = setup();
            stance[0].lift = 0.;
            let mut p = stance.map(|c| Plant {
                last: Some(c),
                ..default()
            });
            let centre = stance[0].pivot - Vec2::new(0.16, -0.24);
            let origin = Vec3::new(centre.x, 1.5, centre.y);
            let mut s = Landing::default();
            let travel = Travel {
                dt: 1. / hz as f32,
                ..default()
            };
            let mut moved = false;
            for step in 0..=hz {
                let yaw = (step as f32 * 5.4 * travel.dt).min(std::f32::consts::FRAC_PI_2);
                let head = Quat::from_rotation_y(yaw) * Vec3::Z;
                assert!(s.prepare(&travel, Floor::Ground, head, origin, [0.31; 2], &mut p));
                let fixed = p
                    .iter()
                    .filter(|f| {
                        let c = f.settle.unwrap();
                        c.lift == 0. && f.last.unwrap().pivot.distance(c.pivot) < 0.0005
                    })
                    .count();
                assert!(fixed >= 1, "two feet turn together at {hz} Hz step {step}");
                moved |= p.iter().any(|f| f.settle.unwrap().lift > 0.025);
                for leg in &mut p {
                    leg.last = leg.settle;
                }
            }
            assert!(moved);
            for leg in p {
                let foot = leg.last.unwrap();
                assert!(foot.axis.dot(Vec3::X) > 0.94);
                assert_eq!(foot.lift, 0.);
            }
        }
    }

    #[test]
    fn linan_push_off_swings_the_lead_boot_while_the_other_holds() {
        let mut from = setup();
        from[0].lift = 0.;
        let mut plants = from.map(|c| Plant {
            last: Some(c),
            ..default()
        });
        for speed in [0.65, 1.68, 2.16, 2.4, 2.74] {
            let q = Push::new(from, speed);
            assert!(q.release >= q.landing);
        }
        let fast = Push::new(from, 6.8);
        assert!(fast.release < fast.landing);
        let mut q = Push::new(from, 2.16);
        let mut to = from;
        for c in &mut to {
            c.axis = Vec3::NEG_Z;
            c.pivot += Vec2::X * 0.33;
        }
        for i in 1..=4 {
            q.advance(1. / 30., &mut plants);
            let flying = plants[0].swing.unwrap().sample(to[0], 0.31);
            assert!(flying.lift > 0.01, "{i}: {flying:?}");
            assert!(flying.axis.is_normalized());
            let bearing = plants[1].swing.unwrap().sample(to[1], 0.31);
            assert_eq!(from[1].pivot, bearing.pivot);
            assert_eq!(bearing.lift, 0.);
        }
        let a = plants[0].swing.unwrap().sample(to[0], 0.31);
        q.advance(0., &mut plants);
        let b = plants[0].swing.unwrap().sample(to[0], 0.31);
        assert_eq!(a.pivot, b.pivot);
        assert_eq!(a.lift, b.lift);
    }

    #[test]
    fn linan_brakes_before_a_fading_run_can_free_both_feet() {
        let mut p = setup().map(|c| Plant {
            last: Some(c),
            ..default()
        });
        let here = setup()[0].pivot - Vec2::new(0.16, -0.24);
        let origin = Vec3::new(here.x, 1.5, here.y);
        let mut s = Landing {
            moving: true,
            ..default()
        };
        let travel = Travel {
            speed: 0.45,
            dt: 1. / 30.,
            ..default()
        };
        assert!(!travel.moving());
        assert!(s.prepare(&travel, Floor::Ground, Vec3::Z, origin, [0.31; 2], &mut p));
        let c = p[1].settle.unwrap();
        assert_eq!(c.pivot, setup()[1].pivot);
        assert_eq!(c.lift, 0.);
    }

    #[test]
    fn linan_begin_walking_during_a_turn_never_suspends_both_boots() {
        let mut stance = setup();
        stance[0].lift = 0.;
        for hz in [20, 30, 60, 120] {
            for speed in [0.82, 1.68, 2.16, 2.70] {
                for high in [0.006, 0.022, 0.062] {
                    stance[1].lift = high;
                    let mut push = Push::new(stance, speed);
                    let mut goal = stance;
                    for c in &mut goal {
                        c.lift = 0.;
                        c.pivot += Vec2::X * 0.28;
                    }
                    let mut lands = false;
                    for _ in 0..hz {
                        let mut feet = [Plant::default(); 2];
                        let active = push.advance(1. / hz as f32, &mut feet);
                        let [l, r] = [0, 1]
                            .map(|i| feet[i].swing.map_or(goal[i], |s| s.sample(goal[i], 0.31)));
                        assert!(l.lift == 0. || r.lift == 0., "{hz} {speed} {l:?} {r:?}");
                        lands |= r.lift == 0. && r.pivot == stance[1].pivot;
                        if !active {
                            break;
                        }
                    }
                    assert!(lands);
                }
            }
        }
    }

    #[test]
    fn linan_turn_to_bow_inherits_a_real_step_and_survives_the_next_roll() {
        let o = Vec3::new(1836., 1.81, 2197.82);
        let q = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        let mut p = [0, 1].map(|i| Plant {
            last: Some(Contact {
                pivot: o.xz() + Vec2::new(if i == 0 { -0.14 } else { 0.14 }, 0.08),
                axis: Vec3::NEG_Z,
                lift: if i == 0 { 0.04 } else { 0. },
                end: 1,
            }),
            ..default()
        });
        let travel = Travel {
            dt: 1. / 60.,
            ..default()
        };
        let mut landing = Landing::default();
        let floor = Floor::Sailing {
            centre: o,
            orientation: q,
        };
        let last = p[1].last.unwrap().pivot;
        let mut locked = None;
        for i in 0..=60 {
            assert!(landing.prepare(&travel, floor, Vec3::X, o, [0.31; 2], &mut p));
            let c = p[1].settle.unwrap();
            if i < 8 {
                assert_eq!(c.pivot, last);
            }
            if i > 20 {
                assert!(c.axis.dot(Vec3::X) > 0.98);
                assert_eq!(c.lift, 0.);
                let v = c.pivot - o.xz();
                let local = q.inverse() * Vec3::new(v.x, 0., v.y);
                assert!(local.abs_diff_eq(*locked.get_or_insert(local), 0.0004));
            }
        }
        let centre = o + Vec3::new(-1.5, 0., -2.);
        let orientation = Quat::from_rotation_y(2.1) * Quat::from_rotation_z(0.027);
        let moved = Floor::Sailing {
            centre,
            orientation,
        };
        assert!(landing.prepare(&travel, moved, Vec3::Z, centre, [0.31; 2], &mut p));
        let contact = p[1].settle.unwrap();
        assert!(
            contact
                .pivot
                .abs_diff_eq((centre + orientation * locked.unwrap()).xz(), 0.0004)
        );
        assert!(contact.axis.dot(orientation * Vec3::Y).abs() < 0.0001);
    }

    fn setup() -> [Contact; 2] {
        let x = super::super::super::m(lake::X);
        let z = super::super::super::m(lake::Z + 11_960);
        std::array::from_fn(|i| Contact {
            pivot: Vec2::new(
                x + if i == 0 { 0.16 } else { -0.16 },
                z + if i == 0 { -0.24 } else { 0.39 },
            ),
            axis: Vec3::Z,
            lift: if i == 0 { 0.07 } else { 0. },
            end: 1,
        })
    }

    #[test]
    fn linan_brake_steps_in_without_dragging_the_supporting_boot() {
        let start = setup();
        let at = Vec2::new(start[0].pivot.x - 0.16, start[0].pivot.y + 0.24);
        let mut s = Gather::new(start, at, Vec2::Y, Floor::Ground, [0.31; 2]).unwrap();
        for i in 0..=35 {
            s.elapsed = i as f32 * 0.01;
            let [l, r] = s.sample();
            if i <= 14 {
                assert_eq!(r.pivot, start[1].pivot);
                assert!(l.lift > 0.);
            } else {
                assert_eq!(l.pivot, s.goal[0].pivot);
                if i <= 19 {
                    assert_eq!(r.pivot, start[1].pivot);
                }
                assert_eq!(l.lift, 0.);
            }
        }
        assert_eq!(s.sample()[1].pivot, s.goal[1].pivot);
    }

    #[test]
    fn linan_stop_repeats_without_time_and_forgets_a_warp_or_a_boarding() {
        let mut plants = setup().map(|c| Plant {
            last: Some(c),
            ..default()
        });
        let mut s = Landing {
            moving: true,
            ..default()
        };
        let mut travel = Travel {
            dt: 0.04,
            ..default()
        };
        let here = setup()[0].pivot - Vec2::new(0.16, -0.24);
        let origin = Vec3::new(here.x, 1.5, here.y);
        assert!(s.prepare(
            &travel,
            Floor::Ground,
            Vec3::Z,
            origin,
            [0.31; 2],
            &mut plants
        ));
        let saved = plants[0].settle.unwrap();
        travel.advance(here, 0.);
        for _ in 0..12 {
            assert!(s.prepare(
                &travel,
                Floor::Ground,
                Vec3::Z,
                origin,
                [0.31; 2],
                &mut plants
            ));
            assert_eq!(plants[0].settle.unwrap().pivot, saved.pivot);
        }
        assert!(!s.prepare(
            &travel,
            Floor::Gangway,
            Vec3::Z,
            origin,
            [0.31; 2],
            &mut plants
        ));
        assert!(plants[0].settle.is_none());
        s.moving = true;
        travel.advance(here, 1. / 60.);
        travel.advance(here + Vec2::X * 2., 1. / 60.);
        assert!(!s.prepare(
            &travel,
            Floor::Ground,
            Vec3::Z,
            origin,
            [0.31; 2],
            &mut plants
        ));
        assert!(s.stop.is_none());
    }
}
