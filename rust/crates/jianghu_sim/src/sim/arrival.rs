//! Arrival and recall are placement requests. Check available ground
//! and existing occupants before committing the trip or moving a party.
use super::*;
use crate::{
    companion_squad::{COMPANION_COUNT, formation_site},
    life_sim::lake_walkers::Walkers,
};
use jianghu_world::{linan as lake, people_clear};

type Point = (i32, i32);
type Present = [bool; COMPANION_COUNT];

/// Search outward in a stable order. Only called on an arrival or
/// restoration, never in the steering loop.
pub(super) fn nearby(p: Point, rings: i32, mut free: impl FnMut(Point) -> bool) -> Option<Point> {
    if free(p) {
        return Some(p);
    }
    for ring in 1..=rings {
        for k in -ring..ring {
            for (u, v) in [(k, ring), (-k, -ring), (ring, -k), (-ring, k)] {
                let next = (p.0 + u * 225, p.1 + v * 225);
                if free(next) {
                    return Some(next);
                }
            }
        }
    }
    None
}

impl SimWorld {
    // An unchanged order keeps its usual preferred formation at the waypost.
    // Search only if a rock, a person or the bank prevents that placement.
    pub(super) fn lake_arrivals(
        &self,
        origin: Point,
        staying: Option<Present>,
    ) -> Option<Vec<Point>> {
        if !lake::SITE.contains(origin.0, origin.1) {
            return None;
        }
        // A destination is populated even while a different region is active.
        let visitors = Walkers::residents(&self.life_sim.regional_citizens);
        let open = |p: Point, r| {
            lake::SITE.contains(p.0, p.1) && lake::walkable(p.0, p.1, r) && visitors.allows(p, p, r)
        };
        let near = |a: Point, b: Point, limit: i64| {
            (i64::from(a.0) - i64::from(b.0)).pow(2) + (i64::from(a.1) - i64::from(b.1)).pow(2)
                <= limit * limit
        };
        let leader = if staying.is_some() {
            origin
        } else {
            nearby(origin, 15, |p| {
                near(p, origin, 3400) && open(p, PLAYER_RADIUS_MM)
            })?
        };
        let here = staying.unwrap_or_default();
        let mut places = Vec::with_capacity(1 + COMPANION_COUNT);
        places.push(leader);
        let squad = &self.companion_squad;
        for (i, m) in squad.members.iter().enumerate() {
            if !m.recruited {
                continue;
            }
            if here[i] {
                places.push((m.x_mm, m.z_mm));
                continue;
            }
            let preferred = formation_site(m.id, squad.order, leader.0, leader.1);
            let free = |at: Point| {
                let clear = |p| people_clear(at, at, p, p, 2 * lake::BODY + 12);
                near(at, leader, 3400)
                    && people_clear(at, at, leader, leader, PLAYER_RADIUS_MM + lake::BODY + 12)
                    && places[1..].iter().copied().all(clear)
                    && squad.members.iter().zip(here).all(|(other, active)| {
                        !active || !other.recruited || clear((other.x_mm, other.z_mm))
                    })
                    && open(at, lake::BODY)
                    && lake::constrain_step(leader, at, lake::BODY) == at
            };
            let at = if free(preferred) {
                preferred
            } else {
                nearby(leader, 15, free)?
            };
            places.push(at);
        }
        Some(places)
    }

    pub(super) fn place_arrivals(&mut self, places: Vec<Point>) {
        for (m, at) in self
            .companion_squad
            .members
            .iter_mut()
            .filter(|m| m.recruited)
            .zip(places.into_iter().skip(1))
        {
            (m.x_mm, m.z_mm) = at;
        }
    }

    pub(super) fn change_party(&mut self, action: u8) -> bool {
        if self.festivals.west_pier.engaged() {
            return false;
        }
        let before = self.companion_squad.members.clone();
        let present = std::array::from_fn(|i| before[i].recruited);
        let (x, z) = (self.player.x_mm, self.player.z_mm);
        if action == 30 {
            self.companion_squad.recruit_all(x, z, self.active_region);
        } else {
            let id = crate::companion_squad::CompanionId::from_u8(action);
            self.companion_squad
                .toggle_recruit(id, x, z, self.active_region);
        }
        if self.active_region == WorldRegionId::LinanWestLake && lake::SITE.contains(x, z) {
            if let Some(places) = self.lake_arrivals((x, z), Some(present)) {
                self.place_arrivals(places);
                return true;
            }
        } else if self.place_market_party(present) {
            return true;
        }
        self.companion_squad.members = before;
        self.companion_squad.last_banter_zh = "此处拥挤，移几步再招呼同行。".to_owned();
        self.push_log(
            self.companion_squad.last_banter_zh.clone(),
            [0.88, 0.84, 0.56],
        );
        false
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use jianghu_world::linan as lake;

    const LAKE: WorldRegionId = WorldRegionId::LinanWestLake;

    fn fresh() -> SimWorld {
        SimWorld::new(42, 1200, 96, &ContentRegistry::default())
    }
    fn check(w: &SimWorld) {
        assert_eq!(w.active_region, LAKE);
        let mut pos = vec![(w.player.x_mm, w.player.z_mm, PLAYER_RADIUS_MM)];
        for m in &w.companion_squad.members {
            if m.recruited {
                assert_eq!(m.region, LAKE);
                pos.push((m.x_mm, m.z_mm, lake::BODY));
            }
        }
        for (i, &(x, z, r)) in pos.iter().enumerate() {
            assert!(lake::walkable(x, z, r), "{x}, {z} is obstructed");
            for &(a, b, s) in &pos[..i] {
                assert!(
                    (x - a).pow(2) + (z - b).pow(2) >= (r + s).pow(2),
                    "party overlap at {x} {z} near {a} {b}"
                );
            }
            for n in w
                .life_sim
                .regional_citizens
                .iter()
                .filter(|v| v.region == LAKE)
            {
                assert!(
                    (x - n.x_mm).pow(2) + (z - n.z_mm).pow(2) >= (r + lake::BODY).pow(2),
                    "party member {i} at {x} {z} arrived on resident {}",
                    n.id
                );
            }
        }
    }

    #[test]
    fn linan_one_continuous_walk_to_each_of_the_south_bank_displays() {
        // First approach each mark from the travelling lane. Keep all
        // residents and the full party live. No position edits or resets.
        fn aim(w: &mut SimWorld, x_axis: bool, mark: i32) {
            let coord = |s: &SimWorld| if x_axis { s.player.x_mm } else { s.player.z_mm };
            let axis_vel = |s: &SimWorld| {
                if x_axis {
                    s.player.vel_x_mm
                } else {
                    s.player.vel_z_mm
                }
            };
            for _ in 0..640 {
                let d = mark - coord(w);
                let vel = axis_vel(w);
                if d.abs() < 90 && vel.abs() <= 500 {
                    break;
                }
                let brake_mm = ((i64::from(vel.abs()) * i64::from(vel.abs())) / 30_000) as i32;
                let v = if vel != 0 && vel.signum() == d.signum() && brake_mm + 60 >= d.abs() {
                    0
                } else {
                    (d.signum() * (d.abs() / 2).clamp(160, 1000)) as i16
                };
                w.step(PlayerIntent {
                    move_x: if x_axis { v } else { 0 },
                    move_z: if x_axis { 0 } else { v },
                    ..Default::default()
                });
                check(w);
            }
            for _ in 0..24 {
                w.step(PlayerIntent::default());
                check(w);
            }
            assert!(
                (coord(w) - mark).abs() < 220,
                "blocked from {mark} at {} {}",
                w.player.x_mm,
                w.player.z_mm
            );
        }
        for seed in [42, 1082, 9217] {
            let mut w = SimWorld::new(seed, 1200, 96, &ContentRegistry::default());
            w.step(PlayerIntent {
                travel_region: Some(LAKE as u8),
                ..Default::default()
            });
            for (x, edge) in [
                (-9_800, 13_740),
                (-16_500, 14_440),
                (-21_500, 13_880),
                (8_600, 14_820),
                (12_200, 15_050),
                (17_500, 14_460),
            ] {
                aim(&mut w, true, lake::X + x);
                let start = w.player.x_mm;
                for i in 0..64 {
                    w.step(PlayerIntent {
                        move_z: 1000,
                        dash_pressed: i == 9,
                        ..Default::default()
                    });
                    if i == 9 {
                        assert!(w.player.dash_ticks > 0);
                    }
                    check(&w);
                }
                let end = w.player.z_mm - lake::Z;
                assert!(
                    (w.player.x_mm - start).abs() <= 130,
                    "unexpected swerve near {x}"
                );
                assert!(
                    end <= edge - PLAYER_RADIUS_MM + 32 && end > edge - PLAYER_RADIUS_MM - 220,
                    "at {x} stand off from {edge} at {end}"
                );
                aim(&mut w, false, lake::Z + 12_000);
            }
        }
    }

    #[test]
    fn linan_arrival_reserves_the_party_before_a_busy_waypost() {
        for order in 10..=13 {
            let mut w = fresh();
            w.apply_companion_action(order);
            let occupied = [
                (lake::X, lake::Z + 12_000),
                (lake::X - 1850, lake::Z + 14_600),
                (lake::X + 1900, lake::Z + 14_600),
                (lake::X, lake::Z + 14_600),
            ];
            for (r, p) in w
                .life_sim
                .regional_citizens
                .iter_mut()
                .filter(|v| v.region == LAKE)
                .zip(occupied)
            {
                (r.x_mm, r.z_mm) = p;
            }
            w.travel_to_region(LAKE);
            check(&w);
            let distance =
                (w.player.x_mm - lake::X).pow(2) + (w.player.z_mm - lake::Z - 12_000).pow(2);
            assert!(distance <= 3400 * 3400);
            for (r, p) in w
                .life_sim
                .regional_citizens
                .iter()
                .filter(|v| v.region == LAKE)
                .zip(occupied)
            {
                assert_eq!((r.x_mm, r.z_mm), p);
            }
        }
    }

    #[test]
    fn linan_arrival_cannot_spend_a_trip_to_an_unsupported_waypost() {
        let mut w = fresh();
        let initial = (
            w.player.x_mm,
            w.player.z_mm,
            w.solar_hour_bps,
            w.day_count,
            w.companion_squad.region_syncs_total,
            w.active_region,
        );
        let wp = w
            .scene
            .wayposts
            .iter_mut()
            .find(|p| p.region == LAKE)
            .unwrap();
        (wp.x_mm, wp.z_mm) = (lake::X + 35_000, lake::Z - 21_000);
        w.travel_to_region(LAKE);
        assert_eq!(
            (
                w.player.x_mm,
                w.player.z_mm,
                w.solar_hour_bps,
                w.day_count,
                w.companion_squad.region_syncs_total,
                w.active_region
            ),
            initial
        );
    }

    #[test]
    fn linan_arrival_on_recall_respects_people_already_here() {
        for (batch, resident) in [(true, true), (true, false), (false, true), (false, false)] {
            let mut w = fresh();
            w.travel_to_region(LAKE);
            w.apply_companion_action(0);
            let p = (lake::X - 1850, lake::Z + 14_600);
            if resident {
                let r = w
                    .life_sim
                    .regional_citizens
                    .iter_mut()
                    .find(|v| v.region == LAKE)
                    .unwrap();
                (r.x_mm, r.z_mm) = p;
            } else {
                let m = &mut w.companion_squad.members[2];
                (m.x_mm, m.z_mm) = p;
            }
            let prior = w
                .companion_squad
                .members
                .each_ref()
                .map(|m| (m.x_mm, m.z_mm));
            w.apply_companion_action(if batch { 30 } else { 0 });
            assert_eq!(w.companion_squad.recruited_count(), 3);
            check(&w);
            for (m, p) in w.companion_squad.members.iter().zip(prior).skip(1) {
                assert_eq!((m.x_mm, m.z_mm), p);
            }
        }
    }

    #[test]
    fn linan_arrival_mid_sailing_keeps_the_return_lane_free() {
        let mut w = fresh();
        w.travel_to_region(LAKE);
        w.apply_companion_action(1);
        for _ in 0..150 {
            w.step(PlayerIntent {
                move_x: -1000,
                ..Default::default()
            });
        }
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        for _ in 0..550 {
            w.step(PlayerIntent::default());
            if w.festivals.boat_ride.boarded_boat_idx.is_some() {
                break;
            }
        }
        assert!(w.festivals.boat_ride.boarded_boat_idx.is_some());
        w.step(PlayerIntent {
            companion_action: Some(1),
            ..Default::default()
        });
        // The crossing owns input until disembarkation. The direct
        // reducer must respect that ownership too.
        assert!(!w.companion_squad.members[1].recruited);
        w.apply_companion_action(30);
        assert!(!w.companion_squad.members[1].recruited);
        for i in 0..1320 {
            w.step(PlayerIntent {
                interact_pressed: i == 40,
                ..Default::default()
            });
            if !w.festivals.west_pier.engaged() {
                break;
            }
        }
        assert_eq!(w.festivals.boat_ride.rides_completed, 1);
        assert!(!w.festivals.west_pier.engaged());
        w.step(PlayerIntent {
            companion_action: Some(1),
            ..Default::default()
        });
        assert!(w.companion_squad.members[1].recruited);
        check(&w);
    }
}
