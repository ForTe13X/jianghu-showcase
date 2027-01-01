use super::*;

pub(super) fn emit(p: &mut SotaSyncParams, origin: Origin, sim: &SimWorld, ev: &SimCombatVfxEvent) {
    if skills::provides(ev.cast, ev.kind) {
        return;
    }
    let Origin {
        sim_time,
        is_guoman,
        is_indoors,
        cam_pos,
        weapon_profile,
    } = origin;
    let pos = Vec3::new(m(ev.pos_mm[0]), m(ev.pos_mm[1]), m(ev.pos_mm[2]));
    let dir = Vec3::new(
        ev.dir_q16[0] as f32 / 65_536.0,
        ev.dir_q16[1] as f32 / 65_536.0,
        ev.dir_q16[2] as f32 / 65_536.0,
    )
    .normalize_or(Vec3::X);
    let yaw = (-dir.z).atan2(dir.x);
    let radius = m(ev.radius_mm).clamp(0.65, 1.62);
    let ground_y = m(sim
        .scene
        .terrain_height_at(ev.pos_mm[0], ev.pos_mm[2], ev.pos_mm[1] + 1_200)
        .0);

    match ev.kind {
        CombatVfxEventKind::BladeBindSpark
        | CombatVfxEventKind::WallClankSpark
        | CombatVfxEventKind::BindLeveragePush
        | CombatVfxEventKind::FlatSlapBounce => {
            let is_clank = matches!(ev.kind, CombatVfxEventKind::WallClankSpark);
            let is_steel = matches!(
                ev.kind,
                CombatVfxEventKind::BladeBindSpark | CombatVfxEventKind::BindLeveragePush
            );
            if pos.distance(cam_pos) > 2.40 {
                spawn_masked_wpo(
                    &mut p.commands,
                    &mut p.wpo_mats,
                    &p.state,
                    p.state.crescent_mesh.clone(),
                    !is_steel,
                    WuxiaMaskedWpoParams {
                        core_hdr: if is_steel {
                            // Diegetic forged-steel blade clash sheen (cool metallic silver-white, zero yellow UI!)
                            Vec4::new(1.56, 1.66, 1.82, 1.0)
                        } else if is_clank {
                            Vec4::new(1.75, 1.48, 0.95, 1.0)
                        } else {
                            Vec4::new(1.55, 1.26, 0.72, 1.0)
                        },
                        rim_color: Vec4::new(0.018, 0.020, 0.026, 0.14),
                        wpo_params: Vec4::new(9.5, 10.0, 0.04, sim_time),
                        mask_params: Vec4::new(0.5, if is_steel { 0.0 } else { 2.0 }, 0.12, 3.2),
                        water_cfg: Vec4::new(0.95, 3.4, 0.4, 0.0),
                    },
                    Transform::from_translation(pos)
                        .with_rotation(Quat::from_rotation_y(yaw))
                        .with_scale(Vec3::splat(0.24)),
                    SotaTransientBehavior::BindSparkStreak {
                        origin: pos,
                        dir,
                        speed: 1.9,
                    },
                    sim_time,
                    0.20,
                );
            }
            if is_clank {
                p.state.pom.impact(PomDecalRecord {
                    world_pos: [pos.x, ground_y, pos.z],
                    yaw,
                    radius_m: 0.62,
                    age_sec: 0.0,
                    kind: 5, // Blade Gouge Scar
                    intensity: 0.85,
                    glow_color: [0.35, 0.35, 0.38, 0.72],
                });
            }
            trigger_pooled_flash(
                &mut p.state,
                &mut p.flash_q,
                pos,
                [1.0, 0.82, 0.42],
                44_000.0,
                7.5,
                0.16,
                sim_time,
            );
        }
        CombatVfxEventKind::WaterSlashRibbon => {
            // Wave-16 (`W16-6`, `#905 V1`): Couple slash wake strictly to the active combatant's
            // `WeaponSpectralProfile` and retire the disconnected horizontal opaque cyan
            // `WaterSplashRing` puddle-blotch sticker!
            let core = Vec4::new(
                (weapon_profile.ink_rgb[0] * 0.72 + weapon_profile.core_rgb[0] * 0.28)
                    .clamp(0.08, 1.15),
                (weapon_profile.ink_rgb[1] * 0.72 + weapon_profile.core_rgb[1] * 0.28)
                    .clamp(0.12, 1.15),
                (weapon_profile.ink_rgb[2] * 0.72 + weapon_profile.core_rgb[2] * 0.28)
                    .clamp(0.14, 1.20),
                1.0,
            );
            let rim = Vec4::new(
                weapon_profile.edge_rgb[0],
                weapon_profile.edge_rgb[1],
                weapon_profile.edge_rgb[2],
                0.20,
            );
            let tight_r = (radius * 0.78 * weapon_profile.ribbon_width_scale).clamp(0.58, 1.22);
            spawn_masked_wpo(
                &mut p.commands,
                &mut p.wpo_mats,
                &p.state,
                p.state.crescent_mesh.clone(),
                false,
                WuxiaMaskedWpoParams {
                    core_hdr: core,
                    rim_color: rim,
                    wpo_params: Vec4::new(8.6, 8.8, 0.14, sim_time),
                    mask_params: Vec4::new(0.5, 0.0, 0.16, 2.8),
                    water_cfg: Vec4::new(0.68, 3.4, 0.78, 0.82),
                },
                Transform::from_translation(pos)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(tight_r)),
                SotaTransientBehavior::WaterSlashSweep {
                    origin: pos,
                    yaw,
                    tilt: 0.24,
                    spin_rad_s: 4.8,
                    base_scale: tight_r,
                },
                sim_time,
                0.28,
            );
            if let Some(bp) = p.battle_pools.as_deref_mut() {
                bp.trigger_shockwave(
                    pos + dir * 0.45,
                    yaw,
                    false,
                    0.34,
                    tight_r.clamp(0.95, 1.55),
                    Vec3::from_array(weapon_profile.core_rgb)
                        * weapon_profile.emissive_gain.min(1.75),
                    Vec3::from_array(weapon_profile.ink_rgb) * 1.15,
                    weapon_profile.refract_strength * 0.75,
                    0.66,
                    sim_time,
                    0.24,
                );
            }
            // The paired ClothWakeGust owns the grain impulse.
        }
        CombatVfxEventKind::FireSpellArc => {
            spawn_masked_wpo(
                &mut p.commands,
                &mut p.wpo_mats,
                &p.state,
                p.state.crescent_mesh.clone(),
                true,
                WuxiaMaskedWpoParams {
                    core_hdr: if is_guoman {
                        Vec4::new(1.78, 0.44, 0.08, 1.0)
                    } else {
                        Vec4::new(1.58, 0.54, 0.14, 1.0)
                    },
                    rim_color: Vec4::new(0.03, 0.014, 0.010, 0.16),
                    wpo_params: Vec4::new(8.0, 8.6, 0.10, sim_time),
                    mask_params: Vec4::new(0.5, 2.0, 0.08, 2.6),
                    water_cfg: Vec4::new(0.4, 2.4, 0.5, 0.0),
                },
                Transform::from_translation(pos),
                SotaTransientBehavior::FireOrbitalArc {
                    center: pos,
                    orbit_yaw: yaw,
                    tilt_x: 0.22,
                    tilt_z: -0.16,
                    spin_rad_s: 6.4,
                    radius_scale: radius.clamp(1.0, 2.2),
                },
                sim_time,
                0.52,
            );
        }
        CombatVfxEventKind::PyroDetonation => {
            if let Some(bp) = p.battle_pools.as_deref_mut() {
                bp.trigger_ember_wake(
                    pos + Vec3::Y * 0.78,
                    Vec3::Y * 0.78,
                    0.72,
                    radius.clamp(1.35, 1.72),
                    is_guoman,
                    is_indoors,
                    sim_time,
                    0.78,
                );
                bp.trigger_shockwave(
                    pos + Vec3::Y * 0.72,
                    yaw,
                    false,
                    0.42,
                    radius.clamp(1.45, 2.35),
                    Vec3::new(1.65, 0.88, 0.34),
                    Vec3::new(1.35, 0.42, 0.12),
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
                pos + Vec3::Y * 0.82,
                0.76,
                radius.clamp(1.35, 1.85),
                0.78,
                sim_time,
                0.80,
            );
            p.state.pom.impact(PomDecalRecord {
                world_pos: [pos.x, ground_y, pos.z],
                yaw,
                radius_m: radius.clamp(0.75, 1.38),
                age_sec: 0.0,
                kind: 1,
                intensity: 0.84,
                glow_color: [1.28, 0.44, 0.15, 0.82],
            });
            trigger_pooled_flash(
                &mut p.state,
                &mut p.flash_q,
                pos + Vec3::Y * 1.2,
                [1.0, 0.48, 0.14],
                88_000.0,
                12.0,
                0.34,
                sim_time,
            );
            // The paired GpuPbdShockwave owns the grain impulse.
            p.state.arc_burst_until_s = sim_time + 1.05;
            p.state.arc_burst_kind = ElementalCrawlKind::Ember;
        }
        CombatVfxEventKind::LightningCrawl | CombatVfxEventKind::VectorHeatArcBurst => {
            p.state.arc_burst_until_s = sim_time + 1.35;
            p.state.arc_burst_kind = ElementalCrawlKind::Lightning;
            if let Some(bp) = p.battle_pools.as_deref_mut() {
                bp.trigger_shockwave(
                    pos + Vec3::Y * 0.18,
                    yaw,
                    true,
                    0.46,
                    radius.clamp(1.35, 2.25),
                    Vec3::new(0.56, 1.18, 2.20),
                    Vec3::new(0.95, 1.38, 1.95),
                    0.68,
                    0.85,
                    sim_time,
                    0.34,
                );
                bp.trigger_parry_sparks(
                    pos + Vec3::Y * 0.85,
                    Vec3::Y,
                    yaw,
                    0.52,
                    1.45,
                    Vec3::new(0.72, 1.32, 2.15),
                    Vec3::new(0.03, 0.05, 0.12),
                    sim_time,
                    0.26,
                );
            }
            p.state.pom.impact(PomDecalRecord {
                world_pos: [pos.x, ground_y, pos.z],
                yaw,
                radius_m: if is_indoors {
                    radius.clamp(0.75, 1.18)
                } else {
                    radius.clamp(1.0, 1.90)
                },
                age_sec: 0.0,
                kind: 0,
                intensity: 0.98,
                glow_color: [0.42, 0.88, 2.15, 1.05],
            });
        }
        CombatVfxEventKind::FrostCrawl => {
            p.state.arc_burst_until_s = sim_time + 1.25;
            p.state.arc_burst_kind = ElementalCrawlKind::Frost;
            spawn_6way_volume(
                &mut p.commands,
                &mut p.pyro_mats,
                &p.state,
                p.view.hero,
                Elemental6WayKind::FrostVapor,
                is_guoman,
                is_indoors,
                cam_pos,
                pos + Vec3::Y * 0.55,
                0.75,
                radius.clamp(1.2, 2.2),
                0.22,
                sim_time,
                0.72,
            );
        }
        CombatVfxEventKind::WetBloodSplatter => {
            // Wave-16 (`W16-6`, `#905 V4`): Retire glossy pink/magenta `kind == 2` latex puddles!
            // Replace with a restrained dark wet-stone / sumi-ink impact contact scar (`kind: 5`)
            // and a light ground mist scuff so Rainbow Bridge & cobblestones never show pink glare.
            p.state.pom.impact(PomDecalRecord {
                world_pos: [pos.x, ground_y, pos.z],
                yaw,
                radius_m: radius.clamp(0.36, 0.72),
                age_sec: 0.0,
                kind: 5,
                intensity: 0.50,
                glow_color: [0.10, 0.11, 0.13, 0.48],
            });
            if let Some(bp) = p.battle_pools.as_deref_mut() {
                bp.trigger_dust_kick(
                    Vec3::new(pos.x, ground_y + 0.16, pos.z),
                    dir * 0.45 + Vec3::Y * 0.25,
                    0.26,
                    0.66,
                    is_guoman,
                    is_indoors,
                    sim_time,
                    0.34,
                );
            }
        }
        CombatVfxEventKind::InkSplashDecal | CombatVfxEventKind::DecalBatchImpact => {
            p.state.pom.impact(PomDecalRecord {
                world_pos: [pos.x, ground_y, pos.z],
                yaw,
                radius_m: radius.clamp(0.85, 1.75),
                age_sec: 0.0,
                kind: 5,
                intensity: 0.88,
                glow_color: [0.22, 0.24, 0.28, 0.85],
            });
        }
        CombatVfxEventKind::WineJarShatter
        | CombatVfxEventKind::PropShatterWood
        | CombatVfxEventKind::PropShatterCeramic
        | CombatVfxEventKind::PropShatterStone
        | CombatVfxEventKind::PropShatterMetal
        | CombatVfxEventKind::PropShatterBamboo => {
            // The ordered break log owns the clip, shards and dust.
            // The scene already projects the wine spill and its pool.
        }
        CombatVfxEventKind::ClothWakeGust => {
            if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                pulses.wakes.push(GpuPbdWakeImpulse {
                    origin: pos,
                    dir,
                    radius_m: radius.clamp(1.1, 2.4),
                    strength: 1.25,
                });
            }
        }
        CombatVfxEventKind::ChladniResonancePulse => {
            if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                pulses.chladni_pulse = pulses.chladni_pulse.max(1.45);
            }
        }
        CombatVfxEventKind::GpuPbdShockwave | CombatVfxEventKind::StairShoveImpact => {
            if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                pulses.shockwaves.push(GpuPbdShockwaveImpulse {
                    origin: pos,
                    strength: 1.55,
                });
            }
        }
    }
}
