//! Wave `U1` skeleton extraction for destructible props, powder-keg chain blasts,
//! fracture debris spawning/stepping, and persistent floor decal placement.
//!
//! Preserves 100% bit-identical behavior, public APIs (`SimWorld::damage_prop`), RNG draw order,
//! and `blake3` `StateHash` while establishing the clean `impl SimWorld` module boundary for
//! Wave `U2` lazy 192-body 6-DoF AVBD destructibles.

use super::*;
use jianghu_world::SubstanceKind;

impl SimWorld {
    pub(super) fn step_keg_blasts(&mut self) {
        if self.pending_keg_blasts.is_empty() {
            return;
        }
        let mut ready = Vec::new();
        let mut i = 0;
        while i < self.pending_keg_blasts.len() {
            if self.pending_keg_blasts[i].delay_ticks == 0 {
                ready.push(self.pending_keg_blasts.swap_remove(i));
            } else {
                self.pending_keg_blasts[i].delay_ticks -= 1;
                i += 1;
            }
        }
        for blast in ready {
            self.keg_explosions_total = self.keg_explosions_total.saturating_add(1);
            let pan = ((blast.x_mm - self.player.x_mm) as f32 / 16_000.0).clamp(-1.0, 1.0);
            self.emit_audio(SimAudioKind::KegExplosion, pan, 0.98);
            self.emit_vfx(
                SimVfxKind::FireMeteorLotus,
                blast.x_mm,
                220,
                blast.z_mm,
                0,
                3_900,
                2,
                true,
                [1.0, 0.42, 0.12],
                [6.2, 2.2, 0.35],
            );
            self.add_decal(DecalKind::ScorchMark, blast.x_mm, blast.z_mm, 2_900, 0);
            self.spawn_debris(
                blast.x_mm,
                560,
                blast.z_mm,
                PropMaterial::IronBrazier,
                16,
                0,
                true,
            );
            self.screen_shake_bps = self.screen_shake_bps.max(5_400);

            let mut hits = 0usize;
            let r2 = 4_300i64 * 4_300i64;
            let t0 = self.agents.tier0_count;
            for a in 0..t0 {
                if self.agents.ai_state[a] == AI_DEAD
                    || !matches!(
                        Faction::from_u8(self.agents.faction[a]),
                        Faction::BlackwindBandit
                            | Faction::WildlingWolf
                            | Faction::WildlingBoar
                            | Faction::WildlingTiger
                    )
                {
                    continue;
                }
                let dx = i64::from(self.agents.rel_x_mm[a] - blast.x_mm);
                let dz = i64::from(self.agents.rel_z_mm[a] - blast.z_mm);
                if dx * dx + dz * dz <= r2 {
                    let dir = atan2_u16(dz as i32, dx as i32);
                    self.damage_agent(a, 148, dir, 8_600, 34, 0, 180, true, ElemAxis::Fire);
                    hits += 1;
                }
            }

            let mut props_hit = 0usize;
            let pr2 = 3_950i64 * 3_950i64;
            let prop_count = self.scene.props.len();
            let mut chain_targets = Vec::new();
            for pi in 0..prop_count {
                let p = &self.scene.props[pi];
                if p.is_destroyed {
                    continue;
                }
                let dx = i64::from(p.x_mm - blast.x_mm);
                let dz = i64::from(p.z_mm - blast.z_mm);
                if dx * dx + dz * dz <= pr2 {
                    chain_targets.push((pi, atan2_u16(dz as i32, dx as i32), p.kind));
                }
            }
            for (pi, dir, kind) in chain_targets {
                let broke = self.damage_prop(pi, 80, dir, true);
                if broke {
                    props_hit += 1;
                    if kind == PropKind::PowderKeg
                        && blast.chain_depth < 6
                        && let Some(last) = self.pending_keg_blasts.last_mut()
                    {
                        last.delay_ticks = 6;
                        last.chain_depth = blast.chain_depth + 1;
                    }
                }
            }
            if hits > 0 || props_hit > 0 {
                let tag = if blast.chain_depth > 0 {
                    "火药连爆"
                } else {
                    "火药轰爆"
                };
                self.push_log(
                    format!("【{tag}】震伤 {hits} 敌 · 毁物 {props_hit}"),
                    [1.0, 0.56, 0.22],
                );
            }
        }
    }

    pub fn damage_prop(&mut self, prop_idx: usize, damage: i32, dir_yaw: u16, fiery: bool) -> bool {
        let p = &mut self.scene.props[prop_idx];
        if p.is_destroyed {
            return false;
        }
        // Interactive `玄宫火阵` subterranean ritual brazier puzzle inside `昭陵地宫 · 秘藏偏殿`:
        // striking any of the 4 interior braziers ignites its ritual seal instead of smashing it;
        // lighting all 4 shatters `玄宫护陵 · 石甲傀`'s stone armor & awards a mythic curio.
        if p.kind == PropKind::BronzeBrazier
            && let Some(slot) = TOMB_RITUAL_BRAZIERS
                .iter()
                .position(|&(bx, bz)| (p.x_mm - bx).abs() <= 400 && (p.z_mm - bz).abs() <= 400)
        {
            let px = p.x_mm;
            let pz = p.z_mm;
            p.hp = PropKind::BronzeBrazier.max_hp();
            p.hit_flash = 10;
            let bit = 1u8 << slot;
            if (self.tomb_braziers_lit & bit) == 0 {
                self.tomb_braziers_lit |= bit;
                let lit = self.tomb_braziers_lit.count_ones();
                self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.90);
                self.emit_vfx(
                    SimVfxKind::ChargeStageGlint,
                    px,
                    820,
                    pz,
                    dir_yaw,
                    1_900,
                    2,
                    true,
                    [1.0, 0.68, 0.24],
                    [5.4, 2.5, 0.45],
                );
                self.add_decal(DecalKind::ScorchMark, px, pz, 1_450, dir_yaw);
                if lit < 4 {
                    self.push_log(
                        format!("【玄宫火阵】燃灯 {lit}/4 · 石室地脉震动！"),
                        [1.0, 0.78, 0.34],
                    );
                } else {
                    self.complete_tomb_brazier_puzzle();
                }
            }
            return true;
        }
        p.hp = (i32::from(p.hp) - damage).max(0) as i16;
        p.hit_flash = 8;
        let kind = p.kind;
        let mat = kind.material();
        let px = p.x_mm;
        let py = p.y_mm;
        let pz = p.z_mm;
        let broke = p.hp <= 0;
        if broke {
            p.is_destroyed = true;
            if kind == PropKind::PowderKeg {
                self.pending_keg_blasts.push(PendingKegBlast {
                    x_mm: px,
                    z_mm: pz,
                    delay_ticks: 2,
                    chain_depth: 0,
                });
            }
            let pan = ((px - self.player.x_mm) as f32 / 14_000.0).clamp(-1.0, 1.0);
            self.audio_queue.push(SimAudioEvent {
                tick: self.tick,
                kind: SimAudioKind::PropBreak(mat),
                pan,
                gain: 0.44,
            });
            let count = match kind {
                PropKind::TeaTable
                | PropKind::ServingCounter
                | PropKind::InkScreen
                | PropKind::DoorLeaf => 14,
                PropKind::WineVat | PropKind::WeaponRack | PropKind::StallTable => 11,
                _ => 8,
            };
            let is_ember = fiery
                || matches!(
                    kind,
                    PropKind::BronzeBrazier | PropKind::HangingLantern | PropKind::StreetLantern
                );
            self.spawn_debris(px, py + 480, pz, mat, count, dir_yaw, is_ember);
            let puff_col = match mat {
                PropMaterial::Ceramic => [0.76, 0.52, 0.30],
                PropMaterial::Bamboo => [0.34, 0.72, 0.34],
                PropMaterial::IronBrazier => [1.0, 0.52, 0.18],
                PropMaterial::SilkLantern => [1.0, 0.36, 0.20],
                PropMaterial::PaperScreen => [0.86, 0.82, 0.72],
                _ => [0.68, 0.48, 0.28],
            };
            self.emit_vfx(
                SimVfxKind::PropShatterPuff,
                px,
                py + 520,
                pz,
                dir_yaw,
                kind.radius_mm() * 2 + 450,
                0,
                is_ember,
                puff_col,
                if is_ember {
                    [6.2, 2.8, 0.8]
                } else {
                    [1.4, 1.2, 0.9]
                },
            );
            match kind {
                PropKind::WineJar | PropKind::WineVat | PropKind::AmphoraCluster => {
                    self.add_decal(
                        DecalKind::WineSpill,
                        px,
                        pz,
                        if kind == PropKind::WineVat {
                            1_650
                        } else {
                            1_150
                        },
                        dir_yaw,
                    );
                }
                PropKind::BronzeBrazier | PropKind::PowderKeg | PropKind::TeaKettleStove => {
                    self.add_decal(DecalKind::ScorchMark, px, pz, 1_650, dir_yaw);
                }
                PropKind::InkScreen => {
                    self.add_decal(DecalKind::InkSlash, px, pz, 1_500, dir_yaw);
                }
                PropKind::TeaTable
                | PropKind::ServingCounter
                | PropKind::DoorLeaf
                | PropKind::StallTable
                | PropKind::SilkLoom
                | PropKind::FirewoodStack => {
                    self.add_decal(DecalKind::WoodDust, px, pz, 1_350, dir_yaw);
                }
                _ => {}
            }
            // M33 Physical Substance Release: vessels spill interactive liquid/vapor/ember/jade pools!
            match kind.contained_substance() {
                Some(SubstanceKind::PureWater) => {
                    self.spawn_substance_pool(SubstancePoolKind::Water, px, py, pz, 3_100, 480);
                    self.emit_audio(SimAudioKind::SubstanceSplash, pan, 0.78);
                    self.push_log(
                        "【清泉四溅】水洼已成，遇寒凝冰、遇雷传导！",
                        [0.46, 0.84, 0.98],
                    );
                }
                Some(SubstanceKind::FermentedLiquor) => {
                    let pkind = if fiery {
                        SubstancePoolKind::FireSea
                    } else {
                        SubstancePoolKind::Alcohol
                    };
                    self.spawn_substance_pool(pkind, px, py, pz, 2_700, 420);
                    self.emit_audio(
                        if fiery {
                            SimAudioKind::OilIgnite
                        } else {
                            SimAudioKind::SubstanceSplash
                        },
                        pan,
                        0.74,
                    );
                }
                Some(SubstanceKind::LampOil) => {
                    let pkind = if fiery {
                        SubstancePoolKind::FireSea
                    } else {
                        SubstancePoolKind::LampOil
                    };
                    self.spawn_substance_pool(pkind, px, py, pz, 3_300, 480);
                    self.emit_audio(
                        if fiery {
                            SimAudioKind::OilIgnite
                        } else {
                            SimAudioKind::SubstanceSplash
                        },
                        pan,
                        0.82,
                    );
                    self.push_log(
                        if fiery {
                            "【猛火桐油 · 烈焰火海】油缸炸裂瞬燃！"
                        } else {
                            "【猛火桐油】黑油满地，遇火星即成火海！"
                        },
                        [1.0, 0.56, 0.20],
                    );
                }
                Some(SubstanceKind::HerbalResin) => {
                    self.spawn_substance_pool(
                        SubstancePoolKind::HerbalMist,
                        px,
                        py,
                        pz,
                        3_500,
                        420,
                    );
                    self.emit_audio(SimAudioKind::HerbGather, pan, 0.78);
                    self.push_log(
                        "【百草药雾】丹香弥散，立于雾中可缓缓回气养血！",
                        [0.48, 0.92, 0.58],
                    );
                }
                Some(SubstanceKind::CoalCharcoal) => {
                    self.spawn_substance_pool(
                        SubstancePoolKind::CharcoalEmbers,
                        px,
                        py,
                        pz,
                        2_400,
                        380,
                    );
                    self.emit_audio(SimAudioKind::OilIgnite, pan, 0.68);
                }
                Some(SubstanceKind::CrystallineJade) => {
                    self.player.qi_x10 = (self.player.qi_x10 + 450).min(self.player.max_qi_x10);
                    self.grant_rage_bps(650);
                    self.substance_reactions_total =
                        self.substance_reactions_total.saturating_add(1);
                    self.emit_audio(SimAudioKind::JadeShatter, pan, 0.92);
                    self.emit_vfx(
                        SimVfxKind::SubstanceReactionBurst,
                        px,
                        py + 720,
                        pz,
                        dir_yaw,
                        3_200,
                        2,
                        true,
                        [0.26, 0.92, 0.66],
                        [1.8, 6.4, 4.4],
                    );
                    self.push_log("【昆仑灵玉碎裂】灵气奔涌，内力 +45！", [0.36, 0.94, 0.70]);
                }
                Some(SubstanceKind::DriedThatch) if fiery => {
                    self.spawn_substance_pool(SubstancePoolKind::FireSea, px, py, pz, 2_800, 320);
                    self.emit_audio(SimAudioKind::OilIgnite, pan, 0.76);
                }
                _ => {}
            }
            // Also burst the adjacent paired double-door leaf open cleanly for wide doorway flow.
            if kind == PropKind::DoorLeaf {
                for other in 0..self.scene.props.len() {
                    if other != prop_idx
                        && !self.scene.props[other].is_destroyed
                        && self.scene.props[other].kind == PropKind::DoorLeaf
                        && (self.scene.props[other].x_mm - px).abs() < 2_800
                        && (self.scene.props[other].z_mm - pz).abs() < 900
                    {
                        self.damage_prop(other, 999, dir_yaw, fiery);
                    }
                }
            }
            // Drop any tabletop wine jars perched directly on a smashed tea table.
            if kind == PropKind::TeaTable {
                for other in 0..self.scene.props.len() {
                    if !self.scene.props[other].is_destroyed
                        && self.scene.props[other].y_mm > 500
                        && (self.scene.props[other].x_mm - px).abs() < 900
                        && (self.scene.props[other].z_mm - pz).abs() < 900
                    {
                        self.damage_prop(other, 999, dir_yaw, fiery);
                    }
                }
            }
            let heat = kind.crime_heat_on_break();
            if heat > 0 {
                self.alert_witnesses(px, pz, 16_000, heat);
            }
        } else {
            self.spawn_debris(px, py + 520, pz, mat, 3, dir_yaw, fiery);
        }
        broke
    }

    pub(super) fn complete_tomb_brazier_puzzle(&mut self) {
        self.emit_audio(SimAudioKind::UltimateRelease, 0.0, 0.92);
        let boss_opt = self.agents.cold.iter().find_map(|(&idx_u32, c)| {
            let i = idx_u32 as usize;
            (c.is_boss
                && i < self.agents.tier0_count
                && self.agents.ai_state[i] != AI_DEAD
                && self.agents.home_x_mm[i] < -80_000
                && self.agents.home_z_mm[i] < -42_000)
                .then_some(i)
        });
        if let Some(bi) = boss_opt {
            let bx = self.agents.rel_x_mm[bi];
            let bz = self.agents.rel_z_mm[bi];
            self.agents.posture[bi] = 0;
            self.agents.stun_ticks[bi] = self.agents.stun_ticks[bi].max(80);
            self.agents.ai_state[bi] = AI_STUNNED;
            self.damage_agent(bi, 110, 0, 4_200, 80, 0, 200, true, ElemAxis::Fire);
            self.emit_vfx(
                SimVfxKind::DeflectRing,
                bx,
                1_080,
                bz,
                0,
                3_200,
                2,
                true,
                [1.0, 0.84, 0.34],
                [6.4, 4.6, 0.95],
            );
        }
        self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(880);
        if self.hero_build.treasures.len() < 36 {
            self.hero_build.treasures.push(TreasureRelic {
                name_zh: "昭陵金缕玉匣印",
                provenance_zh: "昭陵地宫",
                rarity: ItemRarity::Mythic,
                value_wen: 5_800,
            });
        }
        self.recompute_hero_stats();
        self.push_log(
            "【玄宫火阵大成】石傀护甲崩碎 · 获传世奇珍「昭陵金缕玉匣印」！",
            [1.0, 0.84, 0.36],
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn spawn_debris(
        &mut self,
        x_mm: i32,
        y_mm: i32,
        z_mm: i32,
        material: PropMaterial,
        count: usize,
        dir_yaw: u16,
        is_ember: bool,
    ) {
        let base_y_mm = if self.active_tomb.active_inside && y_mm > -5_000 {
            y_mm + TOMB_FLOOR_Y_MM
        } else {
            y_mm
        };
        let s = self.rng.stream(RngStreamId::Battle);
        for _ in 0..count {
            let spread = s.range_i32(-22_000, 22_000) as i16 as u16;
            let yaw = dir_yaw.wrapping_add(spread);
            let hspd = s.range_i32(2_400, 8_600);
            let vy = if is_ember {
                s.range_i32(4_200, 9_800)
            } else {
                s.range_i32(2_800, 7_200)
            };
            let slot = &mut self.debris[self.debris_cursor];
            self.debris_cursor = (self.debris_cursor + 1) % MAX_DEBRIS;
            *slot = DebrisChunk {
                active: true,
                material,
                x_mm: x_mm + s.range_i32(-240, 240),
                y_mm: base_y_mm + s.range_i32(-80, 320),
                z_mm: z_mm + s.range_i32(-240, 240),
                vx_mm: (cos_bps(yaw) * hspd) / 10_000,
                vy_mm: vy,
                vz_mm: (sin_bps(yaw) * hspd) / 10_000,
                yaw_u16: (s.next_u32() & 0xFFFF) as u16,
                pitch_u16: (s.next_u32() & 0xFFFF) as u16,
                spin: s.range_i32(-2_600, 2_600) as i16,
                scale_mm: if is_ember {
                    s.range_i32(75, 165) as i16
                } else {
                    s.range_i32(115, 290) as i16
                },
                age_ticks: 0,
                is_ember,
            };
        }
    }

    pub(super) fn step_debris(&mut self) {
        for d in &mut self.debris {
            if !d.active {
                continue;
            }
            d.age_ticks += 1;
            if (d.is_ember && d.age_ticks > 68) || d.age_ticks > 1_600 {
                d.active = false;
                continue;
            }
            let floor_mm = if d.y_mm < -5_000 { TOMB_FLOOR_Y_MM } else { 0 };
            if d.is_ember {
                d.vy_mm -= 95;
                d.vx_mm = (d.vx_mm * 96) / 100;
                d.vz_mm = (d.vz_mm * 96) / 100;
                d.x_mm += (d.vx_mm * DT_60HZ_Q16) >> 16;
                d.y_mm = (d.y_mm + ((d.vy_mm * DT_60HZ_Q16) >> 16)).max(floor_mm + 60);
                d.z_mm += (d.vz_mm * DT_60HZ_Q16) >> 16;
                d.yaw_u16 = d.yaw_u16.wrapping_add(d.spin as u16);
                continue;
            }
            if d.y_mm > floor_mm + 85
                || d.vy_mm.abs() > 180
                || d.vx_mm.abs() > 140
                || d.vz_mm.abs() > 140
            {
                d.vy_mm -= 340;
                d.x_mm += (d.vx_mm * DT_60HZ_Q16) >> 16;
                d.y_mm += (d.vy_mm * DT_60HZ_Q16) >> 16;
                d.z_mm += (d.vz_mm * DT_60HZ_Q16) >> 16;
                d.yaw_u16 = d.yaw_u16.wrapping_add(d.spin as u16);
                d.pitch_u16 = d.pitch_u16.wrapping_add((d.spin / 2) as u16);
                if d.y_mm <= floor_mm + 85 {
                    d.y_mm = floor_mm + 85;
                    d.vy_mm = if d.vy_mm < -900 {
                        -(d.vy_mm * 38) / 100
                    } else {
                        0
                    };
                    d.vx_mm = (d.vx_mm * 64) / 100;
                    d.vz_mm = (d.vz_mm * 64) / 100;
                    d.spin = ((i32::from(d.spin) * 60) / 100) as i16;
                }
            }
        }
    }

    pub(super) fn add_decal(
        &mut self,
        kind: DecalKind,
        x_mm: i32,
        z_mm: i32,
        radius_mm: i32,
        yaw_u16: u16,
    ) {
        if self.decals.len() >= MAX_DECALS {
            self.decals.pop_front();
        }
        let id = self.alloc_id();
        let y_mm = if self.active_tomb.active_inside {
            TOMB_FLOOR_Y_MM + 42
        } else if self.scene.building_containing(x_mm, z_mm).is_some() {
            68
        } else {
            34
        };
        self.decals.push_back(FloorDecal {
            id,
            kind,
            x_mm,
            z_mm,
            y_mm,
            radius_mm,
            yaw_u16,
        });
    }
}
