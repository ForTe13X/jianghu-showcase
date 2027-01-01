use super::*;

#[derive(Clone, Copy)]
enum Recipe {
    Water,
    Fire,
    Frost,
    Thunder,
    Qi,
    Spark,
    Seal,
    Vapor,
}

fn recipe(skill: SimVfxKind) -> Option<Recipe> {
    match skill {
        SimVfxKind::BladeArcWave
        | SimVfxKind::WhirlwindVortex
        | SimVfxKind::LiumaiWaveCast
        | SimVfxKind::SwordRainUltimate
        | SimVfxKind::LingboMirageRing
        | SimVfxKind::QinggongLeapRing => Some(Recipe::Water),
        SimVfxKind::FireMeteorLotus
        | SimVfxKind::MagmaCalderaUltimate
        | SimVfxKind::GaibangDragonAoE
        | SimVfxKind::FeilongOrbitBurst => Some(Recipe::Fire),
        SimVfxKind::FrostSpikeFan | SimVfxKind::FrostLotusEruption => Some(Recipe::Frost),
        SimVfxKind::ThunderSkyBolt
        | SimVfxKind::StormJudgementUltimate
        | SimVfxKind::StarChartMythicArray => Some(Recipe::Thunder),
        SimVfxKind::MeridianPierceCone
        | SimVfxKind::ZhongchongBazooka
        | SimVfxKind::GoldenPalmBellDome
        | SimVfxKind::ShaoshangControlPulse => Some(Recipe::Qi),
        SimVfxKind::DeflectRing
        | SimVfxKind::HitSpark
        | SimVfxKind::CancelFlash
        | SimVfxKind::SeeThroughCounterFlash
        | SimVfxKind::DeathblowExecution => Some(Recipe::Spark),
        SimVfxKind::SnareNetBurst
        | SimVfxKind::QiEmpowerDome
        | SimVfxKind::SuperconductChain
        | SimVfxKind::SubstanceReactionBurst => Some(Recipe::Seal),
        SimVfxKind::MeltReactionBurst => Some(Recipe::Vapor),
        _ => None,
    }
}

/// Only the originating skill can provide the same effect. Independent
/// contacts stay visible even if their tick and position are identical.
pub(super) fn provides(cast: Option<SimVfxKind>, cue: CombatVfxEventKind) -> bool {
    use CombatVfxEventKind::*;
    match cast.and_then(recipe) {
        Some(Recipe::Water) => matches!(cue, WaterSlashRibbon | ClothWakeGust),
        Some(Recipe::Fire) => matches!(cue, FireSpellArc | PyroDetonation | GpuPbdShockwave),
        Some(Recipe::Thunder) => matches!(cue, LightningCrawl | PyroDetonation),
        Some(Recipe::Frost) => cue == FrostCrawl,
        _ => false,
    }
}

pub(super) fn emit(p: &mut SotaSyncParams, origin: Origin, req: SotaVfxRequest) {
    let Origin {
        sim_time,
        is_guoman,
        is_indoors,
        cam_pos,
        weapon_profile,
    } = origin;
    let dir = Vec3::new(req.yaw_rad.cos(), 0.0, -req.yaw_rad.sin());
    let stage_mul = 1.0 + f32::from(req.charge_stage) * 0.08;
    let scaled_r = (req.radius_m * stage_mul).clamp(0.75, 1.65);
    match recipe(req.kind) {
        Some(Recipe::Water) => {
            // Wave-16 (`W16-6`, `#905 V1`): Derive slash arc chroma strictly from the active
            // weapon's `WeaponSpectralProfile` instead of detached neon-cyan blotches!
            let core = Vec4::new(
                (weapon_profile.ink_rgb[0] * 0.68 + weapon_profile.core_rgb[0] * 0.32)
                    .clamp(0.08, 1.15),
                (weapon_profile.ink_rgb[1] * 0.68 + weapon_profile.core_rgb[1] * 0.32)
                    .clamp(0.12, 1.15),
                (weapon_profile.ink_rgb[2] * 0.68 + weapon_profile.core_rgb[2] * 0.32)
                    .clamp(0.14, 1.22),
                1.0,
            );
            let rim = Vec4::new(
                weapon_profile.edge_rgb[0],
                weapon_profile.edge_rgb[1],
                weapon_profile.edge_rgb[2],
                if is_guoman { 0.22 } else { 0.16 },
            );
            let is_whirl = req.kind == SimVfxKind::WhirlwindVortex;
            let is_qinggong = matches!(
                req.kind,
                SimVfxKind::QinggongLeapRing | SimVfxKind::LingboMirageRing
            );
            let slash_scale =
                (scaled_r * 0.80 * weapon_profile.ribbon_width_scale).clamp(0.64, 1.25);
            if is_qinggong {
                if let Some(bp) = p.battle_pools.as_deref_mut() {
                    bp.trigger_evade_wind(
                        req.pos + Vec3::Y * 0.72,
                        dir,
                        2.1,
                        Vec3::new(0.70, 0.48, 1.0),
                        Vec3::new(1.75, 1.12, 1.0),
                        Vec3::from_array(weapon_profile.core_rgb),
                        Vec3::from_array(weapon_profile.ink_rgb),
                        sim_time,
                        0.32,
                    );
                    bp.trigger_dust_kick(
                        req.pos + Vec3::Y * 0.18,
                        -dir * 0.65 + Vec3::Y * 0.32,
                        0.34,
                        0.96,
                        is_guoman,
                        is_indoors,
                        sim_time,
                        0.42,
                    );
                }
            } else {
                // Primary weapon-coupled curling ink/steel wake crest
                spawn_masked_wpo(
                    &mut p.commands,
                    &mut p.wpo_mats,
                    &p.state,
                    p.state.crescent_mesh.clone(),
                    false,
                    WuxiaMaskedWpoParams {
                        core_hdr: core,
                        rim_color: rim,
                        wpo_params: Vec4::new(8.6, 8.8, 0.15, sim_time),
                        mask_params: Vec4::new(0.5, 0.0, 0.16, 2.8),
                        water_cfg: Vec4::new(0.68, 3.4, 0.80, 0.84),
                    },
                    Transform::from_translation(req.pos + Vec3::Y * 0.95)
                        .with_rotation(Quat::from_rotation_y(req.yaw_rad))
                        .with_scale(Vec3::splat(slash_scale)),
                    SotaTransientBehavior::WaterSlashSweep {
                        origin: req.pos + Vec3::Y * 0.95,
                        yaw: req.yaw_rad,
                        tilt: if is_whirl { 0.18 } else { 0.28 },
                        spin_rad_s: if is_whirl { 8.5 } else { 4.4 },
                        base_scale: slash_scale,
                    },
                    sim_time,
                    if is_whirl { 0.38 } else { 0.26 },
                );
            }
            if is_whirl && let Some(bp) = p.battle_pools.as_deref_mut() {
                bp.trigger_evade_wind(
                    req.pos + Vec3::Y * 0.85,
                    dir,
                    0.85,
                    Vec3::new(0.85, 0.65, 1.0),
                    Vec3::new(2.10, 1.35, 1.0),
                    Vec3::from_array(weapon_profile.core_rgb),
                    Vec3::from_array(weapon_profile.ink_rgb),
                    sim_time,
                    0.40,
                );
                bp.trigger_dust_kick(
                    req.pos + Vec3::Y * 0.24,
                    Vec3::Y * 0.52,
                    0.44,
                    1.18,
                    is_guoman,
                    is_indoors,
                    sim_time,
                    0.48,
                );
                bp.trigger_shockwave(
                    req.pos + Vec3::Y * 0.20,
                    req.yaw_rad,
                    true,
                    0.42,
                    slash_scale.clamp(1.15, 1.95),
                    Vec3::from_array(weapon_profile.core_rgb) * 1.45,
                    Vec3::from_array(weapon_profile.ink_rgb) * 1.15,
                    weapon_profile.refract_strength,
                    0.72,
                    sim_time,
                    0.32,
                );
            }
            let spark_origin = req.pos + dir * 0.65 + Vec3::Y * 1.08;
            if (req.charge_stage >= 1 || is_whirl)
                && spark_origin.distance(cam_pos) > 1.85
                && let Some(bp) = p.battle_pools.as_deref_mut()
            {
                bp.trigger_parry_sparks(
                    spark_origin,
                    dir,
                    req.yaw_rad,
                    0.42,
                    1.15,
                    Vec3::from_array(weapon_profile.core_rgb) * 1.45,
                    Vec3::from_array(weapon_profile.edge_rgb),
                    sim_time,
                    0.20,
                );
            }
            if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                pulses.wakes.push(GpuPbdWakeImpulse {
                    origin: req.pos + Vec3::Y * 0.35,
                    dir,
                    radius_m: slash_scale.clamp(0.95, 1.8),
                    strength: 1.35,
                });
            }
        }
        Some(Recipe::Fire) => {
            if let Some(bp) = p.battle_pools.as_deref_mut() {
                bp.trigger_ember_wake(
                    req.pos + Vec3::Y * 0.85,
                    Vec3::Y * 0.72,
                    0.72,
                    scaled_r.clamp(1.25, 1.72),
                    is_guoman,
                    is_indoors,
                    sim_time,
                    0.76,
                );
                bp.trigger_shockwave(
                    req.pos + Vec3::Y * 0.75,
                    req.yaw_rad,
                    false,
                    0.44,
                    scaled_r.clamp(1.35, 2.20),
                    Vec3::new(1.65, 0.88, 0.34),
                    Vec3::new(1.32, 0.42, 0.12),
                    0.74,
                    0.82,
                    sim_time,
                    0.34,
                );
            }
            spawn_6way_volume(
                &mut p.commands,
                &mut p.pyro_mats,
                &p.state,
                p.view.hero,
                Elemental6WayKind::Pyro,
                is_guoman,
                is_indoors,
                cam_pos,
                req.pos + Vec3::Y * 0.88,
                0.76,
                scaled_r.clamp(1.25, 1.85),
                0.75,
                sim_time,
                0.78,
            );
            spawn_masked_wpo(
                &mut p.commands,
                &mut p.wpo_mats,
                &p.state,
                p.state.crescent_mesh.clone(),
                true,
                WuxiaMaskedWpoParams {
                    core_hdr: if is_guoman {
                        Vec4::new(1.38, 0.52, 0.18, 0.92)
                    } else {
                        Vec4::new(1.32, 0.56, 0.22, 0.92)
                    },
                    rim_color: Vec4::new(0.03, 0.015, 0.012, 0.18),
                    wpo_params: Vec4::new(8.2, 9.0, 0.09, sim_time),
                    mask_params: Vec4::new(0.5, 2.0, 0.14, 2.6),
                    water_cfg: Vec4::new(0.4, 2.5, 0.5, 0.0),
                },
                Transform::from_translation(req.pos + Vec3::Y * 0.90),
                SotaTransientBehavior::FireOrbitalArc {
                    center: req.pos + Vec3::Y * 0.90,
                    orbit_yaw: req.yaw_rad,
                    tilt_x: 0.24,
                    tilt_z: -0.18,
                    spin_rad_s: 6.2,
                    radius_scale: scaled_r.clamp(0.95, 1.62),
                },
                sim_time,
                0.54,
            );
            p.state.pom.impact(PomDecalRecord {
                world_pos: [req.pos.x, req.pos.y, req.pos.z],
                yaw: req.yaw_rad,
                radius_m: req.radius_m.clamp(0.75, 1.38),
                age_sec: 0.0,
                kind: 1, // Fire Scorch POM crater
                intensity: 0.84,
                glow_color: [1.28, 0.44, 0.15, 0.82],
            });
            trigger_pooled_flash(
                &mut p.state,
                &mut p.flash_q,
                req.pos + Vec3::Y * 1.4,
                [1.0, 0.48, 0.14],
                88_000.0,
                12.5,
                0.34,
                sim_time,
            );
            if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                pulses.shockwaves.push(GpuPbdShockwaveImpulse {
                    origin: req.pos,
                    strength: 1.65,
                });
            }
            p.state.arc_burst_until_s = sim_time + 1.05;
            p.state.arc_burst_kind = ElementalCrawlKind::Ember;
        }
        Some(Recipe::Frost) => {
            spawn_6way_volume(
                &mut p.commands,
                &mut p.pyro_mats,
                &p.state,
                p.view.hero,
                Elemental6WayKind::FrostVapor,
                is_guoman,
                is_indoors,
                cam_pos,
                req.pos + dir * 1.1 + Vec3::Y * 0.65,
                0.48,
                scaled_r.clamp(0.90, 1.45),
                0.22,
                sim_time,
                0.72,
            );
            p.state.pom.impact(PomDecalRecord {
                world_pos: [req.pos.x + dir.x * 1.2, req.pos.y, req.pos.z + dir.z * 1.2],
                yaw: req.yaw_rad,
                radius_m: req.radius_m.clamp(1.1, 2.2),
                age_sec: 0.0,
                kind: 4, // Frost Rime POM ridge
                intensity: 0.92,
                glow_color: [0.30, 0.72, 1.25, 0.92],
            });
            p.state.arc_burst_until_s = sim_time + 1.15;
            p.state.arc_burst_kind = ElementalCrawlKind::Frost;
        }
        Some(Recipe::Thunder) => {
            if let Some(bp) = p.battle_pools.as_deref_mut() {
                bp.trigger_dust_kick(
                    req.pos + Vec3::Y * 0.28,
                    Vec3::Y * 0.48,
                    0.42,
                    1.15,
                    is_guoman,
                    is_indoors,
                    sim_time,
                    0.54,
                );
                bp.trigger_shockwave(
                    req.pos + Vec3::Y * 0.18,
                    req.yaw_rad,
                    true,
                    0.46,
                    scaled_r.clamp(1.35, 2.30),
                    Vec3::new(0.56, 1.18, 2.20),
                    Vec3::new(0.95, 1.38, 1.95),
                    0.72,
                    0.86,
                    sim_time,
                    0.34,
                );
                bp.trigger_parry_sparks(
                    req.pos + Vec3::Y * 0.92,
                    Vec3::Y,
                    req.yaw_rad,
                    0.55,
                    1.55,
                    Vec3::new(0.72, 1.32, 2.15),
                    Vec3::new(0.03, 0.05, 0.12),
                    sim_time,
                    0.28,
                );
            } else {
                spawn_6way_volume(
                    &mut p.commands,
                    &mut p.pyro_mats,
                    &p.state,
                    p.view.hero,
                    Elemental6WayKind::InkDust,
                    is_guoman,
                    is_indoors,
                    cam_pos,
                    req.pos + Vec3::Y * 0.55,
                    0.42,
                    scaled_r.clamp(0.85, 1.15),
                    0.48,
                    sim_time,
                    0.58,
                );
            }
            p.state.pom.impact(PomDecalRecord {
                world_pos: [req.pos.x, req.pos.y, req.pos.z],
                yaw: req.yaw_rad,
                radius_m: if is_indoors {
                    req.radius_m.clamp(0.75, 1.18)
                } else {
                    req.radius_m.clamp(1.15, 2.05)
                },
                age_sec: 0.0,
                kind: 0, // Lightning POM Fissure
                intensity: 1.0,
                glow_color: [0.42, 0.88, 2.15, 1.05],
            });
            trigger_pooled_flash(
                &mut p.state,
                &mut p.flash_q,
                req.pos + Vec3::Y * 1.8,
                [0.64, 0.74, 1.0],
                92_000.0,
                13.5,
                0.30,
                sim_time,
            );
            p.state.arc_burst_until_s = sim_time + 1.35;
            p.state.arc_burst_kind = ElementalCrawlKind::Lightning;
        }
        Some(Recipe::Qi) => {
            let pierce_scale = scaled_r.clamp(0.82, 1.55);
            spawn_masked_wpo(
                &mut p.commands,
                &mut p.wpo_mats,
                &p.state,
                p.state.crescent_mesh.clone(),
                false,
                WuxiaMaskedWpoParams {
                    core_hdr: Vec4::new(0.22, 0.96, 0.84, 1.0),
                    rim_color: Vec4::new(0.012, 0.018, 0.024, 0.20),
                    wpo_params: Vec4::new(8.0, 9.0, 0.08, sim_time),
                    mask_params: Vec4::new(0.5, 0.0, 0.14, 3.0),
                    water_cfg: Vec4::new(0.55, 3.2, 0.68, 0.78),
                },
                Transform::from_translation(req.pos + Vec3::Y * 0.95)
                    .with_rotation(Quat::from_rotation_y(req.yaw_rad))
                    .with_scale(Vec3::new(pierce_scale, 0.72, 0.92)),
                SotaTransientBehavior::WaterSlashSweep {
                    origin: req.pos + Vec3::Y * 0.95,
                    yaw: req.yaw_rad,
                    tilt: 0.08,
                    spin_rad_s: 2.2,
                    base_scale: pierce_scale,
                },
                sim_time,
                0.30,
            );
            p.state.arc_burst_until_s = sim_time + 0.85;
            p.state.arc_burst_kind = ElementalCrawlKind::Qi;
        }
        Some(Recipe::Spark) => {
            // Compact diegetic forged-steel specular clash routed to zero-churn Houdini 22 pools.
            let is_steel_clash = matches!(
                req.kind,
                SimVfxKind::DeflectRing | SimVfxKind::SeeThroughCounterFlash
            );
            let spark_origin = req.pos + Vec3::Y * 0.95;
            if let Some(bp) = p.battle_pools.as_deref_mut() {
                let core = if is_steel_clash {
                    Vec3::new(1.56, 1.64, 1.78)
                } else {
                    Vec3::new(1.48, 1.32, 0.88)
                };
                bp.trigger_parry_sparks(
                    spark_origin,
                    dir,
                    req.yaw_rad,
                    0.48,
                    if is_steel_clash { 1.48 } else { 1.15 },
                    core,
                    Vec3::new(0.025, 0.025, 0.032),
                    sim_time,
                    0.22,
                );
                if is_steel_clash {
                    bp.trigger_shockwave(
                        spark_origin,
                        req.yaw_rad,
                        false,
                        0.36,
                        1.85,
                        core,
                        Vec3::new(1.38, 0.92, 0.44),
                        0.72,
                        0.84,
                        sim_time,
                        0.26,
                    );
                }
            } else if spark_origin.distance(cam_pos) > 2.40 {
                spawn_masked_wpo(
                    &mut p.commands,
                    &mut p.wpo_mats,
                    &p.state,
                    p.state.crescent_mesh.clone(),
                    !is_steel_clash,
                    WuxiaMaskedWpoParams {
                        core_hdr: if is_steel_clash {
                            Vec4::new(1.56, 1.64, 1.78, 1.0)
                        } else {
                            Vec4::new(1.48, 1.38, 1.18, 1.0)
                        },
                        rim_color: Vec4::new(0.018, 0.020, 0.024, 0.14),
                        wpo_params: Vec4::new(9.0, 9.5, 0.03, sim_time),
                        mask_params: Vec4::new(
                            0.5,
                            if is_steel_clash { 0.0 } else { 2.0 },
                            0.18,
                            3.0,
                        ),
                        water_cfg: Vec4::new(0.95, 3.4, 0.4, 0.0),
                    },
                    Transform::from_translation(spark_origin)
                        .with_rotation(Quat::from_rotation_y(req.yaw_rad))
                        .with_scale(Vec3::splat(0.24)),
                    SotaTransientBehavior::BindSparkStreak {
                        origin: spark_origin,
                        dir,
                        speed: 1.8,
                    },
                    sim_time,
                    0.18,
                );
            }
        }
        Some(Recipe::Seal) => {
            // Ground-hugging POM shock fissure + Vector-Heat crawling Qi/Lightning arcs
            // (zero white cube-grid nets or opaque dome spheres!).
            let is_elec = matches!(req.kind, SimVfxKind::SuperconductChain);
            p.state.pom.impact(PomDecalRecord {
                world_pos: [req.pos.x, req.pos.y, req.pos.z],
                yaw: req.yaw_rad,
                radius_m: if is_indoors {
                    req.radius_m.clamp(0.68, 1.10)
                } else {
                    req.radius_m.clamp(0.85, 1.45)
                },
                age_sec: 0.0,
                kind: 0,
                intensity: 0.88,
                glow_color: if is_elec {
                    [0.42, 0.88, 2.05, 1.0]
                } else {
                    [0.24, 0.96, 0.86, 0.92]
                },
            });
            p.state.arc_burst_until_s = sim_time + 0.78;
            p.state.arc_burst_kind = if is_elec {
                ElementalCrawlKind::Lightning
            } else {
                ElementalCrawlKind::Qi
            };
        }
        Some(Recipe::Vapor) => {
            spawn_6way_volume(
                &mut p.commands,
                &mut p.pyro_mats,
                &p.state,
                p.view.hero,
                Elemental6WayKind::FrostVapor,
                is_guoman,
                is_indoors,
                cam_pos,
                req.pos + Vec3::Y * 0.65,
                0.38,
                scaled_r.clamp(0.75, 1.10),
                0.35,
                sim_time,
                0.52,
            );
            p.state.pom.impact(PomDecalRecord {
                world_pos: [req.pos.x, req.pos.y, req.pos.z],
                yaw: req.yaw_rad,
                radius_m: req.radius_m.clamp(0.95, 1.45),
                age_sec: 0.0,
                kind: 1,
                intensity: 0.92,
                glow_color: [1.82, 0.58, 0.14, 1.0],
            });
            p.state.arc_burst_until_s = sim_time + 0.85;
            p.state.arc_burst_kind = ElementalCrawlKind::Ember;
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use CombatVfxEventKind::*;
    use SimVfxKind::*;

    #[test]
    fn only_a_matching_skill_replaces_generic_elemental_work() {
        for (skill, cue) in [
            (BladeArcWave, WaterSlashRibbon),
            (WhirlwindVortex, ClothWakeGust),
            (FrostSpikeFan, FrostCrawl),
            (ThunderSkyBolt, LightningCrawl),
            (FireMeteorLotus, FireSpellArc),
            (FireMeteorLotus, PyroDetonation),
            (FireMeteorLotus, GpuPbdShockwave),
        ] {
            assert!(provides(Some(skill), cue));
            assert!(!provides(None, cue));
            assert!(!provides(Some(HitSpark), cue));
            assert!(!provides(Some(skill), PropShatterWood));
        }
        assert!(!provides(Some(ThunderSkyBolt), GpuPbdShockwave));
        assert!(!provides(Some(FireMeteorLotus), ClothWakeGust));
        assert!(!provides(Some(BladeArcWave), FrostCrawl));
    }
}
