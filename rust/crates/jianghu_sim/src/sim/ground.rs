//! Static collision candidates in authoring order for the Qinghe hub.
//! Only the topology is cached. Door and breakage state comes from the live scene.
use crate::character_kernel::{
    CharacterBody, CharacterMoveIntent, CharacterStepOutcome, step_character_body,
};
use jianghu_world::{
    SettlementScene,
    continent_pcg::HERO_HUB_HALF_M,
    settlement::{push_circle_out_of_aabb, push_circle_out_of_disc},
};

const ACCEL_MIN_MM: i32 = -288_000;
const ACCEL_CELL_MM: i32 = 8_000;
const ACCEL_DIM: usize = 72;
const ACCEL_CELLS: usize = ACCEL_DIM * ACCEL_DIM;
const ACCEL_PAD_MM: i32 = 1_600;

#[derive(Clone, Debug)]
struct CsrGridU16 {
    ranges: Vec<(u32, u16)>,
    indices: Vec<u16>,
}

impl CsrGridU16 {
    fn build<F>(count: usize, mut bounds_fn: F) -> Self
    where
        F: FnMut(usize) -> Option<(i32, i32, i32, i32)>,
    {
        let mut buckets: Vec<Vec<u16>> = vec![Vec::new(); ACCEL_CELLS];
        for idx in 0..count {
            let Some((raw_min_x, raw_max_x, raw_min_z, raw_max_z)) = bounds_fn(idx) else {
                continue;
            };
            let (min_x, max_x) = if raw_min_x <= raw_max_x {
                (raw_min_x, raw_max_x)
            } else {
                (raw_max_x, raw_min_x)
            };
            let (min_z, max_z) = if raw_min_z <= raw_max_z {
                (raw_min_z, raw_max_z)
            } else {
                (raw_max_z, raw_min_z)
            };
            let cx0 = ((min_x - ACCEL_MIN_MM).div_euclid(ACCEL_CELL_MM))
                .clamp(0, (ACCEL_DIM - 1) as i32) as usize;
            let cx1 = ((max_x - ACCEL_MIN_MM).div_euclid(ACCEL_CELL_MM))
                .clamp(0, (ACCEL_DIM - 1) as i32) as usize;
            let cz0 = ((min_z - ACCEL_MIN_MM).div_euclid(ACCEL_CELL_MM))
                .clamp(0, (ACCEL_DIM - 1) as i32) as usize;
            let cz1 = ((max_z - ACCEL_MIN_MM).div_euclid(ACCEL_CELL_MM))
                .clamp(0, (ACCEL_DIM - 1) as i32) as usize;
            let id_u16 = idx as u16;
            for cz in cz0..=cz1 {
                let row = cz * ACCEL_DIM;
                for cx in cx0..=cx1 {
                    buckets[row + cx].push(id_u16);
                }
            }
        }
        let total: usize = buckets.iter().map(Vec::len).sum();
        let mut ranges = Vec::with_capacity(ACCEL_CELLS);
        let mut indices = Vec::with_capacity(total);
        for b in buckets {
            let off = indices.len() as u32;
            let len = b.len() as u16;
            indices.extend_from_slice(&b);
            ranges.push((off, len));
        }
        Self { ranges, indices }
    }

    #[inline]
    fn cell_idx(x_mm: i32, z_mm: i32) -> Option<usize> {
        let rx = x_mm - ACCEL_MIN_MM;
        let rz = z_mm - ACCEL_MIN_MM;
        if rx < 0 || rz < 0 {
            return None;
        }
        let cx = (rx / ACCEL_CELL_MM) as usize;
        let cz = (rz / ACCEL_CELL_MM) as usize;
        if cx >= ACCEL_DIM || cz >= ACCEL_DIM {
            return None;
        }
        Some(cz * ACCEL_DIM + cx)
    }

    #[inline]
    fn slice_at(&self, cell: usize) -> &[u16] {
        let (off, len) = self.ranges[cell];
        let start = off as usize;
        &self.indices[start..(start + usize::from(len))]
    }
}

struct GroundContact {
    position: (i32, i32),
    bumped_door: Option<usize>,
    in_canal: bool,
}

#[derive(Clone, Debug)]
pub(super) struct SceneCollisionAccel {
    pub(super) enabled: bool,
    pub(super) aegis_all_in_grid: bool,
    solids: (usize, usize),
    aegis_walls: CsrGridU16,
    floor0_walls: CsrGridU16,
    floor0_props: CsrGridU16,
    floor0_columns: CsrGridU16,
    floor0_static_obs: CsrGridU16,
    floor0_stalls: CsrGridU16,
    floor0_trees: CsrGridU16,
    floor0_lamps: CsrGridU16,
    watchtowers: CsrGridU16,
    farmhouses: CsrGridU16,
    creeks: CsrGridU16,
    buildings: CsrGridU16,
    ramps: CsrGridU16,
    platforms: CsrGridU16,
}

impl SceneCollisionAccel {
    pub(super) fn build(
        scene: &SettlementScene,
        aegis_wall_boxes: &[crate::aegis_crowd::SolidBox2dMm],
    ) -> Self {
        let has_hub_macro_interiors = scene.macro_interiors.iter().any(|m| {
            m.footprint_min_x_mm <= 300_000
                && m.footprint_max_x_mm >= -300_000
                && m.footprint_min_z_mm <= 300_000
                && m.footprint_max_z_mm >= -300_000
        });
        let fits_u16 = scene.walls.len() < u16::MAX as usize
            && scene.props.len() < u16::MAX as usize
            && scene.columns.len() < u16::MAX as usize
            && scene.static_obstacles.len() < u16::MAX as usize
            && scene.stalls.len() < u16::MAX as usize
            && scene.trees.len() < u16::MAX as usize
            && scene.promenade_lamps.len() < u16::MAX as usize
            && aegis_wall_boxes.len() < u16::MAX as usize
            && scene.watchtowers.len() < u16::MAX as usize
            && scene.rural_farmhouses.len() < u16::MAX as usize
            && scene.woodland_creeks.len() < u16::MAX as usize
            && scene.buildings.len() < u16::MAX as usize
            && scene.terrain_ramps.len() < u16::MAX as usize
            && scene.terrain_platforms.len() < u16::MAX as usize;
        let max_lim = -ACCEL_MIN_MM - 1_600;
        let aegis_all_in_grid = fits_u16
            && aegis_wall_boxes.iter().all(|w| {
                w.min_x_mm >= -max_lim
                    && w.max_x_mm <= max_lim
                    && w.min_z_mm >= -max_lim
                    && w.max_z_mm <= max_lim
            });
        let aegis_walls = CsrGridU16::build(aegis_wall_boxes.len(), |i| {
            let w = aegis_wall_boxes[i];
            Some((
                w.min_x_mm - 1_500,
                w.max_x_mm + 1_500,
                w.min_z_mm - 1_500,
                w.max_z_mm + 1_500,
            ))
        });
        let floor0_walls = CsrGridU16::build(scene.walls.len(), |i| {
            let w = &scene.walls[i];
            (w.floor_level == 0).then_some((
                w.min_x - ACCEL_PAD_MM,
                w.max_x + ACCEL_PAD_MM,
                w.min_z - ACCEL_PAD_MM,
                w.max_z + ACCEL_PAD_MM,
            ))
        });
        let floor0_props = CsrGridU16::build(scene.props.len(), |i| {
            let p = &scene.props[i];
            if p.floor_level != 0 {
                return None;
            }
            let [x, z] = p.walking_extents_mm()?;
            let half_x = x + ACCEL_PAD_MM;
            let half_z = z + ACCEL_PAD_MM;
            Some((
                p.x_mm - half_x,
                p.x_mm + half_x,
                p.z_mm - half_z,
                p.z_mm + half_z,
            ))
        });
        let floor0_columns = CsrGridU16::build(scene.columns.len(), |i| {
            let c = &scene.columns[i];
            if c.floor_level != 0 {
                return None;
            }
            let r = c.radius_mm.max(140) + ACCEL_PAD_MM;
            Some((c.x_mm - r, c.x_mm + r, c.z_mm - r, c.z_mm + r))
        });
        let floor0_static_obs = CsrGridU16::build(scene.static_obstacles.len(), |i| {
            let o = &scene.static_obstacles[i];
            Some((
                o.min_x - ACCEL_PAD_MM,
                o.max_x + ACCEL_PAD_MM,
                o.min_z - ACCEL_PAD_MM,
                o.max_z + ACCEL_PAD_MM,
            ))
        });
        let floor0_stalls = CsrGridU16::build(scene.stalls.len(), |i| {
            let st = &scene.stalls[i];
            if jianghu_world::qinghe::on_market(st.x_mm, st.z_mm) && st.x_mm <= 26_000 {
                return None;
            }
            let hw = st.half_w_mm + ACCEL_PAD_MM + 200;
            let hd = st.half_d_mm + ACCEL_PAD_MM + 200;
            Some((st.x_mm - hw, st.x_mm + hw, st.z_mm - hd, st.z_mm + hd))
        });
        let floor0_trees = CsrGridU16::build(scene.trees.len(), |i| {
            let t = &scene.trees[i];
            if jianghu_world::qinghe::on_market(t.x_mm, t.z_mm) {
                return None;
            }
            let tr = (t.scale_bps * 24 / 1_000).clamp(180, 380) + ACCEL_PAD_MM;
            Some((t.x_mm - tr, t.x_mm + tr, t.z_mm - tr, t.z_mm + tr))
        });
        let floor0_lamps = CsrGridU16::build(scene.promenade_lamps.len(), |i| {
            let l = &scene.promenade_lamps[i];
            if jianghu_world::qinghe::on_market(l.x_mm, l.z_mm) {
                return None;
            }
            let lr = 260 + ACCEL_PAD_MM;
            Some((l.x_mm - lr, l.x_mm + lr, l.z_mm - lr, l.z_mm + lr))
        });
        let watchtowers = CsrGridU16::build(scene.watchtowers.len(), |i| {
            let wt = &scene.watchtowers[i];
            let s = wt.half_span_mm + ACCEL_PAD_MM;
            Some((wt.x_mm - s, wt.x_mm + s, wt.z_mm - s, wt.z_mm + s))
        });
        let farmhouses = CsrGridU16::build(scene.rural_farmhouses.len(), |i| {
            let fh = &scene.rural_farmhouses[i];
            let hw = fh.width_mm / 2 + ACCEL_PAD_MM;
            let hd = fh.depth_mm / 2 + ACCEL_PAD_MM;
            Some((fh.x_mm - hw, fh.x_mm + hw, fh.z_mm - hd, fh.z_mm + hd))
        });
        let creeks = CsrGridU16::build(scene.woodland_creeks.len(), |i| {
            let ck = &scene.woodland_creeks[i];
            Some((
                ck.min_x - ACCEL_PAD_MM,
                ck.max_x + ACCEL_PAD_MM,
                ck.min_z - ACCEL_PAD_MM,
                ck.max_z + ACCEL_PAD_MM,
            ))
        });
        let buildings = CsrGridU16::build(scene.buildings.len(), |i| {
            let b = &scene.buildings[i];
            (!b.is_background_shell).then_some((
                b.min_x - (ACCEL_PAD_MM + 400),
                b.max_x + (ACCEL_PAD_MM + 400),
                b.min_z - (ACCEL_PAD_MM + 400),
                b.max_z + (ACCEL_PAD_MM + 1_000),
            ))
        });
        let ramps = CsrGridU16::build(scene.terrain_ramps.len(), |i| {
            let r = &scene.terrain_ramps[i];
            Some((
                r.min_x - ACCEL_PAD_MM,
                r.max_x + ACCEL_PAD_MM,
                r.min_z - ACCEL_PAD_MM,
                r.max_z + ACCEL_PAD_MM,
            ))
        });
        let platforms = CsrGridU16::build(scene.terrain_platforms.len(), |i| {
            let p = &scene.terrain_platforms[i];
            Some((
                p.min_x - ACCEL_PAD_MM,
                p.max_x + ACCEL_PAD_MM,
                p.min_z - ACCEL_PAD_MM,
                p.max_z + ACCEL_PAD_MM,
            ))
        });
        Self {
            enabled: fits_u16 && !has_hub_macro_interiors,
            aegis_all_in_grid,
            solids: (scene.walls.len(), scene.props.len()),
            aegis_walls,
            floor0_walls,
            floor0_props,
            floor0_columns,
            floor0_static_obs,
            floor0_stalls,
            floor0_trees,
            floor0_lamps,
            watchtowers,
            farmhouses,
            creeks,
            buildings,
            ramps,
            platforms,
        }
    }

    #[inline]
    pub(super) fn query_aegis_walls(
        &self,
        ax: i32,
        az: i32,
        walls: &[crate::aegis_crowd::SolidBox2dMm],
        out: &mut [crate::aegis_crowd::SolidBox2dMm; crate::aegis_crowd::RESERVED_WALL_SLOTS],
    ) -> usize {
        if !self.aegis_all_in_grid {
            let mut n = 0usize;
            for w in walls {
                if n >= out.len() {
                    break;
                }
                if ax >= w.min_x_mm - 1_500
                    && ax <= w.max_x_mm + 1_500
                    && az >= w.min_z_mm - 1_500
                    && az <= w.max_z_mm + 1_500
                {
                    out[n] = *w;
                    n += 1;
                }
            }
            return n;
        }
        let Some(cell) = CsrGridU16::cell_idx(ax, az) else {
            return 0;
        };
        let mut n = 0usize;
        for &wi in self.aegis_walls.slice_at(cell) {
            if n >= out.len() {
                break;
            }
            let w = walls[usize::from(wi)];
            if ax >= w.min_x_mm - 1_500
                && ax <= w.max_x_mm + 1_500
                && az >= w.min_z_mm - 1_500
                && az <= w.max_z_mm + 1_500
            {
                out[n] = w;
                n += 1;
            }
        }
        n
    }

    pub(super) fn clear_ground_path(
        &self,
        [x0, z0]: [i32; 2],
        [x1, z1]: [i32; 2],
        walls: &[crate::aegis_crowd::SolidBox2dMm],
    ) -> bool {
        // The crowd uses up to four constraints at one position. Sight
        // must check every wall in every cell the segment may cross.
        use crate::aegis_crowd::{has_clear_los_mm, segment_hits_aabb_mm};
        let cells = (CsrGridU16::cell_idx(x0, z0), CsrGridU16::cell_idx(x1, z1));
        if self.aegis_all_in_grid
            && let (Some(a), Some(b)) = cells
        {
            let (ax, az) = (a % ACCEL_DIM, a / ACCEL_DIM);
            let (bx, bz) = (b % ACCEL_DIM, b / ACCEL_DIM);
            for row in az.min(bz)..=az.max(bz) {
                for col in ax.min(bx)..=ax.max(bx) {
                    for &i in self.aegis_walls.slice_at(row * ACCEL_DIM + col) {
                        if segment_hits_aabb_mm(x0, z0, x1, z1, &walls[usize::from(i)]) {
                            return false;
                        }
                    }
                }
            }
            return true;
        }
        has_clear_los_mm(x0, z0, x1, z1, walls)
    }

    /// Return None before committing any movement when the full floor pass is needed.
    fn project_ground(
        &self,
        scene: &SettlementScene,
        (start_x, start_z): (i32, i32),
        r: i32,
        ignore_doors: bool,
    ) -> Option<GroundContact> {
        const LIMIT: i32 = HERO_HUB_HALF_M * 1_000;
        if !self.enabled
            || self.solids != (scene.walls.len(), scene.props.len())
            || !(0..=420).contains(&r)
            || start_x.unsigned_abs() > (LIMIT - 2_000) as u32
            || start_z.unsigned_abs() > (LIMIT - 2_000) as u32
        {
            return None;
        }
        let cell = CsrGridU16::cell_idx(start_x, start_z)?;
        let mut x = start_x;
        let mut z = start_z;

        // Canal and pond first, with the same asymmetric pier ends as project_on_floor.
        let near_canal = z > scene.canal_min_z - r - 600 && z < scene.canal_max_z + r + 600;
        let mut in_canal = false;
        if near_canal {
            let on_bridge = scene
                .bridges
                .iter()
                .any(|b| x >= b.min_x + r && x <= b.max_x - r);
            let on_pier = scene.piers.iter().any(|p| {
                x >= p.min_x + r && x <= p.max_x - r && z >= p.min_z - r && z <= p.max_z - r
            });
            if !on_bridge && !on_pier && x.abs() <= SettlementScene::CANAL_HALF_LENGTH_MM {
                let water_top = scene.canal_min_z - r;
                let water_bot = scene.canal_max_z + r;
                if z > water_top && z < water_bot {
                    in_canal = true;
                    if (z - water_top) <= (water_bot - z) {
                        z = water_top;
                    } else {
                        z = water_bot;
                    }
                    if (z - start_z).abs() > 900 {
                        return None;
                    }
                }
            }
        }

        if x >= scene.pond.min_x - r - 600
            && x <= scene.pond.max_x + r + 600
            && z >= scene.pond.min_z - r - 600
            && z <= scene.pond.max_z + r + 600
        {
            let on_causeway = x >= 18_100 + r && x <= 20_900 - r;
            let gdx = i64::from(x - 19_500);
            let gdz = i64::from(z - 34_000);
            let on_gazebo = gdx * gdx + gdz * gdz <= 3_150 * 3_150;
            if !on_causeway && !on_gazebo {
                push_circle_out_of_aabb(
                    &mut x,
                    &mut z,
                    r,
                    scene.pond.min_x,
                    scene.pond.max_x,
                    scene.pond.min_z,
                    scene.pond.max_z,
                );
                if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                    return None;
                }
            }
        }

        // Check every intermediate excursion. The start cell covers the entire path
        // as long as displacement plus radius fits the 1,600 mm padding.
        for &wi in self.watchtowers.slice_at(cell) {
            let wt = &scene.watchtowers[usize::from(wi)];
            push_circle_out_of_aabb(
                &mut x,
                &mut z,
                r,
                wt.x_mm - wt.half_span_mm,
                wt.x_mm + wt.half_span_mm,
                wt.z_mm - wt.half_span_mm,
                wt.z_mm + wt.half_span_mm,
            );
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return None;
            }
        }
        for &fi in self.farmhouses.slice_at(cell) {
            let fh = &scene.rural_farmhouses[usize::from(fi)];
            let hw = fh.width_mm / 2;
            let hd = fh.depth_mm / 2;
            push_circle_out_of_aabb(
                &mut x,
                &mut z,
                r,
                fh.x_mm - hw,
                fh.x_mm + hw,
                fh.z_mm - hd,
                fh.z_mm + hd,
            );
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return None;
            }
        }
        for &ci in self.creeks.slice_at(cell) {
            let ck = &scene.woodland_creeks[usize::from(ci)];
            let on_creek_bridge = x >= ck.bridge_min_x + r && x <= ck.bridge_max_x - r;
            if !on_creek_bridge && x >= ck.min_x && x <= ck.max_x {
                push_circle_out_of_aabb(&mut x, &mut z, r, ck.min_x, ck.max_x, ck.min_z, ck.max_z);
                if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                    return None;
                }
            }
        }
        for &wi in self.floor0_walls.slice_at(cell) {
            let w = &scene.walls[usize::from(wi)];
            push_circle_out_of_aabb(&mut x, &mut z, r, w.min_x, w.max_x, w.min_z, w.max_z);
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return None;
            }
        }

        let mut bumped_door = None;
        for &pi in self.floor0_props.slice_at(cell) {
            let idx = usize::from(pi);
            if scene.props[idx].resolve_walking_circle(&mut x, &mut z, r, ignore_doors) {
                bumped_door = Some(idx);
            }
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return None;
            }
        }
        // W25-1: Mirror single-source floor-0 columns, static world obstacles, non-market stalls,
        // trees & promenade lamps strictly matching `SettlementScene::resolve_circle_collision_at_floor`.
        for &ci in self.floor0_columns.slice_at(cell) {
            let col = &scene.columns[usize::from(ci)];
            let cr = col.radius_mm.max(140);
            push_circle_out_of_disc(&mut x, &mut z, r, col.x_mm, col.z_mm, cr);
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return None;
            }
        }
        let elev_approx = scene.ground_height_mm(x, z);
        for &oi in self.floor0_static_obs.slice_at(cell) {
            let obs = &scene.static_obstacles[usize::from(oi)];
            if obs.base_y_mm > 400 && (elev_approx - obs.base_y_mm).abs() > 1_500 {
                continue;
            }
            push_circle_out_of_aabb(
                &mut x, &mut z, r, obs.min_x, obs.max_x, obs.min_z, obs.max_z,
            );
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return None;
            }
        }
        for &si in self.floor0_stalls.slice_at(cell) {
            let st = &scene.stalls[usize::from(si)];
            let px = st.half_w_mm * 92 / 100;
            let pz = st.half_d_mm * 88 / 100;
            for &(ox, oz) in &[(-px, -pz), (px, -pz), (-px, pz), (px, pz)] {
                push_circle_out_of_disc(&mut x, &mut z, r, st.x_mm + ox, st.z_mm + oz, 120);
            }
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return None;
            }
        }
        for &ti in self.floor0_trees.slice_at(cell) {
            let t = &scene.trees[usize::from(ti)];
            let tr = (t.scale_bps * 24 / 1_000).clamp(180, 380);
            push_circle_out_of_disc(&mut x, &mut z, r, t.x_mm, t.z_mm, tr);
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return None;
            }
        }
        for &li in self.floor0_lamps.slice_at(cell) {
            let l = &scene.promenade_lamps[usize::from(li)];
            push_circle_out_of_disc(&mut x, &mut z, r, l.x_mm, l.z_mm, 140);
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return None;
            }
        }

        // Preserve the final recovery pass for contacts with street furniture.
        if !scene.market_clear((x, z), (x, z), r, 0) {
            return None;
        }
        Some(GroundContact {
            position: (x, z),
            bumped_door,
            in_canal,
        })
    }

    /// Constrain a reserved walking endpoint without advancing the actor's gait.
    pub(super) fn walking_endpoint(
        &self,
        scene: &SettlementScene,
        at: (i32, i32),
        radius: i32,
    ) -> (i32, i32) {
        if let Some(hit) = self.project_ground(scene, at, radius, false) {
            return hit.position;
        }
        let (mut x, mut z) = at;
        scene.resolve_circle_collision(&mut x, &mut z, radius, false);
        (x, z)
    }

    pub(super) fn step_tier0_character_body(
        &self,
        body: &mut CharacterBody,
        intent: CharacterMoveIntent,
        scene: &SettlementScene,
        prev_xz: (i32, i32),
    ) -> CharacterStepOutcome {
        if body.floor_level != 0
            || body.active_building.is_some()
            || !intent.position_pre_integrated
            || intent.enforce_building_exclusion
            || intent.target_yaw_u16.is_some()
        {
            return step_character_body(body, intent, scene, prev_xz);
        }
        let intended_xz = (body.x_mm, body.z_mm);
        let Some(hit) =
            self.project_ground(scene, intended_xz, body.radius_mm, intent.allow_smooth_door)
        else {
            return step_character_body(body, intent, scene, prev_xz);
        };
        let (x, z) = hit.position;
        let Some(cell_post) = CsrGridU16::cell_idx(x, z) else {
            return step_character_body(body, intent, scene, prev_xz);
        };
        let prev_elev = body.elevation_mm;
        body.x_mm = x;
        body.z_mm = z;
        let water_blocked = intent.enforce_water_guard && hit.in_canal && (x, z) != intended_xz;

        // Sample the destination cell after the last push using unified `ground_height_mm`
        // (covers Hongqiao camber, timber canal bridges `190 mm`, mooring piers `120 mm`, creek bridges & 1F slabs!).
        let mut best_y = scene.ground_height_mm(x, z);
        let mut terrain_label: Option<&'static str> = None;
        for &ri in self.ramps.slice_at(cell_post) {
            let rm = &scene.terrain_ramps[usize::from(ri)];
            if x >= rm.min_x && x <= rm.max_x && z >= rm.min_z && z <= rm.max_z {
                let sx = (rm.max_x - rm.min_x).max(1);
                let sz = (rm.max_z - rm.min_z).max(1);
                let t_bps: i64 = match rm.ascend_axis {
                    0 => i64::from(x - rm.min_x) * 10_000 / i64::from(sx),
                    1 => i64::from(rm.max_x - x) * 10_000 / i64::from(sx),
                    2 => i64::from(z - rm.min_z) * 10_000 / i64::from(sz),
                    _ => i64::from(rm.max_z - z) * 10_000 / i64::from(sz),
                }
                .clamp(0, 10_000);
                let y = rm.base_y_mm
                    + ((i64::from(rm.top_y_mm - rm.base_y_mm) * t_bps) / 10_000) as i32;
                if y <= prev_elev + 1_100 && y >= best_y {
                    best_y = y;
                    terrain_label = Some("青石登仙台阶");
                }
            }
        }
        for &pi in self.platforms.slice_at(cell_post) {
            let pl = &scene.terrain_platforms[usize::from(pi)];
            if x >= pl.min_x
                && x <= pl.max_x
                && z >= pl.min_z
                && z <= pl.max_z
                && pl.top_y_mm <= prev_elev + 950
                && pl.top_y_mm >= best_y
            {
                best_y = pl.top_y_mm;
                terrain_label = Some(pl.name_zh);
            }
        }

        // Resolve stairs and storeys in the same cell.
        let cur_b = self.buildings.slice_at(cell_post).iter().find_map(|&bi| {
            let b = &scene.buildings[usize::from(bi)];
            b.contains_cutaway(x, z).then_some(b.id)
        });
        body.active_building = cur_b;
        let mut on_stair = false;
        let mut stair_floor_changed = false;
        if let Some(bid) = cur_b {
            let (new_floor, stair_elev_mm, st_flag) =
                scene.sample_stair_and_elevation(Some(bid), x, z, 0);
            on_stair = st_flag;
            stair_floor_changed = new_floor != 0;
            body.floor_level = new_floor;
            body.elevation_mm = if new_floor > 0 || st_flag {
                stair_elev_mm
            } else {
                scene.building_base_y_mm(bid).max(best_y)
            };
        } else {
            body.floor_level = 0;
            body.elevation_mm = best_y;
        }
        body.is_indoors = cur_b.is_some();

        let (actual_ds_mm, eff_speed_mm_s, wall_blocked) = body.apply_post_collision_gait(
            prev_xz,
            intended_xz,
            intent.stride_phase_per_mm,
            intent.stride_phase_max_inc,
            intent.run_speed_threshold_mm_s,
            intent.update_locomotion_gait,
        );
        CharacterStepOutcome {
            bumped_door: hit.bumped_door,
            water_blocked,
            wall_blocked,
            on_stair,
            stair_floor_changed,
            actual_ds_mm,
            eff_speed_mm_s,
            terrain_label,
        }
    }
}
