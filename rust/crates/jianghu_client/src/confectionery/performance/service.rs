//! Retain gestures between turns without retaining an order.
use super::super::{Counter, cue, expression, grip, grip_at};
use super::{Beat, Carry, Performer, Sale, SimWorld, ease, point, shop};
use bevy::prelude::Vec3;

// A reply is visible in more than one shot. Remember the actual offer
// that evoked it, in simulation ticks. Never extend the invitation or
// repeat Zhang's words once an order has been accepted.
#[derive(Default)]
pub(super) struct Reply {
    offer: Option<(usize, u64)>,
    pub(super) nod: f32,
}

impl Reply {
    fn time(&mut self, cue: Counter, clock: u64, repeat: bool) -> Option<f32> {
        self.nod = 0.;
        let Some(id) = cue.seller.filter(|_| repeat) else {
            self.offer = None;
            return None;
        };
        match cue.phase {
            Sale::Quote => {
                self.offer = clock.checked_sub(u64::from(cue.elapsed)).map(|at| (id, at))
            }
            Sale::Align | Sale::Replate | Sale::Handover => {}
            _ => self.offer = None,
        }
        let (source, at) = self.offer?;
        let age = clock.saturating_sub(at);
        if source != id || clock < at || age >= 74 {
            self.offer = None;
            return None;
        }
        let t = age as f32;
        self.nod = 0.082 * (ease(t, 36., 49.) - ease(t, 51., 70.));
        Some(t)
    }
}

impl Performer {
    pub(in crate::confectionery) fn setting_down(&self, tick: u64) -> Option<Beat> {
        self.arm
            .dish
            .filter(|(when, _)| *when == tick)
            .map(|(_, b)| b)
    }
    /// Read once in the actor's expression pass. Closing the menu or
    /// redrawing a frozen tick cannot advance the reaction.
    pub(crate) fn face(&mut self, s: &SimWorld) -> ([f32; 10], f32) {
        let cue = cue(s);
        let mut face = expression(s, self.seller);
        let mut grip = grip(s, self.seller);
        if let Some(t) = self
            .reply
            .time(cue, s.tick, s.hero_build.pantry.lotus_receipts > 0)
            && cue.phase != Sale::Quote
        {
            if self.seller {
                // Keep the smile but release the mouth to the next line.
                let soft = 1. - ease(t, 32., 53.);
                face[1] = face[1].max(0.07 + 0.40 * soft);
                face[8] = face[8].max(0.15 * soft);
            } else {
                super::super::answer(&mut face, t);
            }
        }
        if self.seller {
            grip = grip.max(self.arm.releasing(cue, s.tick, s.pastry_plated()));
        }
        (face, grip)
    }
}

// An interrupted order ceases to exist immediately. Its last physical
// pose can still be put down. Never mutate the counter or retain stock.
#[derive(Default)]
pub(super) struct ServiceArm {
    invitation: f32,
    turn: f32,
    hurry: f32,
    working: Option<(u64, Beat, Carry)>,
    dish: Option<(u64, Beat)>,
}

impl ServiceArm {
    // An immediate second visit can shorten the retreat. Keep the
    // time gained on that visit even if it is cancelled in turn.
    fn tempo(&self, cue: Counter) -> f32 {
        let price = f32::from(jianghu_sim::sim::confection::PRICE_TICK);
        if cue.phase == Sale::Quote {
            self.hurry.max((f32::from(cue.elapsed) / price).min(1.))
        } else {
            self.hurry
        }
    }

    fn withdrawal(&self, cue: Counter, clock: u64, plated: bool) -> Option<(Beat, Carry, f32)> {
        if matches!(cue.phase, Sale::Replate | Sale::Handover | Sale::Thanks) {
            return None;
        }
        let (last, mut pose, mut hand) = self.working?;
        let age = clock.checked_sub(last)? as f32;
        // A refill taken off its paper before the plate tick has to
        // go back into that very paper. A slid saucer stays horizontal.
        let arc = pose
            .replate
            .map_or(0., |r| if plated { 0. } else { r.progress });
        let hold = if arc > 0. {
            6. + 18. * arc.sqrt()
        } else if pose.slide > 0. {
            6. + 14. * pose.slide.sqrt()
        } else {
            0.
        };
        let t = age + self.tempo(cue) * hold;
        if t >= hold + 30. {
            return None;
        }
        let release = (t - hold).max(0.);
        if hold > 0. {
            let back = ease(t, 0., hold);
            if let Some(r) = &mut pose.replate {
                r.put_back(back);
                hand = Carry::sell(pose);
            } else {
                let home = point(shop::PLATE_X, shop::CASE_TOP, shop::PLATE_START);
                let shift = (home - pose.plate) * back;
                hand.point += shift;
                pose.plate += shift;
                pose.slide *= 1. - back;
            }
        }
        Some((pose, hand, release))
    }

    fn releasing(&self, cue: Counter, clock: u64, plated: bool) -> f32 {
        self.withdrawal(cue, clock, plated)
            .map_or(0., |(pose, _, t)| {
                grip_at(pose, true) * (1. - ease(t, 0., 10.))
            })
    }

    pub(super) fn sample(
        &mut self,
        cue: Counter,
        beat: Beat,
        plated: bool,
        tick: u64,
        dt: f32,
    ) -> (Beat, Carry) {
        self.dish = None;
        let invite = match cue.phase {
            Sale::Quote => ease(f32::from(cue.elapsed), 6., 28.),
            Sale::Align | Sale::Replate => 1.,
            Sale::Handover if cue.elapsed < 30 => self.invitation,
            _ => 0.,
        };
        let serving = matches!(cue.phase, Sale::Align | Sale::Replate | Sale::Handover);
        self.turn = (self.turn + dt * if serving { 2.5 } else { -2.5 }).clamp(0., 1.);
        let turn = ease(self.turn, 0., 1.);
        self.invitation += (invite - self.invitation) * (1. - (-11. * dt).exp());
        if self.invitation < 0.0001 {
            self.invitation = 0.
        }
        let carry = Carry::sell(beat).present(self.invitation, plated, turn);
        if matches!(cue.phase, Sale::Replate | Sale::Handover | Sale::Thanks) {
            self.hurry = 0.;
            self.working = (beat.chef > 0.).then_some((tick, beat, carry));
            return (beat, carry);
        }
        let Some((mut pose, previous, t)) = self.withdrawal(cue, tick, plated) else {
            self.working = None;
            return (beat, carry);
        };
        self.hurry = self.tempo(cue);
        if let Some(r) = &mut pose.replate {
            r.pinch *= 1. - ease(t, 0., 8.);
        }
        // Independently of an interruption, the plate and its contents
        // are shown only if the current kitchen still owns them.
        self.dish = Some((tick, pose));
        // Let an earlier lean follow the withdrawing arm rather
        // than retracting the shoulder while the fingers are low.
        let back = ease(t, 5., 24.);
        let unwind = ease(t, 10., 28.);
        let rest = ease(t, 14., 30.);
        let open = Carry::sell(beat).present(1., plated, turn);
        let lift = 0.092 * ease(t, 0., 10.) * (1. - ease(t, 14., 25.));
        let wrist = previous.wrist().lerp(open.wrist(), back) + Vec3::Y * lift;
        let hand = previous.hand.slerp(open.hand, unwind);
        let reach = previous.reach + (carry.reach - previous.reach) * rest;
        pose.chef *= 1. - ease(t, 5., 24.);
        let tray = previous.tray * (1. - unwind);
        (
            pose,
            Carry {
                point: wrist,
                hand,
                offset: Vec3::ZERO,
                reach,
                tray,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::default;

    #[test]
    fn qinghe_wrist_releases_the_same_piece_before_returning_to_idle() {
        use jianghu_sim::sim::confection::PLATE_TICK;
        for stock_at_pickup in 1..=9 {
            for stop in [17, 37, 38, 39, 48, 52, 65, 71, 72, 73, 90] {
                let plated = stop >= PLATE_TICK;
                let mut service = ServiceArm {
                    invitation: 1.,
                    turn: 1.,
                    ..default()
                };
                let counter = Counter {
                    phase: Sale::Replate,
                    elapsed: stop,
                    stock_at_pickup,
                    ..default()
                };
                let beat = Beat::new(counter);
                let dt = 1. / 60.;
                let (_, c) = service.sample(counter, beat, plated, 200, dt);
                let start = c.wrist();
                let mut prev = c;
                let mut last = beat.replate.unwrap();
                let reset = Counter::default();
                let neutral = Beat::new(reset);
                let mut raised = false;
                for t in 1..=54 {
                    let curl = service.releasing(reset, 200 + t, plated);
                    let (pose, c) = service.sample(reset, neutral, plated, 200 + t, dt);
                    let (_, paused) = service.sample(reset, neutral, plated, 200 + t, 0.);
                    assert_eq!(c.wrist(), paused.wrist());
                    assert_eq!(c.hand, paused.hand);
                    assert_eq!(c.reach, paused.reach);
                    // After blending back to the animated idle there is
                    // no wrist constraint. A zero-weight goal is unused.
                    if c.reach <= 0.0001 && prev.reach < 0.02 {
                        assert!(service.dish.is_none() || t > 45);
                        prev = c;
                        continue;
                    }
                    let step = c.wrist().distance(prev.wrist());
                    assert!(
                        step < 0.042,
                        "stock {stock_at_pickup} stop {stop} t{t} step {step}"
                    );
                    assert!(prev.hand.angle_between(c.hand) < 0.30, "stop {stop} t{t}");
                    if t == 1 {
                        assert!(
                            start.distance(c.wrist()) < 0.005,
                            "first frame {} stop {stop}",
                            start.distance(c.wrist())
                        );
                    }
                    if t < 12 {
                        assert!(c.reach > 0.995);
                    }
                    if let Some(r) = pose.replate {
                        assert_eq!(r.slot, last.slot);
                        assert!(r.progress <= last.progress);
                        if plated {
                            assert_eq!(r.progress, 1.);
                        }
                        if !plated && r.progress > 0. {
                            assert_eq!(curl, 1.);
                            assert_eq!(r.pinch, 1.);
                            let normal = Carry::sell(pose);
                            assert!(normal.wrist().distance(c.wrist()) < 1e-5);
                        }
                        if r.progress == if plated { 1. } else { 0. } {
                            raised |= c.wrist().y > Carry::sell(pose).wrist().y + 0.048;
                        }
                        last = r;
                    } else {
                        assert!(service.dish.is_none());
                        assert_eq!(curl, 0.);
                    }
                    prev = c;
                }
                assert!(raised);
                assert_eq!(last.progress, if plated { 1. } else { 0. });
                assert!(service.working.is_none());
                assert!(prev.reach < 0.01);
            }
        }
    }

    #[test]
    fn qinghe_early_exit_brings_the_plate_back_once_at_different_frame_rates() {
        for stop in [35, 43, 58, 70, 85, 107] {
            for hz in [20, 30, 60, 120] {
                for invite_again in [false, true] {
                    let mut server = Performer::new(true);
                    let from = Counter {
                        phase: Sale::Handover,
                        elapsed: stop,
                        ..default()
                    };
                    let beat = Beat::new(from);
                    let start = beat.plate;
                    let home = Beat::new(Counter::default()).plate;
                    let mut prev = start;
                    server.arm.sample(from, beat, true, 100, 0.);
                    let mut prior = 0;
                    for i in 1..=hz {
                        let age = i * 60 / hz;
                        let mut cue = Counter::default();
                        if invite_again && age >= 2 {
                            cue.phase = Sale::Quote;
                            cue.elapsed = (age - 2) as u16;
                        }
                        assert!(server.setting_down(100 + age + 1).is_none());
                        let (b, c) = server.arm.sample(
                            cue,
                            Beat::new(cue),
                            true,
                            100 + age,
                            (age - prior) as f32 / 60.,
                        );
                        let now = server
                            .setting_down(100 + age)
                            .unwrap_or_else(|| Beat::new(cue))
                            .plate;
                        assert_eq!(now, b.plate);
                        assert_eq!(now.y, home.y);
                        assert_eq!(now.x, home.x);
                        assert!(now.distance(home) <= prev.distance(home) + 0.00001);
                        if now.distance(home) > 0.00001 {
                            let expected = Carry::sell(b);
                            assert!(expected.wrist().distance(c.wrist()) < 0.00001);
                        }
                        if prior == age {
                            assert_eq!(now, prev);
                        }
                        if invite_again && age >= 32 {
                            assert!(server.arm.working.is_none())
                        }
                        (prev, prior) = (now, age);
                    }
                    assert_eq!(prev, home);
                    assert!(server.arm.dish.is_none());
                }
            }
        }
    }

    #[test]
    fn qinghe_the_earliest_confirmation_allows_an_answer_only_for_the_same_seller() {
        let mut reply = Reply::default();
        let mut c = Counter {
            phase: Sale::Quote,
            elapsed: 29,
            seller: Some(6),
            ..default()
        };
        let _ = reply.time(c, 229, true);
        for (t, phase) in [
            (31, Sale::Align),
            (35, Sale::Replate),
            (48, Sale::Replate),
            (53, Sale::Handover),
        ] {
            c.phase = phase;
            assert_eq!(reply.time(c, 200 + t, true), Some(t as f32));
            let nod = reply.nod;
            if t == 48 {
                assert!(nod > 0.08)
            }
            reply.time(c, 200 + t, true);
            assert_eq!(nod, reply.nod);
        }
        assert!(reply.time(c, 274, true).is_none());
        assert_eq!(reply.nod, 0.);
        c.phase = Sale::Quote;
        assert!(reply.time(c, 329, false).is_none());
        for (phase, id) in [
            (Sale::Ready, Some(6)),
            (Sale::ShortOfCash, Some(6)),
            (Sale::Align, Some(7)),
            (Sale::Align, None),
        ] {
            let _ = reply.time(c, 429, true);
            assert!(
                reply
                    .time(
                        Counter {
                            phase,
                            seller: id,
                            ..c
                        },
                        448,
                        true
                    )
                    .is_none()
            );
            assert_eq!(reply.nod, 0.);
        }
    }

    #[test]
    fn qinghe_offer_uses_the_displayed_terms_even_before_the_price_and_during_a_refusal() {
        let mut arm = ServiceArm::default();
        let mut c = Counter {
            phase: Sale::Quote,
            ..default()
        };
        for t in 0..=29 {
            c.elapsed = t;
            arm.sample(c, Beat::new(c), true, u64::from(t), 1. / 60.);
        }
        assert!(arm.invitation > 0.7);
        let beat = Beat::new(c);
        for reason in [Sale::ShortOfCash, Sale::SoldOut, Sale::Unable] {
            c.phase = reason;
            let mut now = ServiceArm {
                invitation: arm.invitation,
                ..default()
            };
            for t in 30..=65 {
                let before = now.invitation;
                now.sample(c, beat, false, t, 1. / 60.);
                assert!(before > now.invitation);
            }
            assert!(now.invitation < 0.002);
        }
    }

    #[test]
    fn qinghe_withdrawing_does_not_reverse_when_another_customer_walks_away() {
        for cancel_at in 5..=30 {
            let mut arm = ServiceArm {
                invitation: 1.,
                turn: 1.,
                ..default()
            };
            let take = Counter {
                phase: Sale::Replate,
                elapsed: 71,
                stock_at_pickup: 1,
                ..default()
            };
            arm.sample(take, Beat::new(take), false, 40, 0.);
            let mut last = 1.;
            let mut grip = 1.;
            for t in 1..=56 {
                let c = if (2..cancel_at).contains(&t) {
                    Counter {
                        phase: Sale::Quote,
                        elapsed: t - 2,
                        ..default()
                    }
                } else {
                    Counter::default()
                };
                let now = 40 + u64::from(t);
                let curl = arm.releasing(c, now, false);
                let (b, _) = arm.sample(c, Beat::new(c), false, now, 1. / 60.);
                let position = b.replate.map_or(0., |r| r.progress);
                assert!(position <= last && curl <= grip, "{cancel_at} at {t}");
                (last, grip) = (position, curl);
            }
            assert_eq!((last, grip), (0., 0.));
        }
    }
}
