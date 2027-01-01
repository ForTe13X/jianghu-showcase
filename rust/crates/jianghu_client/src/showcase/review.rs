//! Reproducible, real-time reviews. Camera direction is the only cut.
//! No actor staging, progress flags, injected clips, or coordinate overrides.
use super::{
    ArchVizPose, CinemaScopeState, PlayerIntent, ShowcaseDirector, ShowcaseStep, SimWorld,
    capture_schedule::{COUNTER, CaptureSchedule, PASSAGE, RESIDENT, RETURN},
};
use jianghu_world::{WorldRegionId, linan as lake};

pub(super) const WEST_FRAMES: u32 = 1_280;
pub(super) const RESIDENT_FRAMES: u32 = 465;
pub(super) const SHOP_FRAMES: u32 = 660;

impl ShowcaseDirector {
    /// One exposure per simulation step. Hold input on the second
    /// exposure just as the 30 Hz path does on its second substep.
    /// Sampling the movement controller again could move the character
    /// even when both takes start at the same place.
    pub(super) fn qinghe_study(&mut self, tick: u32, world: &SimWorld) -> ShowcaseStep {
        use jianghu_world::qinghe as shop;
        let f = tick / 2;
        let mut shot = self.qinghe_shop(f, world, true);
        if tick.is_multiple_of(2) {
            self.shop_hold = shot.intent.held_only();
            shot.keyframe_name = None;
        } else {
            shot.intent = self.shop_hold;
        }
        // The reverse angle stays in the east passage. These are fixed
        // lenses and marks. They never change the approach or the acting.
        let x = shop::X as f32 * 0.001;
        let z = shop::Z as f32 * 0.001;
        let portrait = camera(
            [x + 0.627, 1.603, z + 0.354],
            [x - 0.044, 1.563, z - 0.639],
            24.7,
        );
        let reverse = match f {
            149..188 | 243..318 | 417..445 | 524..600 => portrait,
            // Keep Zhang on the right when the buyer steps back and
            // approaches again. The tea flag stays on the far side.
            188..243 => dolly(
                camera(
                    [x + 2.19, 2.87, z + 3.58],
                    [x - 0.081, 1.143, z + 0.878],
                    41.,
                ),
                camera(
                    [x + 1.77, 2.13, z + 1.395],
                    [x - 0.09, 1.31, z + 0.191],
                    41.8,
                ),
                f,
                215,
                244,
            ),
            // The end of the lane is busy. Look past the buyer's back
            // to separate his profile from the approaching residents.
            318..342 => camera(
                [x + 1.59, 1.87, z + 1.294],
                [x - 0.075, 1.385, z + 0.057],
                41.7,
            ),
            342..387 => camera(
                [x + 0.470, 1.483, z - 0.132],
                [x - 0.175, 1.102, z - 0.066],
                34.,
            ),
            387..417 => {
                crate::confectionery::lens::taste(x, z, f32::from(world.counter.elapsed) + 1., true)
            }
            _ => return shot,
        };
        self.review_camera(&mut shot, reverse);
        shot
    }

    /// Repeat customer, same start and cadence as the street study. The
    /// second order must be taken from the case, even after walking away.
    pub(super) fn qinghe_return(&mut self, tick: u32, world: &SimWorld) -> ShowcaseStep {
        if tick < 298 {
            return self.qinghe_study(tick, world);
        }
        let mut step = review(tick, RETURN, "清河 · 回头客");
        let z = world.player.z_mm;
        step.intent.move_z = match tick {
            636..682 => advance(7_750 - z, 760),
            695..744 => -advance(z - 6_342, 760),
            1196.. => advance(9_020 - z, 760),
            _ => 0,
        };
        step.intent.aim_z = if step.intent.move_z > 0 { 1000 } else { -1000 };
        step.intent.interact_pressed = matches!(tick, 298 | 372 | 752 | 807);
        let x = jianghu_world::qinghe::X as f32 * 0.001;
        self.review_camera(
            &mut step,
            dolly(
                camera([x + 2.425, 3.02, 8.802], [x - 0.16, 1.226, 6.157], 42.5),
                camera([x + 3.28, 2.83, 9.73], [x - 0.02, 1.12, 7.24], 48.),
                tick,
                1196,
                1308,
            ),
        );
        step
    }

    pub(super) fn qinghe_shop(&mut self, f: u32, world: &SimWorld, close: bool) -> ShowcaseStep {
        use jianghu_world::qinghe as shop;
        let mut step = review(f, COUNTER, "清河 · 张掌柜的荷花酥");
        let p = &world.player;
        // No teleport, direct clock edits or staged NPC commands.

        let intent = &mut step.intent;
        // Calibrated to W15-1's `<= 15.6 m/s²` C1 startup ramp & 4-gear analog stick ladder so
        // the buyer reaches Zhang's counter on the exact same script cues (`f = 149, 243, 318, 524`).
        if f < 7 {
            intent.move_z = advance(shop::STREET_Z - p.z_mm, 1000);
        } else if f < 131 {
            intent.move_x = advance(shop::X - 215 - p.x_mm, if f < 122 { 1000 } else { 780 });
        } else if (131..148).contains(&f) {
            intent.move_z = -advance(p.z_mm - 6_428, 880);
        } else if (188..213).contains(&f) || (459..482).contains(&f) || f >= 600 {
            intent.move_z = advance((if f < 600 { 7_789 } else { 9_020 }) - p.z_mm, 820);
        } else if (216..241).contains(&f) || (495..521).contains(&f) {
            intent.move_z = -advance(p.z_mm - 6_342, 820);
        }
        if f >= 120 {
            intent.aim_x = 0;
            intent.aim_z = if intent.move_z > 0 { 1000 } else { -1000 };
        }
        intent.interact_pressed = matches!(f, 149 | 243 | 318 | 524);
        if close {
            let x = p.x_mm as f32 * 0.001;
            let z = p.z_mm as f32 * 0.001;
            let at = shop::X as f32 * 0.001;
            // Track far enough down the arcade to see the arrival. The
            // previous hard cut to the empty stall lost the runner for
            // more than half a second. Both film cameras ride this rail.
            let street = street_camera(f, x, z);
            let pair = camera([at - 1.76, 2.72, 8.14], [at - 0.132, 1.228, 5.901], 41.3);
            let side = camera([at - 1.82, 2.78, 8.9], [at - 0.128, 1.177, 6.26], 42.5);
            let close = camera([at - 1.243, 2.072, 7.411], [at - 0.124, 1.312, 5.712], 40.8);
            let leave = camera([at + 2.425, 3.02, 8.802], [at - 0.16, 1.226, 6.157], 42.5);
            let pose = match f {
                0..118 => street,
                118..148 => dolly(street, pair, f, 118, 148),
                148..182 => pair,
                182..208 => dolly(pair, side, f, 182, 208),
                208..217 => side,
                217..244 => dolly(side, close, f, 217, 244),
                244..445 => close,
                445..596 => leave,
                _ => dolly(
                    leave,
                    camera([at + 3.28, 2.83, 9.73], [at - 0.02, 1.12, 7.24], 48.),
                    f,
                    596,
                    654,
                ),
            };
            self.review_camera(&mut step, pose);
        } else {
            self.cinema_override = None;
            step.target_zoom = 1.;
        }
        step
    }
}

// Swing past the row of customers by the brazier before settling
// behind the runner. Keep the radius constant to avoid a false push
// into the crowd. The ordinary camera remains under player control.
fn street_camera(f: u32, x: f32, z: f32) -> ArchVizPose {
    let u = (f as f32 / 38.).min(1.);
    let side = 1. - u * u * (3. - 2. * u);
    let (sin, cos) = (0.72 * side).sin_cos();
    camera(
        [
            x - 3.41 * cos + 1.03 * sin,
            2.92 + 0.38 * side,
            z + 1.03 * cos + 3.41 * sin,
        ],
        [x + 0.48, 1.13, z - 0.14],
        42.,
    )
}

fn advance(remaining: i32, limit: i32) -> i16 {
    if remaining <= 0 {
        0
    } else {
        (remaining * 2).clamp(140, limit) as i16
    }
}

fn dolly(a: ArchVizPose, b: ArchVizPose, frame: u32, first: u32, last: u32) -> ArchVizPose {
    use bevy::prelude::Vec3;
    let u = (frame.saturating_sub(first) as f32 / (last - first) as f32).min(1.);
    let t = u * u * (3. - 2. * u);
    let blend = |p, q| Vec3::from_array(p).lerp(Vec3::from_array(q), t).to_array();
    camera(
        blend(a.eye_pos, b.eye_pos),
        blend(a.look_target, b.look_target),
        a.fov_deg + (b.fov_deg - a.fov_deg) * t,
    )
}

fn camera(eye_pos: [f32; 3], look_target: [f32; 3], fov_deg: f32) -> ArchVizPose {
    ArchVizPose {
        eye_pos,
        look_target,
        fov_deg,
    }
}

// Use openings in the real canopy. The camera never moves a lamp or
// changes the roof. The heading comes from the same boat the passenger
// is riding. The approach and the last two shots have different scales.
fn through_canopy(frame: u32, world: &SimWorld) -> ArchVizPose {
    use bevy::prelude::Vec3;
    let boat = &world.festivals.lantern_boats[0];
    let angle = f32::from(boat.progress_bps) * std::f32::consts::TAU / 10_000.;
    let (s, c) = angle.sin_cos();
    let bow = Vec3::new(c, 0., -s);
    let water_side = Vec3::new(-s, 0., -c);
    let (x, y, z) = jianghu_sim::festivals::eval_lantern_boat_deck_mm(boat);
    let deck = Vec3::new(x as f32, y as f32, z as f32) / 1000.;
    let p = &world.player;
    let feet = Vec3::new(p.x_mm as f32, p.elevation_mm as f32, p.z_mm as f32) / 1000.;
    let (eye, aim, fov) = if frame < 346 {
        // Across the threshold. See the eyes before the turn to the bow.
        let t = (frame - 257) as f32 / 89.;
        // Push along the open side. Stay inboard of the bow post so it
        // cannot cross the hand lamp as the deck turns away. Keep enough
        // parallax to separate the head from the folding gangway.
        let u = ((frame as f32 - 286.) / 59.).clamp(0., 1.);
        let turn = u * u * (3. - 2. * u);
        (
            deck + water_side * (3.99 - 2.95 * t + 0.19 * turn)
                + bow * (0.74 + 0.17 * t + 0.18 * turn)
                + Vec3::Y * (1.82 - 0.36 * t),
            feet + Vec3::Y * (0.968 + 0.365 * turn) + bow * (0.055 + 0.115 * t),
            53.0,
        )
    } else if frame < 435 {
        // Ease across the open side, holding the far arch against the
        // motion of the hull. Never align with a post in this interval.
        let t = (frame - 346) as f32 / 89.;
        let offset = (124.0_f32 - 63. * t).to_radians();
        let bearing = bow * offset.cos() + water_side * offset.sin();
        (
            deck + bearing * (10.8 - 0.95 * t) + Vec3::Y * (2.83 - 0.55 * t),
            feet + Vec3::Y * 0.95 + bow * (0.46 - 0.28 * t),
            26.5,
        )
    } else {
        // Look up slightly through the forward opening. Keep the
        // procession on the arch below the passenger's hairline.
        let t = (frame - 435) as f32 / 45.;
        (
            deck + bow * (1.79 - 0.32 * t)
                + water_side * (0.23 - 0.25 * t)
                + Vec3::Y * (1.455 - 0.016 * t),
            feet + Vec3::Y * (1.555 + 0.035 * t) + water_side * 0.051,
            31.0,
        )
    };
    camera(eye.to_array(), aim.to_array(), fov)
}

fn review(frame: u32, schedule: CaptureSchedule, caption: &'static str) -> ShowcaseStep {
    ShowcaseStep {
        intent: PlayerIntent::default(),
        caption,
        target_zoom: 1.16,
        target_orbit_rad: 0.,
        time_of_day: 0.46,
        day_number: 1,
        camera_focus_override: None,
        teleport_mm: None,
        teleport_floor: None,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage: false,
        world_map_view: None,
        keyframe_name: schedule.keyframe(frame),
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

impl ShowcaseDirector {
    fn review_camera(&mut self, step: &mut ShowcaseStep, pose: ArchVizPose) {
        self.cinema_override = Some(CinemaScopeState {
            active: true,
            hud_clean: true,
            // Review lenses focus on the subject being followed, which can be
            // tens of metres from the player. The lens aim point is on-axis.
            dof_focal_override: Some(
                bevy::prelude::Vec3::from_array(pose.eye_pos)
                    .distance(bevy::prelude::Vec3::from_array(pose.look_target)),
            ),
            title_card: None,
        });
        step.archviz_pose = Some(pose);
    }

    pub(super) fn west_lake(&mut self, f: u32, world: &SimWorld) -> ShowcaseStep {
        let mut step = review(f, PASSAGE, "临安西湖 · 苏堤过桥");
        let p = &world.player;
        if f == 0 {
            step.intent.set_weather = Some(0);
        }
        // Board and disembark through the same action as in the live client.
        // Calibrated to W15-1's `<= 15.6 m/s²` C1 startup ramp & `6.0 m/s` sprint speed (`69` frames = `138` ticks).
        if f < 69 {
            step.intent.move_x = -1000;
        }
        if f == 86 || f == 500 {
            step.intent.interact_pressed = true;
        }
        // Ease the stick over the final 1.25 m to account for W15-1 braking inertia (`<= 15 m/s²`),
        // settling squarely onto the Su Causeway spine (`lake::X`) before turning north onto the arch.
        if (869..948).contains(&f) {
            let err = lake::X - p.x_mm;
            step.intent.move_x = if err > 1_250 {
                1000
            } else if err > 280 {
                380
            } else if err < -60 {
                -260
            } else {
                0
            };
            // Gently sidestep onto the adjacent clear causeway strip if a companion or resident
            // is directly ahead on `RETURN_Z` while accelerating under W15-1's C1 ramp.
            let ahead_blocked = err > 280
                && world
                    .companion_squad
                    .members
                    .iter()
                    .filter(|m| m.recruited)
                    .map(|m| (m.x_mm, m.z_mm))
                    .chain(
                        world
                            .life_sim
                            .regional_citizens
                            .iter()
                            .filter(|r| r.region == WorldRegionId::LinanWestLake)
                            .map(|r| (r.x_mm, r.z_mm)),
                    )
                    .any(|(ox, oz)| {
                        let dx = ox - p.x_mm;
                        let dz = (oz - p.z_mm).abs();
                        (0..=1_450).contains(&dx) && dz < 880
                    });
            if ahead_blocked {
                step.intent.move_z = if p.z_mm <= lake::RETURN_Z + 550 {
                    340
                } else {
                    -340
                };
            }
        }
        if f >= 950 && p.z_mm > lake::Z - 16_650 {
            step.intent.move_z = -695;
        }
        let y = p.elevation_mm as f32 * 0.001;
        let z = p.z_mm as f32 * 0.001;
        let x = lake::X as f32 * 0.001;
        let pose = match f {
            0..57 => {
                let t = f as f32 / 57.;
                camera(
                    [x - 22. + 2.6 * t, 10.8 - 1.6 * t, 2209.],
                    [x + 1., 3.1, 2196.],
                    41.,
                )
            }
            57..203 => return step,
            203..257 => {
                let t = (f - 203) as f32 / 143.;
                camera(
                    [x - 20.7 + t, 4.85 - 0.95 * t, 2198.3 - 2.4 * t],
                    [x - 14., 2.5, z - 0.52],
                    34.,
                )
            }
            257..480 => through_canopy(f, world),
            480..588 => return step,
            588..647 => {
                // Back alongside the wharf. Keep the hinge in the right
                // half of the picture while the plank drops. Look from
                // outside the bow through the real end of the canopy.
                use bevy::prelude::Vec3;
                let t = (f - 588) as f32 / 59.;
                let boat = &world.festivals.lantern_boats[0];
                let tf = crate::m76_atmosphere_wildlife::lake_skiff_transform(
                    boat,
                    world.tick as f32 / 60.,
                );
                let deck = tf.transform_point(Vec3::Y * (lake::SKIFF_FLOOR as f32 * 0.001));
                let eye = deck + *tf.forward() * (7.8 - 1.1 * t) - *tf.right() * (0.34 + 0.40 * t)
                    + Vec3::Y * (1.66 - 0.28 * t);
                let aim = deck + Vec3::Y * 1.06 + *tf.right() * (1.23 - 0.53 * t);
                camera(eye.to_array(), aim.to_array(), 35.)
            }
            647..715 => {
                // Cut on the first step, once the passage is open.
                // Retreat down the plank before turning out to the side.
                let t = (f - 647) as f32 / 68.;
                let turn = t * t * (3. - 2. * t);
                camera(
                    [
                        x - 13.36 + 3.52 * turn,
                        y + 1.51 + 1.52 * turn,
                        z + 4.86 - 1.82 * turn,
                    ],
                    [x - 14., y + 0.95, z + 0.12],
                    39. - 2. * turn,
                )
            }
            715..993 => return step,
            993..1085 => {
                let t = (f - 993) as f32 / 92.;
                camera(
                    // Stay on the water side of the cloth standard at
                    // X - 8.66 m. Clear the stone lantern at Z + 3.7 m.
                    [x - 7.64 + 0.78 * t, 5.86 - 1.32 * t, z + 1.82 - 1.55 * t],
                    [x, y + 0.76, z - 0.54],
                    38.,
                )
            }
            // Start low enough to see the merchant on the far slope.
            // Rise above the first companion as the two silhouettes pass.
            1085..1181 => dolly(
                camera(
                    [x + 0.67, y + 2.15, z + 3.53],
                    [x + 0.40, y + 0.81, z - 0.26],
                    49.,
                ),
                camera(
                    [x + 0.43, y + 2.78, z + 3.15],
                    [x + 0.36, y + 0.705, z - 0.26],
                    49.,
                ),
                f,
                1085,
                1146,
            ),
            _ => {
                // Turn with the runner as the bridge falls away. The
                // party still needs space on the left when the traveller
                // stops on the terrace, about six metres past the cut.
                let elapsed = (f - 1181) as f32;
                let t = elapsed / 99.;
                let fall = (elapsed / 33.).min(1.);
                let drop = fall * fall * (3. - 2. * fall);
                // Pan at walking speed until braking, then lose that
                // speed over 32 frames. Finish the arc as the others arrive.
                let brake = (elapsed - 46.).clamp(0., 32.);
                let travel = elapsed.min(78.) - brake * brake / 64.;
                // The last companion is still high on the bridge at
                // the stop. Stay close to head height so all three
                // followers share the frame with the traveller.
                camera(
                    [x + 3.4 + 1.5 * t, 2.73 + 0.09 * t, 2181.7 - 0.5 * t],
                    [
                        x - 0.86 + 1.07 * t,
                        2.85 - 0.35 * drop,
                        2190.28 - 0.1 * travel,
                    ],
                    44.,
                )
            }
        };
        self.review_camera(&mut step, pose);
        step
    }

    pub(super) fn lake_resident(&mut self, f: u32, world: &SimWorld) -> ShowcaseStep {
        let mut step = review(f, RESIDENT, "临安 · 顾画舫过苏堤");
        let Some(r) = world.life_sim.regional_citizens.iter().find(|r| r.id == 27) else {
            return step;
        };
        let [x, y, z] = [r.x_mm, r.y_mm, r.z_mm].map(crate::actors::m);
        step.camera_focus_override = Some([x, z]);
        let dir = if x < lake::X as f32 * 0.001 {
            -1.0
        } else {
            1.0
        };
        let pose = match f {
            0..84 => return step,
            84..192 => camera(
                [x + 5.55, y + 2.42, z + dir * 2.3],
                [x, y + 0.88, z + dir * 0.42],
                30.,
            ),
            192..316 => {
                let t = (f - 192) as f32 / 124.;
                camera(
                    // Track toward Gu's lane as he nears the crest. This
                    // keeps the ochre flag to camera right of the brim.
                    [x + 1.25 - 0.76 * t, y + 1.50, z + dir * (2.70 - 0.20 * t)],
                    [x - 0.14, y + 1.455, z],
                    32.,
                )
            }
            // The oncoming scholar first enters the opposite lane here.
            // Stay on the boatman's side of the action until the glance ends.
            316..378 => camera(
                [x + 0.55, y + 1.50, z + dir * 4.25],
                [x + 0.78, y + 1.43, z],
                23.,
            ),
            378..427 => camera(
                [x + 3.4, y + 3.05, z - dir * 4.45],
                [x, y + 0.65, z + dir * 0.85],
                36.,
            ),
            _ => return step,
        };
        self.review_camera(&mut step, pose);
        step
    }
}

// Only the historical 900-frame festival montage compresses the boat trip.
// The two field reviews above always use the normal simulation cadence.
pub(crate) fn prepare_festival_trip(sim: &mut SimWorld, fps: u32) {
    arrive_west_lake(sim);
    for t in 0..172 {
        sim.step(PlayerIntent {
            move_x: if t < 138 { -1000 } else { 0 },
            set_festival: (t == 0).then_some(2),
            ..Default::default()
        });
    }
    sim.step(PlayerIntent {
        interact_pressed: true,
        ..Default::default()
    });
    if fps <= 30 {
        for _ in 0..130 {
            sim.step(PlayerIntent::default());
        }
    } else {
        for _ in 0..450 {
            if sim.festivals.boat_ride.boarded_boat_idx.is_some() {
                break;
            }
            sim.step(PlayerIntent::default());
        }
        for _ in 0..450 {
            sim.step(PlayerIntent::default());
        }
    }
}

pub(crate) fn arrive_for_resident(sim: &mut SimWorld) {
    arrive_west_lake(sim);
    // Run the whole world up to Gu's shift. No teleport or resident edits.
    for _ in 0..3360 {
        sim.step(PlayerIntent::default());
    }
}

pub(crate) fn arrive_west_lake(sim: &mut SimWorld) {
    // Resolve the actual waypost action before asset warmup so frame zero
    // already has the correct streamed region and resident skeletons.
    sim.step(PlayerIntent {
        travel_region: Some(WorldRegionId::LinanWestLake as u8),
        ..Default::default()
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn qinghe_study_keeps_the_runner_on_screen_and_every_market_step_clear() {
        use bevy::prelude::Vec3;
        use jianghu_world::qinghe::{on_market, people_clear};
        let mut s = SimWorld::new(42, 100_000, 96, &jianghu_core::ContentRegistry::default());
        let mut director = ShowcaseDirector::new(ShowcaseKind::QingheStudy);
        let mut bridge_crossers = std::collections::BTreeSet::new();
        let mut positions = Vec::new();
        let mut steps = Vec::new();
        for f in 0..director.total_frames {
            let view = director.evaluate(f, &s);
            let start = (s.player.x_mm, s.player.z_mm);
            positions.clear();
            positions.extend(
                (0..s.agents.tier0_count).map(|i| (s.agents.rel_x_mm[i], s.agents.rel_z_mm[i])),
            );
            let t0 = positions.len();
            positions.extend(s.companion_squad.members.iter().map(|m| (m.x_mm, m.z_mm)));
            s.step(view.intent);
            let end = (s.player.x_mm, s.player.z_mm);
            assert!(s.scene.market_clear(start, end, 400, 0), "hero step {f}");
            if f < 296 {
                let shot = view.archviz_pose.unwrap();
                let eye = Vec3::from_array(shot.eye_pos);
                let forward = (Vec3::from_array(shot.look_target) - eye).normalize();
                let right = forward.cross(Vec3::Y).normalize();
                let up = right.cross(forward);
                for height in [0.97, 1.74] {
                    let offset =
                        Vec3::new(end.0 as f32 * 0.001, height, end.1 as f32 * 0.001) - eye;
                    let extent = offset.dot(forward) * (shot.fov_deg.to_radians() * 0.5).tan();
                    let u = offset.dot(right) / extent * (9. / 16.);
                    let v = offset.dot(up) / extent;
                    assert!(
                        extent > 0. && u.abs() < 0.90 && v.abs() < 0.745,
                        "framing {f} {height} {u} {v}"
                    );
                }
            }
            // Pin both crossings in the reported study. A different route
            // or a pause in front of an invisible wall cannot pass this.
            // Calibrated to W15-1's deterministic C1 startup-inertia ramp (`<= 15.6 m/s²`),
            // 4-gear analog stick ladder, and W20-4's live 12 mm RVO yield around passing
            // Long Street dawn pedestrians at `f = 130`.
            match f {
                102 => assert_eq!(end, (2791, 7162)),
                140 => assert_eq!(end, (6541, 7170)),
                245 => assert_eq!(end, (16924, 7170)),
                _ => {}
            }
            steps.clear();
            for (i, &a) in positions.iter().enumerate() {
                let b = if let Some(k) = i.checked_sub(t0) {
                    let m = &s.companion_squad.members[k];
                    assert!(m.recruited, "lost companion {k}");
                    if f == 756 {
                        let separation =
                            i64::from(m.x_mm - end.0).pow(2) + i64::from(m.z_mm - end.1).pow(2);
                        assert!(
                            separation <= 4_000 * 4_000,
                            "companion {k} missing at payment at {},{}",
                            m.x_mm,
                            m.z_mm
                        );
                    }
                    (m.x_mm, m.z_mm)
                } else {
                    if s.agents.ai_state[i] == jianghu_sim::AI_DEAD {
                        continue;
                    }
                    let b = (s.agents.rel_x_mm[i], s.agents.rel_z_mm[i]);
                    if a.1 < 12_500 && b.1 >= 12_500 && (-6_000..=-2_800).contains(&b.0) {
                        bridge_crossers.insert(i);
                    }
                    b
                };
                if !on_market(b.0, b.1) {
                    continue;
                }
                assert!(
                    s.scene.market_clear(a, b, 360, 0),
                    "step {f} person {i} {a:?} {b:?}"
                );
                assert!(
                    i64::from(b.0 - a.0).pow(2) + i64::from(b.1 - a.1).pow(2) <= 74 * 74,
                    "step {f} person {i} jumped from {a:?} to {b:?}"
                );
                assert!(people_clear(start, end, a, b, 760), "step {f} hero and {i}");
                for &(j, c, d) in &steps {
                    assert!(people_clear(a, b, c, d, 720), "step {f} {i} and {j}");
                }
                steps.push((i, a, b));
            }
        }
        assert!(bridge_crossers.len() >= 4, "{bridge_crossers:?}");
        assert_eq!(s.hero_build.pantry.lotus_receipts, 1);
        // Settled walkaway mark calibrated to W15-1's bounded braking deceleration (`<= 15 m/s²`).
        assert_eq!((s.player.x_mm, s.player.z_mm), (18_600, 9107));
    }

    #[test]
    fn qinghe_offscreen_errands_continue_after_the_purchase() {
        use jianghu_world::qinghe::traffic_area;
        // Keep the same customer in town for another 48 seconds. Three
        // people used to converge on one marker at the bridge, and the
        // west alley let a bare body pass but stopped a sleeve forever.
        let mut s = SimWorld::new(42, 100_000, 96, &jianghu_core::ContentRegistry::default());
        let mut director = ShowcaseDirector::new(ShowcaseKind::QingheStudy);
        let mut progress = vec![None; s.agents.tier0_count];
        let mut longest = 0;
        for f in 0..director.total_frames + 48 * 60 {
            let intent = if f < director.total_frames {
                director.evaluate(f, &s).intent
            } else {
                PlayerIntent::default()
            };
            s.step(intent);
            for resident in &s.life_sim.residents {
                let i = resident.agent_idx;
                let (x, z) = (s.agents.rel_x_mm[i], s.agents.rel_z_mm[i]);
                if !traffic_area(x, z)
                    || resident.wp_idx >= resident.wp_len
                    || s.agents.ai_state[i] == jianghu_sim::AI_DEAD
                {
                    progress[i] = None;
                    continue;
                }
                let goal = resident.waypoints[usize::from(resident.wp_idx)];
                let distance =
                    (i64::from(x - goal.0).pow(2) + i64::from(z - goal.1).pow(2)).isqrt();
                // Turning back and forth on one spot is not progress.
                if let Some((target, best, last)) = progress[i]
                    && goal == target
                    && distance + 200 >= best
                {
                    longest = longest.max(f - last);
                    assert!(
                        f - last < 6 * 60,
                        "step {f} resident {i} stuck at {x},{z} going to {goal:?}"
                    );
                } else {
                    progress[i] = Some((goal, distance, f));
                }
            }
        }
        eprintln!("Longest interval without advancing 200 mm: {longest} steps");
    }

    #[test]
    fn qinghe_return_walks_back_and_pays_only_after_each_handover() {
        use jianghu_sim::sim::confection::Sale::*;
        let mut s = SimWorld::new(42, 1200, 96, &jianghu_core::ContentRegistry::default());
        let mut d = ShowcaseDirector::new(ShowcaseKind::QingheReturn);
        let mut keys = 0;
        let mut actions = Vec::new();
        let purse = s.hero_build.copper_wen;
        let mut count = 0;
        for f in 0..d.total_frames {
            let frame = d.evaluate(f, &s);
            if let Some(key) = frame.keyframe_name {
                assert_eq!(key, format!("view_{keys:02}.png"));
                keys += 1;
            }
            assert!(frame.teleport_mm.is_none() && frame.teleport_floor.is_none());
            assert!(frame.intent.travel_region.is_none() && frame.archviz_pose.is_some());
            let before = s.counter.phase;
            s.step(frame.intent);
            if before != s.counter.phase {
                let after = s.counter.phase;
                actions.push(after);
                eprintln!(
                    "repeat {f} {after:?} buyer z{} reserve {}",
                    s.player.z_mm, s.counter.stock_at_pickup
                );
                if after == Thanks {
                    assert_eq!(before, Handover);
                    count += 1;
                }
                if after == Handover {
                    assert!(s.pastry_plated());
                }
                if matches!(after, Thanks | Ready | Replate) {
                    assert!(!s.pastry_plated());
                }
            }
            if f == 690 {
                assert!(s.player.z_mm >= 7750);
            }
            assert_eq!(u32::from(s.hero_build.pantry.lotus_receipts), count);
            assert_eq!(s.hero_build.copper_wen, purse - count * 38);
        }
        assert_eq!(
            actions,
            [
                Quote, Align, Handover, Thanks, Ready, Quote, Align, Replate, Handover, Thanks,
                Ready
            ]
        );
        assert_eq!(keys, 20);
        assert!(s.player.z_mm >= 9_020);
    }

    // A well-framed runner can still disappear behind a closer pedestrian.
    // Check the eye to both shoulders as well as the centre of the figure
    // against every standing person, including the traveller's own party.
    fn clear_opening(shot: &ArchVizPose, s: &SimWorld, frame: u32) {
        use bevy::prelude::{Vec2, Vec3, Vec3Swizzles};
        let eye = Vec3::from_array(shot.eye_pos);
        let at = Vec3::from_array(shot.look_target);
        let right = (at - eye).cross(Vec3::Y).normalize();
        let ground = |x: i32, z: i32| Vec2::new(x as f32, z as f32) * 0.001;
        let hero = ground(s.player.x_mm, s.player.z_mm);
        for (h, side) in [
            (0.2, 0.),
            (0.985, 0.),
            (1.77, 0.),
            (1.16, -0.218),
            (1.16, 0.218),
        ] {
            let ray = hero + right.xz() * side - eye.xz();
            let first = (eye.y - 1.95) / (eye.y - h);
            let check = |feet: Vec2| {
                let t = ((feet - eye.xz()).dot(ray) / ray.length_squared()).clamp(first, 1.);
                assert!(
                    (eye.xz() + t * ray).distance(feet) > 0.33,
                    "runner hidden at {frame}, height {h}, side {side} by {feet:?}"
                );
            };
            let a = &s.agents;
            for i in 0..a.tier0_count {
                if a.hp[i] != 0 && a.ai_state[i] != jianghu_sim::AI_DEAD {
                    check(ground(a.rel_x_mm[i], a.rel_z_mm[i]));
                }
            }
            for member in &s.companion_squad.members {
                if member.recruited {
                    check(ground(member.x_mm, member.z_mm));
                }
            }
        }
    }

    #[test]
    fn qinghe_three_views_share_a_real_approach_walkaway_handover_and_revisit() {
        use jianghu_sim::sim::confection::Sale;
        let run = |kind| {
            let mut s = SimWorld::new(42, 1200, 96, &jianghu_core::ContentRegistry::default());
            let mut d = ShowcaseDirector::new(kind);
            let mut hashes = Vec::new();
            let mut keys = 0;
            let mut last = Sale::Ready;
            let mut actions = Vec::new();
            let per_frame = if kind == ShowcaseKind::QingheStudy {
                1
            } else {
                2
            };
            let mut nearest = (i64::MAX, 0, 0, 0);
            let paid = s.hero_build.copper_wen;
            for f in 0..d.total_frames {
                let frame = d.evaluate(f, &s);
                keys += usize::from(frame.keyframe_name.is_some());
                assert_eq!(
                    frame.archviz_pose.is_some(),
                    kind != ShowcaseKind::QinghePlay
                );
                assert!(frame.teleport_mm.is_none() && frame.teleport_floor.is_none());
                assert!(frame.intent.travel_region.is_none());
                for intent in [frame.intent, frame.intent.held_only()]
                    .into_iter()
                    .take(per_frame)
                {
                    let start = (s.player.x_mm, s.player.z_mm);
                    s.step(intent);
                    if f * (per_frame as u32) < 76
                        && let Some(shot) = &frame.archviz_pose
                    {
                        clear_opening(shot, &s, f);
                    }
                    let p = &s.player;
                    assert!(
                        i64::from(p.x_mm - start.0).pow(2) + i64::from(p.z_mm - start.1).pow(2)
                            < 116 * 116
                    );
                    if s.counter.phase != last {
                        last = s.counter.phase;
                        actions.push(last);
                        eprintln!(
                            "frame {f}  {last:?}  ({},{})  copper {}  seals {}",
                            p.x_mm,
                            p.z_mm,
                            s.hero_build.copper_wen,
                            s.hero_build.pantry.lotus_receipts
                        );
                    }
                    let greeting = s
                        .counter_prompt()
                        .is_some_and(|(_, p)| p.contains("照上回"));
                    if f * (per_frame as u32) == 1048 && intent.interact_pressed {
                        assert!(greeting);
                    }
                    if last != Sale::Ready {
                        let seller = s.counter_server().unwrap();
                        for j in 0..s.agents.tier0_count {
                            if seller == j || s.agents.hp[j] == 0 {
                                continue;
                            }
                            for id in 0..2 {
                                let (x, z) = if id == 0 {
                                    (p.x_mm, p.z_mm)
                                } else {
                                    jianghu_world::qinghe::WORK
                                };
                                let gap = i64::from(x - s.agents.rel_x_mm[j]).pow(2)
                                    + i64::from(z - s.agents.rel_z_mm[j]).pow(2);
                                nearest = nearest.min((gap, f, j, id));
                            }
                        }
                    }
                    hashes.push(s.state_hash());
                }
            }
            eprintln!(
                "nearest person at the active counter {} mm at f {} agent {} to {}",
                nearest.0.isqrt(),
                nearest.1,
                nearest.2,
                nearest.3
            );
            use Sale::*;
            assert_eq!(
                actions,
                [
                    Quote, Ready, Quote, Align, Handover, Thanks, Ready, Quote, Ready
                ]
            );
            assert_eq!(
                (
                    keys,
                    s.hero_build.copper_wen,
                    s.hero_build.pantry.lotus_receipts
                ),
                (20, paid - 38, 1)
            );
            assert!(nearest.0 > 720 * 720);
            hashes
        };
        let a = run(ShowcaseKind::QinghePlay);
        let b = run(ShowcaseKind::QingheReview);
        let study = run(ShowcaseKind::QingheStudy);
        assert_eq!(a.len(), 2 * SHOP_FRAMES as usize);
        assert!(a == b && b == study);
    }
    #[test]
    fn linan_sailing_keeps_the_face_between_the_lanterns_and_posts() {
        use bevy::prelude::Vec3;
        // Two-sided ray against the real door panels, roof, hooks and
        // lanterns. Only intersections in front of the head count.
        fn cuts(a: Vec3, ray: Vec3, [p, q, r]: [Vec3; 3]) -> bool {
            let u = q - p;
            let v = r - p;
            let h = ray.cross(v);
            let det = u.dot(h);
            if det.abs() < 1e-8 {
                return false;
            }
            let d = a - p;
            let b1 = d.dot(h) / det;
            if !(0.0..=1.).contains(&b1) {
                return false;
            }
            let n = d.cross(u);
            let b2 = ray.dot(n) / det;
            if b2 < 0. || b1 + b2 > 1. {
                return false;
            }
            (0.0..1.).contains(&(v.dot(n) / det))
        }
        let groups = crate::wave1_render::west_lake::skiff::passenger_obstructions();
        assert!(groups.len() > 500);
        let mut w = SimWorld::new(42, 1200, 96, &jianghu_core::ContentRegistry::default());
        arrive_west_lake(&mut w);
        let mut director = ShowcaseDirector::new(ShowcaseKind::WestLakePassage);
        let mut occluded = Vec::new();
        let mut cropped = Vec::new();
        for f in 0..715 {
            let step = director.evaluate(f, &w);
            w.set_solar_clock(step.day_number, step.time_of_day);
            w.step(step.intent);
            w.step(step.intent.held_only());
            if f < 257 || (480..588).contains(&f) {
                continue;
            }
            let pose = step.archviz_pose.unwrap();
            let eye = Vec3::from_array(pose.eye_pos);
            let dir = (Vec3::from_array(pose.look_target) - eye).normalize();
            let right = dir.cross(Vec3::Y).normalize();
            let up = right.cross(dir);
            let boat = crate::m76_atmosphere_wildlife::lake_skiff_transform(
                &w.festivals.lantern_boats[0],
                w.tick as f32 / 60.,
            );
            let local = boat.compute_affine().inverse();
            let origin = local.transform_point3(eye);
            let player = &w.player;
            let feet = Vec3::new(
                player.x_mm as f32,
                player.elevation_mm as f32,
                player.z_mm as f32,
            ) / 1000.;
            if f >= 588 {
                // An overhead cutaway hid an obstructed return. Require
                // the head, shoulders, sash and feet to pass through
                // the actual opening at every camera sample.
                assert!(dir.y > -0.50, "overhead return at {f}");
                for (height, spread) in [(0.04, 0.19), (0.81, 0.25), (1.31, 0.32), (1.87, 0.12)] {
                    for offset in [-spread, 0., spread] {
                        let target = feet + Vec3::Y * height + right * offset;
                        let ray = local.transform_point3(target) - origin;
                        let v = target - eye;
                        let half = v.dot(dir) * (pose.fov_deg.to_radians() * 0.5).tan();
                        if up.dot(v).abs() > half * 0.71 || right.dot(v).abs() > half * 1.69 {
                            cropped.push(f);
                        }
                        if groups.iter().any(|&tri| cuts(origin, ray, tri)) {
                            occluded.push(f);
                        }
                    }
                }
                continue;
            }
            // Keep the contact in frame at the threshold. The full
            // projected foot box accounts for the support step.
            if f <= 286 {
                for offset in [-0.36, 0.36] {
                    let v = feet + Vec3::Z * offset - eye;
                    let half = v.dot(dir) * (pose.fov_deg.to_radians() * 0.5).tan();
                    if up.dot(v).abs() > half * 0.74 {
                        cropped.push(f);
                    }
                }
            }
            // After the turn, frame the lamp on the starboard side too.
            // Keep the globe, tassel and wrist within the 2.39:1 crop.
            if (290..346).contains(&f) {
                for (height, station) in [(0.81, 0.54), (1.06, 0.54), (1.23, 0.54), (1.17, 0.28)] {
                    let mark = feet + boat.rotation * Vec3::new(0.27, height, -station);
                    for offset in [-0.145, 0., 0.145] {
                        let target = mark + right * offset;
                        let ray = local.transform_point3(target) - origin;
                        let v = target - eye;
                        let half = v.dot(dir) * (pose.fov_deg.to_radians() * 0.5).tan();
                        assert!(
                            up.dot(v).abs() < half * 0.74 && right.dot(v).abs() < half * 1.65,
                            "carried lamp cropped at {f}"
                        );
                        assert!(
                            !groups.iter().any(|&tri| cuts(origin, ray, tri)),
                            "carried lamp obscured at {f}"
                        );
                    }
                }
            }
            // While the gangway is vertical, don't align it with
            // the actor's profile, even though it is behind him.
            if (306..346).contains(&f) {
                let line = feet - eye;
                let hinge = lake::PLANK[3].0 as f32 * 0.001;
                let head_x = feet.x + (hinge - 1.1 - feet.z) * line.x / line.z;
                assert!(
                    (head_x - lake::PIER_X as f32 * 0.001).abs()
                        > lake::GANGWAY_HALF as f32 * 0.001 + 0.24,
                    "head aligned with the folded walk at {f}"
                );
            }
            // A clear head alone can still leave a lantern filling
            // a quarter of the portrait. Sample the middle three
            // quarters of the image up to just before the passenger.
            if f >= 435 {
                // Test the silhouette too. A clear foreground ray can
                // still leave the head of a distant person growing out
                // of the passenger's topknot as the boat turns.
                let p = feet + Vec3::Y * 1.72 - eye;
                for r in w
                    .life_sim
                    .regional_citizens
                    .iter()
                    .filter(|r| r.region == w.active_region)
                {
                    let other = (Vec3::new(r.x_mm as f32, r.y_mm as f32 + 1860., r.z_mm as f32)
                        * 0.001)
                        - eye;
                    if other.dot(dir) > p.dot(dir) + 1. {
                        let diff = other * (p.dot(dir) / other.dot(dir)) - p;
                        if right.dot(diff).abs() < 0.17 {
                            assert!(up.dot(diff) < -0.022, "silhouette overlap at {f}");
                        }
                    }
                }
                // Look beyond the knot to the far crosshead as well.
                // These rays leave a margin above the silhouetted hair.
                for x in [-0.08, 0., 0.08] {
                    let top = local.transform_point3(feet + Vec3::Y * 1.86 + right * x);
                    let ray = (top - origin) * 2.25;
                    assert!(
                        !groups.iter().any(|&tri| cuts(origin, ray, tri)),
                        "roof tangent at {f}"
                    );
                }
                let distance = dir.dot(feet - eye + Vec3::Y * 1.6) - 0.22;
                let half = distance * (pose.fov_deg.to_radians() * 0.5).tan();
                for x in -4..=4 {
                    for y in -2..=2 {
                        let target = eye
                            + dir * distance
                            + right * (half * x as f32 / 3.)
                            + up * (half * y as f32 / 3.);
                        let ray = local.transform_point3(target) - origin;
                        if groups.iter().any(|&triangle| cuts(origin, ray, triangle)) {
                            occluded.push(f);
                        }
                    }
                }
            }
            for height in [1.47, 1.62, 1.78] {
                for delta in [-0.135, 0., 0.135] {
                    let head = feet + Vec3::Y * height + right * delta;
                    let ray = local.transform_point3(head) - origin;
                    let v = head - eye;
                    let half = v.dot(dir) * (pose.fov_deg.to_radians() * 0.5).tan();
                    if half < 0.
                        || up.dot(v).abs() > half * 0.74
                        || right.dot(v).abs() > half * 1.75
                    {
                        cropped.push(f);
                    }
                    if groups.iter().any(|&triangle| cuts(origin, ray, triangle)) {
                        occluded.push(f);
                    }
                }
            }
        }
        occluded.dedup();
        cropped.dedup();
        assert!(
            occluded.is_empty() && cropped.is_empty(),
            "blocked {occluded:?}, cropped {cropped:?}"
        );
    }

    #[test]
    fn linan_lens_tracks_gu_rather_than_the_player_at_the_ferry() {
        let mut sim = SimWorld::new(42, 1200, 96, &jianghu_core::ContentRegistry::default());
        arrive_for_resident(&mut sim);
        let mut director = ShowcaseDirector::new(ShowcaseKind::WestLakeResident);
        for f in [192, 230, 315] {
            let shot = director.lake_resident(f, &sim);
            let pose = shot.archviz_pose.unwrap();
            let distance = director
                .cinema_override
                .as_ref()
                .unwrap()
                .dof_focal_override
                .unwrap();
            let actual = bevy::prelude::Vec3::from_array(pose.look_target)
                .distance(bevy::prelude::Vec3::from_array(pose.eye_pos));
            assert!((distance - actual).abs() < 0.001 && (2.5..3.1).contains(&distance));
        }
    }

    #[test]
    fn linan_gu_crosses_the_entire_span_in_both_sampling_modes() {
        let run = |paired: bool| {
            let mut world = SimWorld::new(42, 1200, 96, &jianghu_core::ContentRegistry::default());
            arrive_for_resident(&mut world);
            let mut director = ShowcaseDirector::new(ShowcaseKind::WestLakeResident);
            let mut ends = 0;
            let mut steps = 0;
            let mut keys = 0;
            let mut heights = Vec::new();
            let mut prior_group = positions(&world);
            let mut nearest = [i64::MAX; 4];
            for f in 0..director.total_frames {
                let step = director.evaluate(f, &world);
                assert!(step.teleport_mm.is_none() && step.teleport_floor.is_none());
                keys += usize::from(step.keyframe_name.is_some());
                world.set_solar_clock(step.day_number, step.time_of_day);
                for sub in 0..2 {
                    world.step(if sub == 0 {
                        step.intent
                    } else {
                        step.intent.held_only()
                    });
                    check_clearance(&world, f, &mut prior_group, &mut nearest);
                    let r = world
                        .life_sim
                        .regional_citizens
                        .iter()
                        .find(|r| r.id == 27)
                        .unwrap();
                    assert_eq!(crate::wave1_render::lake_role(r.id), Some(2));
                    if sub == 1 && paired && (192..316).contains(&f) {
                        use crate::song_cloth::{GOLD_YAW, LINAN_GOLD};
                        use bevy::prelude::{Quat, Vec3};
                        let shot = step.archviz_pose.as_ref().unwrap();
                        let eye = Vec3::from_array(shot.eye_pos);
                        let dir = (Vec3::from_array(shot.look_target) - eye).normalize();
                        let right = dir.cross(Vec3::Y).normalize();
                        let project = |p: Vec3| {
                            let v = p - eye;
                            let d = v.dot(dir);
                            assert!(d > 0.);
                            v.dot(right) / d * 360. / (shot.fov_deg.to_radians() * 0.5).tan()
                        };
                        // The brim is 0.83 m across. Include lateral gait
                        // and the nearest end of the pole's crossbar.
                        let head =
                            Vec3::new(r.x_mm as f32, r.y_mm as f32 + 1690., r.z_mm as f32) * 0.001;
                        let peak = project(head + right * 0.45);
                        let crossbar = Vec3::from_array(LINAN_GOLD)
                            + Quat::from_rotation_y(GOLD_YAW) * Vec3::new(0.485, 0.03, 0.);
                        let gap = project(crossbar) - peak;
                        assert!(gap >= 12., "flag touches Gu's brim at {f}, {gap:.1} px");
                    }
                    let support = lake::support(r.x_mm, r.z_mm).unwrap();
                    assert_eq!(support.y_mm, r.y_mm);
                    ends |= u8::from(r.z_mm < lake::ARCH_NORTH)
                        | (u8::from(r.z_mm > lake::ARCH_SOUTH) * 2);
                    if support.surface == lake::Surface::Crossing {
                        steps += 1;
                    }
                    if !paired || sub == 1 {
                        heights.push((r.x_mm, r.y_mm, r.z_mm));
                    }
                }
            }
            assert_eq!((keys, ends), (12, 3));
            assert!(steps >= 745);
            (world.state_hash(), heights)
        };
        let (a, every) = run(false);
        let (b, paired) = run(true);
        assert_eq!(a, b);
        assert!(every.into_iter().skip(1).step_by(2).eq(paired));
    }
    use super::*;
    use crate::showcase::ShowcaseKind;
    #[test]
    fn linan_legacy_festival_montage_returns_to_land_before_tea() {
        for fps in [30, 60] {
            let mut world = SimWorld::new(42, 512, 32, &jianghu_core::ContentRegistry::default());
            prepare_festival_trip(&mut world, fps);
            let mut director = ShowcaseDirector::new(ShowcaseKind::InteractiveFestivalsM84);
            for f in 0..152 {
                let s = director.evaluate(f, &world);
                assert!(s.teleport_mm.is_none() && s.teleport_floor.is_none());
                world.set_solar_clock(s.day_number, s.time_of_day);
                for sub in 0..(60 / fps) * u32::from(s.sim_speed_mult) {
                    world.step(if sub == 0 {
                        s.intent
                    } else {
                        s.intent.held_only()
                    });
                }
            }
            assert_eq!(world.festivals.boat_ride.rides_completed, 1);
            assert!(!world.festivals.west_pier.engaged());
            assert_eq!(world.festivals.wishes_launched_total, 3);
        }
    }

    #[test]
    fn linan_eviction_and_return_do_not_reset_a_resident_mid_crossing() {
        use WorldRegionId::{ChengduBrocade, DunhuangMogao, LinanWestLake, LuoyangLongmen};
        let mut world = SimWorld::new(42, 1200, 96, &jianghu_core::ContentRegistry::default());
        let mut cache = crate::macro_streaming::MacroRegionLruCache::default();
        let travel = |world: &mut SimWorld, id: WorldRegionId| {
            world.step(PlayerIntent {
                travel_region: Some(id as u8),
                ..Default::default()
            });
            assert_eq!(world.active_region, id);
        };
        travel(&mut world, LinanWestLake);
        assert_eq!(
            cache.ensure_region(LinanWestLake),
            (Some(LinanWestLake), None)
        );
        for dest in [ChengduBrocade, DunhuangMogao, LuoyangLongmen] {
            travel(&mut world, dest);
            let (_, evict) = cache.ensure_region(dest);
            if dest == LuoyangLongmen {
                assert_eq!(evict, Some(LinanWestLake));
            }
        }
        let locate = |w: &SimWorld| {
            let r = w
                .life_sim
                .regional_citizens
                .iter()
                .find(|r| r.id == 27)
                .unwrap();
            (r.x_mm, r.y_mm, r.z_mm)
        };
        for _ in 0..4600 {
            let (x, y, z) = locate(&world);
            if lake::ARCH.contains(x, z) && y > 2750 {
                break;
            }
            world.step(PlayerIntent::default());
        }
        let before = locate(&world);
        assert!(
            before.1 > 2750,
            "resident 27 never climbed during eviction {before:?}"
        );
        travel(&mut world, LinanWestLake);
        assert_eq!(cache.ensure_region(LinanWestLake).0, Some(LinanWestLake));
        let (x, y, z) = locate(&world);
        assert!(lake::ARCH.contains(x, z));
        assert_eq!(y, lake::deck_y(z));
        assert!((x - before.0).abs() + (z - before.2).abs() <= 29);
        let root = crate::wave1_render::regional_height(LinanWestLake, y);
        assert!((root * 1000. - y as f32).abs() < 0.001);
    }

    // Independent closest approach in the moving neighbourhood of each
    // actor. Both endpoints and the exact rational minimizer count. Check
    // every 60 Hz step including the one between consecutive movie frames.
    type Group = [(i32, i32); 10];
    fn positions(world: &SimWorld) -> Group {
        let mut points = [(0, 0); 10];
        points[0] = (world.player.x_mm, world.player.z_mm);
        for (point, member) in points[1..4].iter_mut().zip(&world.companion_squad.members) {
            assert!(member.recruited);
            *point = (member.x_mm, member.z_mm);
        }
        let mut n = 0;
        for r in world
            .life_sim
            .regional_citizens
            .iter()
            .filter(|r| r.region == WorldRegionId::LinanWestLake)
        {
            points[n + 4] = (r.x_mm, r.z_mm);
            n += 1;
        }
        assert_eq!(n, 6);
        points
    }

    fn check_clearance(world: &SimWorld, f: u32, prior: &mut Group, nearest: &mut [i64; 4]) {
        let now = positions(world);
        for (i, &p) in now.iter().enumerate() {
            let r = if i == 0 { 400 } else { 365 };
            for (j, &q) in now.iter().enumerate().skip(i + 1) {
                let (x, z) = (
                    i128::from(prior[i].0 - prior[j].0),
                    i128::from(prior[i].1 - prior[j].1),
                );
                let (vx, vz) = (i128::from(p.0 - q.0) - x, i128::from(p.1 - q.1) - z);
                let den = (vx * vx + vz * vz).max(1);
                let t = (-(x * vx + z * vz)).clamp(0, den);
                let gap = (x * den + vx * t).pow(2) + (z * den + vz * t).pow(2);
                let d = (gap / (den * den)) as i64;
                if i < 4 && j >= 4 {
                    nearest[i] = nearest[i].min(d);
                }
                assert!(
                    d >= (r + 365) * (r + 365),
                    "frame {f} tick {} pair {i}/{j} {:?}->{p:?} vs {:?}->{q:?}, minimum {} mm",
                    world.tick,
                    prior[i],
                    prior[j],
                    d.isqrt()
                );
            }
        }
        *prior = now;
    }

    fn check_bridge_shot(shot: &ArchVizPose, world: &SimWorld, f: u32) {
        use bevy::prelude::{Vec3, Vec3Swizzles};
        // Project the post-step positions. In a 16:9 frame the cinema
        // bars leave just over 74 percent of the height for the action.
        let eye = Vec3::from_array(shot.eye_pos);
        let dir = (Vec3::from_array(shot.look_target) - eye).normalize();
        let right = dir.cross(Vec3::Y).normalize();
        let up = right.cross(dir);
        let focal = (shot.fov_deg.to_radians() * 0.5).tan().recip();
        let point = |x: i32, y: i32, z: i32| Vec3::new(x as f32, y as f32, z as f32) * 0.001 - eye;
        let p = &world.player;
        let feet = point(p.x_mm, p.elevation_mm, p.z_mm);
        let framed = |v: Vec3, radius: f32| {
            let margin = 0.74 * v.dot(dir) - (v.dot(up).abs() + radius) * focal;
            assert!(margin > 0., "cut silhouette at frame {f}, {margin}");
        };
        framed(feet + Vec3::Y * 1.94, 0.);
        for z in [-0.4, 0.4] {
            framed(feet + Vec3::new(0., -0.02, z), 0.);
        }
        if f >= 1181 {
            for x in [-0.36, 0.36] {
                for y in [-0.02, 1.94] {
                    for z in [-0.4, 0.4] {
                        let corner = feet + Vec3::new(x, y, z);
                        framed(corner, 0.);
                        assert!(
                            1.47 * corner.dot(dir) > corner.dot(right).abs() * focal,
                            "traveller off the side at {f}"
                        );
                    }
                }
            }
            // Follow the terrain sample used by companion_render. The
            // rear member can still be over a metre above the leader.
            for actor in &world.companion_squad.members {
                assert!(actor.recruited);
                let h = world
                    .scene
                    .terrain_height_at(actor.x_mm, actor.z_mm, 45_000)
                    .0;
                let root = point(actor.x_mm, h, actor.z_mm);
                for (height, radius) in [(0.12, 0.18), (1.18, 0.43), (1.81, 0.16)] {
                    let center = root + Vec3::Y * height;
                    framed(center, radius);
                    assert!(
                        1.68 * center.dot(dir) > (center.dot(right).abs() + radius) * focal,
                        "companion off the side at {f}"
                    );
                }
            }
            return;
        }
        let silk = world
            .life_sim
            .regional_citizens
            .iter()
            .find(|r| r.id == 29)
            .unwrap();
        let face = point(silk.x_mm, silk.y_mm, silk.z_mm) + Vec3::Y * 1.53;
        if face.z < feet.z {
            framed(face, 0.193);
        }
        if (face.z - feet.z).abs() < 4. && face.dot(dir) > 1.2 {
            let shoulder = feet + Vec3::Y * 1.225;
            let near_edge = (face.dot(right) - 0.174) / face.dot(dir);
            let far_edge = (shoulder.dot(right) + 0.379) / shoulder.dot(dir);
            assert!(near_edge > far_edge, "merchant hidden behind runner at {f}");
        }

        // Check the foreground as the downhill turn brings companions
        // above the runner. Only the ray below head height can be blocked.
        for &(x, z) in &positions(world)[1..] {
            let Some(floor) = lake::support(x, z) else {
                continue;
            };
            let cap = point(x, floor.y_mm, z) + Vec3::Y * 1.91;
            for (h, side) in [(0.12, 0.), (1., -0.216), (1., 0.216), (1.73, 0.)] {
                let line = feet + Vec3::new(side, h, 0.);
                let near = (cap.y / line.y).clamp(0., 1.);
                let ray = line.xz();
                let t = (cap.xz().dot(ray) / ray.length_squared()).clamp(near, 1.);
                assert!(
                    cap.xz().distance(t * ray) > 0.355,
                    "foreground at {f}, {x} {z}"
                );
            }
        }
    }

    #[test]
    fn linan_review_visits_a_boat_and_reaches_the_pagoda_by_live_inputs() {
        let mut world = SimWorld::new(42, 1200, 96, &jianghu_core::ContentRegistry::default());
        arrive_west_lake(&mut world);
        let mut director = ShowcaseDirector::new(ShowcaseKind::WestLakePassage);
        let mut keys = 0;
        let mut peak = 0;
        let mut passing = 0;
        let mut party_crossed = [false; 3];
        // Turns on the main approach have room to brake. The swept
        // resolver can still require a sudden stop beside a neighbour.
        let mut movement = [(0, 0); 3];
        let mut peaks = [(0, 0); 3];
        let mut check_turn = |world: &SimWorld, f| {
            for (i, m) in world.companion_squad.members.iter().enumerate() {
                let current = (m.vx_mm, m.vz_mm);
                let (x, z) = std::mem::replace(&mut movement[i], current);
                let delta = ((current.0 - x).pow(2) + (current.1 - z).pow(2)).isqrt();
                peaks[i] = peaks[i].max((delta, f));
                assert!(
                    x * current.0 + z * current.1 >= -1_000_000,
                    "flip {i}, {f}, ({x},{z}) to {current:?}"
                );
            }
        };
        let mut last_party = None;
        let mut afloat = 0;
        let mut prior = (world.player.x_mm, world.player.z_mm);
        let mut nearest = [i64::MAX; 4];
        let mut prior_group = positions(&world);
        for f in 0..director.total_frames {
            let step = director.evaluate(f, &world);
            assert!(step.teleport_mm.is_none() && step.teleport_floor.is_none());
            assert_eq!(step.sim_speed_mult, 1);
            if let Some(key) = step.keyframe_name {
                assert_eq!(key, format!("view_{keys:02}.png"));
                keys += 1;
            }
            world.set_solar_clock(step.day_number, step.time_of_day);
            world.step(step.intent);
            check_clearance(&world, f, &mut prior_group, &mut nearest);
            check_turn(&world, f);
            world.step(step.intent.held_only());
            check_clearance(&world, f, &mut prior_group, &mut nearest);
            check_turn(&world, f);
            if f >= 1085 {
                check_bridge_shot(step.archviz_pose.as_ref().unwrap(), &world, f);
            }
            let on_boat = world.festivals.boat_ride.boarded_boat_idx.is_some();
            if on_boat {
                afloat += 1;
            }
            let p = &world.player;
            assert_eq!(p.hp, p.max_hp, "civilian route at {f}");
            let change = (p.x_mm - prior.0).pow(2) + (p.z_mm - prior.1).pow(2);
            assert!(change <= 275 * 275, "frame {f} movement {change}");
            if step.intent.move_x == 1000 {
                // Free passage on the full-stick leg. Preserve the
                // easing into the turn and the resident's own route.
                // Under W15-1's C1 acceleration ramp (`<= 15.6 m/s²`, `260 mm/s/tick`, `6.0 m/s` cruise),
                // frames `869..=885` accelerate monotonically (`>= 6 mm -> >= 185 mm`) onto cruise.
                let min_step = if f <= 885 {
                    (6 + ((f - 869) as i32) * 11).min(185)
                } else {
                    185
                };
                assert!(
                    p.x_mm - prior.0 >= min_step,
                    "blocked departure at {f} (dx={}, lx={}, lz={})",
                    p.x_mm - prior.0,
                    p.x_mm - lake::X,
                    p.z_mm - lake::Z
                );
            }
            prior = (p.x_mm, p.z_mm);
            assert!(world.squads_lairs.active_lair.is_none());
            let group = world
                .companion_squad
                .members
                .each_ref()
                .map(|m| (m.x_mm, m.z_mm));
            for (i, &(x, z)) in group.iter().enumerate() {
                assert!(
                    lake::walkable(x, z, lake::BODY),
                    "companion {i} at {f}: {x} {z}"
                );
                if lake::ARCH.contains(x, z) {
                    party_crossed[i] = true;
                }
            }
            if world.festivals.west_pier.engaged() && f > 86 {
                assert_eq!(last_party, Some(group));
            }
            last_party = Some(group);
            if world.festivals.west_pier.engaged() {
                continue;
            }
            let floor = lake::support(p.x_mm, p.z_mm).unwrap();
            assert_eq!(p.elevation_mm, floor.y_mm);
            if floor.surface == lake::Surface::Crossing {
                peak = peak.max(p.elevation_mm);
                let n = world
                    .life_sim
                    .regional_citizens
                    .iter()
                    .filter(|r| lake::ARCH.contains(r.x_mm, r.z_mm))
                    .count();
                if n >= 2 {
                    passing += 1;
                }
                assert!((p.x_mm - lake::X).abs() < 140, "frame {f} x {}", p.x_mm);
            }
        }
        eprintln!(
            "Nearest full-route clearance in mm {:?}, peak changes of velocity (mm/s, frame) {peaks:?}",
            nearest.map(i64::isqrt)
        );
        assert_eq!(keys, 16);
        assert_eq!(afloat, lake::PASSAGE_TICKS / 2);
        assert_eq!(world.festivals.boat_ride.rides_completed, 1);
        assert_eq!(party_crossed, [true; 3]);
        assert!(peaks.iter().all(|&(d, _)| d < 2100), "{peaks:?}");
        assert!(
            peak > 3230 && passing > 90,
            "peak {peak}, shared frames {passing}"
        );
        let p = &world.player;
        assert_eq!(
            lake::support(p.x_mm, p.z_mm).unwrap().surface,
            lake::Surface::Forecourt
        );
        assert!(p.z_mm < lake::Z - 16_000);
    }
}
