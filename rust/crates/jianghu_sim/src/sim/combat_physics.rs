//! Wave `U1` skeleton extraction for melee arc, area-effect, and agent hit-routing helpers.
//!
//! Preserves 100% bit-identical behavior, public APIs, RNG draw order, and `blake3` `StateHash`
//! while carving out the clean `impl SimWorld` module boundary for Wave `U2` deterministic
//! Dual-Space Stable-PD AVBD weapon-bind physics.

use super::*;
use jianghu_core::ElemTriple;

impl SimWorld {
    pub(super) fn arc_radius(&self, radius_mm: i32) -> i32 {
        (i64::from(radius_mm) * i64::from(self.hero_build.weapon_class.reach_bps()) / 10_000) as i32
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply_arc_damage(
        &mut self,
        ox: i32,
        oz: i32,
        aim_yaw: u16,
        radius_mm: i32,
        arc_half_u16: u16,
        damage: i32,
        knock_speed: i32,
        stun: u16,
        chill: u16,
        burn: u16,
        fiery: bool,
        axis: ElemAxis,
    ) -> (usize, usize) {
        let radius_mm = self.arc_radius(radius_mm);
        let result = self.apply_area_effect(
            ox,
            oz,
            aim_yaw,
            radius_mm,
            arc_half_u16,
            damage,
            knock_speed,
            stun,
            chill,
            burn,
            fiery,
            axis,
        );
        // Only a direct strike can open a chest. Ringing the town bell
        // already consumed a press and confers no claim on nearby loot.
        self.try_open_nearby_chest(ox, oz, (radius_mm + 900).min(5_200));
        result
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply_area_effect(
        &mut self,
        ox: i32,
        oz: i32,
        aim_yaw: u16,
        radius_mm: i32,
        arc_half_u16: u16,
        damage: i32,
        knock_speed: i32,
        stun: u16,
        chill: u16,
        burn: u16,
        fiery: bool,
        axis: ElemAxis,
    ) -> (usize, usize) {
        let damage = (i64::from(damage) * i64::from(self.hero_build.weapon_class.damage_bps())
            / 10_000) as i32;
        if self.active_tomb.active_inside {
            let (t_hits, t_smashed) =
                self.apply_tomb_combat_hit(ox, oz, aim_yaw, radius_mm, damage, fiery, axis);
            self.react_substance_pools(ox, oz, radius_mm, axis, fiery);
            return (t_hits, t_smashed);
        }
        let mut mountain_hits = 0usize;
        // M83: Route AoE melee/offering strikes in YanyunPass directly into Stormveil timber balconies & boss!
        if self.active_region == WorldRegionId::YanyunPass {
            let collapsed = self.citadel_raid.damage_balconies_in_radius(
                ox,
                oz,
                radius_mm.saturating_add(1_600),
                damage,
            );
            if collapsed > 0 {
                mountain_hits += usize::from(collapsed);
                self.screen_shake_bps = self.screen_shake_bps.max(3_400);
                self.emit_audio(
                    SimAudioKind::PropBreak(PropMaterial::TimberCrate),
                    0.0,
                    0.96,
                );
                self.push_log(
                    format!("【镇岳破廊】劲气崩塌 {collapsed} 座敌楼木栈！"),
                    [0.98, 0.72, 0.34],
                );
            }
            let boss = self.citadel_raid.iron_pagoda_boss;
            if boss.awakened && !boss.defeated {
                let ddx = i64::from(boss.x_mm - ox);
                let ddz = i64::from(boss.z_mm - oz);
                let reach = i64::from(radius_mm + 2_200);
                if ddx * ddx + ddz * ddz <= reach * reach {
                    let cev = self.citadel_raid.apply_action(5, ox, oz, &mut self.rng);
                    mountain_hits += 1;
                    if cev.boss_defeated {
                        self.hero_build.copper_wen =
                            self.hero_build.copper_wen.saturating_add(cev.copper_gained);
                        self.push_log(
                            "【斩将夺关】镇岳铁浮屠·幽冥战尊伏诛！传世龙纹秘库大开！",
                            [1.0, 0.78, 0.30],
                        );
                    }
                }
            }
        }
        // M106: Route melee/offering strikes into active Outer Wave 4–5B Boss & subterranean crypt props!
        if let Some((bx, by, bz)) = self
            .outer_bosses_crypts
            .active_boss()
            .map(|b| (b.x_mm, b.elev_mm, b.z_mm))
        {
            let ddx = i64::from(bx - ox);
            let ddz = i64::from(bz - oz);
            let reach = i64::from(radius_mm + 2_200);
            if ddx * ddx + ddz * ddz <= reach * reach
                && (self.player.elevation_mm - by).abs() <= 6_500
                && self.apply_outer_boss_melee_hit(damage, (damage / 2).max(40), false)
            {
                mountain_hits += 1;
            }
        }
        if self.outer_bosses_crypts.active_crypt_idx.is_some() {
            self.apply_outer_boss_crypt_action(OuterBossCryptIntent::SmashCryptProp);
        }
        // M81: Route player AoE & melee strikes into active Boss Lair tiered squad enemies & destructible arena cover!
        if self.squads_lairs.active_lair.is_some() {
            let airborne = self.player.air_jumps_used > 0 || self.player.vel_y_mm > 500;
            let heavy = damage >= 110 || radius_mm >= 5_800;
            let sq_hit = self
                .squads_lairs
                .apply_area_strike(ox, oz, radius_mm, damage, heavy, airborne, true);
            if sq_hit.enemies_hit > 0 {
                mountain_hits += sq_hit.enemies_hit as usize;
                self.player.combo_hits = self.player.combo_hits.saturating_add(sq_hit.enemies_hit);
                self.player.combo_timer = 210;
                self.grant_rage_bps((sq_hit.enemies_hit * 240).min(1_200) as u16);
                if sq_hit.shields_broken > 0 {
                    self.emit_audio(SimAudioKind::Deflect, 0.0, 0.98);
                    self.push_log(
                        format!(
                            "【破盾重击】轰碎 {} 面铁甲重盾！护卫失衡破防！",
                            sq_hit.shields_broken
                        ),
                        [1.0, 0.84, 0.30],
                    );
                } else if sq_hit.frontal_shield_blocks > 0 {
                    self.emit_audio(SimAudioKind::Deflect, 0.0, 0.72);
                }
            }
            for (ckind, cx, cy, cz) in sq_hit.cover_props_broken {
                let pmat = match ckind {
                    crate::enemy_squads_lairs::LairCoverKind::DragonStonePillar => {
                        PropMaterial::Ceramic
                    }
                    crate::enemy_squads_lairs::LairCoverKind::IronWarBrazier => {
                        PropMaterial::IronBrazier
                    }
                };
                self.emit_audio(SimAudioKind::PropBreak(pmat), 0.0, 0.96);
                self.spawn_debris(cx, cy, cz, pmat, 14, aim_yaw, false);
                self.emit_vfx(
                    SimVfxKind::PropShatterPuff,
                    cx,
                    cy,
                    cz,
                    aim_yaw,
                    3_400,
                    2,
                    true,
                    [1.0, 0.66, 0.22],
                    [5.6, 3.0, 0.8],
                );
                self.push_log(
                    format!(
                        "【场景崩毁】武学劲气震碎【{}】！碎石星火飞溅！",
                        ckind.name_zh()
                    ),
                    [1.0, 0.74, 0.28],
                );
            }
        }
        // M80: Route player offerings, heavy attacks & Menpai ultimates cleanly into active Wuxia Legend Boss!
        if let Some((bx, by, bz, b_col, b_cid)) = self.wuxia_gauntlet.active_boss().map(|b| {
            (
                b.x_mm,
                b.elevation_mm,
                b.z_mm,
                b.kind.aura_rgb(),
                b.kind.caster_id(),
            )
        }) {
            let ddx = i64::from(bx - ox);
            let ddz = i64::from(bz - oz);
            let reach = i64::from(radius_mm + 1_600);
            if ddx * ddx + ddz * ddz <= reach * reach
                && (self.player.elevation_mm - by).abs() <= 6_500
            {
                let airborne = self.player.air_jumps_used > 0 || self.player.vel_y_mm > 500;
                let heavy = damage >= 110 || radius_mm >= 5_800;
                let lh = self.wuxia_gauntlet.apply_player_hit(
                    damage,
                    (damage / 2).max(48),
                    heavy,
                    airborne,
                );
                if lh.dealt_damage > 0 {
                    mountain_hits += 1;
                    self.player.combo_hits = self.player.combo_hits.saturating_add(1);
                    self.player.combo_timer = 210;
                    self.grant_rage_bps(if lh.triggered_deathblow || lh.triggered_see_through {
                        1_100
                    } else {
                        480
                    });
                    self.emit_damage_popup(
                        bx,
                        by + 2_250,
                        bz,
                        lh.dealt_damage,
                        if lh.triggered_deathblow
                            || lh.triggered_see_through
                            || lh.triggered_focus_smash
                        {
                            DamagePopupKind::Melt
                        } else {
                            DamagePopupKind::Normal
                        },
                    );
                    if lh.triggered_deathblow {
                        self.hitstop_ticks = self.hitstop_ticks.max(6);
                        self.screen_shake_bps = self.screen_shake_bps.max(9_200);
                        self.emit_audio(SimAudioKind::DeathblowFinish, 0.0, 1.0);
                        self.emit_vfx(
                            SimVfxKind::DeathblowExecution,
                            bx,
                            by + 1_100,
                            bz,
                            aim_yaw,
                            5_600,
                            2,
                            true,
                            [1.0, 0.22, 0.16],
                            [7.4, 2.2, 0.8],
                        );
                    } else if lh.triggered_see_through || lh.triggered_focus_smash {
                        self.hitstop_ticks = self.hitstop_ticks.max(5);
                        self.screen_shake_bps = self.screen_shake_bps.max(7_600);
                        self.emit_audio(SimAudioKind::SeeThroughBoom, 0.0, 0.98);
                        self.emit_vfx(
                            SimVfxKind::SeeThroughCounterFlash,
                            bx,
                            by + 1_150,
                            bz,
                            aim_yaw,
                            4_800,
                            2,
                            true,
                            [1.0, 0.72, 0.22],
                            [6.8, 3.8, 0.9],
                        );
                    } else {
                        self.emit_audio(SimAudioKind::HitImpact, 0.0, 0.90);
                    }
                    if let Some(new_p) = lh.phase_shifted_to {
                        self.emit_audio(SimAudioKind::DragonRoar, 0.0, 0.98);
                        self.screen_shake_bps = self.screen_shake_bps.max(7_400);
                        self.emit_vfx(
                            if new_p >= 3 {
                                SimVfxKind::SanfenTriElementSphere
                            } else {
                                SimVfxKind::QiEmpowerDome
                            },
                            bx,
                            by + 1_450,
                            bz,
                            aim_yaw,
                            6_400,
                            2,
                            true,
                            b_col,
                            [b_col[0] * 5.4, b_col[1] * 5.4, b_col[2] * 5.4],
                        );
                    }
                    if lh.defeated_now {
                        self.boss_telegraphs.retain(|t| t.caster_idx != b_cid);
                        self.hero_build.copper_wen =
                            self.hero_build.copper_wen.saturating_add(1_800);
                        self.raid_clears = self.raid_clears.saturating_add(1);
                        self.emit_audio(SimAudioKind::StarChartChime, 0.0, 1.0);
                    }
                    if let Some((msg, rgb)) = lh.log_msg {
                        self.push_log(msg, rgb);
                    }
                }
            }
        }
        if self.mountain_trials.active_trial.is_some() {
            let airborne = self.player.air_jumps_used > 0 || self.player.vel_y_mm > 500;
            let mh = self.mountain_trials.apply_hit(
                ox,
                oz,
                self.player.elevation_mm,
                radius_mm,
                damage,
                airborne,
            );
            if let Some(kind) = mh.hit_boss {
                mountain_hits = 1;
                self.player.combo_hits = self.player.combo_hits.saturating_add(1);
                self.player.combo_timer = 210;
                self.grant_rage_bps(if mh.aerial_bonus { 620 } else { 380 });
                self.hitstop_ticks = self.hitstop_ticks.max(if mh.aerial_bonus { 3 } else { 2 });
                self.emit_audio(SimAudioKind::HitImpact, 0.0, 0.88);
                self.emit_damage_popup(
                    mh.boss_x_mm,
                    mh.boss_y_mm + 2_150,
                    mh.boss_z_mm,
                    mh.dealt_damage,
                    if mh.aerial_bonus {
                        DamagePopupKind::Melt
                    } else {
                        DamagePopupKind::Normal
                    },
                );
                let col = kind.accent_rgb();
                self.emit_vfx(
                    SimVfxKind::BladeArcWave,
                    mh.boss_x_mm,
                    mh.boss_y_mm + 1_150,
                    mh.boss_z_mm,
                    aim_yaw,
                    2_600,
                    if mh.aerial_bonus { 2 } else { 1 },
                    mh.aerial_bonus,
                    col,
                    [col[0] * 5.2, col[1] * 5.2, col[2] * 5.2],
                );
                if mh.poise_broken {
                    self.emit_audio(SimAudioKind::Deflect, 0.0, 0.94);
                    self.push_log(
                        format!("【破招失衡】「{}」架势崩解！快趁势追击！", kind.name_zh()),
                        [1.0, 0.88, 0.36],
                    );
                }
                if mh.phase2_triggered {
                    self.emit_audio(SimAudioKind::DragonRoar, 0.0, 0.94);
                    self.screen_shake_bps = self.screen_shake_bps.max(5_200);
                    self.emit_vfx(
                        SimVfxKind::QiEmpowerDome,
                        mh.boss_x_mm,
                        mh.boss_y_mm + 240,
                        mh.boss_z_mm,
                        aim_yaw,
                        5_600,
                        2,
                        true,
                        col,
                        [col[0] * 5.8, col[1] * 5.8, col[2] * 5.8],
                    );
                    self.push_log(
                        format!(
                            "【宗师变阵】「{}」运转二阶绝学「{}」！",
                            kind.name_zh(),
                            kind.phase2_cast_zh()
                        ),
                        col,
                    );
                }
                if mh.trial_cleared {
                    self.boss_telegraphs
                        .retain(|t| t.caster_idx != kind.caster_id());
                    self.hero_build.copper_wen =
                        self.hero_build.copper_wen.saturating_add(mh.reward_copper);
                    self.raid_clears = self.raid_clears.saturating_add(1);
                    self.emit_audio(SimAudioKind::StarChartChime, 0.0, 1.0);
                    self.push_log(
                        format!(
                            "【论剑得胜】折服「{}」· 获赐【{}】与 {} 文赏银！",
                            kind.name_zh(),
                            kind.relic_name_zh(),
                            mh.reward_copper
                        ),
                        [1.0, 0.88, 0.42],
                    );
                }
            }
        }
        let t0_n = self.agents.tier0_count;
        filter_within_radius_sq(
            &self.agents.rel_x_mm[..t0_n],
            &self.agents.rel_z_mm[..t0_n],
            ox,
            oz,
            radius_mm + AGENT_RADIUS_MM,
            &mut self.query_scratch,
        );
        let candidates = std::mem::take(&mut self.query_scratch);
        let mut hits = mountain_hits;
        for &idx_u32 in &candidates {
            let i = idx_u32 as usize;
            if self.agents.ai_state[i] == AI_DEAD {
                continue;
            }
            let fac = Faction::from_u8(self.agents.faction[i]);
            let hostile_target = matches!(
                fac,
                Faction::BlackwindBandit
                    | Faction::WildlingWolf
                    | Faction::WildlingBoar
                    | Faction::WildlingTiger
            ) || (fac == Faction::SixDoorsConstable
                && self.wanted_stars() >= 1);
            if !hostile_target {
                continue;
            }
            let dx = self.agents.rel_x_mm[i] - ox;
            let dz = self.agents.rel_z_mm[i] - oz;
            let ang = atan2_u16(dz, dx);
            if arc_half_u16 < 32_767 && angle_diff_u16(ang, aim_yaw).abs() > i32::from(arc_half_u16)
            {
                // Always catch enemies virtually touching the caster.
                if i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz) > 1_150 * 1_150 {
                    continue;
                }
            }
            self.damage_agent(i, damage, ang, knock_speed, stun, chill, burn, fiery, axis);
            hits += 1;
        }
        self.query_scratch = candidates;

        // Simultaneously shatter / chip every surrounding indoor or outdoor destructible object!
        let mut smashed = 0usize;
        for p_idx in 0..self.scene.props.len() {
            if self.scene.props[p_idx].is_destroyed
                || self.scene.props[p_idx].floor_level != self.player.floor_level
            {
                continue;
            }
            let px = self.scene.props[p_idx].x_mm;
            let pz = self.scene.props[p_idx].z_mm;
            let pr = self.scene.props[p_idx].kind.radius_mm();
            let dx = px - ox;
            let dz = pz - oz;
            let lim = i64::from(radius_mm + pr);
            let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
            if d2 > lim * lim {
                continue;
            }
            let ang = atan2_u16(dz, dx);
            if arc_half_u16 < 32_767
                && d2 > 1_200 * 1_200
                && angle_diff_u16(ang, aim_yaw).abs() > i32::from(arc_half_u16) + 2_200
            {
                continue;
            }
            if self.damage_prop(p_idx, damage, ang, fiery) {
                smashed += 1;
            }
        }
        self.react_substance_pools(ox, oz, radius_mm, axis, fiery);

        (hits, smashed)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn damage_agent(
        &mut self,
        i: usize,
        damage: i32,
        dir_yaw: u16,
        knock_speed: i32,
        stun: u16,
        chill: u16,
        burn: u16,
        fiery: bool,
        axis: ElemAxis,
    ) {
        let ch = self.computed_stats.elem[axis as usize];
        let fac = Faction::from_u8(self.agents.faction[i]);
        let target_res = match (fac, axis) {
            (Faction::SixDoorsConstable, ElemAxis::Xuan) => 1_800,
            (Faction::BlackwindBandit, ElemAxis::Fire) => 1_200,
            (Faction::WildlingWolf, ElemAxis::Ice) => 1_600,
            _ => 800,
        };
        let elem_mult = ElemTriple::damage_multiplier_bps(ch.atk_bps, ch.shred_bps, target_res);
        let is_crit = self
            .rng
            .stream(RngStreamId::Battle)
            .chance_bps(self.computed_stats.crit_bps);
        let crit_mult = if is_crit { 135 } else { 100 };
        let mut final_damage = ((damage * elem_mult) / 10_000 * crit_mult) / 100;
        let mut reaction_kind: Option<DamagePopupKind> = None;

        let ax = self.agents.rel_x_mm[i];
        let az = self.agents.rel_z_mm[i];
        // Cross-element wuxia reactions reward delay-canceling lingering fields into complementary schools.
        if (axis == ElemAxis::Fire && self.agents.chill_ticks[i] > 0)
            || (axis == ElemAxis::Ice && self.agents.burn_ticks[i] > 0)
        {
            self.agents.chill_ticks[i] = 0;
            self.agents.burn_ticks[i] = 0;
            final_damage = (final_damage * 145) / 100;
            reaction_kind = Some(DamagePopupKind::Melt);
            self.reactions_triggered_total = self.reactions_triggered_total.saturating_add(1);
            self.grant_rage_bps(650);
            self.emit_audio(SimAudioKind::ElementalReaction, 0.0, 0.84);
            self.emit_vfx(
                SimVfxKind::MeltReactionBurst,
                ax,
                980,
                az,
                dir_yaw,
                2_900,
                2,
                true,
                [1.0, 0.56, 0.22],
                [5.4, 2.2, 0.48],
            );
            self.push_log("冰火相激 · 【融爆】", [1.0, 0.60, 0.26]);
        } else if axis == ElemAxis::Xuan && self.agents.chill_ticks[i] > 0 {
            self.agents.chill_ticks[i] /= 2;
            final_damage = (final_damage * 132) / 100;
            self.agents.posture[i] = (i32::from(self.agents.posture[i]) - 45).max(0) as i16;
            reaction_kind = Some(DamagePopupKind::Superconduct);
            self.reactions_triggered_total = self.reactions_triggered_total.saturating_add(1);
            self.grant_rage_bps(650);
            self.emit_audio(SimAudioKind::ElementalReaction, 0.0, 0.82);
            self.emit_vfx(
                SimVfxKind::SuperconductChain,
                ax,
                1_080,
                az,
                dir_yaw,
                3_200,
                2,
                true,
                [0.64, 0.78, 1.0],
                [3.4, 4.2, 7.6],
            );
            self.push_log("寒雷相鸣 · 【感电】破势", [0.68, 0.80, 1.0]);
        }
        final_damage = final_damage.max(1);

        let prev_posture = self.agents.posture[i];
        self.agents.hp[i] = (i32::from(self.agents.hp[i]) - final_damage).max(0) as i16;
        self.agents.posture[i] =
            (i32::from(self.agents.posture[i]) - final_damage / 2).max(0) as i16;
        let pop_kind = if let Some(rk) = reaction_kind {
            rk
        } else if prev_posture > 0 && self.agents.posture[i] == 0 {
            DamagePopupKind::Break
        } else if is_crit || final_damage >= 78 || fiery {
            DamagePopupKind::Crit
        } else {
            DamagePopupKind::Normal
        };
        self.emit_damage_popup(ax, 1_960, az, final_damage, pop_kind);
        self.agents.hit_flash[i] = 9;
        self.agents.vel_x_mm[i] = (cos_bps(dir_yaw) * knock_speed) / 10_000;
        self.agents.vel_z_mm[i] = (sin_bps(dir_yaw) * knock_speed) / 10_000;
        if stun > 0 {
            self.agents.stun_ticks[i] = self.agents.stun_ticks[i].max(stun);
            self.agents.ai_state[i] = AI_STUNNED;
        }
        if chill > 0 && reaction_kind != Some(DamagePopupKind::Melt) {
            self.agents.chill_ticks[i] = self.agents.chill_ticks[i].max(chill);
        }
        if burn > 0 && reaction_kind != Some(DamagePopupKind::Melt) {
            self.agents.burn_ticks[i] = self.agents.burn_ticks[i].max(burn);
        }
        self.player.combo_hits += 1;
        self.player.combo_timer = 210;
        self.player.fury_ramp_stacks = self.player.fury_ramp_stacks.saturating_add(1).min(8);
        self.player.fury_ramp_timer = 280;
        self.grant_rage_bps(310);
        if let Some((mname, mrank)) = self.hero_build.grant_combat_insight(axis, 14) {
            self.recompute_hero_stats();
            self.push_log(
                format!("心法突破 · 《{mname}》第{mrank}重"),
                [0.98, 0.86, 0.44],
            );
        }
        let pan = ((ax - self.player.x_mm) as f32 / 14_000.0).clamp(-1.0, 1.0);
        self.emit_audio(SimAudioKind::HitImpact, pan, 0.52);
        self.emit_vfx(
            SimVfxKind::HitSpark,
            ax,
            1_080,
            az,
            dir_yaw,
            if fiery { 1_150 } else { 880 },
            1,
            fiery,
            if fiery {
                [1.0, 0.48, 0.16]
            } else {
                [0.98, 0.90, 0.56]
            },
            if fiery {
                [8.0, 3.6, 1.0]
            } else {
                [6.8, 5.8, 2.8]
            },
        );
        if self.agents.hp[i] <= 0 {
            self.agents.ai_state[i] = AI_DEAD;
            self.agents.anim_state[i] = ANIM_DEAD;
            self.agents.vel_x_mm[i] /= 2;
            self.agents.vel_z_mm[i] /= 2;
            self.player.kills += 1;
            self.grant_rage_bps(820);
            if let Some((mname, mrank)) = self.hero_build.grant_combat_insight(axis, 36) {
                self.recompute_hero_stats();
                self.push_log(
                    format!("心法突破 · 《{mname}》第{mrank}重"),
                    [0.98, 0.86, 0.44],
                );
            }
            let is_boss = self.agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss);
            if is_boss {
                let hx = self.agents.home_x_mm[i];
                let hz = self.agents.home_z_mm[i];
                let is_fortress_court = (46_000..=80_000).contains(&hx) && hz < -42_000;
                let is_armory_wing = hx > 80_000 && hz < -42_000;
                let is_palace_court = (-80_000..=-44_000).contains(&hx) && hz < -42_000;
                let is_tomb_wing = hx < -80_000 && hz < -42_000;
                let is_outpost = hx < -22_000 && hz < -18_000 && !is_palace_court && !is_tomb_wing;
                if is_fortress_court
                    || is_armory_wing
                    || is_palace_court
                    || is_tomb_wing
                    || is_outpost
                {
                    self.raid_clears = self.raid_clears.saturating_add(1);
                }
                if is_fortress_court || is_palace_court {
                    let chest_pos = self.scene.chests.iter().find_map(|ch| {
                        let matches = ch.is_imperial
                            && ((is_fortress_court
                                && (46_000..=80_000).contains(&ch.x_mm)
                                && ch.z_mm < -42_000)
                                || (is_palace_court
                                    && (-80_000..=-44_000).contains(&ch.x_mm)
                                    && ch.z_mm < -42_000));
                        matches.then_some((ch.x_mm, ch.z_mm, ch.yaw_u16, ch.label_zh))
                    });
                    if let Some((cx, cz, cyaw, clabel)) = chest_pos {
                        self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.94);
                        self.emit_vfx(
                            SimVfxKind::CancelFlash,
                            cx,
                            920,
                            cz,
                            cyaw,
                            3_200,
                            2,
                            true,
                            [1.0, 0.86, 0.36],
                            [4.6, 3.2, 0.6],
                        );
                        self.push_log(
                            format!("【封印破碎】首领伏诛 · 「{clabel}」灵印已解！"),
                            [1.0, 0.86, 0.38],
                        );
                    }
                }
            }
            let loot_rng = self.rng.stream(RngStreamId::Loot);
            if let Some(drop) = self.hero_build.roll_enemy_loot(is_boss, loot_rng) {
                let (msg, col, is_treasure) = match drop {
                    LootDrop::Gear(it) => (
                        format!(
                            "拾获［{}］{} {}★",
                            it.rarity.label_zh(),
                            it.name_zh,
                            it.stars
                        ),
                        it.rarity.color_rgb(),
                        false,
                    ),
                    LootDrop::Gem(gem) => (
                        format!("拾获灵玉 · {}", gem.label_short()),
                        [0.44, 0.88, 0.96],
                        false,
                    ),
                    LootDrop::Treasure(tr) => (
                        format!("拾获奇珍［{}］{}", tr.rarity.label_zh(), tr.name_zh),
                        tr.rarity.color_rgb(),
                        true,
                    ),
                };
                if is_treasure {
                    self.recompute_hero_stats();
                }
                self.push_log(msg, col);
            }
            self.add_decal(DecalKind::InkSlash, ax, az, 1_150, dir_yaw);
        } else if Faction::from_u8(self.agents.faction[i]) == Faction::SixDoorsConstable {
            self.add_crime_heat(550);
        }
    }
}
