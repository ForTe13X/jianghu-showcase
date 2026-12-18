//! Lin'an movement is resolved in three phases per fixed tick. Followers
//! predict around the resident snapshot, the player takes a swept step, and
//! residents commit only if the resulting party and quay crossing are clear.
//! Everything here is derived. The route cursor remains the saved authority.

use super::RegionalCitizenLive;
use crate::{
    aegis_crowd::NeighborPedestrian,
    companion_squad::{COMPANION_COUNT, CompanionMember, CompanionSquadState},
};
use jianghu_world::{WorldRegionId, linan as lake, people_clear};

type Point = (i32, i32);
const MARGIN: i32 = 820;

/// Eight slots match the pavement capacity in linan::station. Stable slot
/// order matters because the crowd solver projects one constraint at a time.
#[derive(Default)]
pub(crate) struct Walkers {
    slots: [Option<NeighborPedestrian>; 8],
    escorts: [Option<(Point, Point)>; COMPANION_COUNT],
}
impl Walkers {
    pub fn residents(citizens: &[RegionalCitizenLive]) -> Self {
        let mut out = Self::default();
        for c in citizens
            .iter()
            .filter(|a| a.region == WorldRegionId::LinanWestLake)
        {
            let slot = &mut out.slots[usize::from(c.id % 8)];
            debug_assert!(slot.is_none());
            *slot = Some(NeighborPedestrian {
                x_mm: c.x_mm,
                z_mm: c.z_mm,
                ..Default::default()
            });
        }
        out
    }
    pub fn neighbours(&self) -> impl Iterator<Item = NeighborPedestrian> + '_ {
        self.slots.iter().flatten().copied()
    }
    /// Reserve still members before proposing any motion. Replace in
    /// stable squad order. For the later player phase the fixed velocity
    /// is exactly 60 times the displacement committed on this tick.
    pub fn reserve(&mut self, squad: &CompanionSquadState, completed: bool) {
        for (slot, m) in self.escorts.iter_mut().zip(&squad.members) {
            *slot = (m.recruited && lake::SITE.contains(m.x_mm, m.z_mm)).then(|| {
                let end = (m.x_mm, m.z_mm);
                let start = if completed {
                    (end.0 - m.vx_mm / 60, end.1 - m.vz_mm / 60)
                } else {
                    end
                };
                (start, end)
            });
        }
    }

    fn path_clear(&self, from: Point, a: Point, b: Point, radius: i32) -> bool {
        let gap = radius + lake::BODY + 12;
        self.neighbours().all(|q| {
            let centre = (q.x_mm, q.z_mm);
            people_clear(a, b, centre, centre, gap)
        }) && self.escorts.iter().flatten().all(|&(c, d)| {
            people_clear(a, b, d, d, gap) && (c == d || people_clear(from, b, c, d, gap))
        })
    }

    /// A velocity proposal does not entitle anyone to walk through a
    /// sibling, the leader or a post. Commit only a swept path, including
    /// when the direct path failed and a slide was suggested instead.
    pub fn escort(&mut self, index: usize, m: &mut CompanionMember, leader: Point, goal: Point) {
        let from = (m.x_mm, m.z_mm);
        self.escorts[index] = None;
        let end = lake::constrain_with(from, goal, lake::BODY, |a, b| {
            people_clear(a, b, leader, leader, lake::BODY + 400 + 12)
                && self.path_clear(from, a, b, lake::BODY)
        });
        self.escorts[index] = Some((from, end));
        (m.x_mm, m.z_mm) = end;
        m.vx_mm = (end.0 - from.0) * 60;
        m.vz_mm = (end.1 - from.1) * 60;
    }

    /// Entering a crossing from one side can box in someone already on
    /// the centre line. Wait one shoulder width back, even if matching the
    /// pier X first would look safe at this particular instant.
    pub fn pier_step(&self, from: Point, target: i32) -> Point {
        let (x, z) = from;
        let dx = (lake::PIER_X - x).clamp(-lake::PIER_STEP_MM, lake::PIER_STEP_MM);
        let dz = if dx == 0 {
            (target - z).clamp(-lake::PIER_STEP_MM, lake::PIER_STEP_MM)
        } else {
            0
        };
        for c in self.neighbours() {
            let offset = z - c.z_mm;
            if (c.x_mm - lake::PIER_X).abs() >= MARGIN || (offset + dz).abs() >= MARGIN {
                continue;
            }
            let retreat = if offset == 0 {
                (z - target).signum()
            } else {
                offset.signum()
            };
            let back = retreat * (MARGIN - offset.abs()).clamp(0, lake::PIER_STEP_MM);
            // Walk away only if the manoeuvre needs space. The normal
            // berth-to-shore path runs on a separate gangway support.
            if back != 0
                && lake::constrain_step(from, (x, z + back), 400) == (x, z + back)
                && self.allows(from, (x, z + back), 400)
            {
                return (0, back);
            }
            return (0, 0);
        }
        if self.allows(from, (x + dx, z + dz), 400) {
            (dx, dz)
        } else {
            (0, 0)
        }
    }
    pub fn allows(&self, from: Point, to: Point, radius: i32) -> bool {
        self.path_clear(from, from, to, radius)
    }

    pub fn step(&self, from: Point, to: Point, radius: i32) -> Point {
        lake::constrain_with(from, to, radius, |p, q| self.path_clear(from, p, q, radius))
    }
}

/// Preserve the priority of a pedestrian already crossing. When the centre
/// strip is empty, give a passenger approaching it a short reservation.
#[derive(Default)]
pub(crate) struct Party {
    positions: [Option<Point>; 4],
    pier: Option<Point>,
}
impl Party {
    pub fn snapshot(player: Point, companions: &CompanionSquadState, boarding: bool) -> Self {
        let mut group = Self {
            pier: boarding.then_some(player),
            ..Default::default()
        };
        group.positions[0] = Some(player);
        for (to, c) in group.positions[1..].iter_mut().zip(&companions.members) {
            if c.recruited && lake::SITE.contains(c.x_mm, c.z_mm) {
                *to = Some((c.x_mm, c.z_mm));
            }
        }
        group
    }
    pub(super) fn allows(&self, a: Point, b: Point) -> bool {
        if let Some((_, z)) = self.pier
            && (a.0 - lake::PIER_X).abs() >= MARGIN
            && (b.0 - lake::PIER_X).abs() < MARGIN
            && (b.1 - z).abs() <= 2300
        {
            return false;
        }
        self.positions
            .iter()
            .flatten()
            .all(|&p| people_clear(a, b, p, p, MARGIN))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_sweep_against_a_neighbour_even_if_both_positions_are_free() {
        let x = lake::PIER_X;
        let z = lake::Z + 4500;
        let mut people = Walkers::default();
        people.slots[0] = Some(NeighborPedestrian {
            x_mm: x,
            z_mm: z,
            ..Default::default()
        });
        // 777 mm separation. Both ends are clear, the middle is 776 mm away.
        let (a, b) = ((x + 776, z - 70), (x + 776, z + 70));
        assert!(people.allows(a, a, 400) && people.allows(b, b, 400));
        assert!(!people.allows(a, b, 400));
        assert!(!people.allows(b, a, 400));
        assert_ne!(people.step(a, b, 400), b);
        assert!(people.allows((x + 777, z - 70), (x + 777, z + 70), 400));
        // Moving through a neighbour is not an escape.
        assert!(!people.allows((x - 40, z), (x + 50, z), 400));
        assert!(people.allows((x + 40, z), (x + 50, z), 400));
    }

    #[test]
    fn linan_occupied_crossing_and_legacy_overlap_can_clear() {
        let x = lake::PIER_X;
        let z = lake::Z + 4500;
        let mut visitors = Party::default();
        visitors.positions[0] = Some((x, z + 1480));
        visitors.pier = visitors.positions[0];
        assert!(!visitors.allows((x + 832, z), (x + 804, z)));
        assert!(visitors.allows((x + 240, z), (x + 212, z)));
        assert!(visitors.allows((x - 812, z), (x - 840, z)));
        visitors.pier = None;
        assert!(visitors.allows((x + 832, z), (x + 804, z)));
        let mut people = Walkers::default();
        people.slots[0] = Some(NeighborPedestrian {
            x_mm: x,
            z_mm: z,
            ..Default::default()
        });
        let far = people.step((x, z + 2000), (x, z - 1900), 400);
        assert!(far.1 > z + 765 && far.1 < z + 920);
        assert_eq!(people.pier_step((x + 752, z + 557), lake::BERTH_Z), (0, 36));
        assert_eq!(people.pier_step((x, z + 835), lake::BERTH_Z), (0, 0));
        assert_eq!(people.pier_step((x, z - 560), lake::RETURN_Z), (0, -36));
        assert!(people.allows((x + 12, z), (x + 25, z), 400));
        assert!(!people.allows((x + 25, z), (x + 12, z), 400));
        assert!(people.allows((x + 810, z + 200), (x + 810, z + 100), 400));
    }
}
