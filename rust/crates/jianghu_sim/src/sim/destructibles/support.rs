//! Storey-aware contacts for scene furniture. The standalone courtyard
//! uses its own authored floor and walls.
use super::*;
use crate::aegis_crowd::SolidBox2dMm;

impl DestructibleBubble192 {
    /// Step all awake props against live `SettlementScene` ground/stairs/walls (single-threaded
    /// deterministic per `LWR-14` since `1T` beats `MT` below ~2,500 rigid bodies!).
    pub fn step_in_scene(
        &mut self,
        scene: &SettlementScene,
        wall_boxes: &[SolidBox2dMm],
        use_simd: bool,
    ) {
        let n = self.count;
        if n == 0 || self.awake_count() == 0 {
            return;
        }
        // The owning scene determines the storey, even during vertical motion.
        let mut levels = [0u8; MAX_DESTRUCTIBLE_BODIES];
        for (i, level) in levels.iter_mut().take(n).enumerate() {
            if let Some(p) = scene.props.get(self.scene_prop_idx[i] as usize) {
                *level = p.floor_level;
            }
        }
        // Save pre-step positions for post-primal dual velocity derivation.
        let mut prev_y = [0i32; MAX_DESTRUCTIBLE_BODIES];
        prev_y[..n].copy_from_slice(&self.pos_y[..n]);

        // Step 1: Bit-exact AVX2 / scalar SoA linear gravity + Q16 integration!
        integrate_soa_axis(
            &mut self.pos_x,
            &mut self.vel_x,
            &self.active_mask,
            0,
            use_simd,
        );
        integrate_soa_axis(
            &mut self.pos_y,
            &mut self.vel_y,
            &self.active_mask,
            GRAVITY_TICK_MM_S,
            use_simd,
        );
        integrate_soa_axis(
            &mut self.pos_z,
            &mut self.vel_z,
            &self.active_mask,
            0,
            use_simd,
        );

        // Step 2 (LWR-07): Symmetric FORWARD primal sweep (floor/stairs/walls + prop-vs-prop)!
        for (i, &level) in levels.iter().enumerate().take(n) {
            if self.active_mask[i] != 0 {
                self.clamp_scene_bounds_single(i, scene, wall_boxes, level);
            }
        }
        self.resolve_contacts(false, Some(&levels));
        self.resolve_contacts(true, Some(&levels));

        // No other body moves after the reverse contact sweep. Reuse the final
        // support sample for sleep, dual ascent and the tunnel check.
        for i in (0..n).rev() {
            if self.active_mask[i] == 0 {
                continue;
            }
            let py = prev_y[i];
            let floor_y = self.clamp_scene_bounds_single(i, scene, wall_boxes, levels[i]);
            let min_y = floor_y + self.hy[i];
            let grounded = self.pos_y[i] <= min_y + 2;
            if grounded {
                self.pos_y[i] = min_y;
                // Zero-restitution resting clamp (`LWR-07`) kills any heavy-on-light rebound!
                let dy = self.pos_y[i] - py;
                if dy.abs() <= 4 && self.vel_y[i].abs() < 600 {
                    self.vel_y[i] = 0;
                }
                self.dual_penalty_k[i] = (self.dual_penalty_k[i] + 2_000).min(12_000_000);
            } else {
                let k_min = (4 * i64::from(self.mass_grams[i])).max(4_000);
                self.dual_penalty_k[i] = ((self.dual_penalty_k[i] * 9) / 10).max(k_min);
            }
            self.integrate_orientation_and_sleep(i, grounded);

            // Exact tunnel check against scene floor support.
            if self.pos_y[i] - self.hy[i] < floor_y - 2 {
                self.tunnels_detected = self.tunnels_detected.saturating_add(1);
            }
        }
    }

    fn clamp_scene_bounds_single(
        &mut self,
        i: usize,
        scene: &SettlementScene,
        wall_boxes: &[SolidBox2dMm],
        level: u8,
    ) -> i32 {
        let bottom = self.pos_y[i] - self.hy[i];
        if level == 0 && bottom < 3600 {
            for w in wall_boxes {
                self.push_wall(i, w);
            }
        } else {
            // The crowd index contains only low ground walls. Upper rooms and
            // mountain terraces use the actual vertical span of the wall.
            let top = self.pos_y[i] + self.hy[i];
            for w in &scene.walls {
                if w.floor_level != level
                    || w.is_stone_parapet
                    || bottom >= w.base_y_mm + w.height_mm
                    || top <= w.base_y_mm
                {
                    continue;
                }
                self.push_wall(
                    i,
                    &SolidBox2dMm {
                        min_x_mm: w.min_x,
                        max_x_mm: w.max_x,
                        min_z_mm: w.min_z,
                        max_z_mm: w.max_z,
                    },
                );
            }
        }
        let floor_y = height_mm(
            scene,
            self.pos_x[i],
            self.pos_z[i],
            self.hx[i],
            self.hz[i],
            Some(level),
        );
        let min_y = floor_y + self.hy[i];
        if self.pos_y[i] <= min_y {
            self.pos_y[i] = min_y;
            self.surface_normal_q16[i] = [0, Q16_ONE, 0];
            if self.vel_y[i] < -650 {
                self.vel_y[i] = (-self.vel_y[i] * 25) / 100;
            } else if self.vel_y[i] < 0 {
                self.vel_y[i] = 0;
            }
            self.vel_x[i] = (self.vel_x[i] * 86) / 100;
            self.vel_z[i] = (self.vel_z[i] * 86) / 100;
        }

        floor_y
    }
    fn push_wall(&mut self, i: usize, w: &SolidBox2dMm) {
        let hx = self.hx[i];
        let hz = self.hz[i];
        if self.pos_x[i] + hx > w.min_x_mm
            && self.pos_x[i] - hx < w.max_x_mm
            && self.pos_z[i] + hz > w.min_z_mm
            && self.pos_z[i] - hz < w.max_z_mm
        {
            let pen_l = (self.pos_x[i] + hx) - w.min_x_mm;
            let pen_r = w.max_x_mm - (self.pos_x[i] - hx);
            let pen_b = (self.pos_z[i] + hz) - w.min_z_mm;
            let pen_t = w.max_z_mm - (self.pos_z[i] - hz);
            let min_x = pen_l.min(pen_r);
            let min_z = pen_b.min(pen_t);
            if min_x <= min_z {
                if pen_l <= pen_r {
                    self.pos_x[i] -= pen_l;
                    if self.vel_x[i] > 0 {
                        self.vel_x[i] = (-self.vel_x[i] * 35) / 100;
                    }
                    self.surface_normal_q16[i] = [-Q16_ONE, 0, 0];
                } else {
                    self.pos_x[i] += pen_r;
                    if self.vel_x[i] < 0 {
                        self.vel_x[i] = (-self.vel_x[i] * 35) / 100;
                    }
                    self.surface_normal_q16[i] = [Q16_ONE, 0, 0];
                }
            } else if pen_b <= pen_t {
                self.pos_z[i] -= pen_b;
                if self.vel_z[i] > 0 {
                    self.vel_z[i] = (-self.vel_z[i] * 35) / 100;
                }
                self.surface_normal_q16[i] = [0, 0, -Q16_ONE];
            } else {
                self.pos_z[i] += pen_t;
                if self.vel_z[i] < 0 {
                    self.vel_z[i] = (-self.vel_z[i] * 35) / 100;
                }
                self.surface_normal_q16[i] = [0, 0, Q16_ONE];
            }
        }
    }
}

/// Use the highest supporting surface under the footprint on this storey.
/// Free debris has no assigned storey and retains its terrain and stair rule.
#[inline]
pub(super) fn height_mm(
    scene: &SettlementScene,
    x: i32,
    z: i32,
    hx: i32,
    hz: i32,
    level: Option<u8>,
) -> i32 {
    let mut best = scene.ground_height_mm(x, z);
    for (sx, sz) in [
        (x - hx, z - hz),
        (x + hx, z - hz),
        (x - hx, z + hz),
        (x + hx, z + hz),
    ] {
        let gy = scene.ground_height_mm(sx, sz);
        if gy > best {
            best = gy;
        }
    }
    if let Some(level) = level {
        for f in &scene.floors {
            if f.floor_level == level
                && f.building_id.is_some()
                && f.y_mm > best
                && x + hx >= f.min_x
                && x - hx <= f.max_x
                && z + hz >= f.min_z
                && z - hz <= f.max_z
            {
                best = f.y_mm;
            }
        }
    }
    for st in &scene.stairs {
        if let Some(level) = level
            && level != st.from_floor
            && level != st.to_floor
        {
            continue;
        }
        if x + hx >= st.min_x && x - hx <= st.max_x && z + hz >= st.min_z && z - hz <= st.max_z {
            let (span, pos) = match st.ascend_axis {
                0 => (
                    (st.max_x - st.min_x).max(1),
                    (x - st.min_x).clamp(0, st.max_x - st.min_x),
                ),
                1 => (
                    (st.max_x - st.min_x).max(1),
                    (st.max_x - x).clamp(0, st.max_x - st.min_x),
                ),
                2 => (
                    (st.max_z - st.min_z).max(1),
                    (z - st.min_z).clamp(0, st.max_z - st.min_z),
                ),
                _ => (
                    (st.max_z - st.min_z).max(1),
                    (st.max_z - z).clamp(0, st.max_z - st.min_z),
                ),
            };
            let sy = st.base_y_mm
                + ((i64::from(st.top_y_mm - st.base_y_mm) * i64::from(pos)) / i64::from(span))
                    as i32;
            if sy > best {
                best = sy;
            }
        }
    }
    best
}

#[cfg(test)]
mod tests;
