//! Keep one local rigid-body set as the player travels. Scene indices are
//! stable. A slot is only an address in the current physics pass.
use super::*;
use jianghu_world::PropDef;

pub(super) const RADIUS_MM: i32 = 24_000;
const FOLLOW_MM: u32 = 8_000;

fn raid_keg(p: &PropDef) -> bool {
    p.kind == PropKind::PowderKeg && (p.x_mm > 46_000 || p.x_mm < -44_000)
}

impl SimWorld {
    pub(in crate::sim) fn follow_scene_props(&mut self) {
        let b = &self.destructibles_v2;
        let dx = b.center_x_mm.abs_diff(self.player.x_mm);
        let dz = b.center_z_mm.abs_diff(self.player.z_mm);
        if dx >= FOLLOW_MM || dz >= FOLLOW_MM || dx * dx + dz * dz >= FOLLOW_MM * FOLLOW_MM {
            self.refresh_props(false);
        }
    }

    pub(in crate::sim) fn rearm_raid_kegs(&mut self) {
        let mut changed = false;
        for p in &mut self.scene.props {
            if raid_keg(p) {
                changed |= p.is_destroyed || p.hp != PropKind::PowderKeg.max_hp();
                p.is_destroyed = false;
                p.hp = PropKind::PowderKeg.max_hp();
                p.hit_flash = 0;
            }
        }
        if changed && self.combat_physics_v2_enabled {
            self.refresh_props(true);
        }
    }

    fn refresh_props(&mut self, rearm: bool) {
        let b = &mut self.destructibles_v2;
        let old = b.clone();
        b.seed_from_scene(&self.scene, self.player.x_mm, self.player.z_mm, RADIUS_MM);
        // Restore only the dynamics of surviving bodies. Binding, health,
        // geometry and mass always come from the new scene selection.
        b.broken_total = old.broken_total;
        b.tunnels_detected = old.tunnels_detected;
        for i in 0..b.count {
            let index = b.scene_prop_idx[i] as usize;
            if rearm && raid_keg(&self.scene.props[index]) {
                continue;
            }
            if let Some(j) = old.scene_slot(index)
                && !old.shattered[j]
                && old.kind[j] == b.kind[i]
            {
                b.pos_x[i] = old.pos_x[j];
                b.pos_y[i] = old.pos_y[j];
                b.pos_z[i] = old.pos_z[j];
                b.vel_x[i] = old.vel_x[j];
                b.vel_y[i] = old.vel_y[j];
                b.vel_z[i] = old.vel_z[j];
                b.quat_q30[i] = old.quat_q30[j];
                b.omega_x[i] = old.omega_x[j];
                b.omega_y[i] = old.omega_y[j];
                b.omega_z[i] = old.omega_z[j];
                b.dual_penalty_k[i] = old.dual_penalty_k[j];
                b.active_mask[i] = old.active_mask[j];
                b.quiet_ticks[i] = old.quiet_ticks[j];
                b.impact_dir_q16[i] = old.impact_dir_q16[j];
                b.surface_normal_q16[i] = old.surface_normal_q16[j];
            }
        }
        b.write_snapshot(self.tick, 0, &mut self.destructibles_v2_snap);
    }

    /// Complement the standalone body hash with the transient region,
    /// changing scene facts and the ordered queue of delayed explosions.
    /// Invoked only in V2. No wall time, viewer state or save data.
    pub(in crate::sim) fn hash_prop_contacts(&self, h: &mut jianghu_core::StateHasher) {
        let b = &self.destructibles_v2;
        h.bytes(b"jianghu.sim.scene_props.v1")
            .i32(b.center_x_mm)
            .i32(b.center_z_mm);
        for i in 0..b.count {
            h.i32(b.scene_prop_idx[i])
                .u8(b.quiet_ticks[i])
                .i32(b.omega_x[i])
                .i32(b.omega_y[i])
                .i32(b.omega_z[i]);
        }
        // Keep the order and identity of damaged props outside the region.
        for (i, p) in self.scene.props.iter().enumerate() {
            if p.is_destroyed || p.hp != p.max_hp {
                h.u32(i as u32)
                    .i32(i32::from(p.hp))
                    .u8(u8::from(p.is_destroyed));
            }
        }
        h.u32(u32::MAX).u32(self.pending_keg_blasts.len() as u32);
        for k in &self.pending_keg_blasts {
            h.i32(k.x_mm)
                .i32(k.base_y_mm)
                .i32(k.z_mm)
                .u8(k.floor_level)
                .u8(k.delay_ticks)
                .u8(k.chain_depth);
        }
    }
}

#[cfg(test)]
mod tests;
