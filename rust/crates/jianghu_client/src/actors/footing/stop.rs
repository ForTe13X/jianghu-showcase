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
    // At push-off the clip's rear ankle is moving rapidly too. Easing
    // toward that moving sample a second time defers the whole stride
    // to the last few frames. On a straight walk use the same forecast
    // heel print as touchdown, then ease back into the captured roll.
    pub(super) fn first_print(self, phase: &mut Phase, forward: Vec3, run: bool) {
        if self.time <= 0. || phase.on_ground {
            return;
        }
        if run {
            // At a running start the rear boot leaves before the lead
            // foot lands. Its source clip is still behind the hip at
            // mid-swing. Reach for the approaching heel print now so
            // the last third of flight need not cover the whole stride.
            let reach = ease((0.78 - self.time) / 0.31);
            phase.approach += reach * (1. - phase.approach);
            phase.reach += reach * (0.55 - phase.reach);
            return;
        }
        let aligned = self.start.axis.xz().normalize_or_zero().dot(forward.xz());
        let straight = ease((aligned - 0.60) / 0.32);
        let near = ease((0.57 - phase.advance) / 0.14);
        let blend = straight * near * ease((1. - self.time) / 0.4);
        phase.approach += blend * (1. - phase.approach);
        phase.reach += blend * (0.68 - phase.reach);
    }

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
    pace: f32,
    follow: f32,
    flight: Option<f32>,
    follow_dt: f32,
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
            pace: speed.max(0.34 / landing),
            follow: 0.,
            flight: None,
            follow_dt: 0.,
            // A walking request can interrupt a turn with the rear
            // foot aloft. Finish that step before transferring weight.
            touch_down: if speed < 2.75 && start[1].lift > 0. && start[0].lift < 0.008 {
                (start[1].lift * 1.12).clamp(0.028, 0.074)
            } else {
                0.
            },
        }
    }

    fn lead(&mut self, dt: f32, speed: f32, plants: &mut [Plant; 2]) {
        // Preserve the first touchdown, then measure the moving step
        // in distance at the original pace. The leader can accelerate
        // strongly during this blend. A brake never prolongs support.
        let before = self.elapsed;
        self.elapsed += dt;
        let moving = (self.elapsed - self.touch_down).clamp(0., dt);
        self.elapsed += moving * ((speed / self.pace).clamp(1., 1.85) - 1.);
        let mut start = self.start[0];
        if self.touch_down > 0. {
            start.lift = 0.;
        }
        let swing_time = self.elapsed - self.touch_down;
        // The first heel can land early under acceleration. The
        // following leg has further to travel. Keep its swing in
        // seconds from release instead of speeding that one up too.
        let progress = self.elapsed - before;
        self.follow_dt = if progress > 0. {
            dt * ((swing_time - self.release) / progress).clamp(0., 1.)
        } else {
            0.
        };
        let time = swing_time / self.landing;
        plants[0].swing = (time < 1.).then_some(Swing { start, time });
    }

    // Called after the lead ankle has chosen its target. A partial
    // clip can delay heel strike past the scheduled time. Conversely,
    // waiting for the previous frame's heel during a turn can pin
    // two soles to the same piece of ground. Use this step's contact.
    fn handoff(&mut self, speed: f32, plants: &mut [Plant; 2]) -> bool {
        let waiting =
            self.follow == 0. && speed < 2.75 && plants[0].last.is_some_and(|p| p.lift > 0.);
        let dt = std::mem::take(&mut self.follow_dt);
        if !waiting {
            self.follow += dt;
        }
        let mut start = self.start[1];
        if self.touch_down > 0. {
            start.lift *= 1. - ease(self.elapsed / self.touch_down);
        }
        // Choose once, when the other foot really bears weight. A
        // straight walk needs the full stride. During a pivot the lead
        // toe already points back across the old footprint. Leaving the
        // heel there any longer forces it through the supporting boot.
        if self.follow > 0. && self.flight.is_none() {
            let lead = plants[0].last.unwrap_or(self.start[0]);
            let aligned = lead
                .axis
                .xz()
                .normalize_or_zero()
                .dot(start.axis.xz().normalize_or_zero());
            let straight = if self.release < self.landing {
                0.
            } else {
                ease((aligned - 0.60) / 0.32)
            };
            self.flight = Some((self.landing * (0.82 + 0.36 * straight)).max(0.103));
        }
        let time = self.flight.map_or(0., |seconds| self.follow / seconds);
        plants[1].swing = (time < 1.).then_some(Swing { start, time });
        plants.iter().any(|p| p.swing.is_some())
    }

    #[cfg(test)]
    fn advance(&mut self, dt: f32, speed: f32, plants: &mut [Plant; 2]) -> bool {
        self.lead(dt, speed, plants);
        self.handoff(speed, plants)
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
    pub(super) fn handoff(&mut self, speed: f32, plants: &mut [Plant; 2]) {
        if let Some(p) = &mut self.push
            && !p.handoff(speed, plants)
        {
            self.push = None;
        }
    }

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
            if let Some(p) = &mut self.push {
                p.lead(travel.dt, travel.speed, plants);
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
    fn linan_trailing_heel_clears_an_about_face_and_keeps_its_flight_time() {
        // A waiting foot about to take the load. The other boot is
        // still on the pier facing west. At 30 Hz, the second frame
        // after this transfer exposed a crossing between clean samples.
        for hz in [20, 24, 30, 48, 60, 90, 120] {
            let dt = 1. / hz as f32;
            let rear = Contact {
                pivot: Vec2::new(-0.413, -0.171),
                axis: Vec3::new(-0.310, 0., -0.022).normalize(),
                lift: 0.,
                end: 1,
            };
            let mut halfway = 0.;
            for (axis, duration) in [
                (Vec3::X, 0.12546),
                (Vec3::Z, 0.12546),
                (Vec3::NEG_X, 0.18054),
            ] {
                let mut push = Push::new([rear; 2], 2.16);
                let mut feet = [Plant::default(); 2];
                let mut elapsed = 0.;
                let mut previous = 0.;
                for _ in 0..hz {
                    push.lead(dt, 2.16, &mut feet);
                    elapsed += dt;
                    let active = previous > 0.;
                    // A changing toe roll after release cannot retime
                    // the free foot, even on a presentation-only frame.
                    feet[0].last = Some(Contact {
                        pivot: Vec2::new(-0.121, -0.157),
                        axis: if active { -axis } else { axis },
                        ..rear
                    });
                    push.handoff(2.16, &mut feet);
                    let time = feet[1].swing.map_or(1., |s| s.time);
                    let expected = ((elapsed - 0.153_f32) / duration).clamp(0., 1.);
                    assert!(
                        (time - expected).abs() < 0.00001,
                        "late heel {hz} {axis:?} {time}"
                    );
                    assert!(time >= previous);
                    if hz == 30 && (elapsed - 0.20).abs() < 0.00001 {
                        if axis == Vec3::X {
                            halfway = time;
                        } else if axis == Vec3::NEG_X {
                            assert!(halfway > time + 0.1);
                        }
                    }
                    if time >= 1. {
                        break;
                    }
                    push.advance(0., 2.16, &mut feet);
                    assert_eq!(time, feet[1].swing.unwrap().time);
                    previous = time;
                }
                assert!(push.follow >= duration);
            }
        }
    }

    #[test]
    fn linan_first_trailing_step_spreads_the_swing_before_landing() {
        // A walk at 1.68 m/s advances the source by 42 samples/s.
        // The next heel print is fixed at z=0.7 m, but the raw animation
        // swings through it late. Following that sample twice produced
        // a >11 m/s burst in the second half of this step.
        for hz in [20, 24, 30, 48, 60, 90, 120] {
            let start = Contact {
                pivot: Vec2::new(-0.144, 0.084),
                axis: Vec3::Z,
                lift: 0.,
                end: 1,
            };
            let mut push = Push::new([start; 2], 1.68);
            let mut plants = [Plant::default(); 2];
            let mut z = start.pivot.y;
            let dt = 1. / hz as f32;
            let mut peak = 0_f32;
            for i in 1..=(hz + 2) / 3 {
                let t = i as f32 * dt;
                push.advance(dt, 1.68, &mut plants);
                let stride = Stride {
                    frame: 3. + 42. * t,
                    run: false,
                    sprint: 0.,
                };
                let mut phase = stride.for_side(1);
                let heel = Vec3::new(-0.144, 0., -0.226 + 0.935 * ease((stride.frame - 8.) / 9.));
                let raw = [heel, heel + Vec3::Z * 0.31];
                let p = &mut plants[1];
                if let Some(swing) = p.swing {
                    swing.first_print(&mut phase, Vec3::Z, false);
                }
                let shift = p.align(raw, Vec3::Z * (t * 1.68), Vec3::Z, 1, &phase);
                let goal = Contact {
                    pivot: (raw[1] + shift).xz(),
                    lift: phase.clearance,
                    ..start
                };
                let next = p.swing.map_or(goal, |s| s.sample(goal, 0.31));
                if t < push.release {
                    assert_eq!(start.pivot, next.pivot);
                }
                let step = next.pivot.y - z;
                peak = peak.max(step.abs() / dt);
                assert!(step >= -0.001, "foot reversed at {hz} Hz");
                z = next.pivot.y;
            }
            assert!((z - 1.01).abs() < 0.003, "missed toe {z} at {hz} Hz");
            assert!(peak < 8.25, "{peak} m/s at {hz} Hz");
        }
    }

    #[test]
    fn linan_starting_in_a_turn_does_not_reach_across_the_body() {
        let swing = Swing {
            start: setup()[1],
            time: 0.52,
        };
        let walking = Stride {
            frame: 12.5,
            run: false,
            sprint: 0.,
        };
        let original = walking.for_side(1);
        for dir in [Vec3::NEG_Z, Vec3::X, Vec3::NEG_X] {
            let mut phase = walking.for_side(1);
            swing.first_print(&mut phase, dir, false);
            assert_eq!(original.approach, phase.approach);
            assert_eq!(original.reach, phase.reach);
        }
    }

    #[test]
    fn linan_running_start_spreads_the_rear_step_without_moving_its_pivot() {
        let start = Contact {
            pivot: Vec2::new(-0.114, -0.171),
            axis: Vec3::Z,
            lift: 0.,
            end: 1,
        };
        let mut push = Push::new([start; 2], 4.68);
        let mut plants = [Plant::default(); 2];
        let mut d = start.pivot;
        let mut x = 0.;
        // Sample the departure from the gangway, turning towards +X.
        // Include the cut into the loop and the following heel strike.
        for (frame, step, rear) in [
            (5.3, 0.156, -0.34),
            (8.1, 0.196, -0.36),
            (11.4, 0.226, -0.224),
            (14.7, 0.226, 0.002),
            (18.0, 0.226, 0.19),
        ] {
            x += step;
            push.advance(1. / 30., step * 30., &mut plants);
            let foot = &mut plants[1];
            let mut phase = Stride {
                frame,
                run: true,
                sprint: 0.,
            }
            .for_side(1);
            if let Some(swing) = foot.swing {
                swing.first_print(&mut phase, Vec3::X, true);
            }
            let heel = Vec3::new(x + rear, 0., 0.17);
            let raw = [heel, heel + Vec3::X * 0.31];
            let shift = foot.align(raw, Vec3::X * x, Vec3::X, 1, &phase);
            let target = Contact {
                pivot: (raw[1] + shift).xz(),
                axis: Vec3::X,
                lift: phase.clearance,
                end: 1,
            };
            let next = foot.swing.map_or(target, |s| s.sample(target, 0.31));
            if push.elapsed < push.release {
                assert_eq!(next.pivot, start.pivot);
            }
            assert!(
                next.pivot.distance(d) < 0.64,
                "{frame} {d:?} {:?}",
                next.pivot
            );
            d = next.pivot;
        }
        assert!(plants[1].swing.is_none());
        assert_eq!(plants[1].sample, Some(0));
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
            q.advance(1. / 30., 2.16, &mut plants);
            let flying = plants[0].swing.unwrap().sample(to[0], 0.31);
            assert!(flying.lift > 0.01, "{i}: {flying:?}");
            assert!(flying.axis.is_normalized());
            let bearing = plants[1].swing.unwrap().sample(to[1], 0.31);
            assert_eq!(from[1].pivot, bearing.pivot);
            assert_eq!(bearing.lift, 0.);
        }
        let a = plants[0].swing.unwrap().sample(to[0], 0.31);
        q.advance(0., 2.16, &mut plants);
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
            speed: 0.05,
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
    fn linan_accelerating_side_step_loads_the_lead_before_rear_reach_runs_out() {
        // An escort pivots towards the pier just as his leader starts
        // running. Initial stance is still pointed across the lane.
        let mut stance = setup();
        stance[0].lift = 0.;
        stance[1].lift = 0.044;
        let mut push = Push::new(stance, 1.41);
        for speed in [1.41, 1.98, 2.43, 2.85, 3.27, 3.60] {
            let mut feet = [Plant::default(); 2];
            push.advance(1. / 30., speed, &mut feet);
            let time = push.elapsed;
            push.advance(0., 8., &mut feet);
            assert_eq!(time, push.elapsed);
        }
        let mut last = [Plant::default(); 2];
        push.advance(0., 3.60, &mut last);
        assert!(last[0].swing.is_none(), "the outside foot has not landed");
        assert!(last[1].swing.is_some_and(|s| s.time > 0. && s.time < 0.35));
        let t = push.follow;
        push.advance(0., 8., &mut last);
        assert_eq!(t, push.follow);
        push.advance(1. / 30., 4.2, &mut last);
        assert!((push.follow - t - 1. / 30.).abs() < 0.00001);
    }

    #[test]
    fn linan_following_boot_leaves_at_this_heel_strike_even_during_a_turn() {
        // At the berth a sharp change of heading can place the two
        // soles on the same patch of deck. Do not pin both there for
        // one extra render just because the last lead sample was up.
        let mut stance = setup();
        stance[0].lift = 0.;
        for hz in [20, 24, 30, 48, 60, 90, 120] {
            let mut push = Push::new(stance, 2.16);
            let mut feet = stance.map(|c| Plant {
                last: Some(c),
                ..default()
            });
            for _ in 0..hz {
                feet[0].swing = None;
                feet[1].swing = None;
                push.lead(1. / hz as f32, 2.16, &mut feet);
                let mut target = stance[0];
                target.pivot += Vec2::X * 0.34;
                let a = feet[0].swing.map_or(target, |s| s.sample(target, 0.31));
                feet[0].last = Some(a);
                push.handoff(2.16, &mut feet);
                let t = feet[1].swing.expect("first step").time;
                if push.elapsed > push.landing + 0.00001 {
                    assert_eq!(a.lift, 0.);
                    assert!(t > 0., "late transfer at {hz} Hz");
                    break;
                }
                assert_eq!(t, 0.);
            }
        }
    }

    #[test]
    fn linan_restarting_a_partial_walk_waits_for_the_real_front_contact() {
        // A brief interruption can resume the walking clip near sample
        // 33, when the left foot is still descending into heel strike.
        let stance = setup();
        let mut push = Push::new(stance, 0.68);
        for (index, left) in [0.122, 0.154, 0.144, 0.112, 0.069, 0.024, 0.012, 0.0]
            .into_iter()
            .enumerate()
        {
            let mut feet = stance.map(|c| Plant {
                last: Some(c),
                ..default()
            });
            feet[0].last.as_mut().unwrap().lift = left;
            push.advance(1. / 30., 1.42, &mut feet);
            let other = feet[1].swing.expect("finish the release in time");
            if left > 0. {
                assert_eq!(other.time, 0., "lost support at {index}");
            } else {
                assert!(other.time > 0.);
            }
        }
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
                        let active = push.advance(1. / hz as f32, speed, &mut feet);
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
