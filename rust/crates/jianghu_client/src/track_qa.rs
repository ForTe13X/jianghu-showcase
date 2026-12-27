//! M26: Lifetime Track Recorder & Runtime Spatial/Physics Anomaly Detector.
//!
//! Streams one structured JSONL telemetry record per rendered frame (`track_log.jsonl`) plus
//! quantitative geomorphology & ecology metrics (`ecology_metrics.json`) so `tools/frame_review_qa.py`
//! can cross-check visual pixels against exact 3D coordinates, footing contact, biome coverage,
//! camera safety, and simulation determinism hashes across an entire lifetime journey.

use crate::{SimRes, actors::Hm08AnimLibrary, wave1_render::Wave1RegionalCitizenVis};
use crate::{
    actors::{HeroRigController, footing::LakeFeet},
    companion_render::CompanionActorVis,
};
use bevy::prelude::*;
use jianghu_sim::SimWorld;
use jianghu_world::{GeoBiome, GeoEcologyMetrics};
use serde::Serialize;
mod shop;
pub(crate) use shop::sample_counter;
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{BufWriter, Write},
    path::PathBuf,
};

#[derive(Serialize)]
struct EcologyMetricsExport {
    region_zh: &'static str,
    metrics: GeoEcologyMetrics,
    biome_names: [(&'static str, &'static str, f32); GeoBiome::COUNT],
}

type SoleSamples = [[[f32; 3]; 2]; 2];
type SoleCoverage = [crate::actors::footing::sole::FootprintSample; 2];
/// The counter rigs append a hand pose after the ten face targets.
/// Reject an unknown layout instead of silently reporting a wrong face.
fn crossing_face(weights: &[f32]) -> Option<[f32; 10]> {
    match weights.len() {
        10 | 11 => weights[..10].try_into().ok(),
        _ => None,
    }
}

#[cfg(test)]
#[test]
fn linan_trace_keeps_ten_face_channels_with_or_without_a_grip() {
    let mut values = [0.25; 12];
    values[10] = 0.9;
    assert_eq!(crossing_face(&values[..10]), Some([0.25; 10]));
    assert_eq!(crossing_face(&values[..11]), Some([0.25; 10]));
    assert_eq!(crossing_face(&values[..9]), None);
    assert_eq!(crossing_face(&values), None);
}

// A four-weight observation from each actual mesh node. Do not infer
// cloth behaviour from the knee when validating a rig.
#[derive(Default, Serialize)]
#[serde(transparent)]
struct Drape([Option<[f32; 4]>; 3]);

impl Drape {
    fn empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }

    fn read(&mut self, name: &str, weights: &MorphWeights) {
        if let Some(slot) = crate::actors::sleeves::pleats::panel(name) {
            self.0[slot] = weights.weights().try_into().ok();
        }
    }
}

// Read both layers independently. Inferring the fold from the first
// surface can conceal a missing or differently bound second layer.
#[derive(Default, Serialize)]
#[serde(transparent)]
struct Vent([Option<[f32; 2]>; 2]);

impl Vent {
    fn empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }

    fn full(&self) -> bool {
        self.0.iter().all(Option::is_some)
    }

    fn read(&mut self, name: &str, weights: &MorphWeights) {
        if let Some(slot) = crate::actors::sleeves::pleats::travel_layer(name) {
            self.0[slot] = weights.weights().try_into().ok();
        }
    }
}

#[derive(Serialize)]
struct CrossingPose {
    archetype: usize,
    meshes: usize,
    visible_in_any_view: usize,
    skin_joints: usize,
    mipmapped_normals: usize,
    normal_slots: usize,
    head_dir: Option<[f32; 3]>,
    eye_dir: Option<[f32; 3]>,
    face: Option<[f32; 10]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    boatman_profile: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    grip: Option<f32>,
    garment_pose: Option<Vec<[f32; 12]>>,
    #[serde(skip_serializing_if = "Drape::empty")]
    drape: Drape,
    transported_skin: bool,
    raw_gap_m: Option<f32>,
    sole_m: Option<SoleSamples>,
    planted: [Option<usize>; 2],
    surface: Option<SoleCoverage>,
}

fn sample_shoes(f: &LakeFeet, globals: &Query<&GlobalTransform>) -> Option<SoleSamples> {
    let points = f.endpoints(globals)?;
    let mut soles = [[[0.; 3]; 2]; 2];
    for (side, pair) in points.into_iter().enumerate() {
        for (j, p) in pair.into_iter().enumerate() {
            soles[side][j] = [
                p.x - crate::actors::m(jianghu_world::linan::X),
                f.clearance(p)?,
                p.z - crate::actors::m(jianghu_world::linan::Z),
            ];
        }
    }
    Some(soles)
}

#[derive(Serialize)]
struct ArtSample {
    target: &'static str,
    guoman_blend: f32,
}

impl From<&crate::guoman_style::ActiveArtStyle> for ArtSample {
    fn from(active: &crate::guoman_style::ActiveArtStyle) -> Self {
        Self {
            target: active.style.as_id(),
            guoman_blend: active.guoman_blend,
        }
    }
}

#[test]
fn art_trace_distinguishes_target_from_current_blend() {
    use jianghu_core::user_options::ArtStyleOption;
    let mut active = crate::guoman_style::ActiveArtStyle::new(ArtStyleOption::SongPhotoreal);
    let before = ArtSample::from(&active);
    assert_eq!(before.target, "song_photoreal");
    assert_eq!(before.guoman_blend, 0.0);
    active.set_style(ArtStyleOption::GuomanHuijuan, false);
    active.guoman_blend = 0.375;
    let during = ArtSample::from(&active);
    assert_eq!(during.target, "guoman_huijuan");
    assert_eq!(during.guoman_blend, 0.375);
}

// Counts describe the procedural probes. Track actual bone and root positions
// separately so a zero probe residual can never stand in for mesh clearance.
#[derive(Serialize)]
struct CrowdSample {
    step: u64,
    actors: u32,
    off_region_roots: u32,
    probes: u32,
    adjusted_roots: u32,
    rejected_roots: u32,
    #[serde(skip_serializing_if = "crate::zeroclip_runtime::Contacts::empty")]
    contacts: crate::zeroclip_runtime::Contacts,
    max_applied_mm: f32,
    probe_residual_mm: f32,
}

#[derive(Serialize)]
struct RegionalAnimation {
    id: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pose: Option<CrossingPose>,
    x_mm: i32,
    z_mm: i32,
    root_x_m: f32,
    root_y_m: f32,
    root_z_m: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    floor_mm: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    crossing: Option<bool>,
    venue_idx: u8,
    walk: Option<bool>,
    seek_s: Option<f32>,
    weight: Option<f32>,
}

#[derive(Serialize)]
struct CompanionSample {
    id: usize,
    x_mm: i32,
    z_mm: i32,
    root_x_m: f32,
    root_y_m: f32,
    root_z_m: f32,
    floor_mm: Option<i32>,
    clip: Option<usize>,
    seek_s: Option<f32>,
    weight: Option<f32>,
    // Measure actual boot separation independently of clip selection.
    boot_span_m: Option<f32>,
    requested_lift_m: Option<[Option<f32>; 2]>,
    weight_shift_xz_m: Option<[f32; 2]>,
    sole_m: Option<SoleSamples>,
    planted: [Option<usize>; 2],
    surface: Option<SoleCoverage>,
}

#[derive(Serialize)]
struct LakeSample {
    x_mm: i32,
    z_mm: i32,
    hero_clip: Option<usize>,
    hero_seek_s: Option<f32>,
    raw_gap_m: Option<f32>,
    requested_lift_m: Option<[Option<f32>; 2]>,
    weight_shift_xz_m: Option<[f32; 2]>,
    // Heel and toe in local lake x,z, with signed support clearance as y.
    sole_m: Option<SoleSamples>,
    deck_sole_m: Option<SoleSamples>,
    surface: Option<SoleCoverage>,
    deck_surface: Option<SoleCoverage>,
    // One palette per subject, only during a lake recording. Read the
    // propagated skin, independent of the foot or gaze solver's intent.
    traveller: Option<Vec<[f32; 12]>>,
    face: Option<[f32; 10]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lock_bend: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "Vent::empty")]
    vent: Vent,
    #[serde(skip_serializing_if = "Option::is_none")]
    grip: Option<f32>,
    arch_cut: u8,
    planted: [Option<usize>; 2],
    companions: Vec<CompanionSample>,
}

type CrossingViews<'w, 's> = (
    Query<'w, 's, &'static GlobalTransform>,
    Query<
        'w,
        's,
        (
            &'static crate::m76_atmosphere_wildlife::M82LanternBoatVis,
            &'static GlobalTransform,
        ),
    >,
    Query<'w, 's, &'static crate::wave1_render::west_lake::skiff::BoardingArch>,
    Query<'w, 's, (), With<crate::actors::PlayerSkinnedRig>>,
);

// Read the bound graph and main playing node after Bevy advances the pose.
// Missing descendants are explicitly unknown. This does not prove visibility,
// deformation or contact. Use the actor ID to compare against the actual shot.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sample_regional_animation(
    sim: Res<SimRes>,
    time: Res<Time>,
    (library, projection, style): (
        Option<Res<Hm08AnimLibrary>>,
        Option<Res<crate::zeroclip_runtime::ZeroClipRuntimeTelemetry>>,
        Option<Res<crate::guoman_style::ActiveArtStyle>>,
    ),
    mut recorder: Option<ResMut<LifetimeTrackRecorder>>,
    roots: Query<(Entity, &Wave1RegionalCitizenVis, &Transform)>,
    children: Query<&Children>,
    party: Query<(&CompanionActorVis, &Transform)>,
    hero: Res<HeroRigController>,
    feet: Query<(Entity, &LakeFeet)>,
    (globals, boats, gates, hero_roots): CrossingViews,
    skins: Query<(
        &bevy::mesh::skinning::SkinnedMesh,
        &ViewVisibility,
        Option<&MeshMaterial3d<StandardMaterial>>,
        Option<&crate::actors::skin::Source>,
    )>,
    materials: Res<Assets<StandardMaterial>>,
    images: Res<Assets<Image>>,
    names: Query<(&Name, Option<&MorphWeights>)>,
    players: Query<(
        &AnimationGraphHandle,
        &AnimationPlayer,
        &AnimationTransitions,
    )>,
) {
    let Some(track) = recorder.as_mut() else {
        return;
    };
    if time.delta().is_zero() || track.finalized {
        return;
    }
    track.animation_dt_s = Some(time.delta_secs());
    track.crowd = projection
        .as_deref()
        .filter(|p| p.frames_solved > 0)
        .map(|p| CrowdSample {
            step: p.frames_solved,
            actors: p.total_crowd_actors,
            off_region_roots: p.off_region_roots,
            probes: p.vertices_tested,
            adjusted_roots: p.adjusted_roots,
            rejected_roots: p.rejected_roots,
            contacts: p.contacts,
            max_applied_mm: p.max_applied_mm,
            probe_residual_mm: p.max_residual_penetration_mm,
        });
    track.art_style = style.as_deref().map(ArtSample::from);
    track.regional_animation.clear();
    for (entity, vis, transform) in &roots {
        let Some(citizen) = sim.0.life_sim.regional_citizens.get(vis.citizen_idx) else {
            continue;
        };
        if citizen.region != sim.0.active_region {
            continue;
        }
        let mut controller = None;
        let sample = children.iter_descendants(entity).find_map(|child| {
            let lib = library.as_ref()?;
            let (graph, player, transitions) = players.get(child).ok()?;
            if graph.0 != *lib.graphs.get(vis.archetype)? {
                return None;
            }
            let node = transitions.get_main_animation()?;
            let clips = lib.nodes.get(vis.archetype)?;
            if node != clips[0] && node != clips[1] {
                return None;
            }
            let active = player.animation(node)?;
            controller = Some(child);
            Some((node == clips[1], active))
        });
        let support = jianghu_world::linan::support(citizen.x_mm, citizen.z_mm);
        let pose = if citizen.id == 27 {
            let mut pose = CrossingPose {
                archetype: vis.archetype,
                meshes: 0,
                visible_in_any_view: 0,
                skin_joints: 0,
                mipmapped_normals: 0,
                normal_slots: 0,
                head_dir: None,
                eye_dir: None,
                face: None,
                boatman_profile: None,
                grip: None,
                garment_pose: None,
                drape: Drape::default(),
                transported_skin: false,
                raw_gap_m: None,
                sole_m: None,
                surface: None,
                planted: [None; 2],
            };
            for desc in children.iter_descendants(entity) {
                if let Ok((skin, visibility, material, original)) = skins.get(desc) {
                    pose.transported_skin |= original.is_some_and(|s| s.is_skin());
                    if pose.garment_pose.is_none() && skin.joints.len() == 27 {
                        pose.garment_pose = skin
                            .joints
                            .iter()
                            .map(|&id| globals.get(id).ok().map(|g| g.affine().to_cols_array()))
                            .collect();
                    }
                    pose.meshes += 1;
                    pose.visible_in_any_view += usize::from(visibility.get());
                    pose.skin_joints = pose.skin_joints.max(skin.joints.len());
                    if let Some(map) = material
                        .map(|m| m.id())
                        .or_else(|| original.map(|s| s.id()))
                        .and_then(|id| materials.get(id))
                        .and_then(|m| m.normal_map_texture.as_ref())
                    {
                        pose.normal_slots += 1;
                        pose.mipmapped_normals += usize::from(
                            images
                                .get(map.id())
                                .is_some_and(|img| img.texture_descriptor.mip_level_count > 1),
                        );
                    }
                }
                if let Ok((name, weights)) = names.get(desc) {
                    if let Some(w) = weights {
                        pose.drape.read(name.as_str(), w);
                    }
                    let direction = |axis: Vec3| {
                        globals.get(desc).ok().map(|tf| {
                            (transform.rotation.inverse() * (tf.rotation() * axis)).to_array()
                        })
                    };
                    match name.as_str() {
                        "Head" => pose.head_dir = direction(Vec3::Z),
                        "Eye.L" => pose.eye_dir = direction(Vec3::Y),
                        crate::actors::presence::SELLER_BODY => {
                            if let Some(w) = weights
                                && crate::actors::presence::known_face(
                                    w.weights().len(),
                                    Some(name.as_str()),
                                )
                            {
                                pose.face = w.weights()[..10].try_into().ok();
                                pose.boatman_profile = w.weights().get(11).copied();
                                pose.grip = w.weights().get(10).copied();
                            }
                        }
                        _ => {}
                    }
                }
            }
            if let Some((_, f)) = controller.and_then(|e| feet.get(e).ok())
                && f.root() == entity
                && !f.is_hero()
            {
                pose.raw_gap_m = f.before;
                pose.sole_m = sample_shoes(f, &globals);
                pose.surface = f.surfaces(&globals, |p| f.clearance(p));
                pose.planted = f.planted();
            }
            Some(pose)
        } else {
            None
        };
        track.regional_animation.push(RegionalAnimation {
            pose,
            floor_mm: support.map(|s| s.y_mm),
            crossing: support.map(|s| s.surface == jianghu_world::linan::Surface::Crossing),
            venue_idx: citizen.venue_idx,
            id: citizen.id,
            x_mm: citizen.x_mm,
            z_mm: citizen.z_mm,
            root_x_m: transform.translation.x,
            root_y_m: transform.translation.y,
            root_z_m: transform.translation.z,
            walk: sample.map(|(walking, _)| walking),
            seek_s: sample.map(|(_, clip)| clip.seek_time()),
            weight: sample.map(|(_, clip)| clip.weight()),
        });
    }
    track.regional_animation.sort_unstable_by_key(|s| s.id);
    track.lake = None;
    if sim.0.active_region == jianghu_world::WorldRegionId::LinanWestLake {
        let mut companions = Vec::with_capacity(3);
        for (vis, tf) in &party {
            let Some(member) = sim
                .0
                .companion_squad
                .members
                .get(vis.idx)
                .filter(|m| m.recruited)
            else {
                continue;
            };
            let sample = vis.player.and_then(|e| {
                let lib = library.as_ref()?;
                let (graph, player, tr) = players.get(e).ok()?;
                if graph.0 != lib.graphs[vis.archetype] {
                    return None;
                }
                let node = tr.get_main_animation()?;
                let clip = if lib.runs[vis.archetype] == Some(node) {
                    2
                } else {
                    lib.nodes[vis.archetype]
                        .iter()
                        .take(2)
                        .position(|&n| n == node)?
                };
                let a = player.animation(node)?;
                Some((clip, a.seek_time(), a.weight()))
            });
            let (x_mm, z_mm) = (member.x_mm, member.z_mm);
            let stance = sample
                .and(vis.player)
                .and_then(|e| feet.get(e).ok())
                .map(|(_, f)| f);
            companions.push(CompanionSample {
                id: vis.idx,
                x_mm,
                z_mm,
                root_x_m: tf.translation.x,
                root_y_m: tf.translation.y,
                root_z_m: tf.translation.z,
                floor_mm: jianghu_world::linan::support(x_mm, z_mm).map(|s| s.y_mm),
                clip: sample.map(|s| s.0),
                seek_s: sample.map(|s| s.1),
                weight: sample.map(|s| s.2),
                surface: stance.and_then(|f| f.surfaces(&globals, |p| f.clearance(p))),
                requested_lift_m: stance.map(LakeFeet::requested_lift),
                weight_shift_xz_m: stance.filter(|f| f.before.is_some()).map(LakeFeet::shift),
                sole_m: stance.and_then(|f| sample_shoes(f, &globals)),
                planted: stance.map_or([None; 2], LakeFeet::planted),
                boot_span_m: stance
                    .and_then(|f| f.endpoints(&globals))
                    .map(|p| (p[0][0].midpoint(p[0][1])).distance(p[1][0].midpoint(p[1][1]))),
            });
        }
        companions.sort_unstable_by_key(|s| s.id);
        // Model slots are local to a library. Only the actual hero's
        // player and graph can authorize measurements of this passenger.
        let player = feet.iter().find_map(|(e, f)| {
            if !f.is_hero() || !hero_roots.contains(f.root()) {
                return None;
            }
            let (graph, player, tr) = players.get(e).ok()?;
            if graph.0 != hero.graph {
                return None;
            }
            let node = tr.get_main_animation()?;
            Some((
                f,
                hero.nodes.iter().position(|&n| n == node)?,
                player.animation(node)?.seek_time(),
            ))
        });
        let rig = player.map(|(f, _, _)| f);
        let raw_gap_m = rig.and_then(|f| f.before);
        let sole_m = rig.and_then(|f| sample_shoes(f, &globals));
        let surface = rig.and_then(|f| f.surfaces(&globals, |p| f.clearance(p)));
        // Recompute in deck space using the propagated boat instead of
        // the floor used by IK. Limit both probes to the walkable bay.
        let deck = rig.and_then(|f| {
            use jianghu_world::linan as lake;
            let pier = sim.0.festivals.west_pier;
            if !pier.engaged() || pier.walking() {
                return None;
            }
            let (_, tf) = boats.iter().find(|(b, _)| b.sim_idx == 0)?;
            let local = tf.affine().inverse();
            let floor = Vec3::Y * crate::actors::m(lake::SKIFF_FLOOR);
            let in_bay = |p: Vec3| {
                let v = local.transform_point3(p) - floor;
                (v.x.abs() <= crate::actors::m(lake::DECK_FLAT_HALF)
                    && v.z.abs() <= crate::actors::m(lake::OPENING_HALF))
                .then_some(v)
            };
            let mut points = f.endpoints(&globals)?;
            for p in points.iter_mut().flatten() {
                *p = in_bay(*p)?;
            }
            let surface = f.surfaces(&globals, |p| in_bay(p).map(|q| q.y));
            Some((points.map(|pair| pair.map(|p| p.to_array())), surface))
        });
        let mut traveller = None;
        let mut face = None;
        let mut lock_bend = None;
        let mut vent = Vent::default();
        let mut grip = None;
        if let Some(rig) = rig {
            for child in children.iter_descendants(rig.root()) {
                if traveller.is_none()
                    && let Ok((skin, _, _, _)) = skins.get(child)
                    && skin.joints.len() == 27
                {
                    traveller = skin
                        .joints
                        .iter()
                        .map(|&id| globals.get(id).ok().map(|g| g.affine().to_cols_array()))
                        .collect();
                }
                if let Ok((name, Some(weights))) = names.get(child) {
                    vent.read(name.as_str(), weights);
                    match name.as_str() {
                        "song_hero_xingzhe_27j_BodyMesh" => {
                            face = crossing_face(weights.weights());
                            grip = weights.weights().get(10).copied();
                        }
                        crate::actors::sleeves::flow::NODE => {
                            lock_bend = weights.weights().try_into().ok()
                        }
                        _ => (),
                    }
                }
                if traveller.is_some() && face.is_some() && lock_bend.is_some() && vent.full() {
                    break;
                }
            }
        }
        track.lake = Some(LakeSample {
            traveller,
            face,
            lock_bend,
            vent,
            grip,
            x_mm: sim.0.player.x_mm,
            z_mm: sim.0.player.z_mm,
            hero_clip: player.map(|a| a.1),
            hero_seek_s: player.map(|a| a.2),
            raw_gap_m,
            requested_lift_m: rig.map(LakeFeet::requested_lift),
            weight_shift_xz_m: rig.filter(|f| f.before.is_some()).map(LakeFeet::shift),
            sole_m,
            surface,
            deck_surface: deck.and_then(|a| a.1),
            deck_sole_m: deck.map(|a| a.0),
            arch_cut: gates.iter().map(|g| g.cut).max().unwrap_or(0),
            planted: rig.map_or([None; 2], |f| f.planted()),
            companions,
        });
    }
}

#[derive(Serialize)]
struct TrackFrameRecord<'a> {
    frame: u32,
    tick: u64,
    day: u16,
    shichen: &'a str,
    time_of_day: f32,
    region: &'a str,
    biome_code: &'a str,
    biome_zh: &'a str,
    room_zh: &'a str,
    is_indoors: bool,
    on_rooftop: bool,
    x_m: f32,
    y_m: f32,
    z_m: f32,
    terrain_y_m: f32,
    foot_gap_m: f32,
    slope_deg: f32,
    speed_m_s: f32,
    cam_x: f32,
    cam_y: f32,
    cam_z: f32,
    cam_zoom: f32,
    cam_orbit_rad: f32,
    fps: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    frame_time_us: Option<u64>,
    active_vfx: usize,
    active_projectiles: usize,
    boss_awake: bool,
    world_map_open: bool,
    state_hash_hex: String,
    keyframe: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hero_box: Option<[f32; 4]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    animation_dt_s: Option<f32>,
    #[serde(skip_serializing_if = "slice_empty")]
    regional_animation: &'a [RegionalAnimation],
    #[serde(skip_serializing_if = "Option::is_none")]
    crowd: Option<&'a CrowdSample>,
    #[serde(skip_serializing_if = "Option::is_none")]
    art_style: Option<&'a ArtSample>,
    hp: i32,
    max_hp: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    lake: Option<&'a LakeSample>,
    #[serde(skip_serializing_if = "Option::is_none")]
    shop: Option<&'a shop::CounterFrame>,
    anomalies: Vec<String>,
}

fn slice_empty<T>(values: &[T]) -> bool {
    values.is_empty()
}

#[derive(Resource)]
pub struct LifetimeTrackRecorder {
    writer: Option<BufWriter<File>>,
    pub log_path: PathBuf,
    pub ecology_path: PathBuf,
    pub frames_logged: u32,
    pub frame_time_us: Option<u64>,
    pub hero_box: Option<[f32; 4]>,
    pub anomaly_frames: u32,
    pub teleport_jumps: u32,
    pub regions_visited: BTreeSet<&'static str>,
    pub biomes_visited: BTreeSet<&'static str>,
    pub min_elev_m: f32,
    pub max_elev_m: f32,
    prev_pos_mm: (i32, i32),
    stuck_streak: u32,
    finalized: bool,
    animation_dt_s: Option<f32>,
    regional_animation: Vec<RegionalAnimation>,
    crowd: Option<CrowdSample>,
    art_style: Option<ArtSample>,
    lake: Option<LakeSample>,
    shop: Option<shop::CounterFrame>,
}

impl LifetimeTrackRecorder {
    pub fn open(log_path: PathBuf, metrics: &GeoEcologyMetrics) -> Result<Self, String> {
        if let Some(parent) = log_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let ecology_path = log_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join("ecology_metrics.json");

        let all_biomes = [
            GeoBiome::RiverChannel,
            GeoBiome::RiparianBank,
            GeoBiome::TemperateBroadleaf,
            GeoBiome::MontaneConifer,
            GeoBiome::AlpineScree,
            GeoBiome::AlpineSnowPeak,
            GeoBiome::DesertDune,
            GeoBiome::SandstoneYardang,
            GeoBiome::DesertOasis,
        ];
        let mut biome_names = [("", "", 0.0f32); GeoBiome::COUNT];
        for (i, b) in all_biomes.iter().enumerate() {
            biome_names[i] = (b.code(), b.name_zh(), metrics.biome_pct[i]);
        }
        let eco_export = EcologyMetricsExport {
            region_zh: "祁连大漠 · 沧浪雪峰",
            metrics: metrics.clone(),
            biome_names,
        };
        let json = serde_json::to_string_pretty(&eco_export).map_err(|e| e.to_string())?;
        fs::write(&ecology_path, json).map_err(|e| format!("{}: {e}", ecology_path.display()))?;

        let file =
            File::create(&log_path).map_err(|e| format!("create {}: {e}", log_path.display()))?;
        Ok(Self {
            writer: Some(BufWriter::new(file)),
            log_path,
            ecology_path,
            frames_logged: 0,
            frame_time_us: None,
            hero_box: None,
            anomaly_frames: 0,
            teleport_jumps: 0,
            regions_visited: BTreeSet::new(),
            biomes_visited: BTreeSet::new(),
            min_elev_m: f32::MAX,
            max_elev_m: f32::MIN,
            prev_pos_mm: (0, 0),
            stuck_streak: 0,
            finalized: false,
            animation_dt_s: None,
            regional_animation: Vec::new(),
            crowd: None,
            art_style: None,
            lake: None,
            shop: None,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_frame(
        &mut self,
        frame: u32,
        sim: &SimWorld,
        time_of_day: f32,
        cam_pos: Vec3,
        cam_zoom: f32,
        cam_orbit_rad: f32,
        fps: f32,
        move_requested: bool,
        world_map_open: bool,
        keyframe: Option<&str>,
    ) -> Result<(), String> {
        if frame != self.frames_logged {
            return Err(format!(
                "expected track frame {}, got {frame}",
                self.frames_logged
            ));
        }
        let writer = self.writer.as_mut().ok_or("track already closed")?;
        let px_m = sim.player.x_mm as f32 * 0.001;
        let py_m = sim.player.elevation_mm as f32 * 0.001;
        let pz_m = sim.player.z_mm as f32 * 0.001;
        let in_tomb = crate::tomb_render::is_subterranean_active(sim);
        let terrain_mm = resolve_expected_floor_mm(sim);
        let terrain_y_m = terrain_mm as f32 * 0.001;
        let foot_gap_m = py_m - terrain_y_m;
        let (slope_deg, biome_code, biome_zh) = if in_tomb {
            (0.0, "subterranean_tomb", "幽冥地宫")
        } else {
            sim.scene
                .geo_field
                .sample_ecology(sim.player.x_mm, sim.player.z_mm)
                .map_or((0.0, "settlement", sim.player.room_name_zh), |(s, b)| {
                    (s, b.code(), b.name_zh())
                })
        };
        let speed_m_s =
            (sim.player.vel_x_mm as f32 * 0.001).hypot(sim.player.vel_z_mm as f32 * 0.001);

        let cur_pos_mm = (sim.player.x_mm, sim.player.z_mm);
        if frame > 0 && !is_continuous_step_valid(self.prev_pos_mm, cur_pos_mm, 12_000) {
            self.teleport_jumps = self.teleport_jumps.saturating_add(1);
        }
        let moved_mm =
            (cur_pos_mm.0 - self.prev_pos_mm.0).abs() + (cur_pos_mm.1 - self.prev_pos_mm.1).abs();
        if move_requested && moved_mm < 45 {
            self.stuck_streak = self.stuck_streak.saturating_add(1);
        } else {
            self.stuck_streak = 0;
        }
        self.prev_pos_mm = cur_pos_mm;

        let mut anomalies = Vec::new();
        if !px_m.is_finite() || !py_m.is_finite() || !pz_m.is_finite() || !cam_pos.is_finite() {
            anomalies.push("NON_FINITE_POS".to_owned());
        }
        if is_out_of_bounds(sim, px_m, pz_m) {
            anomalies.push("OUT_OF_BOUNDS".to_owned());
        }
        if !sim.player.is_indoors
            && !sim.player.on_rooftop
            && sim.player.vel_y_mm == 0
            && sim.player.floor_level == 0
        {
            if foot_gap_m > 0.55 {
                anomalies.push(format!("FLOATING_FEET({foot_gap_m:+.2}m)"));
            } else if foot_gap_m < -0.45 {
                anomalies.push(format!("TERRAIN_SINK({foot_gap_m:+.2}m)"));
            }
        }
        let cam_terr_m = if in_tomb {
            terrain_y_m
        } else {
            let cam_ceil_mm = ((cam_pos.y * 1000.0) as i32 + 5_000).max(50_000);
            sim.scene
                .terrain_height_at(
                    (cam_pos.x * 1000.0) as i32,
                    (cam_pos.z * 1000.0) as i32,
                    cam_ceil_mm,
                )
                .0 as f32
                * 0.001
        };
        if cam_pos.y < cam_terr_m + 1.0 {
            anomalies.push(format!(
                "CAMERA_UNDER_TERRAIN(cam={:.1}m,terr={:.1}m)",
                cam_pos.y, cam_terr_m
            ));
        }
        if self.stuck_streak >= 24 {
            anomalies.push(format!("STUCK_MOTION({}f)", self.stuck_streak));
        }

        if !anomalies.is_empty() {
            self.anomaly_frames += 1;
        }
        self.regions_visited.insert(sim.active_region.name_zh());
        self.biomes_visited.insert(biome_code);
        self.min_elev_m = self.min_elev_m.min(py_m);
        self.max_elev_m = self.max_elev_m.max(py_m);

        let rec = TrackFrameRecord {
            frame,
            tick: sim.tick,
            day: sim.day_count,
            shichen: sim.solar_shichen_zh(),
            time_of_day,
            region: sim.active_region.name_zh(),
            biome_code,
            biome_zh,
            room_zh: sim.player.room_name_zh,
            is_indoors: sim.player.is_indoors,
            on_rooftop: sim.player.on_rooftop,
            x_m: (px_m * 100.0).round() * 0.01,
            y_m: (py_m * 100.0).round() * 0.01,
            z_m: (pz_m * 100.0).round() * 0.01,
            terrain_y_m: (terrain_y_m * 100.0).round() * 0.01,
            foot_gap_m: (foot_gap_m * 1000.0).round() * 0.001,
            slope_deg: (slope_deg * 10.0).round() * 0.1,
            speed_m_s: (speed_m_s * 100.0).round() * 0.01,
            cam_x: (cam_pos.x * 100.0).round() * 0.01,
            cam_y: (cam_pos.y * 100.0).round() * 0.01,
            cam_z: (cam_pos.z * 100.0).round() * 0.01,
            cam_zoom: (cam_zoom * 1000.0).round() * 0.001,
            cam_orbit_rad: (cam_orbit_rad * 1000.0).round() * 0.001,
            fps: (fps * 10.0).round() * 0.1,
            frame_time_us: self.frame_time_us,
            active_vfx: sim.skill_fields.len(),
            active_projectiles: sim.projectiles.len(),
            boss_awake: sim.nearest_awake_boss(40_000).is_some(),
            world_map_open,
            state_hash_hex: sim.state_hash().short_hex(),
            keyframe,
            hero_box: self.hero_box,
            animation_dt_s: self.animation_dt_s,
            regional_animation: &self.regional_animation,
            crowd: self.crowd.as_ref(),
            art_style: self.art_style.as_ref(),
            hp: sim.player.hp,
            max_hp: sim.player.max_hp,
            lake: self.lake.as_ref(),
            shop: self.shop.as_ref(),
            anomalies,
        };
        let line = serde_json::to_string(&rec).map_err(|e| e.to_string())?;
        writeln!(writer, "{line}").map_err(|e| format!("write track frame {frame}: {e}"))?;
        self.frames_logged += 1;
        Ok(())
    }

    pub fn finish_capture(&mut self, expected: u32) -> Result<(), String> {
        if expected == 0 || self.frames_logged != expected {
            return Err(format!(
                "expected {expected} track frames, got {}",
                self.frames_logged
            ));
        }
        self.finalize()
    }

    fn finalize(&mut self) -> Result<(), String> {
        if self.finalized {
            return Ok(());
        }
        let mut w = self.writer.take().ok_or("track failed to finalize")?;
        w.flush().map_err(|e| format!("flush track: {e}"))?;
        self.finalized = true;
        println!(
            "[jianghu_track_qa] logged {} frames -> {} (ecology -> {}) | regions={} | biomes={} | elev={:.1}..{:.1}m | teleports={} | anomaly_frames={}",
            self.frames_logged,
            self.log_path.display(),
            self.ecology_path.display(),
            self.regions_visited.len(),
            self.biomes_visited.len(),
            if self.min_elev_m.is_finite() && self.min_elev_m < 1e6 {
                self.min_elev_m
            } else {
                0.0
            },
            if self.max_elev_m.is_finite() && self.max_elev_m > -1e6 {
                self.max_elev_m
            } else {
                0.0
            },
            self.teleport_jumps,
            self.anomaly_frames
        );
        Ok(())
    }
}

impl Drop for LifetimeTrackRecorder {
    fn drop(&mut self) {
        if !self.finalized
            && self.writer.is_some()
            && let Err(e) = self.finalize()
        {
            eprintln!("[jianghu_track_qa] {e}");
        }
    }
}

/// Resolves the expected walkable floor elevation (`mm`) for telemetry `foot_gap_m`, unifying
/// M88 Underground Tombs (`-18.0 m`), M106 Outer Secret Crypts (`crypt.floor_elev_mm`),
/// West Lake gangplank / skiff decks, and overworld terrain.
#[inline]
pub(crate) fn resolve_expected_floor_mm(sim: &SimWorld) -> i32 {
    if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
        floor_mm
    } else if sim.festivals.west_pier.walking() {
        jianghu_world::linan::passage_y(sim.player.z_mm)
    } else if let Some(boat) = sim
        .festivals
        .boat_ride
        .boarded_boat_idx
        .and_then(|i| sim.festivals.lantern_boats.get(i as usize))
    {
        jianghu_sim::festivals::eval_lantern_boat_deck_mm(boat).1
    } else {
        sim.scene
            .terrain_height_at(
                sim.player.x_mm,
                sim.player.z_mm,
                (sim.player.elevation_mm + 3_000).max(50_000),
            )
            .0
    }
}

/// Checks play-space bounds against the active M88 tomb layout, active M106 outer crypt entrance
/// graph, or overworld continent half-extent.
#[inline]
pub(crate) fn is_out_of_bounds(sim: &SimWorld, px_m: f32, pz_m: f32) -> bool {
    if sim.active_tomb.active_inside {
        let ox = sim.active_tomb.layout.origin_x_mm as f32 * 0.001;
        let oz = sim.active_tomb.layout.origin_z_mm as f32 * 0.001;
        (px_m - ox).abs() > 64.0 || pz_m < oz - 72.0 || pz_m > oz + 18.0
    } else if let Some(crypt) = sim
        .outer_bosses_crypts
        .active_crypt_idx
        .and_then(|idx| sim.outer_bosses_crypts.crypts.get(usize::from(idx)))
    {
        let ox = crypt.entrance_x_mm as f32 * 0.001;
        let oz = crypt.entrance_z_mm as f32 * 0.001;
        (px_m - ox).abs() > 64.0 || pz_m < oz - 140.0 || pz_m > oz + 24.0
    } else {
        let arena_m = (sim.scene.continent_half_extent_mm as f32 * 0.001).max(11_800.0);
        px_m.abs() > arena_m + 0.5 || pz_m.abs() > arena_m + 0.5
    }
}

/// Validates that a single rendered video frame step (`prev_mm -> next_mm`) stays within the
/// continuous zero-teleport movement envelope (`<= max_step_mm`, e.g. `1_500 mm = 1.5 m`).
#[inline]
pub(crate) fn is_continuous_step_valid(
    prev_mm: (i32, i32),
    next_mm: (i32, i32),
    max_step_mm: i32,
) -> bool {
    let dx = i64::from(next_mm.0) - i64::from(prev_mm.0);
    let dz = i64::from(next_mm.1) - i64::from(prev_mm.1);
    let lim = i64::from(max_step_mm.max(0));
    dx * dx + dz * dz <= lim * lim
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_sim::{PlayerIntent, sim::OuterBossCryptIntent};
    use jianghu_world::{TOMB_FLOOR_Y_MM, WorldRegionId};

    #[test]
    fn track_qa_expected_floor_and_bounds_cover_m106_outer_crypt_with_zero_foot_gap() {
        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        sim.travel_to_region(WorldRegionId::JingdezhenKiln);
        let crypt_idx = sim
            .outer_bosses_crypts
            .index_for_region(WorldRegionId::JingdezhenKiln)
            .expect("JingdezhenKiln M106 crypt");
        sim.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::DiscoverCrypt(crypt_idx)),
            ..Default::default()
        });
        sim.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::EnterCrypt(crypt_idx)),
            ..Default::default()
        });

        let expected_floor_mm = resolve_expected_floor_mm(&sim);
        let foot_gap_m = (sim.player.elevation_mm - expected_floor_mm) as f32 * 0.001;
        assert_eq!(
            expected_floor_mm, sim.player.elevation_mm,
            "M106 crypt telemetry floor must match player crypt floor_elev_mm"
        );
        assert!(
            foot_gap_m.abs() < 1e-6,
            "M106 crypt foot_gap_m must be 0.000 m, got {foot_gap_m:+.3} m"
        );
        assert!(
            !is_out_of_bounds(
                &sim,
                sim.player.x_mm as f32 * 0.001,
                sim.player.z_mm as f32 * 0.001,
            ),
            "Active M106 outer crypt spawn must be inside crypt bounds (zero false OUT_OF_BOUNDS)"
        );

        // Advancing deeper into Room 1 also stays in-bounds with 0.000 m foot gap
        sim.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::AdvanceCryptRoom),
            ..Default::default()
        });
        assert_eq!(resolve_expected_floor_mm(&sim), sim.player.elevation_mm);
        assert!(!is_out_of_bounds(
            &sim,
            sim.player.x_mm as f32 * 0.001,
            sim.player.z_mm as f32 * 0.001,
        ));

        // M88 tombs still report TOMB_FLOOR_Y_MM (-18.0 m)
        sim.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::ExitCrypt),
            ..Default::default()
        });
        sim.active_tomb.active_inside = true;
        assert_eq!(resolve_expected_floor_mm(&sim), TOMB_FLOOR_Y_MM);
    }

    #[test]
    fn track_qa_continent_highway_multi_tick_steps_have_zero_oob_or_teleport_anomalies() {
        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        // Sample continent highway checkpoints from Qinghe (0, 6m) across seam (248m) to Wuchang (-400, 1750m)
        for (x_mm, z_mm) in [
            (0, 6_000),
            (0, 248_000),
            (12_000, 312_000),
            (44_000, 468_000),
            (-180_000, 1_060_000),
            (-400_000, 1_750_000),
            (11_750_000, -11_750_000),
        ] {
            sim.player.x_mm = x_mm;
            sim.player.z_mm = z_mm;
            sim.player.elevation_mm = sim.scene.terrain_height_at(x_mm, z_mm, 80_000).0;
            assert!(
                !is_out_of_bounds(&sim, x_mm as f32 * 0.001, z_mm as f32 * 0.001),
                "continent coordinate ({x_mm}, {z_mm}) must never trigger OUT_OF_BOUNDS"
            );
            assert_eq!(
                resolve_expected_floor_mm(&sim),
                sim.player.elevation_mm,
                "continent terrain floor must match high-altitude player ground at ({x_mm}, {z_mm})"
            );
        }
        // Multi-tick highway gallop steps (<= 1.2..1.45 m/frame) pass zero-teleport check, while teleports fail
        assert!(is_continuous_step_valid(
            (0, 248_000),
            (-300, 249_180),
            1_500
        ));
        assert!(!is_continuous_step_valid(
            (0, 248_000),
            (-400_000, 1_750_000),
            1_500
        ));
    }

    #[test]
    fn track_frame_serializes_explicit_hero_box_only_when_present() {
        let scratch = std::env::temp_dir().join(format!(
            "jianghu-track-hero-box-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).unwrap();
        let log_path = scratch.join("track_log.jsonl");
        let sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let mut rec = LifetimeTrackRecorder::open(log_path.clone(), &Default::default()).unwrap();
        rec.hero_box = None;
        rec.record_frame(
            0,
            &sim,
            0.21,
            Vec3::new(0.0, 2.5, 6.0),
            1.0,
            0.0,
            60.0,
            false,
            false,
            Some("sota_vfx_00"),
        )
        .unwrap();
        rec.hero_box = Some([912.5, 480.0, 1007.5, 598.5]);
        rec.record_frame(
            1,
            &sim,
            0.21,
            Vec3::new(0.0, 2.5, 6.0),
            1.0,
            0.0,
            60.0,
            false,
            false,
            Some("sota_vfx_01"),
        )
        .unwrap();
        rec.finish_capture(2).unwrap();
        let raw = fs::read_to_string(&log_path).unwrap();
        let lines: Vec<&str> = raw.lines().collect();
        assert_eq!(lines.len(), 2);
        let r0: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        let r1: serde_json::Value = serde_json::from_str(lines[1]).unwrap();
        assert!(r0.get("hero_box").is_none());
        assert_eq!(
            r1["hero_box"],
            serde_json::json!([912.5, 480.0, 1007.5, 598.5])
        );
        let _ = fs::remove_dir_all(&scratch);
    }
}
