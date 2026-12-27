//! Architectural dressing for the three seamless M7 raid zones and interactive 3D treasure chests:
//! - `伏牛山寨 · 黑风堡` (NE Stone Fortress): crenulated battlement merlons, twin towering corner
//!   watch-bastions, heavy timber gatehouse portal, fluttering crimson war banners, stepped carpet
//!   warlord dais, and central ceremonial battle medallion.
//! - `昭陵秘窟 · 玄宫` (NW Sunken Underground Palace): weathered stone *que* twin tomb gate towers,
//!   8 carved lotus guardian spirit-way columns (`华表/望柱`), mossy monolithic lintels, and a
//!   luminous turquoise-bronze `八卦玄坛` subterranean sanctuary array with eerie jade torchlight.
//! - `黑风外哨` (West Bandit Outpost): timber watch-scaffold, sharpening posts & red clan pennants.
//! - Interactive ironbound / gilded imperial chests with animated hinged lids and tapering vertical
//!   rarity light beams (`珍品` cobalt, `绝品` amethyst, `传世` imperial gold).

use crate::{
    SimRes,
    actors::{build_ring_mesh, m, sim_yaw_quat},
    foliage_arch::spawn_curved_song_roof,
    textures::ProceduralTextures,
    world_render::CutawayGroup,
};
use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_world::{BuildingId, RaidSiteKind, SettlementScene, WorldRegionId};

#[derive(Component)]
pub struct RaidChestLid {
    pub idx: usize,
}

#[derive(Component)]
pub struct RaidChestBeacon {
    pub idx: usize,
    pub building_id: Option<BuildingId>,
}

/// Rotating arcane vermilion-gold seal ward hovering over boss-guarded imperial vault chests.
#[derive(Component)]
pub struct RaidVaultSeal {
    pub idx: usize,
}

#[derive(Component)]
pub struct RaidBannerWave {
    pub phase: f32,
}

#[derive(Component)]
pub struct PalaceAltarSpin;

/// Glowing ritual brazier seal ring inside `昭陵地宫 · 秘藏偏殿` (`玄宫火阵` puzzle 0..4).
#[derive(Component)]
pub struct TombBrazierSeal {
    pub bit: u8,
}

/// Interactive bronze lever handle inside `黑风暗窟 · 连环迷宫` (`机关掣` 0..2).
#[derive(Component)]
pub struct MazeLeverArm {
    pub id: u8,
    pub building_id: BuildingId,
}

/// Crimson (locked) or jade (pulled) indicator crystal hovering over each labyrinth lever.
#[derive(Component)]
pub struct MazeLeverOrb {
    pub id: u8,
    pub building_id: BuildingId,
    pub show_when_pulled: bool,
}

/// Sliding heavy blackened-iron portcullis grate sealing labyrinth/citadel passages until levers pulled.
#[derive(Component)]
pub struct MazeGateVis {
    pub id: u8,
    pub building_id: BuildingId,
    pub base_y: f32,
}

/// M29/M30 Counterweight carved stone floor pressure plate (`踏石机关`).
#[derive(Component)]
pub struct PressurePlateVis {
    pub id: u8,
    pub building_id: Option<BuildingId>,
    pub base_y: f32,
}

/// M29/M30 Glowing muzzle core of cyclical fortress wall crossbow/flame turret (`连弩火机`).
#[derive(Component)]
pub struct WallTurretMuzzleVis {
    pub disable_lever_id: u8,
    pub period_ticks: u16,
}

/// M29/M30 Soaring crimson frontier wolf-smoke (`狼烟`) & flame plume atop Peak Castle beacon.
#[derive(Component)]
pub struct SignalBeaconPlumeVis {
    pub id: u8,
    pub is_bell: bool,
    pub base_y: f32,
}

/// VIS-05: Layered Northern Song masonry course (battered plinth, stringcourse, or coping lip)
/// upgrading Windcliff Citadel (`听风悬城`, R07) ramparts from bare ochre cuboids.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindcliffMasonryCourse {
    pub center: Vec3,
    pub scale: Vec3,
    pub is_plinth: bool,
}

/// VIS-05: Two-piece carved ashlar + limestone-capstone Song crenelated merlon (`女墙垛口`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindcliffMerlonSpec {
    pub base_pos: Vec3,
    pub width_x: f32,
    pub depth_z: f32,
    pub height: f32,
}

/// VIS-05: Open-column Song rampart watchtower / gatehouse pavilion (`敌楼飞檐`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindcliffWatchtowerSpec {
    pub base_pos: Vec3,
    pub span_x: f32,
    pub span_z: f32,
    pub post_height: f32,
    pub roof_ridge: f32,
    pub has_plinth: bool,
}

/// VIS-05: Warm iron tripod brazier (`烽火铜盆`) mounted on Windcliff battlements.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindcliffBrazierSpec {
    pub pos: Vec3,
    pub emit_light: bool,
}

/// VIS-05: Waving crimson-and-gold Northern Song war banner (`战旗`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindcliffBannerSpec {
    pub pole_base: Vec3,
    pub pole_height: f32,
    pub phase: f32,
}

/// Deterministic architectural dressing plan for Windcliff Citadel (`R07`, `听风悬城`) ramparts.
#[derive(Clone, Debug, Default)]
pub struct WindcliffRampartPlan {
    pub masonry_courses: Vec<WindcliffMasonryCourse>,
    pub merlons: Vec<WindcliffMerlonSpec>,
    pub watchtowers: Vec<WindcliffWatchtowerSpec>,
    pub braziers: Vec<WindcliffBrazierSpec>,
    pub banners: Vec<WindcliffBannerSpec>,
}

/// Builds the deterministic Song-dynasty masonry rampart upgrade plan for Windcliff Citadel (`R07`),
/// keeping strictly clear of the barbican portcullis archway (`x: -127..-121 m`) and all stair ramps.
pub fn build_windcliff_rampart_plan(scene: &SettlementScene) -> WindcliffRampartPlan {
    let mut plan = WindcliffRampartPlan::default();
    let ramps: Vec<(f32, f32, f32, f32)> = scene
        .terrain_ramps
        .iter()
        .map(|r| (m(r.min_x), m(r.max_x), m(r.min_z), m(r.max_z)))
        .collect();
    let near_any_ramp = |x: f32, z: f32, pad: f32| -> bool {
        ramps.iter().any(|&(x0, x1, z0, z1)| {
            x >= x0 - pad && x <= x1 + pad && z >= z0 - pad && z <= z1 + pad
        })
    };
    let in_portcullis_gap =
        |x: f32, z: f32| -> bool { (-127.6..=-120.4).contains(&x) && (-87.6..=-84.4).contains(&z) };

    // 1. South Barbican Curtain Wall (`z = -86.0 m`, flanked at `x: -140..-127` & `-121..-108`)
    //    Upgrade flat wall into battered stone plinth + mid-height stringcourse + cornice + crenelated merlons!
    for &(x0, x1) in &[(-140.0_f32, -127.0_f32), (-121.0, -108.0)] {
        let span = x1 - x0;
        let cx = (x0 + x1) * 0.5;
        // Stepped granite plinth base (`须弥台基`)
        plan.masonry_courses.push(WindcliffMasonryCourse {
            center: Vec3::new(cx, 0.42, -86.0),
            scale: Vec3::new(span + 0.36, 0.84, 1.42),
            is_plinth: true,
        });
        // Carved limestone mid-wall stringcourse band (`石腰线`)
        plan.masonry_courses.push(WindcliffMasonryCourse {
            center: Vec3::new(cx, 2.05, -86.0),
            scale: Vec3::new(span + 0.24, 0.26, 1.18),
            is_plinth: false,
        });
        // Top battlement cornice lip (`女墙压顶`)
        plan.masonry_courses.push(WindcliffMasonryCourse {
            center: Vec3::new(cx, 3.58, -86.0),
            scale: Vec3::new(span + 0.30, 0.24, 1.24),
            is_plinth: false,
        });
        // Crenelated merlons (`垛口`) along barbican parapet
        let mut mx = x0 + 1.05;
        while mx <= x1 - 0.95 {
            if !in_portcullis_gap(mx, -86.0) {
                plan.merlons.push(WindcliffMerlonSpec {
                    base_pos: Vec3::new(mx, 3.70, -86.0),
                    width_x: 1.16,
                    depth_z: 0.78,
                    height: 0.86,
                });
            }
            mx += 2.20;
        }
    }

    // 2. Stepped battered plinths, stringcourse bands & south-facing merlons across Windcliff rampart platforms
    for plat in scene
        .terrain_platforms
        .iter()
        .filter(|p| p.region == WorldRegionId::WindcliffCitadel)
    {
        let x0 = m(plat.min_x);
        let x1 = m(plat.max_x);
        let z0 = m(plat.min_z);
        let z1 = m(plat.max_z);
        let w = x1 - x0;
        let d = z1 - z0;
        let cx = (x0 + x1) * 0.5;
        let cz = (z0 + z1) * 0.5;
        let top_y = m(plat.top_y_mm);

        if plat.is_mountain_cliff && matches!(plat.id, 4 | 5 | 7 | 8 | 9 | 11 | 12) {
            // Battered granite base plinth along south cliff approach face
            let plinth_h = (top_y * 0.28).clamp(0.75, 2.40);
            if !near_any_ramp(cx, z1, 1.0) {
                plan.masonry_courses.push(WindcliffMasonryCourse {
                    center: Vec3::new(cx, plinth_h * 0.5, z1 + 0.42),
                    scale: Vec3::new((w - 1.2).max(2.0), plinth_h, 1.12),
                    is_plinth: true,
                });
            }
            // Horizontal ashlar stringcourse cornice just beneath terrace rim (breaks vertical ochre faces!)
            plan.masonry_courses.push(WindcliffMasonryCourse {
                center: Vec3::new(cx, top_y - 0.36, z1 + 0.28),
                scale: Vec3::new(w + 0.58, 0.32, 0.62),
                is_plinth: false,
            });
            // Flanking west/east battered masonry stringcourses on outer rampart bastions
            if matches!(plat.id, 5 | 8 | 12) {
                plan.masonry_courses.push(WindcliffMasonryCourse {
                    center: Vec3::new(x0 - 0.28, top_y - 0.36, cz),
                    scale: Vec3::new(0.62, 0.32, d + 0.52),
                    is_plinth: false,
                });
            }
            if matches!(plat.id, 7 | 8 | 11 | 12) {
                plan.masonry_courses.push(WindcliffMasonryCourse {
                    center: Vec3::new(x1 + 0.28, top_y - 0.36, cz),
                    scale: Vec3::new(0.62, 0.32, d + 0.52),
                    is_plinth: false,
                });
            }
        }

        // South-facing crenelated Song merlons on approach terraces & sky-rampart bridge (plat 5, 6, 7, 8, 12)
        if matches!(plat.id, 5 | 6 | 7 | 8 | 12) {
            let mut mx = x0 + 1.3;
            while mx <= x1 - 1.3 {
                let mz = z1 - 0.34;
                if !near_any_ramp(mx, mz, 1.45) {
                    // Leave center of Sky-Rampart Bridge (`plat.id == 6`) open under Gatehouse Watchtower arch
                    let under_gatehouse_center = plat.id == 6 && (-126.2..=-121.8).contains(&mx);
                    if !under_gatehouse_center {
                        plan.merlons.push(WindcliffMerlonSpec {
                            base_pos: Vec3::new(mx, top_y + 0.04, mz),
                            width_x: 1.18,
                            depth_z: 0.54,
                            height: 1.04,
                        });
                    }
                }
                mx += 2.35;
            }
        }
    }

    // 3. Five Song-Dynasty Curved-Eave Watchtower Pavilions (`敌楼飞檐`):
    //    - Barbican Gatehouse Watchtower straddling the sealed portcullis (`plat 6`, `y=4.6 m`, open columns around lever)
    //    - West & East Rampart Corner Watch-Bastions (`plat 5` & `plat 7`, `y=4.6 m`)
    //    - Twin Summit Arena Approach Watchtowers (`plat 8`, `y=8.4 m`)
    plan.watchtowers.extend([
        WindcliffWatchtowerSpec {
            base_pos: Vec3::new(-124.0, 4.60, -88.7),
            span_x: 7.4,
            span_z: 4.4,
            post_height: 3.35,
            roof_ridge: 1.95,
            has_plinth: false,
        },
        WindcliffWatchtowerSpec {
            base_pos: Vec3::new(-146.0, 4.60, -92.4),
            span_x: 4.6,
            span_z: 4.6,
            post_height: 3.15,
            roof_ridge: 1.65,
            has_plinth: true,
        },
        WindcliffWatchtowerSpec {
            base_pos: Vec3::new(-102.0, 4.60, -88.8),
            span_x: 4.6,
            span_z: 4.6,
            post_height: 3.15,
            roof_ridge: 1.65,
            has_plinth: true,
        },
        WindcliffWatchtowerSpec {
            base_pos: Vec3::new(-149.2, 8.40, -130.8),
            span_x: 4.8,
            span_z: 4.8,
            post_height: 3.25,
            roof_ridge: 1.75,
            has_plinth: true,
        },
        WindcliffWatchtowerSpec {
            base_pos: Vec3::new(-100.8, 8.40, -130.8),
            span_x: 4.8,
            span_z: 4.8,
            post_height: 3.25,
            roof_ridge: 1.75,
            has_plinth: true,
        },
    ]);

    // 4. Warm Iron Tripod Rampart Braziers & Fluttering Crimson Song War Banners
    for &(bx, by, bz, emit_light) in &[
        (-129.6_f32, 0.04_f32, -84.6_f32, true),
        (-118.4, 0.04, -84.6, true),
        (-129.2, 4.62, -88.7, true),
        (-118.8, 4.62, -88.7, true),
        (-150.2, 4.62, -98.0, false),
        (-150.2, 4.62, -114.0, true),
        (-97.8, 4.62, -98.0, false),
        (-97.8, 4.62, -114.0, true),
        (-136.4, 8.42, -130.2, true),
        (-111.6, 8.42, -130.2, true),
    ] {
        plan.braziers.push(WindcliffBrazierSpec {
            pos: Vec3::new(bx, by, bz),
            emit_light,
        });
    }
    for (idx, &(fx, fy, fz, h)) in [
        (-130.6_f32, 3.70_f32, -86.0_f32, 5.4_f32),
        (-117.4, 3.70, -86.0, 5.4),
        (-150.8, 4.60, -91.2, 5.8),
        (-97.2, 4.60, -87.4, 5.8),
        (-150.8, 4.60, -110.0, 5.6),
        (-97.2, 4.60, -110.0, 5.6),
        (-146.5, 8.40, -129.0, 6.2),
        (-103.5, 8.40, -129.0, 6.2),
        (-135.0, 12.20, -153.2, 6.4),
        (-113.0, 12.20, -153.2, 6.4),
    ]
    .iter()
    .enumerate()
    {
        plan.banners.push(WindcliffBannerSpec {
            pole_base: Vec3::new(fx, fy, fz),
            pole_height: h,
            phase: idx as f32 * 0.92 + 0.4,
        });
    }

    plan
}

#[allow(clippy::too_many_arguments)]
fn spawn_windcliff_song_ramparts(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
    cube: &Handle<Mesh>,
    cyl: &Handle<Mesh>,
    stone_dark: &Handle<StandardMaterial>,
    stone_cap: &Handle<StandardMaterial>,
    timber_dark: &Handle<StandardMaterial>,
    lacquer_red: &Handle<StandardMaterial>,
    iron_dark: &Handle<StandardMaterial>,
    gold_trim: &Handle<StandardMaterial>,
    roof_mat: &Handle<StandardMaterial>,
) {
    let plan = build_windcliff_rampart_plan(scene);
    let ashlar_plinth =
        tex.flagstone
            .to_material(materials, Color::srgb(0.36, 0.35, 0.34), 0.90, 0.0);
    let ember_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.46, 0.16),
        base_color_texture: Some(tex.red_brick.diffuse.clone()),
        emissive: LinearRgba::new(3.6, 1.35, 0.24, 1.0),
        perceptual_roughness: 0.85,
        ..default()
    });
    // Wave-11 (`V4`): Crossed-quad alpha-feathered flame plumes replacing raw solid orange cones.
    let flame_cone = meshes.add(crate::world_render::build_crossed_flame_quad_mesh(
        0.48, 0.64,
    ));
    let flame_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.78, 0.36, 0.94),
        base_color_texture: Some(tex.vfx_flame_plume.clone()),
        emissive: LinearRgba::new(4.2, 1.95, 0.38, 1.0),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        unlit: true,
        ..default()
    });

    // 1. Stepped battered plinths & horizontal carved limestone stringcourses
    for course in &plan.masonry_courses {
        let mat = if course.is_plinth {
            ashlar_plinth.clone()
        } else {
            stone_cap.clone()
        };
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(course.center).with_scale(course.scale),
        ));
    }

    // 2. Layered ashlar + overhanging limestone-capstone Song crenelated merlons (`女墙垛口`)
    for merlon in &plan.merlons {
        let body_h = merlon.height * 0.80;
        let cap_h = merlon.height * 0.20;
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(stone_dark.clone()),
            Transform::from_xyz(
                merlon.base_pos.x,
                merlon.base_pos.y + body_h * 0.5,
                merlon.base_pos.z,
            )
            .with_scale(Vec3::new(merlon.width_x, body_h, merlon.depth_z)),
        ));
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(stone_cap.clone()),
            Transform::from_xyz(
                merlon.base_pos.x,
                merlon.base_pos.y + body_h + cap_h * 0.5,
                merlon.base_pos.z,
            )
            .with_scale(Vec3::new(
                merlon.width_x + 0.16,
                cap_h,
                merlon.depth_z + 0.14,
            )),
        ));
    }

    // 3. Curved-eave Northern Song Rampart Watchtowers & Barbican Gatehouse (`敌楼飞檐`)
    for wt in &plan.watchtowers {
        commands
            .spawn((
                Transform::from_translation(wt.base_pos),
                Visibility::Visible,
            ))
            .with_children(|p| {
                let y_off = if wt.has_plinth {
                    p.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(ashlar_plinth.clone()),
                        Transform::from_xyz(0.0, 0.24, 0.0).with_scale(Vec3::new(
                            wt.span_x + 0.45,
                            0.48,
                            wt.span_z + 0.45,
                        )),
                    ));
                    0.48
                } else {
                    0.0
                };
                let hx = wt.span_x * 0.5 - 0.35;
                let hz = wt.span_z * 0.5 - 0.35;
                for &(px, pz) in &[(-hx, -hz), (hx, -hz), (-hx, hz), (hx, hz)] {
                    p.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(stone_cap.clone()),
                        Transform::from_xyz(px, y_off + 0.16, pz)
                            .with_scale(Vec3::new(0.46, 0.32, 0.46)),
                    ));
                    p.spawn((
                        Mesh3d(cyl.clone()),
                        MeshMaterial3d(lacquer_red.clone()),
                        Transform::from_xyz(px, y_off + wt.post_height * 0.5, pz)
                            .with_scale(Vec3::new(0.15, wt.post_height, 0.15)),
                    ));
                }
                // Perimeter eaves lintel beams (`额枋`) tying all 4 crimson columns together
                let beam_y = y_off + wt.post_height - 0.18;
                for &bz in &[-hz, hz] {
                    p.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(timber_dark.clone()),
                        Transform::from_xyz(0.0, beam_y, bz)
                            .with_scale(Vec3::new(wt.span_x, 0.30, 0.24)),
                    ));
                }
                for &bx in &[-hx, hx] {
                    p.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(timber_dark.clone()),
                        Transform::from_xyz(bx, beam_y, 0.0)
                            .with_scale(Vec3::new(0.24, 0.30, wt.span_z)),
                    ));
                }
                spawn_curved_song_roof(
                    p,
                    meshes,
                    cube,
                    roof_mat.clone(),
                    timber_dark.clone(),
                    lacquer_red.clone(),
                    stone_dark.clone(),
                    gold_trim.clone(),
                    wt.span_x + 1.5,
                    wt.span_z + 1.5,
                    y_off + wt.post_height,
                    wt.roof_ridge,
                    true,
                );
            });
    }

    // 4. Sculpted iron tripod rampart braziers + glowing coals + warm illumination
    for br in &plan.braziers {
        commands
            .spawn((Transform::from_translation(br.pos), Visibility::Visible))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stone_cap.clone()),
                    Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::new(0.86, 0.28, 0.86)),
                ));
                p.spawn((
                    Mesh3d(cyl.clone()),
                    MeshMaterial3d(iron_dark.clone()),
                    Transform::from_xyz(0.0, 0.62, 0.0).with_scale(Vec3::new(0.38, 0.56, 0.38)),
                ));
                p.spawn((
                    Mesh3d(cyl.clone()),
                    MeshMaterial3d(gold_trim.clone()),
                    Transform::from_xyz(0.0, 0.92, 0.0).with_scale(Vec3::new(0.46, 0.10, 0.46)),
                ));
                p.spawn((
                    Mesh3d(cyl.clone()),
                    MeshMaterial3d(ember_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.99, 0.0).with_scale(Vec3::new(0.32, 0.09, 0.32)),
                ));
                p.spawn((
                    Mesh3d(flame_cone.clone()),
                    MeshMaterial3d(flame_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 1.24, 0.0),
                ));
                if br.emit_light {
                    p.spawn((
                        PointLight {
                            color: Color::srgb(1.0, 0.60, 0.24),
                            intensity: 420_000.0,
                            range: 18.0,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 1.75, 0.0),
                    ));
                }
            });
    }

    // 5. Fluttering Northern Song crimson-and-gold rampart war banners (`RaidBannerWave`)
    for bn in &plan.banners {
        commands.spawn((
            Mesh3d(cyl.clone()),
            MeshMaterial3d(timber_dark.clone()),
            Transform::from_xyz(
                bn.pole_base.x,
                bn.pole_base.y + bn.pole_height * 0.5,
                bn.pole_base.z,
            )
            .with_scale(Vec3::new(0.08, bn.pole_height, 0.08)),
        ));
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(gold_trim.clone()),
            Transform::from_xyz(
                bn.pole_base.x + 0.46,
                bn.pole_base.y + bn.pole_height - 0.18,
                bn.pole_base.z,
            )
            .with_scale(Vec3::new(0.96, 0.09, 0.09)),
        ));
        commands.spawn((
            RaidBannerWave { phase: bn.phase },
            Mesh3d(cube.clone()),
            MeshMaterial3d(lacquer_red.clone()),
            Transform::from_xyz(
                bn.pole_base.x + 0.48,
                bn.pole_base.y + bn.pole_height - 1.48,
                bn.pole_base.z,
            )
            .with_scale(Vec3::new(0.92, 2.45, 0.055)),
        ));
    }
}

#[allow(clippy::too_many_lines)]
pub fn spawn_raid_zones_and_chests(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
) {
    let cube = meshes.add(Cuboid::from_length(1.0));
    let cyl = meshes.add(Cylinder::new(1.0, 1.0));
    let quad = meshes.add(Plane3d::default().mesh().size(2.0, 2.0).build());
    let ring = meshes.add(build_ring_mesh(0.88, 1.0, 40));

    let stone_dark = tex
        .flagstone
        .to_material(materials, Color::srgb(0.42, 0.41, 0.40), 0.88, 0.0);
    let stone_moss =
        tex.slate_yard
            .to_material(materials, Color::srgb(0.30, 0.35, 0.33), 0.90, 0.0);
    let stone_cap = tex
        .limestone
        .to_material(materials, Color::srgb(0.56, 0.54, 0.50), 0.82, 0.0);
    let timber_dark =
        tex.oak_timber
            .to_material(materials, Color::srgb(0.32, 0.21, 0.14), 0.80, 0.0);
    let lacquer_red =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.58, 0.13, 0.11), 0.72, 0.0);
    let carpet_red =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.48, 0.11, 0.10), 0.88, 0.0);
    let iron_dark =
        tex.bare_steel
            .to_material(materials, Color::srgb(0.22, 0.23, 0.25), 0.42, 0.84);
    let gold_trim = tex
        .brass
        .to_material(materials, Color::srgb(0.90, 0.73, 0.34), 0.28, 0.90);
    let jade_stone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.42, 0.37),
        perceptual_roughness: 0.34,
        metallic: 0.12,
        ..default()
    });
    let roof_mat = tex
        .roof_slate
        .to_material(materials, Color::srgb(0.26, 0.28, 0.32), 0.62, 0.08);
    let medallion_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.plaza_medallion.clone()),
        alpha_mode: AlphaMode::Blend,
        unlit: false,
        perceptual_roughness: 0.78,
        depth_bias: 2.0,
        ..default()
    });
    let palace_bagua_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.vfx_bagua_array.clone()),
        base_color: Color::linear_rgba(0.24, 1.85, 1.48, 0.90),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        depth_bias: 3.0,
        ..default()
    });
    let jade_flame_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.vfx_flame_plume.clone()),
        base_color: Color::linear_rgba(0.32, 2.55, 1.98, 0.95),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });

    for site in &scene.raid_sites {
        let min_x = m(site.min_x);
        let max_x = m(site.max_x);
        let min_z = m(site.min_z);
        let max_z = m(site.max_z);
        let ax = m(site.altar_x_mm);
        let az = m(site.altar_z_mm);

        match site.kind {
            RaidSiteKind::Fortress => {
                // Crenulated stone battlement merlons along north (high) & west (high) curtain walls
                let mut mx = min_x + 1.0;
                while mx <= max_x - 1.0 {
                    commands.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(stone_cap.clone()),
                        Transform::from_xyz(mx, 3.92, min_z - 0.5)
                            .with_scale(Vec3::new(1.18, 0.72, 1.48)),
                    ));
                    mx += 2.2;
                }
                let mut mz = min_z + 1.2;
                while mz <= max_z - 1.2 {
                    commands.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(stone_cap.clone()),
                        Transform::from_xyz(min_x - 0.5, 3.72, mz)
                            .with_scale(Vec3::new(1.48, 0.68, 1.18)),
                    ));
                    mz += 2.2;
                }
                // Twin fortified corner bastion watchtowers with curved dark-slate Song hip roofs
                for &(tx, tz) in &[(min_x + 0.6, min_z + 0.6), (max_x - 0.6, min_z + 0.6)] {
                    commands
                        .spawn((Transform::from_xyz(tx, 0.0, tz), Visibility::Visible))
                        .with_children(|tw| {
                            tw.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(stone_dark.clone()),
                                Transform::from_xyz(0.0, 2.8, 0.0)
                                    .with_scale(Vec3::new(4.8, 5.6, 4.8)),
                            ));
                            tw.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(timber_dark.clone()),
                                Transform::from_xyz(0.0, 6.2, 0.0)
                                    .with_scale(Vec3::new(4.1, 1.8, 4.1)),
                            ));
                            spawn_curved_song_roof(
                                tw,
                                meshes,
                                &cube,
                                roof_mat.clone(),
                                timber_dark.clone(),
                                timber_dark.clone(),
                                stone_dark.clone(),
                                gold_trim.clone(),
                                6.2,
                                6.2,
                                7.1,
                                1.95,
                                true,
                            );
                        });
                }
                // Heavy timber south gatehouse pylons flanking the breach road
                for &gx in &[ax - 3.6, ax + 3.6] {
                    commands.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(stone_dark.clone()),
                        Transform::from_xyz(gx, 2.1, max_z - 0.5)
                            .with_scale(Vec3::new(1.9, 4.2, 1.9)),
                    ));
                    commands.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(stone_cap.clone()),
                        Transform::from_xyz(gx, 4.35, max_z - 0.5)
                            .with_scale(Vec3::new(2.25, 0.36, 2.25)),
                    ));
                }
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(timber_dark.clone()),
                    Transform::from_xyz(ax, 3.9, max_z - 0.5)
                        .with_scale(Vec3::new(8.6, 0.55, 0.72)),
                ));
                // Stepped crimson-carpet warlord throne dais along the north rampart
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stone_dark.clone()),
                    Transform::from_xyz(ax, 0.16, min_z + 5.6)
                        .with_scale(Vec3::new(13.8, 0.32, 6.4)),
                ));
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(carpet_red.clone()),
                    Transform::from_xyz(ax, 0.34, min_z + 5.8)
                        .with_scale(Vec3::new(4.6, 0.04, 10.8)),
                ));
                // Ceremonial radial stone sparring medallion inside the central fortress bailey
                commands.spawn((
                    Mesh3d(quad.clone()),
                    MeshMaterial3d(medallion_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(ax, 0.045, az).with_scale(Vec3::splat(6.2)),
                ));
                // Six fluttering tall crimson Blackwind clan war banners
                for (i, &(bx, bz)) in [
                    (ax - 6.8, min_z + 2.8),
                    (ax + 6.8, min_z + 2.8),
                    (ax - 3.6, min_z + 2.6),
                    (ax + 3.6, min_z + 2.6),
                    (ax - 4.4, max_z - 1.2),
                    (ax + 4.4, max_z - 1.2),
                ]
                .iter()
                .enumerate()
                {
                    commands.spawn((
                        Mesh3d(cyl.clone()),
                        MeshMaterial3d(timber_dark.clone()),
                        Transform::from_xyz(bx, 3.4, bz).with_scale(Vec3::new(0.085, 6.8, 0.085)),
                    ));
                    commands.spawn((
                        RaidBannerWave {
                            phase: i as f32 * 1.15,
                        },
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(lacquer_red.clone()),
                        Transform::from_xyz(bx + 0.52, 5.2, bz)
                            .with_scale(Vec3::new(0.96, 2.65, 0.055)),
                    ));
                }
                commands.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.58, 0.24),
                        intensity: 680_000.0,
                        range: 26.0,
                        ..default()
                    },
                    Transform::from_xyz(ax, 4.2, min_z + 6.0),
                ));

                // --- Walkable cutaway Fortress Armory & War-Room (`黑风堡 · 军械议事厅`) dressing ---
                let armory_bid = scene.building_containing(92_000, -59_500).map(|b| b.id);
                for &(az_pier, cut_pier) in &[(-62.4f32, false), (-56.6, true)] {
                    let mut pier = commands.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(stone_dark.clone()),
                        Transform::from_xyz(79.6, 1.85, az_pier)
                            .with_scale(Vec3::new(1.55, 3.7, 1.05)),
                    ));
                    if cut_pier && let Some(bid) = armory_bid {
                        pier.insert(CutawayGroup::front_wall(bid, 0));
                    }
                }
                let mut a_lintel = commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(timber_dark.clone()),
                    Transform::from_xyz(79.6, 3.88, -59.5).with_scale(Vec3::new(1.85, 0.62, 7.4)),
                ));
                if let Some(bid) = armory_bid {
                    a_lintel.insert(CutawayGroup::front_wall(bid, 0));
                }
                // Inner war-room crimson carpet dais & tactical medallion beneath `堡主密库兵匣`
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(carpet_red.clone()),
                    Transform::from_xyz(96.8, 0.068, -59.5).with_scale(Vec3::new(4.8, 0.04, 5.6)),
                ));
                commands.spawn((
                    Mesh3d(quad.clone()),
                    MeshMaterial3d(medallion_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(85.6, 0.064, -59.5).with_scale(Vec3::splat(4.2)),
                ));
                commands.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.56, 0.22),
                        intensity: 640_000.0,
                        range: 20.0,
                        ..default()
                    },
                    Transform::from_xyz(85.6, 3.2, -59.5),
                ));
                commands.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.78, 0.34),
                        intensity: 660_000.0,
                        range: 20.0,
                        ..default()
                    },
                    Transform::from_xyz(96.4, 3.2, -59.5),
                ));
            }
            RaidSiteKind::UndergroundPalace => {
                // Twin monumental weathered Song burial *que* stone gate towers (`石阙`)
                for &gx in &[ax - 4.2, ax + 4.2] {
                    commands
                        .spawn((
                            Transform::from_xyz(gx, 0.0, max_z - 0.6),
                            Visibility::Visible,
                        ))
                        .with_children(|gt| {
                            gt.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(stone_moss.clone()),
                                Transform::from_xyz(0.0, 2.75, 0.0)
                                    .with_scale(Vec3::new(2.6, 5.5, 2.6)),
                            ));
                            spawn_curved_song_roof(
                                gt,
                                meshes,
                                &cube,
                                roof_mat.clone(),
                                stone_cap.clone(),
                                timber_dark.clone(),
                                stone_moss.clone(),
                                jade_stone.clone(),
                                4.2,
                                4.2,
                                5.5,
                                1.35,
                                true,
                            );
                        });
                }
                // Stepped north imperial reliquary tomb alcove framed by jade-crested shrine roof
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stone_moss.clone()),
                    Transform::from_xyz(ax, 0.22, min_z + 5.2)
                        .with_scale(Vec3::new(14.5, 0.44, 6.6)),
                ));
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stone_cap.clone()),
                    Transform::from_xyz(ax, 2.7, min_z + 2.2).with_scale(Vec3::new(9.6, 5.0, 1.4)),
                ));
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(jade_stone.clone()),
                    Transform::from_xyz(ax, 2.8, min_z + 3.0).with_scale(Vec3::new(3.4, 3.8, 0.22)),
                ));
                // 8 tall carved lotus guardian spirit-way columns (`华表`) lining the sunken avenue
                for &side in &[-1.0f32, 1.0] {
                    for &rz in &[-49.8f32, -55.8, -61.8, -67.6] {
                        let px = ax + side * 6.8;
                        commands.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(stone_cap.clone()),
                            Transform::from_xyz(px, 0.32, rz)
                                .with_scale(Vec3::new(1.32, 0.64, 1.32)),
                        ));
                        commands.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(stone_moss.clone()),
                            Transform::from_xyz(px, 2.65, rz)
                                .with_scale(Vec3::new(0.42, 4.2, 0.42)),
                        ));
                        commands.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(gold_trim.clone()),
                            Transform::from_xyz(px, 4.55, rz)
                                .with_scale(Vec3::new(1.48, 0.22, 0.26)),
                        ));
                        // Eerie hovering turquoise ghost-fire crossed flame ribbons crowning each column
                        for &rot_y in &[0.4f32, 1.97] {
                            commands.spawn((
                                Mesh3d(meshes.add(Rectangle::new(0.88, 1.48))),
                                MeshMaterial3d(jade_flame_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(px, 5.38, rz)
                                    .with_rotation(Quat::from_rotation_y(rot_y)),
                            ));
                        }
                    }
                }
                // Towering northwest imperial stone monolith corner ruins
                for &(tx, tz, h) in &[
                    (min_x + 1.4, min_z + 1.4, 6.4f32),
                    (max_x - 1.4, min_z + 1.4, 5.8),
                ] {
                    commands.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(stone_moss.clone()),
                        Transform::from_xyz(tx, h * 0.5, tz).with_scale(Vec3::new(3.6, h, 3.6)),
                    ));
                }
                // Rotating glowing turquoise-bronze `八卦玄坛` sanctuary circle in center of mausoleum
                commands.spawn((
                    Mesh3d(quad.clone()),
                    MeshMaterial3d(medallion_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(ax, 0.04, az).with_scale(Vec3::splat(7.4)),
                ));
                commands.spawn((
                    PalaceAltarSpin,
                    Mesh3d(quad.clone()),
                    MeshMaterial3d(palace_bagua_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(ax, 0.065, az).with_scale(Vec3::splat(6.6)),
                ));
                commands.spawn((
                    PointLight {
                        color: Color::srgb(0.28, 0.94, 0.80),
                        intensity: 760_000.0,
                        range: 28.0,
                        ..default()
                    },
                    Transform::from_xyz(ax, 3.6, az),
                ));
                commands.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.78, 0.34),
                        intensity: 520_000.0,
                        range: 18.0,
                        ..default()
                    },
                    Transform::from_xyz(ax, 3.0, min_z + 5.8),
                ));

                // --- Walkable cutaway subterranean tomb wing (`昭陵地宫 · 秘藏偏殿`) dressing ---
                // Carved imperial burial archway lintel + 8 sentinel terracotta guardian statues
                // (`兵马石俑`) + inner sanctum `琉璃丹室` Bagua reliquary array & emerald lighting.
                let tomb_bid = scene.building_containing(-95_000, -59_500).map(|b| b.id);
                for &(az_pier, cut_pier) in &[(-62.4f32, false), (-56.6, true)] {
                    let mut pier = commands.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(stone_cap.clone()),
                        Transform::from_xyz(-79.5, 2.0, az_pier)
                            .with_scale(Vec3::new(1.75, 4.0, 1.1)),
                    ));
                    if cut_pier && let Some(bid) = tomb_bid {
                        pier.insert(CutawayGroup::front_wall(bid, 0));
                    }
                }
                let mut lintel = commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stone_moss.clone()),
                    Transform::from_xyz(-79.5, 4.18, -59.5).with_scale(Vec3::new(2.05, 0.72, 7.6)),
                ));
                if let Some(bid) = tomb_bid {
                    lintel.insert(CutawayGroup::front_wall(bid, 0));
                }
                // 8 silent terracotta guardian warriors lining north & south niches of `兵马石室`
                for &(gx, gz, face_z) in &[
                    (-82.2f32, -69.1f32, 1.0f32),
                    (-85.0, -69.1, 1.0),
                    (-88.8, -69.1, 1.0),
                    (-93.4, -69.1, 1.0),
                    (-82.2, -49.9, -1.0),
                    (-85.0, -49.9, -1.0),
                    (-88.8, -49.9, -1.0),
                    (-93.4, -49.9, -1.0),
                ] {
                    commands
                        .spawn((Transform::from_xyz(gx, 0.05, gz), Visibility::Visible))
                        .with_children(|st| {
                            // Carved limestone pedestal
                            st.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(stone_cap.clone()),
                                Transform::from_xyz(0.0, 0.22, 0.0)
                                    .with_scale(Vec3::new(0.92, 0.44, 0.92)),
                            ));
                            // Terracotta armored torso & lamellar skirt
                            st.spawn((
                                Mesh3d(cyl.clone()),
                                MeshMaterial3d(stone_moss.clone()),
                                Transform::from_xyz(0.0, 1.08, 0.0)
                                    .with_scale(Vec3::new(0.28, 1.28, 0.24)),
                            ));
                            st.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(jade_stone.clone()),
                                Transform::from_xyz(0.0, 1.38, face_z * 0.06)
                                    .with_scale(Vec3::new(0.62, 0.42, 0.34)),
                            ));
                            // Helmeted head + ceremonial halberd shaft
                            st.spawn((
                                Mesh3d(cyl.clone()),
                                MeshMaterial3d(stone_cap.clone()),
                                Transform::from_xyz(0.0, 1.84, 0.0)
                                    .with_scale(Vec3::new(0.16, 0.30, 0.16)),
                            ));
                            st.spawn((
                                Mesh3d(cyl.clone()),
                                MeshMaterial3d(gold_trim.clone()),
                                Transform::from_xyz(0.36, 1.36, face_z * 0.14)
                                    .with_scale(Vec3::new(0.032, 2.25, 0.032)),
                            ));
                        });
                }
                // Inner reliquary sanctum (`内室 · 琉璃丹室`) raised jade dais + spinning Bagua seal
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stone_moss.clone()),
                    Transform::from_xyz(-97.4, 0.04, -59.5).with_scale(Vec3::new(4.2, 0.08, 5.2)),
                ));
                commands.spawn((
                    PalaceAltarSpin,
                    Mesh3d(quad.clone()),
                    MeshMaterial3d(palace_bagua_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(-96.2, 0.08, -59.5).with_scale(Vec3::splat(3.9)),
                ));
                commands.spawn((
                    PointLight {
                        color: Color::srgb(0.32, 0.96, 0.82),
                        intensity: 620_000.0,
                        range: 20.0,
                        ..default()
                    },
                    Transform::from_xyz(-85.8, 3.2, -59.5),
                ));
                commands.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.80, 0.36),
                        intensity: 640_000.0,
                        range: 19.0,
                        ..default()
                    },
                    Transform::from_xyz(-96.8, 3.1, -59.5),
                ));
                // 4 ritual brazier puzzle seal rings (`玄宫火阵`) flaring bright gold-crimson when lit
                let brazier_seal_mat = materials.add(StandardMaterial {
                    base_color: Color::linear_rgba(3.4, 1.35, 0.24, 0.92),
                    alpha_mode: AlphaMode::Add,
                    unlit: true,
                    cull_mode: None,
                    ..default()
                });
                for (bit, &(bx, bz)) in [
                    (-83.8f32, -63.6f32),
                    (-83.8, -55.4),
                    (-93.2, -63.6),
                    (-93.2, -55.4),
                ]
                .iter()
                .enumerate()
                {
                    commands.spawn((
                        TombBrazierSeal { bit: bit as u8 },
                        Mesh3d(ring.clone()),
                        MeshMaterial3d(brazier_seal_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(bx, 0.14, bz).with_scale(Vec3::splat(1.15)),
                        Visibility::Hidden,
                    ));
                }
            }
            RaidSiteKind::Outpost => {
                // M35 Architectural Open-Frame Song Timber Watchtower Scaffold (replacing solid brown placeholder cube!)
                let tx = max_x - 2.4;
                let tz = min_z + 2.2;
                commands
                    .spawn((Transform::from_xyz(tx, 0.0, tz), Visibility::Visible))
                    .with_children(|tw| {
                        // Stone plinth footings & 4 corner structural timber posts
                        for &(px, pz) in &[(-1.2f32, -1.2f32), (1.2, -1.2), (-1.2, 1.2), (1.2, 1.2)]
                        {
                            tw.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(stone_dark.clone()),
                                Transform::from_xyz(px, 0.20, pz)
                                    .with_scale(Vec3::new(0.46, 0.40, 0.46)),
                            ));
                            tw.spawn((
                                Mesh3d(cyl.clone()),
                                MeshMaterial3d(timber_dark.clone()),
                                Transform::from_xyz(px, 2.35, pz)
                                    .with_scale(Vec3::new(0.14, 4.70, 0.14)),
                            ));
                        }
                        // Elevated wooden lookout deck + perimeter timber railings
                        tw.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(timber_dark.clone()),
                            Transform::from_xyz(0.0, 2.65, 0.0)
                                .with_scale(Vec3::new(2.95, 0.22, 2.95)),
                        ));
                        for &(rx, rz, sx, sz) in &[
                            (0.0f32, -1.35f32, 2.75f32, 0.10f32),
                            (0.0, 1.35, 2.75, 0.10),
                            (-1.35, 0.0, 0.10, 2.75),
                            (1.35, 0.0, 0.10, 2.75),
                        ] {
                            tw.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(timber_dark.clone()),
                                Transform::from_xyz(rx, 3.45, rz)
                                    .with_scale(Vec3::new(sx, 0.14, sz)),
                            ));
                            tw.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(lacquer_red.clone()),
                                Transform::from_xyz(rx, 3.08, rz).with_scale(Vec3::new(
                                    sx * 0.94,
                                    0.56,
                                    sz * 0.94,
                                )),
                            ));
                        }
                        // Curved Northern Song dark-slate watchtower roof
                        spawn_curved_song_roof(
                            tw,
                            meshes,
                            &cube,
                            roof_mat.clone(),
                            timber_dark.clone(),
                            timber_dark.clone(),
                            stone_dark.clone(),
                            gold_trim.clone(),
                            3.6,
                            3.6,
                            4.65,
                            1.18,
                            false,
                        );
                    });
                commands.spawn((
                    Mesh3d(cyl.clone()),
                    MeshMaterial3d(timber_dark.clone()),
                    Transform::from_xyz(max_x - 2.2, 2.8, max_z - 2.2)
                        .with_scale(Vec3::new(0.08, 5.6, 0.08)),
                ));
                commands.spawn((
                    RaidBannerWave { phase: 2.3 },
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(lacquer_red.clone()),
                    Transform::from_xyz(max_x - 1.75, 4.4, max_z - 2.2)
                        .with_scale(Vec3::new(0.86, 2.1, 0.05)),
                ));
                // --- M12 Megaproject: 5-Chamber Stronghold Labyrinth (`黑风暗窟 · 连环迷宫`) dressing ---
                let maze_bid = scene.building_containing(-65_000, -30_000).map(|b| b.id);
                for &(az_pier, cut_pier) in &[(-33.4f32, false), (-28.6, true)] {
                    let mut pier = commands.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(timber_dark.clone()),
                        Transform::from_xyz(-42.7, 1.80, az_pier)
                            .with_scale(Vec3::new(0.78, 3.6, 0.78)),
                    ));
                    if cut_pier && let Some(bid) = maze_bid {
                        pier.insert(CutawayGroup::front_wall(bid, 0));
                    }
                }
                let mut m_lintel = commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(timber_dark.clone()),
                    Transform::from_xyz(-42.7, 3.74, -31.0).with_scale(Vec3::new(1.05, 0.48, 5.8)),
                ));
                if let Some(bid) = maze_bid {
                    m_lintel.insert(CutawayGroup::front_wall(bid, 0));
                }
                // Inner treasury vault (`绝壁密室 · 暗窟金库`) carpet dais + spinning arcane seal + lights
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(carpet_red.clone()),
                    Transform::from_xyz(-66.0, 0.068, -30.0).with_scale(Vec3::new(4.4, 0.04, 5.4)),
                ));
                commands.spawn((
                    PalaceAltarSpin,
                    Mesh3d(quad.clone()),
                    MeshMaterial3d(palace_bagua_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(-65.4, 0.082, -30.0).with_scale(Vec3::splat(3.6)),
                ));
                for &(lx, lz, col, inten) in &[
                    (
                        -47.0f32,
                        -30.0f32,
                        Color::srgb(1.0, 0.62, 0.28),
                        540_000.0f32,
                    ),
                    (-55.6, -30.0, Color::srgb(1.0, 0.52, 0.22), 560_000.0),
                    (-51.0, -21.8, Color::srgb(1.0, 0.72, 0.36), 460_000.0),
                    (-65.4, -30.0, Color::srgb(0.98, 0.80, 0.34), 680_000.0),
                ] {
                    commands.spawn((
                        PointLight {
                            color: col,
                            intensity: inten,
                            range: 18.0,
                            ..default()
                        },
                        Transform::from_xyz(lx, 3.1, lz),
                    ));
                }
            }
        }
    }

    // --- Spawn ornate interactive 3D Treasure Chests + tapering rarity loot light spires ---
    let beacon_cone = meshes.add(Cone::new(1.0, 1.0));
    for (idx, ch) in scene.chests.iter().enumerate() {
        let building_id = scene.building_containing(ch.x_mm, ch.z_mm).map(|b| b.id);
        let body_mat = if ch.is_imperial {
            gold_trim.clone()
        } else {
            lacquer_red.clone()
        };
        let band_mat = if ch.is_imperial {
            jade_stone.clone()
        } else {
            iron_dark.clone()
        };
        let (core_col, halo_col) = if ch.min_stars >= 6 {
            (
                Color::linear_rgba(2.35, 1.58, 0.28, 0.56),
                Color::linear_rgba(1.45, 0.86, 0.14, 0.18),
            )
        } else if ch.min_stars >= 5 {
            (
                Color::linear_rgba(1.48, 0.76, 2.65, 0.52),
                Color::linear_rgba(0.88, 0.42, 1.65, 0.17),
            )
        } else {
            (
                Color::linear_rgba(0.54, 1.38, 2.45, 0.46),
                Color::linear_rgba(0.28, 0.82, 1.55, 0.15),
            )
        };
        let beam_core_mat = materials.add(StandardMaterial {
            base_color: core_col,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let beam_halo_mat = materials.add(StandardMaterial {
            base_color: halo_col,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let ring_mat = materials.add(StandardMaterial {
            base_color: core_col,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let terr_y = m(scene.terrain_height_at(ch.x_mm, ch.z_mm, 20_000).0);
        let y_base = terr_y
            + if ch.is_imperial && terr_y < 1.0 {
                0.44
            } else {
                0.06
            };
        let scale = if ch.is_imperial { 1.26 } else { 1.0 };

        commands
            .spawn((
                Transform::from_xyz(m(ch.x_mm), y_base, m(ch.z_mm))
                    .with_rotation(sim_yaw_quat(ch.yaw_u16))
                    .with_scale(Vec3::splat(scale)),
                Visibility::Visible,
            ))
            .with_children(|root| {
                // Chest lower trunk + corner strapping bands + central brass clasp
                root.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(body_mat.clone()),
                    Transform::from_xyz(0.0, 0.34, 0.0).with_scale(Vec3::new(0.84, 0.64, 1.32)),
                ));
                for &bz in &[-0.46f32, 0.0, 0.46] {
                    root.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(band_mat.clone()),
                        Transform::from_xyz(0.0, 0.35, bz).with_scale(Vec3::new(0.90, 0.67, 0.11)),
                    ));
                }
                root.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(gold_trim.clone()),
                    Transform::from_xyz(0.45, 0.56, 0.0).with_scale(Vec3::new(0.08, 0.24, 0.22)),
                ));
                // Hinged arched upper lid (flips open backward upon interaction/attack)
                root.spawn((
                    RaidChestLid { idx },
                    Transform::from_xyz(-0.42, 0.66, 0.0),
                    Visibility::Inherited,
                ))
                .with_children(|lid| {
                    lid.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(body_mat),
                        Transform::from_xyz(0.42, 0.14, 0.0)
                            .with_scale(Vec3::new(0.88, 0.28, 1.36)),
                    ));
                    lid.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(band_mat),
                        Transform::from_xyz(0.42, 0.29, 0.0)
                            .with_scale(Vec3::new(0.62, 0.10, 1.38)),
                    ));
                });
                // Tapering vertical Diablo-inspired chromatic rarity spire + pulsing floor halo
                let start_vis = if building_id.is_some() {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
                // M42: Inside peaceful town interiors (`building_id.is_some() && !ch.is_imperial`),
                // replace tall ceiling-piercing cyan arcade beams with a subtle low-profile gilded floor
                // shimmer ring so indoor Song winehouses stay photorealistic!
                let is_quiet_indoor = building_id.is_some() && !ch.is_imperial;
                root.spawn((
                    RaidChestBeacon { idx, building_id },
                    Transform::from_xyz(0.0, 0.10, 0.0),
                    start_vis,
                ))
                .with_children(|bc| {
                    if !is_quiet_indoor {
                        bc.spawn((
                            Mesh3d(beacon_cone.clone()),
                            MeshMaterial3d(beam_core_mat),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 3.6, 0.0)
                                .with_scale(Vec3::new(0.16, 7.2, 0.16)),
                        ));
                        bc.spawn((
                            Mesh3d(beacon_cone.clone()),
                            MeshMaterial3d(beam_halo_mat),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 2.6, 0.0)
                                .with_scale(Vec3::new(0.52, 5.2, 0.52)),
                        ));
                    }
                    bc.spawn((
                        Mesh3d(ring.clone()),
                        MeshMaterial3d(ring_mat),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.05, 0.0)
                            .with_scale(Vec3::splat(if is_quiet_indoor { 0.92 } else { 1.28 })),
                    ));
                });
                if ch.is_imperial {
                    let seal_ring_mat = materials.add(StandardMaterial {
                        base_color: Color::linear_rgba(3.1, 0.56, 0.18, 0.88),
                        alpha_mode: AlphaMode::Add,
                        unlit: true,
                        cull_mode: None,
                        ..default()
                    });
                    let seal_bagua_mat = materials.add(StandardMaterial {
                        base_color_texture: Some(tex.vfx_bagua_array.clone()),
                        base_color: Color::linear_rgba(2.8, 0.72, 0.24, 0.84),
                        alpha_mode: AlphaMode::Blend,
                        unlit: true,
                        cull_mode: None,
                        depth_bias: 3.0,
                        ..default()
                    });
                    root.spawn((
                        RaidVaultSeal { idx },
                        Transform::from_xyz(0.0, 0.88, 0.0),
                        Visibility::Inherited,
                    ))
                    .with_children(|sl| {
                        sl.spawn((
                            Mesh3d(ring.clone()),
                            MeshMaterial3d(seal_ring_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, -0.22, 0.0).with_scale(Vec3::splat(1.18)),
                        ));
                        sl.spawn((
                            Mesh3d(ring.clone()),
                            MeshMaterial3d(seal_ring_mat),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.34, 0.0)
                                .with_rotation(Quat::from_rotation_x(0.28))
                                .with_scale(Vec3::splat(1.02)),
                        ));
                        sl.spawn((
                            Mesh3d(quad.clone()),
                            MeshMaterial3d(seal_bagua_mat),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::splat(1.95)),
                        ));
                    });
                }
            });
    }

    // --- M16 Interactive Labyrinth Levers (`机关掣`) & Iron Portcullis Vault Gates (`玄铁闸门`) ---
    let sphere = meshes.add(Sphere::new(0.24).mesh().uv(18, 12));
    let orb_locked_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.24, 0.16),
        emissive: LinearRgba::new(5.8, 0.9, 0.4, 1.0),
        unlit: true,
        ..default()
    });
    let orb_open_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.96, 0.76),
        emissive: LinearRgba::new(0.7, 5.6, 4.2, 1.0),
        unlit: true,
        ..default()
    });
    for lv in &scene.maze_levers {
        let lx = m(lv.x_mm);
        let ly = m(lv.y_mm);
        let lz = m(lv.z_mm);
        commands
            .spawn((Transform::from_xyz(lx, ly, lz), Visibility::Visible))
            .with_children(|root| {
                // Carved stone base plinth + brass housing
                root.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stone_dark.clone()),
                    Transform::from_xyz(0.0, 0.28, 0.0).with_scale(Vec3::new(0.76, 0.56, 0.76)),
                ));
                root.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(gold_trim.clone()),
                    Transform::from_xyz(0.0, 0.59, 0.0).with_scale(Vec3::new(0.54, 0.10, 0.34)),
                ));
                // Rotating bronze lever shaft + grip
                root.spawn((
                    MazeLeverArm {
                        id: lv.id,
                        building_id: lv.building_id,
                    },
                    Transform::from_xyz(0.0, 0.62, 0.0).with_rotation(Quat::from_rotation_z(0.55)),
                    Visibility::Inherited,
                ))
                .with_children(|arm| {
                    arm.spawn((
                        Mesh3d(cyl.clone()),
                        MeshMaterial3d(iron_dark.clone()),
                        Transform::from_xyz(0.0, 0.52, 0.0).with_scale(Vec3::new(0.06, 1.04, 0.06)),
                    ));
                    arm.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(gold_trim.clone()),
                        Transform::from_xyz(0.0, 1.04, 0.0).with_scale(Vec3::new(0.36, 0.12, 0.12)),
                    ));
                });
                // Crimson (locked) and Jade (pulled) beacon orbs + ring
                root.spawn((
                    MazeLeverOrb {
                        id: lv.id,
                        building_id: lv.building_id,
                        show_when_pulled: false,
                    },
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(orb_locked_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 1.85, 0.0),
                    Visibility::Hidden,
                ));
                root.spawn((
                    MazeLeverOrb {
                        id: lv.id,
                        building_id: lv.building_id,
                        show_when_pulled: true,
                    },
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(orb_open_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 1.85, 0.0),
                    Visibility::Hidden,
                ));
            });
    }
    for g in &scene.maze_gates {
        let gx = m((g.min_x + g.max_x) / 2);
        let gz = m((g.min_z + g.max_z) / 2);
        let dx_m = m(g.max_x - g.min_x);
        let dz_m = m(g.max_z - g.min_z);
        let span = dx_m.max(dz_m);
        let rot = if dx_m > dz_m {
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
        } else {
            Quat::IDENTITY
        };
        let gh = m(g.height_mm);
        let base_y = if g.building_id == 250 {
            0.05
        } else {
            m(scene.building_base_y_mm(g.building_id)) + 0.05
        };
        let init_vis = if g.building_id == 250 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        commands
            .spawn((
                MazeGateVis {
                    id: g.id,
                    building_id: g.building_id,
                    base_y,
                },
                Transform::from_xyz(gx, base_y, gz).with_rotation(rot),
                init_vis,
            ))
            .with_children(|gt| {
                // Top & bottom heavy cast-iron crossbars with brass studs
                gt.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(iron_dark.clone()),
                    Transform::from_xyz(0.0, gh - 0.18, 0.0)
                        .with_scale(Vec3::new(0.26, 0.24, span)),
                ));
                gt.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(iron_dark.clone()),
                    Transform::from_xyz(0.0, 0.92, 0.0).with_scale(Vec3::new(0.22, 0.16, span)),
                ));
                gt.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(gold_trim.clone()),
                    Transform::from_xyz(0.0, 1.82, 0.0).with_scale(Vec3::new(
                        0.24,
                        0.12,
                        span - 0.14,
                    )),
                ));
                // Vertical iron portcullis bars scaled cleanly to gate span
                let bars = ((span / 0.55).round() as usize).clamp(6, 12);
                for b in 0..bars {
                    let u = (b as f32 + 0.5) / bars as f32 - 0.5;
                    gt.spawn((
                        Mesh3d(cyl.clone()),
                        MeshMaterial3d(iron_dark.clone()),
                        Transform::from_xyz(0.0, gh * 0.5, u * (span - 0.22))
                            .with_scale(Vec3::new(0.055, gh, 0.055)),
                    ));
                }
            });
    }

    // --- M29/M30 Counterweight Stone Pressure Plates (`踏石机关`), Wall Turrets (`连弩火机`), & Signal Beacons (`狼烟`) ---
    let plate_stone_mat =
        tex.terrazzo_marble
            .to_material(materials, Color::srgb(0.46, 0.54, 0.50), 0.55, 0.08);
    let wolf_smoke_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.26, 0.23, 0.21, 0.46),
        base_color_texture: Some(tex.vfx_smoke_wisp.clone()),
        emissive: LinearRgba::new(0.32, 0.12, 0.05, 1.0),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        unlit: true,
        ..default()
    });
    for pl in &scene.pressure_plates {
        let px = m(pl.x_mm);
        let pz = m(pl.z_mm);
        let py = m(pl.y_mm) + 0.06;
        commands
            .spawn((
                PressurePlateVis {
                    id: pl.id,
                    building_id: pl.building_id,
                    base_y: py,
                },
                Transform::from_xyz(px, py, pz),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(plate_stone_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(1.55, 0.11, 1.55)),
                ));
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(orb_open_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.065, 0.0).with_scale(Vec3::new(0.92, 0.03, 0.92)),
                ));
            });
    }
    for tur in &scene.wall_turrets {
        let tx = m(tur.x_mm);
        let ty = m(tur.y_mm);
        let tz = m(tur.z_mm);
        let yaw = if tur.dir_x > 0 {
            0.0f32
        } else if tur.dir_x < 0 {
            std::f32::consts::PI
        } else if tur.dir_z > 0 {
            -std::f32::consts::FRAC_PI_2
        } else {
            std::f32::consts::FRAC_PI_2
        };
        commands
            .spawn((
                Transform::from_xyz(tx, ty, tz).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(iron_dark.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.75, 0.68, 0.72)),
                ));
                p.spawn((
                    Mesh3d(cyl.clone()),
                    MeshMaterial3d(gold_trim.clone()),
                    Transform::from_xyz(0.42, 0.04, 0.0)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.14, 0.42, 0.14)),
                ));
                p.spawn((
                    WallTurretMuzzleVis {
                        disable_lever_id: tur.disable_lever_id,
                        period_ticks: tur.period_ticks,
                    },
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(orb_locked_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.62, 0.04, 0.0).with_scale(Vec3::splat(0.16)),
                ));
            });
    }
    for bc in &scene.signal_beacons {
        let bx = m(bc.x_mm);
        let by = m(bc.y_mm);
        let bz = m(bc.z_mm);
        commands
            .spawn((
                SignalBeaconPlumeVis {
                    id: bc.id,
                    is_bell: bc.is_bell,
                    base_y: by + 1.65,
                },
                Transform::from_xyz(bx, by + 1.65, bz),
                Visibility::Hidden,
            ))
            .with_children(|p| {
                if bc.is_bell {
                    p.spawn((
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(orb_open_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.2, 0.0).with_scale(Vec3::new(2.2, 0.25, 2.2)),
                    ));
                } else {
                    // Organic billowing Song frontier wolf-smoke (`狼烟`) — 7 staggered wind-drifting puffs + glowing hearth core
                    for (pi, &(ox, oy, oz, rx, ry, rz)) in [
                        (0.0f32, 0.7f32, 0.0f32, 0.55f32, 0.75f32, 0.55f32),
                        (0.28, 2.2, -0.18, 0.82, 1.05, 0.78),
                        (0.68, 4.1, -0.44, 1.15, 1.25, 1.05),
                        (1.18, 6.2, -0.78, 1.48, 1.42, 1.32),
                        (1.82, 8.6, -1.16, 1.82, 1.55, 1.62),
                        (2.58, 11.2, -1.62, 2.15, 1.65, 1.88),
                        (3.45, 14.0, -2.14, 2.48, 1.75, 2.15),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let _ = pi;
                        p.spawn((
                            Mesh3d(sphere.clone()),
                            MeshMaterial3d(wolf_smoke_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(ox, oy, oz).with_scale(Vec3::new(rx, ry, rz)),
                        ));
                    }
                    p.spawn((
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(orb_locked_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.45, 0.0).with_scale(Vec3::new(0.62, 0.95, 0.62)),
                    ));
                }
            });
    }

    // --- VIS-05: Layered Song-Dynasty Masonry Ramparts, Merlons, Watchtowers & Braziers at Windcliff Citadel (R07) ---
    spawn_windcliff_song_ramparts(
        commands,
        meshes,
        materials,
        tex,
        scene,
        &cube,
        &cyl,
        &stone_dark,
        &stone_cap,
        &timber_dark,
        &lacquer_red,
        &iron_dark,
        &gold_trim,
        &roof_mat,
    );
}

#[allow(clippy::type_complexity)]
pub fn sync_raid_zones_and_chests(
    sim_res: Res<SimRes>,
    mut lid_q: Query<
        (&RaidChestLid, &mut Transform),
        (
            Without<RaidBannerWave>,
            Without<PalaceAltarSpin>,
            Without<RaidVaultSeal>,
            Without<TombBrazierSeal>,
        ),
    >,
    mut beacon_q: Query<
        (&RaidChestBeacon, &mut Transform, &mut Visibility),
        (
            Without<RaidChestLid>,
            Without<RaidBannerWave>,
            Without<PalaceAltarSpin>,
            Without<RaidVaultSeal>,
            Without<TombBrazierSeal>,
        ),
    >,
    mut seal_q: Query<
        (&RaidVaultSeal, &mut Transform, &mut Visibility),
        (
            Without<RaidChestLid>,
            Without<RaidChestBeacon>,
            Without<RaidBannerWave>,
            Without<PalaceAltarSpin>,
            Without<TombBrazierSeal>,
        ),
    >,
    mut banner_q: Query<
        (&RaidBannerWave, &mut Transform),
        (
            Without<RaidChestLid>,
            Without<PalaceAltarSpin>,
            Without<RaidVaultSeal>,
            Without<TombBrazierSeal>,
        ),
    >,
    mut altar_q: Query<
        &mut Transform,
        (
            With<PalaceAltarSpin>,
            Without<RaidVaultSeal>,
            Without<TombBrazierSeal>,
        ),
    >,
    mut brazier_seal_q: Query<
        (&TombBrazierSeal, &mut Transform, &mut Visibility),
        (
            Without<RaidChestLid>,
            Without<RaidChestBeacon>,
            Without<RaidVaultSeal>,
            Without<RaidBannerWave>,
            Without<PalaceAltarSpin>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    for (lid, mut tf) in &mut lid_q {
        let opened = sim.chest_opened.get(lid.idx).copied().unwrap_or(false);
        let target_z = if opened { 1.65 } else { 0.0 };
        tf.rotation = Quat::from_rotation_z(target_z);
    }
    for (bc, mut tf, mut vis) in &mut beacon_q {
        let opened = sim.chest_opened.get(bc.idx).copied().unwrap_or(true);
        let occluded_by_roof = bc.building_id.is_some_and(|bid| {
            sim.player.active_building != Some(bid) || sim.player.floor_level > 0
        });
        if opened || occluded_by_roof {
            *vis = Visibility::Hidden;
        } else {
            *vis = Visibility::Inherited;
            let pulse = 0.90 + 0.14 * (t * 4.2 + bc.idx as f32).sin();
            tf.scale = Vec3::new(pulse, 1.0, pulse);
            tf.rotation = Quat::from_rotation_y(t * 1.4);
        }
    }
    for (seal, mut tf, mut vis) in &mut seal_q {
        if sim.is_chest_vault_sealed(seal.idx) {
            *vis = Visibility::Inherited;
            tf.rotation = Quat::from_rotation_y(-t * 1.85);
            tf.translation.y = 0.88 + (t * 3.1 + seal.idx as f32).sin() * 0.08;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for (bn, mut tf) in &mut banner_q {
        let sway = (t * 3.8 + bn.phase).sin() * 0.14;
        tf.rotation = Quat::from_euler(EulerRot::YXZ, sway * 1.8, sway * 0.5, sway * 0.35);
    }
    for mut tf in &mut altar_q {
        tf.rotation = Quat::from_rotation_y(t * 0.36);
    }
    let tomb_bid = sim
        .scene
        .building_containing(-95_000, -59_500)
        .map(|b| b.id);
    let inside_tomb = tomb_bid.is_some() && sim.player.active_building == tomb_bid;
    for (bs, mut tf, mut vis) in &mut brazier_seal_q {
        let lit = (sim.tomb_braziers_lit & (1u8 << bs.bit)) != 0;
        if lit && inside_tomb {
            *vis = Visibility::Inherited;
            let pulse = 1.05 + 0.16 * (t * 5.2 + f32::from(bs.bit)).sin();
            tf.scale = Vec3::new(pulse, 1.0, pulse);
            tf.rotation = Quat::from_rotation_y(t * 1.9);
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

/// Synchronizes M16 interactive labyrinth levers (`机关掣`) and sliding iron portcullis gates.
#[allow(clippy::type_complexity)]
pub fn sync_maze_mechanisms(
    sim_res: Res<SimRes>,
    mut arm_q: Query<
        (&MazeLeverArm, &mut Transform, &mut Visibility),
        (
            Without<MazeLeverOrb>,
            Without<MazeGateVis>,
            Without<PressurePlateVis>,
            Without<WallTurretMuzzleVis>,
            Without<SignalBeaconPlumeVis>,
        ),
    >,
    mut orb_q: Query<
        (&MazeLeverOrb, &mut Transform, &mut Visibility),
        (
            Without<MazeLeverArm>,
            Without<MazeGateVis>,
            Without<PressurePlateVis>,
            Without<WallTurretMuzzleVis>,
            Without<SignalBeaconPlumeVis>,
        ),
    >,
    mut gate_q: Query<
        (&MazeGateVis, &mut Transform, &mut Visibility),
        (
            Without<MazeLeverArm>,
            Without<MazeLeverOrb>,
            Without<PressurePlateVis>,
            Without<WallTurretMuzzleVis>,
            Without<SignalBeaconPlumeVis>,
        ),
    >,
    mut plate_q: Query<
        (&PressurePlateVis, &mut Transform, &mut Visibility),
        (
            Without<MazeLeverArm>,
            Without<MazeLeverOrb>,
            Without<MazeGateVis>,
            Without<WallTurretMuzzleVis>,
            Without<SignalBeaconPlumeVis>,
        ),
    >,
    mut turret_q: Query<
        (&WallTurretMuzzleVis, &mut Transform, &mut Visibility),
        (
            Without<MazeLeverArm>,
            Without<MazeLeverOrb>,
            Without<MazeGateVis>,
            Without<PressurePlateVis>,
            Without<SignalBeaconPlumeVis>,
        ),
    >,
    mut beacon_q: Query<
        (&SignalBeaconPlumeVis, &mut Transform, &mut Visibility),
        (
            Without<MazeLeverArm>,
            Without<MazeLeverOrb>,
            Without<MazeGateVis>,
            Without<PressurePlateVis>,
            Without<WallTurretMuzzleVis>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    let gate_mask = sim.unlocked_gate_mask();
    for (arm, mut tf, mut vis) in &mut arm_q {
        let visible_here =
            arm.building_id == 250 || sim.player.active_building == Some(arm.building_id);
        *vis = if visible_here {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let pulled = (sim.maze_levers_pulled & (1u8 << arm.id)) != 0;
        let target_z = if pulled { -0.62 } else { 0.55 };
        tf.rotation = tf.rotation.slerp(Quat::from_rotation_z(target_z), 0.18);
    }
    for (orb, mut tf, mut vis) in &mut orb_q {
        let visible_here =
            orb.building_id == 250 || sim.player.active_building == Some(orb.building_id);
        let pulled = (sim.maze_levers_pulled & (1u8 << orb.id)) != 0;
        if visible_here && pulled == orb.show_when_pulled {
            *vis = Visibility::Inherited;
            let bob = (t * 3.4 + f32::from(orb.id) * 1.4).sin() * 0.08;
            tf.translation.y = 1.85 + bob;
            let sc = 0.92 + 0.14 * (t * 4.5).sin();
            tf.scale = Vec3::splat(sc);
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for (g, mut tf, mut vis) in &mut gate_q {
        let visible_here =
            g.building_id == 250 || sim.player.active_building == Some(g.building_id);
        let unlocked = (gate_mask & (1u8 << (g.id & 7))) != 0;
        let target_y = if unlocked { g.base_y + 3.25 } else { g.base_y };
        tf.translation.y += (target_y - tf.translation.y) * 0.16;
        *vis = if visible_here && tf.translation.y < g.base_y + 3.05 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (pl, mut tf, mut vis) in &mut plate_q {
        let visible_here = pl.building_id.is_none() || sim.player.active_building == pl.building_id;
        *vis = if visible_here {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let pressed = (sim.pressure_plates_active & (1u8 << (pl.id & 7))) != 0;
        let target_y = if pressed {
            pl.base_y - 0.055
        } else {
            pl.base_y
        };
        tf.translation.y += (target_y - tf.translation.y) * 0.25;
    }
    for (tur, mut tf, mut vis) in &mut turret_q {
        let disabled = (sim.maze_levers_pulled & (1u8 << (tur.disable_lever_id & 7))) != 0;
        if disabled {
            *vis = Visibility::Hidden;
        } else {
            *vis = Visibility::Visible;
            let phase = (sim.tick % u64::from(tur.period_ticks.max(30))) as f32
                / f32::from(tur.period_ticks.max(30));
            let sc = 0.12 + 0.14 * (phase * std::f32::consts::TAU * 2.0).sin().abs();
            tf.scale = Vec3::splat(sc);
        }
    }
    for (bc, mut tf, mut vis) in &mut beacon_q {
        let lit = (sim.signal_beacons_lit & (1u8 << (bc.id & 7))) != 0;
        if lit {
            *vis = Visibility::Visible;
            if bc.is_bell {
                let ring = 1.0 + (t * 6.0).sin() * 0.18;
                tf.scale = Vec3::new(ring, 1.0, ring);
            } else {
                let sway = (t * 2.4 + f32::from(bc.id)).sin() * 0.08;
                tf.translation.y = bc.base_y + (t * 3.0).sin() * 0.12;
                tf.rotation = Quat::from_rotation_z(sway);
                tf.scale = Vec3::new(1.0 + sway.abs(), 1.0 + (t * 4.5).sin() * 0.05, 1.0);
            }
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::RngService;

    #[test]
    fn vis05_windcliff_ramparts_upgrade_bare_cuboids_to_layered_song_masonry_and_clear_gates() {
        let mut rng = RngService::new(0x5096_2026);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let plan = build_windcliff_rampart_plan(&scene);

        assert!(
            plan.masonry_courses.len() >= 18,
            "expected layered plinths & stringcourses across Windcliff tiers, got {}",
            plan.masonry_courses.len()
        );
        assert!(
            plan.masonry_courses.iter().any(|c| c.is_plinth)
                && plan.masonry_courses.iter().any(|c| !c.is_plinth),
            "must include both battered granite plinths and carved limestone stringcourses"
        );
        assert!(
            plan.merlons.len() >= 40,
            "expected >= 40 Song crenelated merlons along barbican & ramparts, got {}",
            plan.merlons.len()
        );
        assert!(
            plan.watchtowers.len() >= 5,
            "expected >= 5 curved-eave Song watchtower pavilions, got {}",
            plan.watchtowers.len()
        );
        assert!(
            plan.braziers.len() >= 10 && plan.braziers.iter().filter(|b| b.emit_light).count() >= 6,
            "expected warm rampart braziers with point lights"
        );
        assert!(
            plan.banners.len() >= 10,
            "expected fluttering Song war banners along Windcliff ramparts"
        );

        // Portcullis gatehouse archway (`x: -127..-121, z: -86`) must stay strictly unobstructed!
        for merlon in &plan.merlons {
            let blocks_portcullis = (-127.0..=-121.0).contains(&merlon.base_pos.x)
                && (-87.0..=-85.0).contains(&merlon.base_pos.z)
                && merlon.base_pos.y < 4.5;
            assert!(
                !blocks_portcullis,
                "merlon at {:?} must not block Windcliff barbican portcullis",
                merlon.base_pos
            );
            // Must never obstruct any Windcliff ramp stairway approach
            for rmp in &scene.terrain_ramps {
                let in_ramp = merlon.base_pos.x >= m(rmp.min_x) - 0.5
                    && merlon.base_pos.x <= m(rmp.max_x) + 0.5
                    && merlon.base_pos.z >= m(rmp.min_z) - 0.5
                    && merlon.base_pos.z <= m(rmp.max_z) + 0.5;
                assert!(
                    !in_ramp,
                    "merlon at {:?} overlaps terrain ramp {}",
                    merlon.base_pos, rmp.id
                );
            }
        }
    }
}
