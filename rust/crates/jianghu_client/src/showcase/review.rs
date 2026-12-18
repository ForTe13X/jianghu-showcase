//! Reproducible, real-time reviews. Camera direction is the only cut.
//! No actor staging, progress flags, injected clips, or coordinate overrides.
use super::{
    ArchVizPose, CinemaScopeState, PlayerIntent, ShowcaseDirector, ShowcaseStep, SimWorld,
};
use jianghu_world::{WorldRegionId, linan as lake};

pub(super) const WEST_FRAMES: u32 = 1_280;
pub(super) const RESIDENT_FRAMES: u32 = 465;
pub(super) const SHOP_FRAMES: u32 = 660;
const VIEWS: [u32; 20] = [
    21, 81, 124, 161, 181, 205, 239, 254, 284, 318, 337, 354, 370, 379, 391, 408, 428, 470, 541,
    622,
];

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
        const RETURN: [u32; 20] = [
            43, 163, 249, 323, 385, 477, 555, 624, 676, 777, 816, 849, 872, 884, 898, 909, 931,
            1032, 1095, 1245,
        ];
        let mut step = review(tick, &RETURN, "清河 · 回头客");
        let z = world.player.z_mm;
        step.intent.move_z = match tick {
            636..682 => advance(7_750 - z, 425),
            695..744 => -advance(z - 6_342, 432),
            1196.. => advance(9_020 - z, 425),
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
        let mut step = review(f, &VIEWS, "清河 · 张掌柜的荷花酥");
        let p = &world.player;
        // No teleport, direct clock edits or staged NPC commands.

        let intent = &mut step.intent;
        if f < 12 {
            intent.move_z = advance(shop::STREET_Z - p.z_mm, 550);
        } else if f < 126 {
            intent.move_x = advance(shop::X - 215 - p.x_mm, if f < 102 { 1000 } else { 455 });
        } else if (126..145).contains(&f) {
            intent.move_z = -advance(p.z_mm - 6_428, 389);
        } else if (188..213).contains(&f) || (459..482).contains(&f) || f >= 600 {
            intent.move_z = advance((if f < 600 { 7_789 } else { 9_020 }) - p.z_mm, 425);
        } else if (216..241).contains(&f) || (495..521).contains(&f) {
            intent.move_z = -advance(p.z_mm - 6_342, 432);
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
            let street = camera([x - 3.41, 2.92, z + 1.03], [x + 0.48, 1.13, z - 0.14], 42.);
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

fn review(frame: u32, keys: &[u32], caption: &'static str) -> ShowcaseStep {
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
        keyframe_name: keys
            .iter()
            .position(|&f| f == frame)
            .map(|i| format!("view_{i:02}.png")),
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
        let keys = [
            32, 77, 174, 248, 282, 325, 394, 449, 527, 626, 687, 894, 1005, 1062, 1121, 1247,
        ];
        let mut step = review(f, &keys, "临安西湖 · 苏堤过桥");
        let p = &world.player;
        if f == 0 {
            step.intent.set_weather = Some(0);
        }
        // Board and disembark through the same action as in the live client.
        if f < 62 {
            step.intent.move_x = -1000;
        }
        if f == 86 || f == 500 {
            step.intent.interact_pressed = true;
        }
        // Ease the stick over the final half metre to account for friction.
        if (869..942).contains(&f) && p.x_mm < lake::X - 40 {
            step.intent.move_x = ((lake::X - p.x_mm) * 2).clamp(150, 1000) as i16;
        }
        if f >= 950 && p.z_mm > lake::Z - 16_650 {
            step.intent.move_z = -441;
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
            203..346 => {
                let t = (f - 203) as f32 / 143.;
                camera(
                    [x - 20.7 + t, 4.85 - 0.95 * t, 2198.3 - 2.4 * t],
                    [x - 14., 2.5, z - 0.52],
                    34.,
                )
            }
            346..480 => {
                let bx = p.x_mm as f32 * 0.001;
                let t = (f - 346) as f32 / 134.;
                camera(
                    [x - 22.4 - 0.85 * t, 4.5 - 0.5 * t, 2195.25 - 2.15 * t],
                    [bx, y + 0.88, z],
                    25.5,
                )
            }
            480..588 => return step,
            588..715 => {
                let t = (f - 588) as f32 / 127.;
                camera(
                    [x - 7.85, 8.45 - 1.35 * t, 2194.65 + t],
                    [x - 14.1, 2.25, z + 0.95],
                    42.,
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
            1085..1181 => camera(
                [x - 1.36, y + 1.96, z + 2.78],
                [x + 0.14, y + 1.26, z - 0.74],
                41.,
            ),
            _ => {
                let t = (f - 1181) as f32 / 99.;
                camera(
                    [x + 3.4 + 1.5 * t, 3.25 + 1.75 * t, 2181.7 - 0.5 * t],
                    [x - 0.75, 2.9, 2187.25 + 0.5 * t],
                    38.,
                )
            }
        };
        self.review_camera(&mut step, pose);
        step
    }

    pub(super) fn lake_resident(&mut self, f: u32, world: &SimWorld) -> ShowcaseStep {
        let keys = [20, 55, 93, 130, 170, 207, 239, 267, 295, 364, 398, 438];
        let mut step = review(f, &keys, "临安 · 顾画舫过苏堤");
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
                    [x + 0.95 + 0.38 * t, y + 1.50, z + dir * (2.68 - 0.25 * t)],
                    [x, y + 1.43, z],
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
            move_x: if t < 124 { -1000 } else { 0 },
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
            match f {
                102 => assert_eq!(end, (4627, 7343)),
                140 => assert_eq!(end, (8921, 7343)),
                245 => assert_eq!(end, (18182, 7343)),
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
        assert_eq!((s.player.x_mm, s.player.z_mm), (18_600, 9062));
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

    #[test]
    fn linan_review_visits_a_boat_and_reaches_the_pagoda_by_live_inputs() {
        let mut world = SimWorld::new(42, 1200, 96, &jianghu_core::ContentRegistry::default());
        arrive_west_lake(&mut world);
        let mut director = ShowcaseDirector::new(ShowcaseKind::WestLakePassage);
        let mut keys = 0;
        let mut peak = 0;
        let mut passing = 0;
        let mut party_crossed = [false; 3];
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
            world.step(step.intent.held_only());
            check_clearance(&world, f, &mut prior_group, &mut nearest);
            let on_boat = world.festivals.boat_ride.boarded_boat_idx.is_some();
            if on_boat {
                afloat += 1;
            }
            let p = &world.player;
            assert_eq!(p.hp, p.max_hp, "civilian route at {f}");
            let change = (p.x_mm - prior.0).pow(2) + (p.z_mm - prior.1).pow(2);
            assert!(change <= 275 * 275, "frame {f} movement {change}");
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
            "Nearest full-route clearance in mm {:?}",
            nearest.map(i64::isqrt)
        );
        assert_eq!(keys, 16);
        assert_eq!(afloat, lake::PASSAGE_TICKS / 2);
        assert_eq!(world.festivals.boat_ride.rides_completed, 1);
        assert_eq!(party_crossed, [true; 3]);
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
