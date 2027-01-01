//! Resolve attacks against scene props once. The live bubble supplies motion
//! and a pose for the fracture, while the scene owns damage and consequences.
use super::*;
use jianghu_core::WeaponClass;
use jianghu_world::PropDef;

pub(super) fn durability(p: &PropDef) -> u16 {
    if p.is_destroyed {
        return 0;
    }
    let cap = u32::from(DestructiblePropKind::from_scene_prop_kind(p.kind).base_hp_bps());
    let max = p.max_hp.max(1);
    (u32::from(p.hp.clamp(1, max) as u16) * cap).div_ceil(max as u32) as u16
}

pub(super) struct Wave {
    centre: [i32; 3],
    radius: i32,
    speed: i32,
    damage_bps: u16,
}

#[derive(Clone, Copy)]
pub(super) struct Impact {
    pub(super) dir: [i32; 3],
    pub(super) speed: i32,
    pub(super) damage_bps: u16,
}

impl Wave {
    pub(super) fn new(centre: [i32; 3], radius: i32, speed: i32, damage_bps: u16) -> Self {
        Self {
            centre,
            radius,
            speed,
            damage_bps,
        }
    }
    pub(super) fn at(&self, b: &DestructibleBubble192, slot: usize) -> Option<Impact> {
        if b.shattered[slot] {
            return None;
        }
        self.at_point(b.pos_x[slot], b.pos_y[slot], b.pos_z[slot])
    }

    fn at_point(&self, px: i32, py: i32, pz: i32) -> Option<Impact> {
        let [x, y, z] = self.centre;
        let r = i64::from(self.radius);
        if r <= 0 || py.abs_diff(y) > 3500 {
            return None;
        }
        let dx = i64::from(px) - i64::from(x);
        let dz = i64::from(pz) - i64::from(z);
        if dx.abs() > r || dz.abs() > r {
            return None;
        }
        let d2 = dx * dx + dz * dz;
        if d2 > r * r {
            return None;
        }
        let dist = isqrt_u64(d2 as u64).max(1) as i64;
        let scale = (r - dist).max(200) * 10_000 / r;
        let planar = |v: i64| (v * i64::from(Q16_ONE) / dist) as i32;
        Some(Impact {
            dir: [planar(dx), Q16_ONE / 4, planar(dz)],
            speed: (i64::from(self.speed) * scale / 10_000) as i32,
            damage_bps: (i64::from(self.damage_bps) * scale / 10_000) as u16,
        })
    }
    fn linked_hit(&self, sim: &SimWorld, slot: usize, level: u8) -> Option<(usize, Impact)> {
        let b = &sim.destructibles_v2;

        let index = usize::try_from(b.scene_prop_idx[slot]).ok()?;
        let p = sim.scene.props.get(index)?;
        // The world collision index and intact meshes stay at the placed
        // footprint. Solver motion must not transfer a hit to another object.
        if b.shattered[slot]
            || p.is_destroyed
            || p.floor_level != level
            || p.x_mm.abs_diff(self.centre[0]) > self.radius.unsigned_abs()
            || p.z_mm.abs_diff(self.centre[2]) > self.radius.unsigned_abs()
        {
            return None;
        }
        let y = placed_base_y_mm(&sim.scene, p) + b.hy[slot];
        self.at_point(p.x_mm, y, p.z_mm).map(|hit| (index, hit))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Shove {
    hit: Impact,
    actor: i32,
    weapon: WeaponClass,
}

impl SimWorld {
    /// Area attacks already spent their damage on the scene inside the
    /// authored arc. The surrounding wave carries momentum only.
    pub(in crate::sim) fn wake_area_props(&mut self, centre: [i32; 3], radius: i32, speed: i32) {
        let wave = Wave::new(centre, radius, speed, 0);
        for slot in 0..self.destructibles_v2.count {
            if let Some((_, hit)) = wave.linked_hit(self, slot, self.player.floor_level) {
                self.destructibles_v2.wake_slot(slot, hit.dir, hit.speed);
            }
        }
    }

    /// A collision behind a shoved opponent is a new hit. Convert the
    /// existing material-relative force to scene HP before committing it.
    pub(in crate::sim) fn shove_furniture(
        &mut self,
        centre: [i32; 3],
        actor: i32,
        weapon: WeaponClass,
    ) -> bool {
        let level = usize::try_from(actor)
            .ok()
            .filter(|&i| i < self.agents.tier0_count)
            .and_then(|i| self.agents.floor_level.get(i).copied())
            .unwrap_or(self.player.floor_level);
        let wave = Wave::new(centre, 1650, 4600, 2400);
        let mut broke = false;
        for slot in 0..self.destructibles_v2.count {
            let Some((index, hit)) = wave.linked_hit(self, slot, level) else {
                continue;
            };
            let p = &self.scene.props[index];
            if !self.clear_impact_path(level, [centre[0], centre[2]], [p.x_mm, p.z_mm]) {
                continue;
            }
            let hp = i32::from(p.max_hp.max(1));
            let capacity = i32::from(self.destructibles_v2.kind[slot].base_hp_bps());
            let damage = ((i32::from(hit.damage_bps) * hp + capacity / 2) / capacity).max(1);
            let yaw = atan2_u16(hit.dir[2], hit.dir[0]);
            self.resolve_prop_hit(
                index,
                damage,
                yaw,
                false,
                Some(Shove { hit, actor, weapon }),
            );
            // Lighting a ritual brazier also counts as a successful hit.
            broke |= self.scene.props[index].is_destroyed;
        }
        broke
    }

    pub(super) fn mirror_prop_hit(
        &mut self,
        index: usize,
        damage: i32,
        yaw: u16,
        fiery: bool,
        shove: Option<Shove>,
    ) {
        let p = &self.scene.props[index];
        let kind = DestructiblePropKind::from_scene_prop_kind(p.kind);
        let destroyed = p.is_destroyed;
        let (dir, speed) = if let Some(s) = shove {
            (s.hit.dir, s.hit.speed)
        } else {
            let planar = |v: i32| (i64::from(v) * i64::from(Q16_ONE) / 10_000) as i32;
            let vertical = if destroyed { Q16_ONE / 4 } else { Q16_ONE / 5 };
            let impulse = if destroyed {
                damage.max(25).saturating_mul(90).clamp(2200, 12000)
            } else {
                damage.max(15).saturating_mul(65).clamp(1600, 8000)
            };
            (
                [planar(cos_bps(yaw)), vertical, planar(sin_bps(yaw))],
                impulse,
            )
        };
        let bubble = &mut self.destructibles_v2;
        if !destroyed {
            if let Some(slot) = bubble.scene_slot(index) {
                bubble.hp_bps[slot] = durability(p);
                bubble.wake_slot(slot, dir, speed);
            }
            return;
        }
        let base_y_mm = placed_base_y_mm(&self.scene, p);
        let mut brk = bubble
            .apply_scene_prop_impulse(self.tick, index, dir, speed, u16::MAX, fiery)
            .unwrap_or(SimDestructibleBreakEvent {
                tick: self.tick,
                prop_id: index as u16,
                scene_prop_idx: index as i32,
                kind,
                pos_mm: [p.x_mm, p.y_mm + 480, p.z_mm],
                base_y_mm,
                shatter_dir_q16: dir,
                surface_normal_q16: [0, Q16_ONE, 0],
                impulse_mm_s: speed,
                fiery,
            });
        // Keep the measured contact height and impulse. Launch the effect
        // from the same place as the prop, its collision and its remnant.
        brk.pos_mm[0] = p.x_mm;
        brk.pos_mm[2] = p.z_mm;
        brk.base_y_mm = base_y_mm;
        let (weapon, actor_idx, intensity_bps, radius_mm, volume) = if let Some(s) = shove {
            (s.weapon, s.actor, 8800, 1800, 8400)
        } else {
            (
                self.hero_build.weapon_class,
                -1,
                9200,
                p.kind.radius_mm() * 2 + 450,
                8600,
            )
        };
        self.destructible_break_events_v2.push(brk);
        self.destructible_break_history.push(brk);
        self.push_combat_vfx_event(SimCombatVfxEvent {
            cast: None,
            tick: self.tick,
            kind: kind.vfx_shatter_kind(),
            pos_mm: brk.pos_mm,
            dir_q16: brk.shatter_dir_q16,
            normal_q16: brk.surface_normal_q16,
            intensity_bps,
            radius_mm,
            weapon,
            prop_kind: kind,
            actor_idx,
        });
        self.emit_acoustic_combat_event(
            kind.acoustic_shatter_kind(),
            brk.pos_mm,
            kind.acoustic_material_id(),
            volume,
        );
    }
}

#[cfg(test)]
mod tests;
