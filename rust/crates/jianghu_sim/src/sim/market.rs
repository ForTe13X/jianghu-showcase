//! Local movement constraints for the commercial street. The player takes
//! the first reservation. Each walker then sees accepted steps for earlier
//! people and the occupied starts of everyone yet to move. Stable slot order
//! makes replays independent of the number of render frames.
use super::*;
#[cfg(test)]
use jianghu_world::qinghe::on_market;
use jianghu_world::qinghe::{self, people_clear};
type Point = (i32, i32);
const PASS: i32 = AGENT_RADIUS_MM * 2;
const SPACE: i32 = PLAYER_RADIUS_MM + AGENT_RADIUS_MM;

// Include the folded cuff at the outside of a passing arm swing.
const WALK_BY: i32 = 500;

const HEAD: i32 = 1800;

// Glide off a newly encountered surface at ordinary aerial speed.
// Each ray must be clear at the current height and finish at a vacant,
// walkable place below. Clear the shoulders of other walkers on the way.
fn landing_step(
    scene: &SettlementScene,
    from: Point,
    wanted: Point,
    height: i32,
    room: impl Fn(Point, Point) -> bool,
) -> Point {
    let v = delta(wanted, from);
    let mut best = None;
    for d in 1..=20 {
        for (dx, dz) in [
            (112, 0),
            (103, 43),
            (79, 79),
            (43, 103),
            (0, 112),
            (-43, 103),
            (-79, 79),
            (-103, 43),
            (-112, 0),
            (-103, -43),
            (-79, -79),
            (-43, -103),
            (0, -112),
            (43, -103),
            (79, -79),
            (103, -43),
        ] {
            let end = (from.0 + dx * d, from.1 + dz * d);
            if !room(end, end)
                || !scene.market_clear(end, end, PLAYER_RADIUS_MM, 0)
                || !scene.market_clear(from, end, PLAYER_RADIUS_MM, height)
                || (height < HEAD && !room(from, end))
            {
                continue;
            }
            let mut floor = end;
            scene.resolve_circle_collision(&mut floor.0, &mut floor.1, PLAYER_RADIUS_MM, false);
            if floor != end {
                continue;
            }
            let score = dx * v.0 + dz * v.1;
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, (from.0 + dx, from.1 + dz)));
            }
        }
        if let Some((_, next)) = best {
            return next;
        }
    }
    // No free landing within one short glide. A crowded courtyard can
    // still be left in midair without dropping through its occupants.
    if height >= HEAD {
        scene.market_step(from, wanted, PLAYER_RADIUS_MM, height)
    } else {
        scene.market_passage(from, wanted, PLAYER_RADIUS_MM, height, |end| {
            room(from, end)
        })
    }
}

fn walking_radius(scene: &SettlementScene, start: Point, close_pass: bool) -> i32 {
    // A worker has a fixed mark at the counter. An arrival or an older
    // saved position already closer to a post must be able to walk away
    // without recovery pushing the walker sideways.
    if !close_pass && scene.market_clear(start, start, WALK_BY, 0) {
        WALK_BY
    } else {
        AGENT_RADIUS_MM
    }
}

#[derive(Clone, Copy)]
pub(super) struct Walk {
    pub(super) slot: usize,
    start: Point,
    end: Point,
}

fn delta(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}
fn norm2((dx, dz): Point) -> i64 {
    i64::from(dx).pow(2) + i64::from(dz).pow(2)
}

fn nearby(p: Point, mut free: impl FnMut(Point) -> bool) -> Option<Point> {
    super::arrival::nearby(p, 24, |q| {
        (q == p || qinghe::traffic_area(q.0, q.1)) && free(q)
    })
}

impl SimWorld {
    /// Step off under the arch before changing the travel clock, party
    /// or region. Never put a passenger inside a waiting resident.
    pub(super) fn market_arrivals(&self, origin: Point) -> Option<Vec<Point>> {
        let count = 1 + self
            .companion_squad
            .members
            .iter()
            .filter(|m| m.recruited)
            .count();
        let mut reserved = Vec::with_capacity(count);
        let a = &self.agents;
        for dz in [0, -860, -1720, -2580, -3300] {
            for dx in [0, 1040, 2080, -1040, 3120, -2080] {
                let at = (origin.0 + dx, origin.1 + dz);
                // Approval distance is the ordinary waypost interaction radius.
                if norm2((dx, dz)) > 3400 * 3400
                    || !self.scene.market_clear(at, at, PLAYER_RADIUS_MM, 0)
                {
                    continue;
                }
                let mut checked = at;
                self.scene.resolve_circle_collision(
                    &mut checked.0,
                    &mut checked.1,
                    PLAYER_RADIUS_MM,
                    false,
                );
                if checked != at
                    || reserved
                        .iter()
                        .any(|&p| norm2(delta(p, at)) < i64::from(SPACE).pow(2))
                    || (0..a.tier0_count).any(|i| {
                        a.ai_state[i] != AI_DEAD
                            && norm2(delta((a.rel_x_mm[i], a.rel_z_mm[i]), at))
                                < i64::from(SPACE).pow(2)
                    })
                {
                    continue;
                }
                reserved.push(at);
                if reserved.len() == count {
                    return Some(reserved);
                }
            }
        }
        None
    }

    pub(super) fn place_market_residents(&mut self) {
        let buyer = (self.player.x_mm, self.player.z_mm);
        let mut occupied = Vec::with_capacity(48);
        let seller = self.confectioner().map(|r| r.agent_idx);
        let a = &mut self.agents;
        for i in 0..a.tier0_count {
            let p = (a.rel_x_mm[i], a.rel_z_mm[i]);
            if !market_reservation(p, p) {
                continue;
            }
            let free = |at: Point, radius| {
                self.scene.market_clear(at, at, radius, 0)
                    && norm2(delta(at, buyer)) >= i64::from(SPACE).pow(2)
                    && occupied
                        .iter()
                        .all(|&q| norm2(delta(at, q)) >= i64::from(PASS).pow(2))
            };
            let r = if Some(i) == seller {
                AGENT_RADIUS_MM
            } else {
                WALK_BY
            };
            let centre = nearby(p, |at| free(at, r))
                .or_else(|| nearby(p, |at| free(at, AGENT_RADIUS_MM)))
                .unwrap_or(p);
            if centre != p {
                (a.rel_x_mm[i], a.rel_z_mm[i]) = centre;
                (a.home_x_mm[i], a.home_z_mm[i]) = centre;
            }
            occupied.push(centre);
        }
        a.rebuild_tier0_spatial();
        self.place_market_party([false; crate::companion_squad::COMPANION_COUNT]);
    }

    pub(super) fn place_market_party(
        &mut self,
        present: [bool; crate::companion_squad::COMPANION_COUNT],
    ) -> bool {
        let buyer = (self.player.x_mm, self.player.z_mm);
        let a = &self.agents;
        let party = &mut self.companion_squad.members;
        let mut complete = true;
        for i in 0..party.len() {
            let p = (party[i].x_mm, party[i].z_mm);
            if !party[i].recruited || present[i] || !market_reservation(p, p) {
                continue;
            }
            let at = nearby(p, |at| {
                if norm2(delta(at, buyer)) < i64::from(SPACE).pow(2)
                    || party.iter().enumerate().any(|(j, q)| {
                        (j < i || present[j])
                            && q.recruited
                            && norm2(delta(at, (q.x_mm, q.z_mm))) < i64::from(PASS).pow(2)
                    })
                    || (0..a.tier0_count).any(|j| {
                        a.ai_state[j] != AI_DEAD
                            && norm2(delta(at, (a.rel_x_mm[j], a.rel_z_mm[j])))
                                < i64::from(PASS).pow(2)
                    })
                    || !self.scene.market_clear(at, at, AGENT_RADIUS_MM, 0)
                {
                    return false;
                }
                let mut check = at;
                self.scene.resolve_circle_collision(
                    &mut check.0,
                    &mut check.1,
                    AGENT_RADIUS_MM,
                    false,
                );
                check == at
            });
            let m = &mut party[i];
            if let Some(centre) = at {
                if centre != p {
                    (m.x_mm, m.z_mm) = centre;
                    (m.vx_mm, m.vz_mm) = (0, 0);
                }
            } else {
                // No legal position even for this initial placement.
                // Player-triggered additions are rolled back as a group.
                m.recruited = false;
                complete = false;
            }
        }
        complete
    }

    /// A true result means a bad ground position has been handled
    /// (including a wait for space). Do not retry it with scenery alone.
    pub(super) fn constrain_market_player(&mut self, x: i32, z: i32, prev_height: i32) -> bool {
        let p = &mut self.player;
        let from = (x, z);
        let wanted = (p.x_mm, p.z_mm);
        if p.floor_level != 0 || self.active_tomb.active_inside || !market_reservation(from, wanted)
        {
            return false;
        }
        let headroom =
            self.scene
                .market_headroom(from, wanted, PLAYER_RADIUS_MM, prev_height, p.elevation_mm);
        if p.elevation_mm > headroom {
            p.elevation_mm = headroom;
            p.vel_y_mm = -60;
        }

        let a = &self.agents;
        let squad = &self.companion_squad;
        let room = |start: Point, end: Point| {
            let d = delta(end, start);
            let radius = d.0.abs().max(d.1.abs()) + SPACE;
            let mut clear = true;
            a.spatial.query_rect(start.0, start.1, radius, |j| {
                let i = j as usize;
                if clear && a.ai_state[i] != AI_DEAD {
                    let q = (a.rel_x_mm[i], a.rel_z_mm[i]);
                    clear = people_clear(start, end, q, q, SPACE);
                }
            });
            clear
                && squad.members.iter().all(|m| {
                    let q = (m.x_mm, m.z_mm);
                    !m.recruited || people_clear(start, end, q, q, SPACE)
                })
        };
        if prev_height == 0 && !self.scene.market_clear(from, from, PLAYER_RADIUS_MM, 0) {
            let free = |end| room(end, end) && room(from, end);
            let at = self
                .scene
                .market_reentry(from, PLAYER_RADIUS_MM, free)
                .unwrap_or(from);
            (p.x_mm, p.z_mm) = at;
            (p.vel_x_mm, p.vel_z_mm) = (0, 0);
            (p.elevation_mm, p.vel_y_mm) = (0, 0);
            if at != from {
                self.clip_audit.actor_obstacle_clips =
                    self.clip_audit.actor_obstacle_clips.saturating_add(1);
            }
            return true;
        }
        let feet = prev_height.min(p.elevation_mm);
        let plinth = self
            .scene
            .market_landing(from, PLAYER_RADIUS_MM, prev_height, feet);
        let shoulder = (feet < HEAD && prev_height >= HEAD && !room(from, from)).then_some(HEAD);
        let landing = plinth.max(shoulder);
        let to = if let Some(height) = landing {
            p.elevation_mm = height;
            // Keep falling on the next tick. No jump reset from making
            // contact with a display, eave or pedestrian.
            p.vel_y_mm = -60;
            landing_step(&self.scene, from, wanted, height, room)
        } else if feet >= HEAD {
            self.scene.market_step(from, wanted, PLAYER_RADIUS_MM, feet)
        } else {
            self.scene
                .market_passage(from, wanted, PLAYER_RADIUS_MM, feet, |end| room(from, end))
        };
        (p.x_mm, p.z_mm) = to;
        if to != wanted {
            // A glide or old-position recovery is a correction, never a
            // launch impulse. Only accepted voluntary motion carries over.
            let step = delta(to, from);
            (p.vel_x_mm, p.vel_z_mm) = if landing.is_some()
                || !self.scene.market_clear(from, from, PLAYER_RADIUS_MM, feet)
            {
                (0, 0)
            } else {
                (step.0 * 60, step.1 * 60)
            };
            self.clip_audit.actor_obstacle_clips =
                self.clip_audit.actor_obstacle_clips.saturating_add(1);
        }
        false
    }

    pub(super) fn propose_market_steps(&mut self) {
        let a = &self.agents;
        self.market_walks.clear();
        for i in 0..a.tier0_count {
            let start = (a.rel_x_mm[i], a.rel_z_mm[i]);
            // Match the Q16 vector integration below, including negative
            // rounding. A pedestrian can enter on this very step.
            let advance = |p: i32, v: i32| p.wrapping_add(v.wrapping_mul(DT_60HZ_Q16) >> 16);
            let end = (
                advance(start.0, a.vel_x_mm[i]),
                advance(start.1, a.vel_z_mm[i]),
            );
            if a.ai_state[i] == AI_DEAD || !market_reservation(start, end) {
                continue;
            }
            self.market_walks.push(Walk {
                slot: i,
                start,
                end: start,
            });
        }
        // Companions come last. They see every approved resident motion,
        // and each resident must first respect their starting footprints.
        for (j, m) in self.companion_squad.members.iter().enumerate() {
            if m.market_step().is_some() {
                let start = (m.x_mm, m.z_mm);
                self.market_walks.push(Walk {
                    slot: a.tier0_count + j,
                    start,
                    end: start,
                });
            }
        }
    }

    pub(super) fn finish_market_steps(&mut self, player_start: Point, v: Point) {
        let buyer = (self.player.x_mm, self.player.z_mm);
        let player_present = market_reservation(buyer, buyer)
            && !self.active_tomb.active_inside
            && self.player.floor_level == 0
            && self.player.elevation_mm < HEAD;
        // A regional transfer during this tick is an arrival, not a
        // walk through the points between two towns.
        let from = if market_reservation(player_start, player_start) {
            player_start
        } else {
            buyer
        };
        let tender = self.confectioner();
        let seller = tender.map(|r| r.agent_idx);
        let passage = tender
            .filter(|r| r.goal == crate::life_sim::LiveActivityGoal::Commuting)
            .map(|r| r.home_venue.pos_mm());
        let a = &mut self.agents;
        let walkers = &mut self.market_walks;
        for j in 0..walkers.len() {
            let Walk { start, slot: i, .. } = walkers[j];
            let companion = i.checked_sub(a.tier0_count);
            let (raw, courteous) = if let Some(k) = companion {
                (
                    self.companion_squad.members[k]
                        .market_step()
                        .unwrap_or(start),
                    true,
                )
            } else {
                let raw = (a.rel_x_mm[i], a.rel_z_mm[i]);
                let courteous = Some(i) != seller
                    && matches!(
                        Faction::from_u8(a.faction[i]),
                        Faction::Civilian
                            | Faction::Merchant
                            | Faction::Scholar
                            | Faction::SixDoorsConstable
                            | Faction::Monk
                    )
                    && !matches!(a.ai_state[i], AI_ATTACK | AI_CHASE | AI_STUNNED);
                (raw, courteous)
            };
            // Relax the shoulder margin when giving way in a narrow
            // lane. A person passing at close range takes priority.
            let crossing = player_present && norm2(delta(start, buyer)) < 2360 * 2360;
            let radius = walking_radius(&self.scene, start, Some(i) == seller || crossing);
            // A bad loaded origin has no valid first chord. Repair it
            // separately and reserve only the new stationary footprint.
            // A correction never supplies velocity or advances the gait.
            if radius == AGENT_RADIUS_MM && !self.scene.market_clear(start, start, radius, 0) {
                let vacant = |at: Point| {
                    let clear = |a: Point, b: Point, spacing: i32| {
                        norm2(delta(at, a)) >= i64::from(spacing).pow(2)
                            && people_clear(at, at, a, b, spacing)
                            && people_clear(start, at, a, b, spacing)
                    };
                    (!player_present || clear(from, buyer, SPACE))
                        && walkers
                            .iter()
                            .all(|other| other.slot == i || clear(other.start, other.end, PASS))
                };
                let at = self
                    .scene
                    .market_reentry(start, radius, vacant)
                    .unwrap_or(start);
                if at != start {
                    self.clip_audit.actor_obstacle_clips =
                        self.clip_audit.actor_obstacle_clips.saturating_add(1);
                }
                walkers[j] = Walk {
                    slot: i,
                    start: at,
                    end: at,
                };
                if let Some(k) = companion {
                    let m = &mut self.companion_squad.members[k];
                    (m.x_mm, m.z_mm) = at;
                    (m.vx_mm, m.vz_mm) = (0, 0);
                    m.update_gait(buyer.0, buyer.1);
                } else {
                    (a.rel_x_mm[i], a.rel_z_mm[i]) = at;
                    (a.vel_x_mm[i], a.vel_z_mm[i]) = (0, 0);
                    if a.anim_state[i] == ANIM_WALK {
                        a.anim_state[i] = ANIM_IDLE;
                    }
                }
                continue;
            }
            let mut target = raw;
            if player_present && courteous {
                target = yield_step(&self.scene, start, target, buyer, v, walkers, radius);
            }
            // A lagging escort can get boxed in by two stationary
            // neighbours whose gap is too narrow even at a tangent.
            // Leave space just as for a person arriving on their own.
            if target == raw
                && courteous
                && companion.is_none()
                && player_present
                && norm2(delta(start, buyer)) > 3_800 * 3_800
            {
                for m in &self.companion_squad.members {
                    let pos = (m.x_mm, m.z_mm);
                    if m.recruited
                        && norm2(delta(start, pos)) < 2_300 * 2_300
                        && norm2(delta(pos, buyer)) > 5_200 * 5_200
                    {
                        target = yield_step(
                            &self.scene,
                            start,
                            raw,
                            pos,
                            (m.vx_mm, m.vz_mm),
                            walkers,
                            radius,
                        );
                        if target != raw {
                            break;
                        }
                    }
                }
            }
            // Keep the mouth of the staff passage clear during a shift
            // change. Visitors still yield to a walking customer first.
            if courteous
                && target == raw
                && let Some(home) = passage
                && (qinghe::EXIT_X - 820..=home.0 + 820).contains(&start.0)
                && (qinghe::WORK_Z - 360..=home.1 + 885).contains(&start.1)
            {
                target = (start.0, start.1 + (home.1 + 900 - start.1).clamp(0, 32));
            }

            let safe = |to: Point| {
                (!player_present
                    || (people_clear(start, to, buyer, buyer, SPACE)
                        && (from == buyer || people_clear(start, to, from, buyer, SPACE))))
                    && walkers.iter().all(|other| {
                        other.slot == i || people_clear(start, to, other.start, other.end, PASS)
                    })
            };
            if companion.is_some() || (courteous && target != raw && target != start) {
                target = through_traffic(
                    &self.scene,
                    walkers,
                    j,
                    target,
                    player_present.then_some((buyer, v)),
                    radius,
                );
            }
            let constrain = |goal| {
                let end = self.scene.market_step(start, goal, radius, 0);
                let result =
                    self.scene_collision_accel
                        .walking_endpoint(&self.scene, end, AGENT_RADIUS_MM);
                if self.scene.market_clear(start, result, radius, 0) {
                    result
                } else {
                    start
                }
            };
            let mut to = constrain(target);
            if to != target {
                self.clip_audit.actor_obstacle_clips =
                    self.clip_audit.actor_obstacle_clips.saturating_add(1);
            }
            if !safe(to) {
                let (dx, dz) = delta(target, start);
                to = start;
                // Try the two shoulders before waiting. Every alternative
                // must pass both the scenery sweep and the relative sweep.
                if courteous {
                    for (sx, sz) in [(dz, -dx), (-dz, dx), (dx, 0), (0, dz)] {
                        let side = (start.0 + sx, start.1 + sz);
                        if side != start && safe(side) && constrain(side) == side {
                            to = side;
                            break;
                        }
                    }
                }
            }
            walkers[j].end = to;
            if let Some(k) = companion {
                let m = &mut self.companion_squad.members[k];
                (m.x_mm, m.z_mm) = to;
                (m.vx_mm, m.vz_mm) = ((to.0 - start.0) * 60, (to.1 - start.1) * 60);
                m.update_gait(buyer.0, buyer.1);
                continue;
            }
            (a.rel_x_mm[i], a.rel_z_mm[i]) = to;
            if to != raw {
                let (dx, dz) = delta(to, start);
                (a.vel_x_mm[i], a.vel_z_mm[i]) = (dx * 60, dz * 60);
                if courteous {
                    if dx == 0 && dz == 0 {
                        a.anim_state[i] = ANIM_IDLE;
                    } else {
                        a.anim_state[i] = ANIM_WALK;
                        a.yaw_u16[i] = crate::life_sim::turn_towards_u16(
                            a.yaw_u16[i],
                            atan2_u16(dz, dx),
                            1150,
                        );
                    }
                }
            }
        }
    }
}

// Look ahead at moving neighbours before reaching them. A late reaction
// at the radius limit can leave a follower stepping left and right on
// successive ticks. Use a small fan of headings at the proposed speed.
// Precomputed unit vectors (thousandths) keep this fixed-point.
fn through_traffic(
    scene: &SettlementScene,
    walkers: &[Walk],
    me: usize,
    target: Point,
    leader: Option<(Point, Point)>,
    radius: i32,
) -> Point {
    let start = walkers[me].start;
    let (dx, dz) = delta(target, start);
    if norm2((dx, dz)) < 12 * 12 {
        return target;
    }
    let mut best = (i32::MIN, target);
    for (forward, turn) in [
        (1000, 0),
        (940, 341),
        (766, 642),
        (500, 866),
        (259, 965),
        (0, 1000),
        (-342, 939),
    ] {
        for sign in [-1, 1] {
            if turn == 0 && sign > 0 {
                break;
            }
            let vx = (dx * forward - dz * turn * sign) / 1000;
            let vz = (dz * forward + dx * turn * sign) / 1000;
            let point = |k| (start.0 + vx * k, start.1 + vz * k);
            let free = |k| {
                let p = point(k);
                leader.is_none_or(|(q, v)| {
                    let t = k - 1;
                    let ahead = (q.0 + v.0 * t / 60, q.1 + v.1 * t / 60);
                    people_clear(start, p, q, ahead, SPACE)
                }) && walkers.iter().enumerate().all(|(n, w)| {
                    if n == me {
                        return true;
                    }
                    let (ux, uz) = delta(w.end, w.start);
                    let ahead = (w.start.0 + ux * k, w.start.1 + uz * k);
                    people_clear(start, p, w.start, ahead, PASS)
                }) && scene.market_clear(start, p, radius, 0)
            };
            if !free(1) {
                continue;
            }
            let reach = if free(15) {
                15
            } else if free(7) {
                7
            } else {
                1
            };
            if turn == 0 && reach == 15 {
                return target;
            }
            let curb = point(reach).1;
            let outside = (6930 - curb).max(0) + (curb - 9040).max(0);
            let value = forward + reach * 98 - outside / 4;
            if value > best.0 {
                best = (value, point(1));
            }
        }
    }
    best.1
}

// Predict up to 0.8 seconds of approach, with a shorter horizon when
// walking. Step to the near curb if it has space, otherwise use the open
// side. Keep the lateral speed under a brisk 2.16 m/s.
fn yield_step(
    scene: &SettlementScene,
    at: Point,
    want: Point,
    buyer: Point,
    v: Point,
    walkers: &[Walk],
    radius: i32,
) -> Point {
    let speed = norm2(v).isqrt();
    // The slowest intentional walk (including a guarded approach)
    // still deserves a gap. Ignore the sub-step tail after release.
    if speed < 160 {
        return want;
    }
    let (x, z) = delta(at, buyer);
    let (vx, vz) = (i64::from(v.0), i64::from(v.1));
    let front = (i64::from(x) * vx + i64::from(z) * vz) / speed;
    let side = (i64::from(z) * vx - i64::from(x) * vz) / speed;
    if front < -560 || front > speed * 4 / 5 + 700 || side.abs() > 1_720 {
        return want;
    }
    let along = |d: i64| {
        (
            at.0 - (vz * d / speed) as i32,
            at.1 + (vx * d / speed) as i32,
        )
    };
    // If two bystanders stand shoulder to shoulder they can wedge a
    // third against the approaching walker. Let the outside row yield
    // as well while somebody inside still needs to pass.
    if front < 2_280
        && side.abs() >= 790
        && walkers.iter().any(|other| {
            let d = delta(other.start, at);
            if d == (0, 0) || norm2(d) > 880 * 880 {
                return false;
            }
            let inner = side + (i64::from(d.1) * vx - i64::from(d.0) * vz) / speed;
            inner.abs() < 775 && inner.abs() + 115 < side.abs()
        })
    {
        return along(side.signum() * 26);
    }
    if front < -180 || side.abs() > 1110 {
        return want;
    }
    let mut sign = if side < 0 { -1 } else { 1 };
    // Only require clearance to a safe separation at the other side.
    // A pedestrian a metre beyond that gap may be crossing independently.
    // Test both sides at the same separation. Otherwise a neighbour
    // just beyond the passing gap can trigger a reversal every time
    // the walker crosses the centre line.
    let gap = i64::from(SPACE) + 65;
    let nearest = along((gap - side.abs()).max(0) * sign);
    let across = along(-(gap + side.abs()) * sign);
    let available = |p| {
        scene.market_clear(at, p, radius, 0)
            && walkers
                .iter()
                .all(|other| other.start == at || people_clear(at, p, other.start, other.end, PASS))
    };
    // Someone already clear of the passing shoulder can wait at a wall
    // or behind another customer. A detour for comfort must never send
    // them back across the nearer lane.
    if side.abs() >= i64::from(SPACE) && !available(along(sign * 200)) {
        return at;
    }
    if !available(nearest) && side.abs() < i64::from(SPACE) && available(across) {
        sign = -sign;
    }
    along(((1080 - side * sign + 4) / 5).clamp(0, 36) * sign)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Include the three companions even though they are absent from the
    // resident spatial index. Check the solved motions independently.
    fn positions(world: &SimWorld, list: &mut Vec<Point>) {
        list.clear();
        let a = &world.agents;
        list.extend((0..a.tier0_count).map(|i| (a.rel_x_mm[i], a.rel_z_mm[i])));
        list.extend(
            world
                .companion_squad
                .members
                .iter()
                .map(|m| (m.x_mm, m.z_mm)),
        );
    }

    #[test]
    fn qinghe_reserves_an_incoming_step_before_a_first_contact_at_the_edge() {
        let mut w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
        let p = (-18_050, 7700);
        (w.player.x_mm, w.player.z_mm) = p;
        // The western entry, tangent to the player at the start.
        let from = (-18_810, 7700);
        let a = &mut w.agents;
        a.rel_x_mm[0] = from.0;
        a.rel_z_mm[0] = from.1;
        a.ai_state[0] = AI_IDLE;
        a.vel_x_mm[0] = 1780;
        a.vel_z_mm[0] = 0;
        assert!(!qinghe::traffic_area(from.0, from.1));
        w.propose_market_steps();
        assert!(w.market_walks.iter().any(|m| m.slot == 0));
        w.agents.rel_x_mm[0] += 29;
        w.finish_market_steps(p, (0, 0));
        let at = (w.agents.rel_x_mm[0], w.agents.rel_z_mm[0]);
        assert!(people_clear(from, at, p, p, SPACE), "{at:?}");
    }

    #[test]
    fn qinghe_slow_approach_is_motion_even_before_the_player_can_advance() {
        let mut w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
        let p = (14_240, 7900);
        (w.player.x_mm, w.player.z_mm) = p;
        let from = (15_000, 7900);
        w.agents.rel_x_mm[0] = from.0;
        w.agents.rel_z_mm[0] = from.1;
        w.agents.ai_state[0] = AI_IDLE;
        w.agents.faction[0] = Faction::Scholar as u8;
        w.market_walks = vec![Walk {
            slot: 0,
            start: from,
            end: from,
        }];
        w.finish_market_steps(p, (0, 0));
        assert_eq!(w.market_walks[0].end, from);
        w.finish_market_steps(p, (816, 0));
        let at = w.market_walks[0].end;
        assert_ne!(at, from);
        assert!(people_clear(p, p, from, at, SPACE));
    }

    #[test]
    fn qinghe_recovery_waits_for_a_gap_and_retries_without_an_impulse() {
        let mut w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
        let centre = qinghe::cart_floor(qinghe::CART).centre;
        (w.player.x_mm, w.player.z_mm) = centre;
        // Enclose the cart with a line of people. A free endpoint on
        // the far side of the line does not make a safe way through.
        let mut guards = Vec::new();
        for side in [1, -1] {
            for x in [-2000, -1000, 0, 1000, 2000] {
                guards.push((centre.0 + x, centre.1 + side * 1400));
            }
            for z in [-470, 470] {
                guards.push((centre.0 + side * 2000, centre.1 + z));
            }
        }
        let mut guard = 0;
        for p in guards {
            if w.scene.market_clear(p, p, AGENT_RADIUS_MM, 0) {
                let a = &mut w.agents;
                (a.rel_x_mm[guard], a.rel_z_mm[guard]) = p;
                a.ai_state[guard] = AI_IDLE;
                (a.vel_x_mm[guard], a.vel_z_mm[guard]) = (0, 0);
                guard += 1;
            }
        }
        assert!(guard > 0);
        w.agents.rebuild_tier0_spatial();
        w.player.vel_z_mm = 2300;
        w.step(PlayerIntent::default());
        assert_eq!((w.player.x_mm, w.player.z_mm), centre, "{guard} guards");
        assert_eq!((w.player.vel_x_mm, w.player.vel_z_mm), (0, 0));
        // A gate opens on the following tick. Recovery must try again.
        for j in 0..guard {
            w.agents.rel_z_mm[j] += 14000;
        }
        w.agents.rebuild_tier0_spatial();
        w.step(PlayerIntent::default());
        let at = (w.player.x_mm, w.player.z_mm);
        assert_ne!(at, centre);
        assert!(w.scene.market_clear(at, at, PLAYER_RADIUS_MM, 0));
        assert_eq!((w.player.vel_x_mm, w.player.vel_z_mm), (0, 0));
    }

    #[test]
    fn qinghe_recovery_places_a_traveller_clear_of_the_person_at_the_cart() {
        let mut w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
        let cart = qinghe::cart_floor(qinghe::CART).centre;
        let nearest = w.scene.market_step(cart, cart, PLAYER_RADIUS_MM, 0);
        assert_ne!(nearest, cart);
        assert!(w.scene.market_clear(nearest, nearest, AGENT_RADIUS_MM, 0));
        (w.player.x_mm, w.player.z_mm) = cart;
        let a = &mut w.agents;
        a.ai_state[0] = AI_IDLE;
        (a.rel_x_mm[0], a.rel_z_mm[0]) = nearest;
        a.rebuild_tier0_spatial();
        // Include the static scene solver, which cannot see this resident.
        w.step(PlayerIntent::default());
        let at = (w.player.x_mm, w.player.z_mm);
        assert!(w.scene.market_clear(at, at, PLAYER_RADIUS_MM, 0), "{at:?}");
        assert!(
            norm2(delta(at, nearest)) >= i64::from(SPACE).pow(2),
            "waiter at {nearest:?}, buyer {at:?}"
        );
        assert_eq!((w.player.vel_x_mm, w.player.vel_z_mm), (0, 0));
        for walker in &w.market_walks {
            assert!(
                people_clear(at, at, walker.start, walker.end, SPACE),
                "slot {} at {at:?}",
                walker.slot
            );
        }
    }

    #[test]
    fn qinghe_recovery_frees_an_embedded_escort_without_faking_a_stride() {
        let mut w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
        let blocked = qinghe::cart_floor(qinghe::CART).centre;
        let nearest = w.scene.market_step(blocked, blocked, AGENT_RADIUS_MM, 0);
        assert_ne!(blocked, nearest);
        // The traveller is waiting at the preferred exit.
        let buyer = (nearest.0, nearest.1 + 80);
        assert!(w.scene.market_clear(buyer, buyer, PLAYER_RADIUS_MM, 0));
        (w.player.x_mm, w.player.z_mm) = buyer;
        let m = &mut w.companion_squad.members[1];
        m.recruited = true;
        (m.x_mm, m.z_mm) = blocked;
        (m.vx_mm, m.vz_mm) = (1150, 1090);
        let stride = m.stride_phase_u16;
        w.propose_market_steps();
        w.finish_market_steps(buyer, (0, 0));
        let m = &w.companion_squad.members[1];
        let at = (m.x_mm, m.z_mm);
        assert!(
            w.scene.market_clear(at, at, AGENT_RADIUS_MM, 0),
            "escort stuck at {at:?}"
        );
        assert!(norm2(delta(at, buyer)) >= i64::from(SPACE).pow(2));
        assert!(norm2(delta(at, blocked)) < 3000 * 3000);
        assert_eq!((m.vx_mm, m.vz_mm), (0, 0));
        assert_eq!(m.stride_phase_u16, stride);
    }

    #[test]
    fn qinghe_recovery_reserves_separate_places_for_two_walkers_in_the_same_cart() {
        let solve = || {
            let mut w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
            let blocked = qinghe::cart_floor(qinghe::CART).centre;
            let buyer = (w.player.x_mm, w.player.z_mm);
            let a = &mut w.agents;
            (a.rel_x_mm[0], a.rel_z_mm[0]) = blocked;
            a.ai_state[0] = AI_IDLE;
            a.anim_state[0] = ANIM_WALK;
            (a.vel_x_mm[0], a.vel_z_mm[0]) = (1200, 990);
            let m = &mut w.companion_squad.members[2];
            m.recruited = true;
            (m.x_mm, m.z_mm) = blocked;
            w.propose_market_steps();
            // Proposed integration cannot be used as a free escape step.
            w.agents.rel_z_mm[0] += 17;
            w.finish_market_steps(buyer, (0, 0));
            let a = &w.agents;
            let m = &w.companion_squad.members[2];
            let ends = [(a.rel_x_mm[0], a.rel_z_mm[0]), (m.x_mm, m.z_mm)];
            for (i, p) in ends.into_iter().enumerate() {
                assert!(
                    w.scene.market_clear(p, p, AGENT_RADIUS_MM, 0),
                    "slot {i} stuck at {p:?}"
                );
                let slot = if i == 0 { 0 } else { a.tier0_count + 2 };
                let walk = w.market_walks.iter().find(|w| w.slot == slot).unwrap();
                assert_eq!((walk.start, walk.end), (p, p));
                for q in w.market_walks.iter().filter(|w| w.slot != slot) {
                    assert!(
                        people_clear(p, p, q.start, q.end, PASS),
                        "recovered onto {}",
                        q.slot
                    );
                }
            }
            assert_eq!((a.vel_x_mm[0], a.vel_z_mm[0]), (0, 0));
            assert_eq!(a.anim_state[0], ANIM_IDLE);
            assert_eq!((m.vx_mm, m.vz_mm), (0, 0));
            ends
        };
        assert_eq!(solve(), solve());
    }

    #[test]
    fn qinghe_recovery_cannot_admit_a_walk_across_a_cart_from_a_legal_origin() {
        let mut w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
        let (x, z) = qinghe::cart_floor(qinghe::CART).centre;
        let start = (x, z + 1460);
        assert!(w.scene.market_clear(start, start, AGENT_RADIUS_MM, 0));
        let a = &mut w.agents;
        a.ai_state[0] = AI_IDLE;
        (a.rel_x_mm[0], a.rel_z_mm[0]) = start;
        w.propose_market_steps();
        w.agents.rel_z_mm[0] = z - 1500;
        w.finish_market_steps((w.player.x_mm, w.player.z_mm), (0, 0));
        let end = (w.agents.rel_x_mm[0], w.agents.rel_z_mm[0]);
        assert!(w.scene.market_clear(start, end, AGENT_RADIUS_MM, 0));
        assert!(end.1 > z);
    }

    #[test]
    fn qinghe_interrupt_landing_on_case_or_cart_does_not_catapult_the_player() {
        for (start, height) in [((qinghe::X, 5460), 1050), ((22_566, 3850), 1450)] {
            let mut w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
            (w.player.x_mm, w.player.z_mm) = start;
            w.player.elevation_mm = height;
            w.player.vel_y_mm = -6000;
            assert!(w.scene.market_clear(start, start, PLAYER_RADIUS_MM, height));
            assert!(
                !w.scene
                    .market_clear(start, start, PLAYER_RADIUS_MM, height - 100)
            );
            let mut last = start;
            for t in 0..90 {
                w.step(PlayerIntent::default());
                let p = (w.player.x_mm, w.player.z_mm);
                let v = (w.player.vel_x_mm, w.player.vel_z_mm);
                assert!(
                    norm2(delta(p, last)) <= 125 * 125,
                    "{start:?} tick {t}, {last:?} to {p:?}, v {v:?}"
                );
                assert!(norm2(v) <= 7_500 * 7_500);
                assert!(
                    w.scene
                        .market_clear(p, p, PLAYER_RADIUS_MM, w.player.elevation_mm),
                    "{start:?} tick {t} at {p:?}"
                );
                if w.player.elevation_mm < HEAD {
                    for i in 0..w.agents.tier0_count {
                        if w.agents.ai_state[i] != AI_DEAD {
                            let q = (w.agents.rel_x_mm[i], w.agents.rel_z_mm[i]);
                            assert!(
                                norm2(delta(p, q)) >= i64::from(SPACE).pow(2),
                                "{start:?} {p:?} hit person {i} at {q:?}"
                            );
                        }
                    }
                }
                last = p;
            }
            assert_eq!(w.player.elevation_mm, 0, "airborne at {last:?}");
            assert!(
                norm2(delta(start, last)) <= 2_500 * 2_500,
                "drifted to {last:?}"
            );
        }
    }

    #[test]
    fn qinghe_interrupt_recruitment_reserves_space_on_both_approaches() {
        for hero in [(-4400, 18_800), (18_585, -10_900)] {
            let mut w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
            (w.player.x_mm, w.player.z_mm) = hero;
            w.player.elevation_mm = w.scene.terrain_height_at(hero.0, hero.1, 45_000).0;
            w.apply_companion_action(1);
            let q = (hero.0 + 1900, hero.1 + 1550);
            w.agents.rel_x_mm[0] = q.0;
            w.agents.rel_z_mm[0] = q.1;
            w.agents.ai_state[0] = AI_IDLE;
            w.agents.rebuild_tier0_spatial();
            w.step(PlayerIntent {
                companion_action: Some(1),
                ..Default::default()
            });
            let m = &w.companion_squad.members[1];
            let p = (m.x_mm, m.z_mm);
            let r = (w.agents.rel_x_mm[0], w.agents.rel_z_mm[0]);
            assert!(
                m.recruited && qinghe::traffic_area(p.0, p.1),
                "{hero:?} {p:?}"
            );
            assert!(
                norm2(delta(p, r)) >= i64::from(PASS).pow(2),
                "{hero:?} {p:?} near {r:?}"
            );
            assert!(w.scene.market_clear(p, p, AGENT_RADIUS_MM, 0));
        }
    }

    #[test]
    fn qinghe_interrupt_steering_at_the_exit_is_not_a_regional_transfer() {
        let mut w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
        let from = (6000, 8000);
        let m = &mut w.companion_squad.members[2];
        (m.x_mm, m.z_mm) = from;
        let mut last = from;
        for z in [10_200, 10_201, 10_202] {
            (w.player.x_mm, w.player.z_mm) = (27_900, z);
            w.step(PlayerIntent::default());
            let m = &w.companion_squad.members[2];
            let p = (m.x_mm, m.z_mm);
            assert!(
                norm2(delta(p, last)) < 125 * 125,
                "at {z} from {last:?} to {p:?}"
            );
            last = p;
        }
    }

    #[test]
    fn qinghe_a_vertical_descent_must_find_room_beside_the_shopkeeper() {
        let mut w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
        let seller = w.confectioner().unwrap().agent_idx;
        let r = w
            .life_sim
            .residents
            .iter_mut()
            .find(|r| r.agent_idx == seller)
            .unwrap();
        r.dwell_ticks = 400;
        let start = (qinghe::X, 4600);
        (w.player.x_mm, w.player.z_mm) = start;
        w.player.elevation_mm = 1850;
        w.player.vel_y_mm = -6000;
        assert_eq!(
            (w.agents.rel_x_mm[seller], w.agents.rel_z_mm[seller]),
            qinghe::WORK
        );
        w.agents.rebuild_tier0_spatial();
        let mut last = start;
        for t in 0..90 {
            w.step(PlayerIntent::default());
            let p = (w.player.x_mm, w.player.z_mm);
            let q = (w.agents.rel_x_mm[seller], w.agents.rel_z_mm[seller]);
            assert_eq!(q, qinghe::WORK);
            assert!(
                norm2(delta(p, last)) <= 125 * 125,
                "tick {t} jumped {last:?} to {p:?}"
            );
            if w.player.elevation_mm < HEAD {
                assert!(
                    norm2(delta(p, q)) >= i64::from(SPACE).pow(2),
                    "tick {t} {p:?} {q:?}"
                );
            }
            assert!(
                w.scene
                    .market_clear(p, p, PLAYER_RADIUS_MM, w.player.elevation_mm),
                "tick {t} {p:?}"
            );
            last = p;
        }
        assert!(w.player.elevation_mm < 160, "still airborne at {last:?}");
    }

    #[test]
    fn qinghe_yield_does_not_reverse_at_the_centre_of_a_gap() {
        let w = SimWorld::new(121, 8_000, 96, &ContentRegistry::default());
        let neighbour = Walk {
            slot: 1,
            start: (16554, 8601),
            end: (16554, 8601),
        };
        // A tea flag to the north, a bystander to the south. Once the
        // walker has picked the clear side there is room to stay on it.
        let at = (16753, 6917);
        let next = yield_step(
            &w.scene,
            at,
            at,
            (15993, 6900),
            (4300, 0),
            &[neighbour],
            AGENT_RADIUS_MM,
        );
        assert!(next.1 > at.1);
        let post = (
            qinghe::layout::TEA_FLAG.0,
            qinghe::layout::TEA_FLAG.1 - qinghe::layout::FLAG_OFFSET,
        );
        let at_edge = (post.0, post.1 + 42 + AGENT_RADIUS_MM);
        assert_eq!(walking_radius(&w.scene, at_edge, false), AGENT_RADIUS_MM);
        assert_eq!(
            walking_radius(&w.scene, (post.0, post.1 + 700), false),
            WALK_BY
        );
        assert_eq!(
            walking_radius(&w.scene, qinghe::WORK, true),
            AGENT_RADIUS_MM
        );
    }

    #[test]
    fn qinghe_yield_does_not_step_back_into_a_clear_lane_for_more_space() {
        let w = SimWorld::new(42, 512, 96, &ContentRegistry::default());
        let at = (6639, 6562);
        let neighbour = Walk {
            slot: 1,
            start: (6365, 5862),
            end: (6365, 5862),
        };
        assert!(people_clear(at, at, neighbour.start, neighbour.end, PASS));
        for (x, v) in [(2254, 6800), (7650, -1900)] {
            let next = yield_step(
                &w.scene,
                at,
                (at.0 - 21, at.1 + 10),
                (x, 7343),
                (v, 0),
                &[neighbour],
                WALK_BY,
            );
            assert_eq!(next, at, "crossed while already safe");
            assert!(people_clear(at, next, (x, 7343), (at.0, 7343), SPACE));
        }
    }

    #[test]
    fn qinghe_can_walk_both_ways_at_different_speeds_after_waiting() {
        let mut before = Vec::new();
        let mut after = Vec::new();
        let mut nearby = Vec::new();
        // Independent phases across the usable width of the street. Include
        // 205, where a 759 mm pass at the first post used to stall for good.
        let approaches = (0..48).map(|i| {
            let speed = [330, 610, 850, 1000][i as usize % 4];
            (
                205 + i as u64,
                i * 73 % 326,
                speed,
                0,
                6670 + i * 491 % 2390,
            )
        });
        // Seed, start delay, held axis, stop at the shop, position across street.
        for (seed, delay, speed, linger, lane) in [
            (42, 0, 1000, 0, 7275),
            (42, 0, 1000, 480, 7275),
            (913, 137, 590, 0, 7275),
            (913, 137, 590, 480, 7275),
            (3, 68, 320, 0, 7275),
            (119, 10, 120, 0, 7780),
            (3, 68, 320, 480, 7275),
            (120, 0, 1000, 0, 6675),
            (121, 51, 640, 180, 6900),
            (122, 102, 410, 0, 7125),
            (123, 153, 720, 360, 7340),
            (124, 27, 1000, 0, 7600),
            (125, 78, 640, 180, 7850),
            (126, 129, 410, 0, 8080),
            (127, 3, 720, 360, 8300),
            (128, 54, 1000, 0, 8530),
            (129, 105, 640, 180, 8750),
            (130, 156, 410, 0, 8985),
            (131, 30, 720, 360, 9010),
        ]
        .into_iter()
        .chain(approaches)
        {
            let mut w = SimWorld::new(seed, 8_000, 96, &ContentRegistry::default());
            let n = w.agents.tier0_count;
            let mut hold = 0;
            let mut leg = 0;
            let mut stops = 0;
            let mut longest = 0;
            // Bound total time too. Creeping forward just a millimetre per
            // step would defeat a test that only looked for stationary feet.
            // Match W15-1's 4-gear speed ladder (`Stroll/Walk/Jog/Sprint`) with
            // ~3 s slack for C1 acceleration, 180° pivot braking, and crowd passing.
            let mag = i32::from(speed);
            let expected_mm_s = if mag <= 340 {
                let band = ((mag - 80).clamp(0, 260) * 1_000) / 260;
                (FOOT_SPEED_STROLL_MM_S * (620 + (380 * band) / 1_000)) / 1_000
            } else if mag <= 660 {
                let band = ((mag - 340).clamp(0, 320) * 1_000) / 320;
                (FOOT_SPEED_WALK_MM_S * (720 + (280 * band) / 1_000)) / 1_000
            } else if mag <= 910 {
                let band = ((mag - 660).clamp(0, 250) * 1_000) / 250;
                (FOOT_SPEED_JOG_MM_S * (780 + (220 * band) / 1_000)) / 1_000
            } else {
                FOOT_SPEED_SPRINT_MM_S
            };
            let walk = 47_200 * FIXED_HZ as i32 / expected_mm_s;
            let budget = delay + linger + walk + (lane - 6450) / 28 + 180;
            for f in 0..budget {
                let a = (w.player.x_mm, w.player.z_mm);
                let mut key = PlayerIntent::default();
                if f >= delay {
                    match leg {
                        0 if a.1 >= lane => leg = 1,
                        1 if a.0 >= 19_300 && hold >= linger => {
                            if linger == 480 {
                                for m in &w.companion_squad.members {
                                    assert!(
                                        norm2(delta(a, (m.x_mm, m.z_mm))) < 3350 * 3350,
                                        "{seed} companion {:?} left behind at {},{}",
                                        m.id,
                                        m.x_mm,
                                        m.z_mm
                                    );
                                }
                            }
                            leg = 2;
                        }
                        2 if a.0 <= -4_300 => {
                            leg = 3;
                            break;
                        }
                        _ => {}
                    }
                    match leg {
                        0 => key.move_z = 500,
                        1 if a.0 >= 19_300 => hold += 1,
                        1 => key.move_x = speed,
                        _ => key.move_x = -speed,
                    }
                }
                positions(&w, &mut before);

                w.step(key);
                positions(&w, &mut after);
                let b = (w.player.x_mm, w.player.z_mm);
                assert!(
                    w.scene.market_clear(a, b, PLAYER_RADIUS_MM, 0),
                    "{seed} {leg} {f} hero"
                );
                nearby.clear();
                for (i, (&c, &d)) in before.iter().zip(&after).enumerate() {
                    if (i < n && w.agents.ai_state[i] == AI_DEAD)
                        || (!on_market(c.0, c.1) && !on_market(d.0, d.1))
                    {
                        continue;
                    }
                    assert!(
                        w.scene.market_clear(c, d, AGENT_RADIUS_MM, 0),
                        "{seed} frame {f} actor {i} {c:?} to {d:?}"
                    );
                    assert!(
                        norm2(delta(c, d)) <= 74 * 74,
                        "{seed} frame {f} actor {i} jumped"
                    );
                    assert!(
                        people_clear(a, b, c, d, SPACE),
                        "{seed} frame {f} player and {i}"
                    );
                    for &(j, p, q) in &nearby {
                        assert!(
                            people_clear(c, d, p, q, PASS),
                            "{seed} z{lane} frame {f} actors {i} {c:?}->{d:?} and {j} {p:?}->{q:?}"
                        );
                    }
                    nearby.push((i, c, d));
                }
                if a == b && (key.move_x != 0 || key.move_z != 0) {
                    stops += 1;
                    longest = longest.max(stops);
                } else {
                    stops = 0;
                }
            }
            eprintln!(
                "route {seed} z{lane} pace {speed} pause {linger} ticks {} wait {longest}",
                w.tick
            );
            assert_eq!(
                leg, 3,
                "{seed} too slow or stopped at {}, {}",
                w.player.x_mm, w.player.z_mm
            );
            assert!(longest < 30, "{seed}: long queue {longest}");
        }
    }
}
