//! Static queries while building one settlement's walking routes.
//! The scene stays borrowed for the entire build. A later build after
//! damage, a door change or a slot load always gets its own geometry.

use super::{
    BuildingId, SettlementScene, push_circle_out_of_aabb, push_circle_out_of_disc,
    push_circle_out_of_prop,
};
use std::collections::BTreeMap;

const CELL_MM: i32 = 4_096;
type Cell = (u8, i32, i32);
type Cells = BTreeMap<Cell, Vec<usize>>;

fn cell(floor: u8, x: i32, z: i32) -> Cell {
    (floor, x.div_euclid(CELL_MM), z.div_euclid(CELL_MM))
}

pub(crate) struct WalkSurface<'a> {
    scene: &'a SettlementScene,
    radius: i32,
    cells: Option<Cells>,
}

impl<'a> WalkSurface<'a> {
    pub(crate) fn scene(&self) -> &'a SettlementScene {
        self.scene
    }

    pub(crate) fn new(scene: &'a SettlementScene, radius: i32) -> Self {
        Self {
            scene,
            radius,
            cells: build_cells(scene, radius),
        }
    }

    #[cfg(test)]
    pub(crate) fn exhaustive(scene: &'a SettlementScene, radius: i32) -> Self {
        Self {
            scene,
            radius,
            cells: None,
        }
    }

    /// A route probe uses the floor resolver's pass-through door policy.
    pub(crate) fn project(
        &self,
        x: &mut i32,
        z: &mut i32,
        floor: u8,
        building: Option<BuildingId>,
    ) {
        let Some(cells) = &self.cells else {
            self.scene
                .resolve_circle_collision_at_floor(x, z, self.radius, true, floor, building);
            return;
        };
        self.scene
            .project_on_floor(x, z, self.radius, floor, building, |x, z| {
                let n_walls = self.scene.walls.len();
                let n_walls_props = n_walls + self.scene.props.len();
                let mut next = 0;
                'search: loop {
                    let key = cell(floor, *x, *z);
                    let Some(ids) = cells.get(&key) else { break };
                    let start = ids.partition_point(|&i| i < next);
                    for &i in &ids[start..] {
                        if i < n_walls {
                            let w = &self.scene.walls[i];
                            push_circle_out_of_aabb(
                                x,
                                z,
                                self.radius,
                                w.min_x,
                                w.max_x,
                                w.min_z,
                                w.max_z,
                            );
                        } else if i < n_walls_props {
                            let p = &self.scene.props[i - n_walls];
                            push_circle_out_of_prop(
                                x,
                                z,
                                self.radius,
                                p.x_mm,
                                p.z_mm,
                                p.kind.radius_mm(),
                            );
                        } else {
                            let col = &self.scene.columns[i - n_walls_props];
                            let cr = col.radius_mm.max(140);
                            push_circle_out_of_disc(x, z, self.radius, col.x_mm, col.z_mm, cr);
                        }
                        // A contact can move the actor into a later obstacle
                        // outside the original cell. Resume in authoring order.
                        if cell(floor, *x, *z) != key {
                            next = i + 1;
                            continue 'search;
                        }
                    }
                    break;
                }
            });
    }
}

fn build_cells(scene: &SettlementScene, radius: i32) -> Option<Cells> {
    let mut cells = Cells::new();
    let mut insert = |i, floor, x0: i32, x1: i32, z0: i32, z1: i32| {
        let (_, left, top) = cell(floor, x0.checked_sub(radius)?, z0.checked_sub(radius)?);
        let (_, right, bottom) = cell(floor, x1.checked_add(radius)?, z1.checked_add(radius)?);
        // Overlong or invalid rectangles fall back to the ordered scan.
        let width = i64::from(right) - i64::from(left) + 1;
        let depth = i64::from(bottom) - i64::from(top) + 1;
        if width <= 0 || depth <= 0 || width * depth > 256 {
            return None;
        }
        for x in left..=right {
            for z in top..=bottom {
                cells.entry((floor, x, z)).or_default().push(i);
            }
        }
        Some(())
    };
    for (id, w) in scene.walls.iter().enumerate() {
        insert(id, w.floor_level, w.min_x, w.max_x, w.min_z, w.max_z)?;
    }
    for (idx, p) in scene.props.iter().enumerate() {
        if p.blocks_route() {
            let r = p.kind.radius_mm();
            insert(
                scene.walls.len() + idx,
                p.floor_level,
                p.x_mm.checked_sub(r)?,
                p.x_mm.checked_add(r)?,
                p.z_mm.checked_sub(r)?,
                p.z_mm.checked_add(r)?,
            )?;
        }
    }
    let col_base = scene.walls.len() + scene.props.len();
    for (idx, col) in scene.columns.iter().enumerate() {
        let r = col.radius_mm.max(140);
        insert(
            col_base + idx,
            col.floor_level,
            col.x_mm.checked_sub(r)?,
            col.x_mm.checked_add(r)?,
            col.z_mm.checked_sub(r)?,
            col.z_mm.checked_add(r)?,
        )?;
    }
    Some(cells)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PropKind;
    use jianghu_core::RngService;

    fn town() -> SettlementScene {
        SettlementScene::build_qinghe(&mut RngService::new(42))
    }

    fn assert_position(
        surface: &WalkSurface<'_>,
        x: i32,
        z: i32,
        level: u8,
        room: Option<BuildingId>,
    ) {
        let (mut a, mut b) = (x, z);
        let (mut c, mut d) = (x, z);
        surface.scene.resolve_circle_collision_at_floor(
            &mut a,
            &mut b,
            surface.radius,
            true,
            level,
            room,
        );
        surface.project(&mut c, &mut d, level, room);
        assert_eq!((a, b), (c, d), "probe {x},{z} on {level} in {room:?}");
    }

    #[test]
    fn route_candidates_match_the_full_floor_pass_before_and_after_damage() {
        let mut scene = town();
        for damaged in [false, true] {
            if damaged {
                for prop in scene.props.iter_mut().step_by(3) {
                    prop.is_destroyed = true;
                    prop.hp = 0;
                }
            }
            let surface = WalkSurface::new(&scene, 360);
            assert!(surface.cells.is_some());
            for p in &scene.props {
                let reach = p.kind.radius_mm() + 360;
                for dx in [0, 1 - reach, reach] {
                    assert_position(&surface, p.x_mm + dx, p.z_mm, p.floor_level, p.building_id);
                }
            }
            for w in &scene.walls {
                for (x, z) in [(w.min_x - 359, w.min_z), (w.max_x, w.max_z + 1)] {
                    assert_position(&surface, x, z, w.floor_level, w.building_id);
                }
            }
            for x in -3..=3 {
                for z in -3..=12 {
                    for step in [-1, 0, 1] {
                        assert_position(&surface, x * CELL_MM + step, z * CELL_MM - step, 0, None);
                    }
                }
            }
        }
    }

    #[test]
    fn crossing_a_cell_continues_in_wall_then_prop_order() {
        let mut scene = town();
        let mut first = scene.walls[0].clone();
        first.floor_level = 1;
        (first.min_x, first.max_x, first.min_z, first.max_z) = (-500, -1, -500, 500);
        let mut next = first.clone();
        next.min_x = 410;
        next.max_x = 570;
        scene.walls = vec![first, next];
        let mut jar = scene
            .props
            .iter()
            .find(|p| p.kind == PropKind::WineJar)
            .unwrap()
            .clone();
        jar.floor_level = 1;
        (jar.x_mm, jar.z_mm, jar.y_mm) = (720, 0, 3450);
        let mut door = jar.clone();
        door.kind = PropKind::DoorLeaf;
        door.x_mm = 40;
        scene.props = vec![jar, door];
        let surface = WalkSurface::new(&scene, 360);
        let (mut x, mut z) = (-1, 0);
        surface.project(&mut x, &mut z, 1, None);
        // The first wall pushes to 359. The second pushes to 50.
        // The jar finishes at 40. Revisiting the first wall is incorrect.
        assert_eq!((x, z), (40, 0));
        // DoorLeaf is non-solid. Keep the original actor behavior for both flags.
        for pass_doors in [false, true] {
            let (mut x, mut z) = (-1, 0);
            assert_eq!(
                scene.resolve_circle_collision_at_floor(&mut x, &mut z, 360, pass_doors, 1, None),
                None
            );
            assert_eq!((x, z), (40, 0));
        }
    }

    #[test]
    fn very_long_walls_use_the_unindexed_resolver() {
        let mut scene = town();
        let w = &mut scene.walls[0];
        (w.min_x, w.max_x, w.min_z, w.max_z) = (-2_000_000, 2_000_000, -500, 500);
        w.floor_level = 1;
        let surface = WalkSurface::new(&scene, 360);
        assert!(surface.cells.is_none());
        assert_position(&surface, -123_456, 0, 1, None);
    }

    #[test]
    fn the_static_index_keeps_a_destroyed_prop_but_walkers_ignore_it_until_repaired() {
        let mut jar = town()
            .props
            .into_iter()
            .find(|p| p.kind == PropKind::WineJar)
            .unwrap();
        jar.building_id = None;
        jar.floor_level = 0;
        (jar.x_mm, jar.y_mm, jar.z_mm) = (-16_000, 399, 1_000);
        // A street-managed prop must not be counted again by the floor pass.
        assert_eq!(jar.walking_extents_mm(), None);
        jar.y_mm = 400;
        for destroyed in [false, true, false] {
            jar.is_destroyed = destroyed;
            assert_eq!(jar.walking_extents_mm(), Some([320, 320]));
            assert_eq!(jar.blocks_route(), !destroyed);
            let (mut x, mut z) = (jar.x_mm, jar.z_mm);
            assert!(!jar.resolve_walking_circle(&mut x, &mut z, 360, true));
            assert_eq!(
                (x - jar.x_mm, z - jar.z_mm),
                (if destroyed { 0 } else { 680 }, 0)
            );
        }
        jar.y_mm += 1;
        assert_eq!(jar.walking_extents_mm(), None);
        jar.floor_level = 1;
        jar.y_mm += 3_450;
        assert_eq!(jar.walking_extents_mm(), None);
        jar.y_mm -= 1;
        assert_eq!(jar.walking_extents_mm(), Some([320, 320]));
    }

    #[test]
    fn box_projection_preserves_interior_ties_tangency_and_corner_rounding() {
        for ((mut x, mut z), expected) in [
            ((0, 0), (-460, 0)),
            ((15, 15), (460, 15)),
            ((0, -1), (0, -460)),
            ((0, 460), (0, 460)),
            ((103, 104), (316, 388)),
            ((-103, -104), (-316, -388)),
        ] {
            push_circle_out_of_aabb(&mut x, &mut z, 360, -100, 100, -100, 100);
            assert_eq!((x, z), expected);
        }
    }
}
