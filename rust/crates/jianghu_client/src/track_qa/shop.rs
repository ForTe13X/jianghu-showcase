//! Observations for an opt-in recording. No queries run in ordinary play.
use super::LifetimeTrackRecorder;
use crate::{
    SimRes,
    actors::{Hm08NpcRig, PlayerSkinnedRig},
    companion_render::CompanionActorVis,
    confectionery::{
        Serving,
        performance::{JointSample, Performer},
    },
    showcase::ShowcaseDirector,
};
use bevy::prelude::*;
use jianghu_sim::sim::confection::PASTRY;
use jianghu_world::WorldRegionId;
use serde::Serialize;

#[derive(Serialize)]
struct Participant {
    joints: Option<JointSample>,
    slot: Option<usize>,
    clip: Option<usize>,
    root: [f32; 3],
    body_facs: Option<[f32; 10]>,
    grip: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    boatman_profile: Option<f32>,
    draws_in_any_view: u16,
    skin_joints: Option<usize>,
    /// Model palette in the glTF skin's joint order. The hand and collar
    /// subsets alone cannot reconstruct a fold over the hips or a free cuff.
    #[serde(skip_serializing_if = "Option::is_none")]
    garment_pose: Option<Vec<[f32; 12]>>,
    #[serde(skip_serializing_if = "super::Drape::empty")]
    drape: super::Drape,
    #[serde(skip_serializing_if = "Option::is_none")]
    lock_bend: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "super::Vent::empty")]
    vent: super::Vent,
    eye_ndc: Option<[f32; 3]>,
}

// Tight views can expose a hand crossing a post despite clean body
// centres. Only the 60 Hz study samples the actual rig. These swept
// segments are conservative leads for frame inspection, never gameplay
// constraints. There is no inference about an unmeasured arm.
#[derive(Default, Serialize)]
struct ArmStudy {
    sampled: u16,
    missing: u16,
    near: Vec<ArmSample>,
    // Simulated residents with no HM08 root, e.g. low-detail proxies.
    // Count these separately from roots with missing or mismatched joints.
    unrigged: Vec<usize>,
    // Global transforms in metres after the crowd solve and propagation.
    residents_m: Vec<(usize, [f32; 3])>,
    company_m: Vec<(u8, [f32; 3])>,
    poses: Vec<NearArm>,
}

#[derive(Serialize)]
struct NearArm {
    resident: Option<usize>,
    companion: Option<usize>,
    archetype: Option<usize>,
    right: bool,
    // Shoulder, upper arm, forearm, wrist, fingers, thumb in skin order.
    pose: Option<Vec<[f32; 12]>>,
}

#[derive(Serialize)]
struct ArmSample {
    // No resident or companion index means the player.
    resident: Option<usize>,
    companion: Option<usize>,
    right: bool,
    hand: bool,
    axis_blocked: bool,
    start_mm: [i32; 3],
    end_mm: [i32; 3],
}

impl ArmStudy {
    fn check(
        &mut self,
        scene: &jianghu_world::SettlementScene,
        who: (Option<usize>, Option<usize>),
        right: bool,
        joints: [Vec3; 4],
    ) {
        self.sampled += 1;
        let [elbow, wrist, knuckle, tip] =
            joints.map(|p| (p * 1000.).round().as_ivec3().to_array());
        for (start_mm, end_mm, radius, hand) in [
            (elbow, wrist, 70, false),
            (wrist, knuckle, 45, true),
            (knuckle, tip, 32, true),
        ] {
            let [x, y, z] = start_mm;
            let [u, v, w] = end_mm;
            if !scene.market_clear((x, z), (u, w), radius, y.min(v) - radius) {
                self.near.push(ArmSample {
                    resident: who.0,
                    companion: who.1,
                    right,
                    hand,
                    axis_blocked: !scene.market_clear((x, z), (u, w), 1, y.min(v)),
                    start_mm,
                    end_mm,
                });
            }
        }
    }
}

#[derive(Serialize)]
pub(super) struct CounterFrame {
    #[serde(skip_serializing_if = "Option::is_none")]
    arms: Option<ArmStudy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    presented: Option<crate::zeroclip_runtime::Presented>,
    // Optical data after animation, in the same frame as the eye poses.
    #[serde(skip_serializing_if = "Option::is_none")]
    optics: Option<Optics>,
    // Authoritative centres in mm for the recorded frame. The ordinary
    // x_m/z_m stream rounds to centimetres and can't resolve tangencies.
    walker_mm: [i32; 2],
    company_mm: Vec<(u8, i32, i32)>,
    residents_mm: Vec<(usize, i32, i32)>,
    state: String,
    ticks: u16,
    server: Option<usize>,
    customer: Option<Participant>,
    merchant: Option<Participant>,
    plate: Option<[f32; 3]>,
    pastry: Option<[f32; 3]>,
    pastry_ndc: Option<[f32; 3]>,
    pastry_visible: Option<bool>,
    pastry_orientation: Option<[f32; 4]>,
    bitten: bool,
    crumbs: u8,
    reserve_mask: u16,
    stock: u16,
    stock_at_pickup: u16,
    plated: bool,
    copper: u32,
    guild: u32,
    tax: u32,
    seals: u16,
    hunger: u16,
    thirst: u16,
    prompt: Option<String>,
}

#[derive(Serialize)]
struct Optics {
    // The track's general camera position is rounded to centimetres.
    // Keep the optical centre beside the lens for eye-scale checks.
    origin_m: [f32; 3],
    forward: [f32; 3],
    fov_rad: f32,
    sensor_m: f32,
    aperture: f32,
    focus_m: f32,
    max_blur_px: f32,
}

type MainView = (With<Camera3d>, With<IsDefaultUiCamera>);

type StreetRig = Or<(
    With<PlayerSkinnedRig>,
    With<Hm08NpcRig>,
    With<CompanionActorVis>,
)>;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn sample_counter(
    director: Option<Res<ShowcaseDirector>>,
    walkers: Query<(Entity, Option<&Hm08NpcRig>, Option<&CompanionActorVis>), StreetRig>,
    residents: Query<(&crate::actors::NpcRoot, &GlobalTransform)>,
    bones: Query<&Name>,
    sim: Res<SimRes>,
    track: Option<ResMut<LifetimeTrackRecorder>>,
    rig: Query<(Entity, &Performer, Option<&Hm08NpcRig>, &GlobalTransform)>,
    globals: Query<&GlobalTransform>,
    (scene, state): (
        Option<Res<crate::zeroclip_runtime::ZeroClipSceneCache>>,
        Option<Res<crate::zeroclip_runtime::ZeroClipSolverState>>,
    ),
    parts: Query<(&Serving, &GlobalTransform, &InheritedVisibility)>,
    children: Query<&Children>,
    names: Query<(&Name, &MorphWeights)>,
    skins: Query<(&bevy::mesh::skinning::SkinnedMesh, &ViewVisibility)>,
    camera: Query<(&Camera, &GlobalTransform, &Projection, &crate::DepthOfField), MainView>,
) {
    let Some(mut rec) = track else {
        return;
    };
    let s = &sim.0;
    rec.shop = None;
    if s.active_region != WorldRegionId::QingheTown
        || (s.player.x_mm - jianghu_world::qinghe::X).abs() > 30_000
        || (s.player.z_mm - jianghu_world::qinghe::Z).abs() > 5_500
    {
        return;
    }
    let study = director.is_some_and(|d| d.kind.tick_by_tick());
    let mut frame =
        CounterFrame {
            arms: study.then(ArmStudy::default),
            presented: match (study, scene, state) {
                (true, Some(cache), Some(solver)) => Some(
                    crate::zeroclip_runtime::Presented::observe(&cache.scene, &solver, &globals),
                ),
                _ => None,
            },
            optics: camera.single().ok().and_then(|(_, tf, projection, dof)| {
                let Projection::Perspective(lens) = projection else {
                    return None;
                };
                Some(Optics {
                    origin_m: tf.translation().to_array(),
                    forward: tf.forward().to_array(),
                    fov_rad: lens.fov,
                    sensor_m: dof.sensor_height,
                    aperture: dof.aperture_f_stops,
                    focus_m: dof.focal_distance,
                    max_blur_px: dof.max_circle_of_confusion_diameter,
                })
            }),
            walker_mm: [s.player.x_mm, s.player.z_mm],
            company_mm: s
                .companion_squad
                .members
                .iter()
                .filter(|m| m.recruited)
                .map(|m| (m.id as u8, m.x_mm, m.z_mm))
                .collect(),
            residents_mm: (0..s.agents.tier0_count)
                .filter(|&i| s.agents.ai_state[i] != jianghu_sim::AI_DEAD)
                .filter_map(|i| {
                    let (x, z) = (s.agents.rel_x_mm[i], s.agents.rel_z_mm[i]);
                    jianghu_world::qinghe::on_market(x, z).then_some((i, x, z))
                })
                .collect(),
            state: format!("{:?}", s.counter.phase),
            ticks: s.counter.elapsed,
            server: s.counter_server(),
            customer: None,
            merchant: None,
            plate: None,
            pastry: None,
            pastry_visible: None,
            pastry_ndc: None,
            pastry_orientation: None,
            bitten: false,
            crumbs: 0,
            reserve_mask: 0,
            stock: s.gastronomy.dish_stock[usize::from(PASTRY)],
            stock_at_pickup: s.counter.stock_at_pickup,
            plated: s.pastry_plated(),
            copper: s.hero_build.copper_wen,
            guild: s.gastronomy.guild_kitchen_copper,
            tax: s.life_sim.yamen_tax_treasury_wen,
            seals: s.hero_build.pantry.lotus_receipts,
            hunger: s.open_road.survival.hunger_bps,
            thirst: s.open_road.survival.thirst_bps,
            prompt: s.counter_prompt().map(|p| p.1),
        };
    let project = |a: Vec3| {
        let (cam, tf, ..) = camera.single().ok()?;
        cam.world_to_ndc(tf, a)
            .filter(|v| v.is_finite())
            .map(|v| v.to_array())
    };
    for (kind, tf, visible) in &parts {
        match kind {
            Serving::Plate => frame.plate = Some(tf.translation().to_array()),
            Serving::Crumb(_) => frame.crumbs += u8::from(visible.get()),
            Serving::Reserve(i) => frame.reserve_mask |= u16::from(visible.get()) << *i,
            Serving::Pastry | Serving::Bitten => {
                if !visible.get() && frame.pastry.is_some() {
                    continue;
                }
                frame.bitten = matches!(kind, Serving::Bitten) && visible.get();
                frame.pastry = Some(tf.translation().to_array());
                frame.pastry_orientation = Some(tf.rotation().to_array());
                frame.pastry_visible = Some(visible.get());
                frame.pastry_ndc = project(tf.translation());
            }
        }
    }
    if let Some(study) = &mut frame.arms {
        study.residents_m = market_roots(
            residents.iter().map(|(n, t)| (n.idx, t.translation())),
            &frame.residents_mm,
        );
        study.company_m = market_roots(
            walkers.iter().filter_map(|(entity, _, member)| {
                let id = u8::try_from(member?.idx).ok()?;
                Some((id, globals.get(entity).ok()?.translation()))
            }),
            &frame.company_mm,
        );
        study
            .unrigged
            .extend(frame.residents_mm.iter().map(|r| r.0));
        for (root, resident, companion) in &walkers {
            let slot = resident.map(|r| r.sim_idx);
            let member = companion.map(|r| r.idx);
            if slot.is_some_and(|i| !frame.residents_mm.iter().any(|r| r.0 == i))
                || member.is_some_and(|i| !frame.company_mm.iter().any(|r| usize::from(r.0) == i))
            {
                continue;
            }
            if let Some(n) = slot {
                study.unrigged.retain(|&i| i != n);
            }
            let Some(skin) = children.iter_descendants(root).find_map(|e| {
                skins
                    .get(e)
                    .ok()
                    .map(|(s, _)| s)
                    .filter(|s| s.joints.len() == 27)
            }) else {
                study.missing += 2;
                continue;
            };
            for (i, expected) in [(13, "L_Forearm"), (23, "R_Forearm")] {
                let joint = |k: usize| globals.get(skin.joints[k]).ok();
                if bones
                    .get(skin.joints[i])
                    .is_ok_and(|n| n.as_str() == expected)
                    && let (Some(a), Some(b), Some(c)) = (joint(i), joint(i + 1), joint(i + 2))
                {
                    // Follow the actual curl, not an extrapolation of the forearm.
                    let before = study.near.len();
                    study.check(
                        &s.scene,
                        (slot, member),
                        i == 23,
                        [
                            a.translation(),
                            b.translation(),
                            c.translation(),
                            c.transform_point(Vec3::Y * 0.073),
                        ],
                    );
                    if study.near.len() > before {
                        let pose = skin.joints[i - 2..=i + 3]
                            .iter()
                            .map(|&id| globals.get(id).ok().map(|g| g.affine().to_cols_array()))
                            .collect();
                        study.poses.push(NearArm {
                            resident: slot,
                            companion: member,
                            archetype: resident
                                .map(|r| usize::from(r.archetype))
                                .or_else(|| companion.map(|r| r.archetype)),
                            right: i == 23,
                            pose,
                        });
                    }
                } else {
                    study.missing += 1;
                }
            }
        }
    }
    for (ent, performer, npc, tf) in &rig {
        let joints = performer.sample(&globals);
        let eye_ndc = joints
            .as_ref()
            .and_then(|j| project(Vec3::from_array(j.eyes)));
        let mut actor = Participant {
            joints,
            slot: npc.map(|a| a.sim_idx),
            clip: npc.map(|a| a.active_clip),
            root: tf.translation().to_array(),
            body_facs: None,
            grip: None,
            boatman_profile: None,
            draws_in_any_view: 0,
            skin_joints: None,
            garment_pose: None,
            drape: super::Drape::default(),
            lock_bend: None,
            vent: super::Vent::default(),
            eye_ndc,
        };
        for e in children.iter_descendants(ent) {
            if let Ok((name, morph)) = names.get(e) {
                actor.drape.read(name.as_str(), morph);
                actor.vent.read(name.as_str(), morph);
                if name.as_str() == crate::actors::sleeves::flow::NODE {
                    actor.lock_bend = morph.weights().try_into().ok();
                }
                if name.as_str().contains("Body") {
                    actor.body_facs = morph.weights().get(..10).and_then(|w| w.try_into().ok());
                    actor.grip = morph.weights().get(10).copied();
                    if name.as_str() == crate::actors::presence::SELLER_BODY
                        && morph.weights().len() == 12
                    {
                        actor.boatman_profile = morph.weights().get(11).copied();
                    }
                }
            }
            if let Ok((skin, vis)) = skins.get(e) {
                // MorphWeights live on the node, SkinnedMesh on its child
                // primitives. All fitted surfaces share the glTF palette.
                if actor.garment_pose.is_none()
                    && skin.joints.len() == 27
                    && (study
                        || !matches!(s.counter.phase, jianghu_sim::sim::confection::Sale::Ready))
                {
                    actor.garment_pose = skin
                        .joints
                        .iter()
                        .map(|&id| globals.get(id).ok().map(|g| g.affine().to_cols_array()))
                        .collect();
                }
                actor.skin_joints = Some(skin.joints.len());
                actor.draws_in_any_view += u16::from(vis.get());
            }
        }
        if performer.seller {
            frame.merchant = Some(actor);
        } else {
            frame.customer = Some(actor);
        }
    }
    rec.shop = Some(frame);
}

// The simulation can report a clear path while the displayed actor has
// moved. Keep the observed roots even for a low-detail body. Do not fill
// absent slots from the simulation or silently merge duplicate entities.
fn market_roots<T: Copy + Ord>(
    present: impl Iterator<Item = (T, Vec3)>,
    owners: &[(T, i32, i32)],
) -> Vec<(T, [f32; 3])> {
    let mut roots = Vec::with_capacity(owners.len());
    for (id, point) in present {
        if owners.iter().any(|a| a.0 == id) {
            roots.push((id, point.to_array()));
        }
    }
    roots.sort_by_key(|p| p.0);
    roots
}

#[test]
fn qinghe_tracks_the_presented_roots_even_when_the_roster_disagrees() {
    let mut world = World::new();
    for (id, x) in [(8, 0.004), (1, 1.333), (15, 2.50), (8, 0.002)] {
        world.spawn((
            crate::actors::NpcRoot {
                idx: id,
                is_wildling: false,
                base_scale: 1.0,
            },
            Transform::default(),
            GlobalTransform::from_translation(Vec3::new(x, 0.021, 3.03)),
        ));
    }
    let samples = market_roots(
        world
            .query::<(&crate::actors::NpcRoot, &GlobalTransform)>()
            .iter(&world)
            .map(|(n, t)| (n.idx, t.translation())),
        &[(1, 1_335, 3_030), (2, 4_152, 5_234), (8, 0, 3_030)],
    );
    assert_eq!(samples.len(), 3);
    assert_eq!(samples[0], (1, [1.333, 0.021, 3.03]));
    assert_eq!((samples[1].0, samples[2].0), (8, 8));
    assert_ne!(samples[1].1, samples[2].1);
}
