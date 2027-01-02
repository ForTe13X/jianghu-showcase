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
    loco_sota::telemetry::HeroTelemetry,
};
use bevy::prelude::*;
use jianghu_sim::SimWorld;
use jianghu_world::{GeoBiome, GeoEcologyMetrics};
use serde::Serialize;
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{BufWriter, Write},
    path::PathBuf,
};
mod combat;
pub(crate) use combat::CombatView;
mod ride;
pub(crate) use ride::sample_ride;
mod road;
use road::RoadMark;
pub(crate) use road::sample_road;
mod shop;
mod sightline;
pub(crate) use shop::sample_counter;

/// In glTF joint order. Missing a single joint invalidates the pose.
fn world_palette(
    skin: &bevy::mesh::skinning::SkinnedMesh,
    globals: &Query<&GlobalTransform>,
) -> Option<Vec<[f32; 12]>> {
    skin.joints
        .iter()
        .map(|&id| globals.get(id).ok().map(|g| g.affine().to_cols_array()))
        .collect()
}

#[derive(Serialize)]
struct Optics {
    // The track's general camera position is rounded to centimetres.
    // Keep the optical centre beside the lens for eye-scale checks.
    origin_m: [f32; 3],
    forward: [f32; 3],
    right: [f32; 3],
    fov_rad: f32,
    sensor_m: f32,
    aperture: f32,
    focus_m: f32,
    max_blur_px: f32,
}

type ShotView<'w, 's> = Query<
    'w,
    's,
    (
        &'static Camera,
        &'static GlobalTransform,
        &'static Projection,
        Option<&'static crate::DepthOfField>,
    ),
    crate::PlayCamera,
>;

impl Optics {
    fn record(camera: &ShotView) -> Option<Self> {
        let (_, tf, projection, dof) = camera.single().ok()?;
        let dof = dof?;
        let Projection::Perspective(lens) = projection else {
            return None;
        };
        Some(Self {
            origin_m: tf.translation().to_array(),
            forward: tf.forward().to_array(),
            right: tf.right().to_array(),
            fov_rad: lens.fov,
            sensor_m: dof.sensor_height,
            aperture: dof.aperture_f_stops,
            focus_m: dof.focal_distance,
            max_blur_px: dof.max_circle_of_confusion_diameter,
        })
    }
}

#[derive(Serialize)]
struct EcologyMetricsExport {
    region_zh: &'static str,
    metrics: GeoEcologyMetrics,
    biome_names: [(&'static str, &'static str, f32); GeoBiome::COUNT],
}

type SoleSamples = [[[f32; 3]; 2]; 2];
type SoleCoverage = [crate::actors::footing::sole::FootprintSample; 2];
/// The traveller appends a service pose and two optional grasp channels.
/// Reject an unknown layout instead of silently reporting a wrong face.
fn crossing_face(weights: &[f32]) -> Option<[f32; 10]> {
    match weights.len() {
        10 | 11 | 13 => weights[..10].try_into().ok(),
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
    assert_eq!(crossing_face(&[0.25; 13]), Some([0.25; 10]));
    assert_eq!(crossing_face(&[0.25; 14]), None);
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

fn projection(camera: &ShotView, point: Vec3) -> Option<[f32; 3]> {
    let (cam, tf, ..) = camera.single().ok()?;
    cam.world_to_ndc(tf, point)
        .filter(|v| v.is_finite())
        .map(|v| v.to_array())
}

/// Fingertips in the instantiated guqin's coordinates. X is the station
/// along the string, Y and Z are offsets from the top of the middle string.
#[derive(Serialize)]
struct GuqinMark {
    pieces: usize,
    visible_in_any_view: usize,
    scale: f32,
    contacts_mm: [[f32; 3]; 2],
}

/// Positions in Zhan's chest frame. Each link also stores its local
/// Y axis including scale so partial appearances remain distinguishable.
#[derive(Serialize)]
struct ChainMark {
    visible_in_any_view: usize,
    grip_mm: [[f32; 3]; 2],
    swivels: [[f32; 3]; 2],
    point: [f32; 3],
    links: [[[f32; 3]; 2]; crate::companion_render::chain::LINKS],
}

/// Projected anchors in the squad film. A missing slot denotes the
/// hero. View membership is separate from projection and occlusion.
#[derive(Serialize)]
struct SquadMark {
    slot: Option<usize>,
    combo_ticks: u16,
    visible_in_any_view: usize,
    root_m: [f32; 3],
    /// Chest-space wrist centres, in metres. Missing bones stay missing.
    wrists: [Option<[f32; 3]>; 2],
    /// Guard, tip and hand station relative to the chest. Require the
    /// loaded mesh even on fast-probe ticks where the camera sleeps.
    #[serde(skip_serializing_if = "Option::is_none")]
    jian: Option<[[f32; 3]; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    jian_in_any_view: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    guqin: Option<GuqinMark>,
    #[serde(skip_serializing_if = "Option::is_none")]
    chain: Option<ChainMark>,
    root_ndc: Option<[f32; 3]>,
    head_ndc: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scenery: Option<sightline::Sample>,
}

impl SquadMark {
    /// NDC uses reverse Z. Test the un-clamped root and animated head
    /// against the picture inside the matte, independently of shadow views.
    fn framed(&self) -> bool {
        let inside = |p: Option<[f32; 3]>| {
            p.is_some_and(|[x, y, z]| x.abs() <= 0.92 && y.abs() <= 0.76 && z > 0. && z <= 1.)
        };
        inside(self.head_ndc) && inside(self.root_ndc)
    }
}

fn check_squad_framing(
    marks: &[SquadMark],
    partner: Option<jianghu_sim::CompanionId>,
    issues: &mut Vec<String>,
) {
    use jianghu_sim::CompanionId;
    let mut require = |id: Option<CompanionId>| {
        let slot = id.map(|c| c as usize);
        if !marks.iter().any(|m| m.slot == slot && m.framed()) {
            issues.push(format!(
                "SHOT_SQUAD_CLIPPED({})",
                id.map_or("hero", CompanionId::name_zh)
            ));
        }
    };
    require(None);
    if let Some(id) = partner {
        require(Some(id));
    } else {
        for id in CompanionId::ALL {
            require(Some(id));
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
struct LampSample {
    mount: [f32; 12],
    hinge: Option<[f32; 12]>,
    swing: f32,
}

#[derive(Serialize)]
struct LakeSample {
    #[serde(skip_serializing_if = "Option::is_none")]
    lamp: Option<LampSample>,
    #[serde(skip_serializing_if = "Option::is_none")]
    optics: Option<Optics>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    fingers: Option<[f32; 2]>,
    arch_cut: u8,
    planted: [Option<usize>; 2],
    companions: Vec<CompanionSample>,
}

type CrossingViews<'w, 's> = (
    ShotView<'w, 's>,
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
    Query<'w, 's, Entity, With<crate::actors::PlayerSkinnedRig>>,
    Query<
        'w,
        's,
        (
            &'static crate::companion_render::CompanionProp,
            &'static InheritedVisibility,
            Option<&'static crate::companion_render::chain::Rig>,
        ),
    >,
    Query<'w, 's, &'static ViewVisibility, With<Mesh3d>>,
    Query<
        'w,
        's,
        (
            &'static crate::actors::sleeves::lamp::HandLamp,
            &'static Visibility,
            &'static ChildOf,
            &'static GlobalTransform,
        ),
    >,
);

// Read the bound graph and main playing node after Bevy advances the pose.
// Missing descendants are explicitly unknown. This does not prove visibility,
// deformation or contact. Use the actor ID to compare against the actual shot.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sample_regional_animation(
    sim: Res<SimRes>,
    time: Res<Time>,
    (library, projection, style, director): (
        Option<Res<Hm08AnimLibrary>>,
        Option<Res<crate::zeroclip_runtime::ZeroClipRuntimeTelemetry>>,
        Option<Res<crate::guoman_style::ActiveArtStyle>>,
        Option<Res<crate::showcase::ShowcaseDirector>>,
    ),
    mut recorder: Option<ResMut<LifetimeTrackRecorder>>,
    roots: Query<(Entity, &Wave1RegionalCitizenVis, &Transform)>,
    children: Query<&Children>,
    party: Query<(Entity, &CompanionActorVis, &Transform)>,
    scenery: sightline::Scenery,
    hero: Res<HeroRigController>,
    feet: Query<(Entity, &LakeFeet)>,
    (camera, globals, boats, gates, hero_roots, props, mesh_view, lamps): CrossingViews,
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
                        pose.garment_pose = world_palette(skin, &globals);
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
    let project = |point: Vec3| self::projection(&camera, point);
    track.squad.clear();
    if director
        .as_deref()
        .is_some_and(|d| d.kind == crate::showcase::ShowcaseKind::CompanionSquadM89)
    {
        // Use the skinned actor and the same camera as the screenshot.
        // Do not clamp to the viewport. A clipped head is useful evidence.
        let frame = track.frames_logged;
        let mark = |slot: Option<usize>, entity, combo_ticks| {
            let root = globals.get(entity).ok()?.translation();
            let mut head = None;
            let mut chest = None;
            let mut hands = [None; 2];
            let mut sword = None;
            let mut instrument = None;
            let mut tether = None;
            let mut jian_in_any_view = None;
            let mut visible_in_any_view = 0;
            for child in children.iter_descendants(entity) {
                if let Ok((_, visibility, ..)) = skins.get(child) {
                    visible_in_any_view += usize::from(visibility.get());
                }
                if let Ok((role, vis, chain)) = props.get(child)
                    && vis.get()
                {
                    use crate::companion_render::CompanionProp;
                    let parts = children
                        .iter_descendants(child)
                        .filter_map(|mesh| mesh_view.get(mesh).ok())
                        .map(|v| v.get());
                    match role {
                        CompanionProp::FrostJian => {
                            jian_in_any_view = parts.reduce(|a, b| a || b);
                            if jian_in_any_view.is_some() {
                                sword = globals.get(child).ok();
                            }
                        }
                        CompanionProp::Guqin(_) => {
                            let (total, seen) =
                                parts.fold((0, 0), |(n, s), v| (n + 1, s + usize::from(v)));
                            instrument = globals.get(child).ok().map(|g| (g, total, seen));
                        }
                        CompanionProp::Chain(_) => {
                            tether = chain.map(|rig| (rig, parts.filter(|v| *v).count()));
                        }
                        CompanionProp::Umbrella(_) => {}
                    }
                }
                let Ok((name, _)) = names.get(child) else {
                    continue;
                };
                let global = || globals.get(child).ok();
                match name.as_str() {
                    "Head" => head = global().map(GlobalTransform::translation),
                    "Chest" => chest = global(),
                    "L_Hand" => hands[0] = global(),
                    "R_Hand" => hands[1] = global(),
                    _ => {}
                }
            }
            let obstruction = head.zip(chest).and_then(|(face, body)| {
                let eye = camera.single().ok()?.1.translation();
                scenery.sample(frame, slot.is_none(), eye, face, body.translation())
            });
            let chest = chest.map(|tf| tf.affine().inverse());
            Some(SquadMark {
                scenery: obstruction,
                slot,
                combo_ticks,
                visible_in_any_view,
                root_m: root.to_array(),
                wrists: hands.map(|hand| {
                    let point = chest?.transform_point3(hand?.translation());
                    point.is_finite().then(|| point.to_array())
                }),
                chain: tether.and_then(|(rig, visible_in_any_view)| {
                    use crate::companion_render::chain::{EYE, LINKS, TIP};
                    let chest = chest?;
                    let [left, right] = [hands[0]?, hands[1]?];
                    let mut grip_mm = [[0.; 3]; 2];
                    let mut swivels = [[0.; 3]; 2];
                    let grips = [
                        globals.get(rig.grips[0]).ok()?,
                        globals.get(rig.grips[1]).ok()?,
                    ];
                    for (side, hand) in [left, right].into_iter().enumerate() {
                        let g = grips[side];
                        let delta = g.translation() - hand.translation();
                        grip_mm[side] =
                            (hand.affine().inverse().transform_vector3(delta) * 1000.).to_array();
                        swivels[side] = (chest * g.affine())
                            .transform_point3(Vec3::Y * EYE)
                            .to_array();
                    }
                    let point = (chest * grips[1].affine())
                        .transform_point3(Vec3::Y * TIP)
                        .to_array();
                    let mut links = [[[0.; 3]; 2]; LINKS];
                    for (sample, &id) in links.iter_mut().zip(&rig.links) {
                        let node = chest * globals.get(id).ok()?.affine();
                        *sample = [node.translation.to_array(), node.matrix3.y_axis.to_array()];
                    }
                    Some(ChainMark {
                        visible_in_any_view,
                        grip_mm,
                        swivels,
                        point,
                        links,
                    })
                }),
                guqin: instrument.and_then(|(board, pieces, visible_in_any_view)| {
                    use crate::companion_render::guqin::{CONTACTS, STRING_TOP};
                    let [left, right] = [hands[0]?, hands[1]?];
                    let local = board.affine().inverse();
                    let contacts = [left, right].into_iter().zip(CONTACTS);
                    let mut contacts_mm = [[0.; 3]; 2];
                    for (out, (hand, point)) in contacts_mm.iter_mut().zip(contacts) {
                        let tip = local.transform_point3(hand.transform_point(point));
                        *out = ((tip - Vec3::Y * STRING_TOP) * 1000.).to_array();
                    }
                    Some(GuqinMark {
                        pieces,
                        visible_in_any_view,
                        scale: (chest? * board.affine()).matrix3.x_axis.length(),
                        contacts_mm,
                    })
                }),
                jian_in_any_view,
                jian: sword.zip(chest).map(|(tf, chest)| {
                    let blade = chest * tf.affine();
                    [0., 1.05, -0.09].map(|y| blade.transform_point3(Vec3::Y * y).to_array())
                }),
                root_ndc: project(root),
                head_ndc: head.and_then(project),
            })
        };
        if let Ok(entity) = hero_roots.single() {
            track.squad.extend(mark(None, entity, 0));
        }
        for (entity, actor, _) in &party {
            let Some(m) = sim
                .0
                .companion_squad
                .members
                .get(actor.idx)
                .filter(|m| m.recruited)
            else {
                continue;
            };
            track
                .squad
                .extend(mark(Some(actor.idx), entity, m.active_combo_ticks));
        }
        track.squad.sort_unstable_by_key(|s| s.slot);
    }
    track.lake = None;
    if sim.0.active_region == jianghu_world::WorldRegionId::LinanWestLake {
        let mut companions = Vec::with_capacity(3);
        for (_, vis, tf) in &party {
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
        let mut lamp = None;
        let mut vent = Vent::default();
        let mut grip = None;
        let mut fingers = None;
        if let Some(rig) = rig {
            for child in children.iter_descendants(rig.root()) {
                if traveller.is_none()
                    && let Ok((skin, _, _, _)) = skins.get(child)
                    && skin.joints.len() == 27
                {
                    // This traversal can finish before it visits the hand's props.
                    // Match the carried light to this skin independently of child order.
                    let mut visible = lamps.iter().filter(|(_, vis, parent, _)| {
                        **vis != Visibility::Hidden && skin.joints.contains(&parent.parent())
                    });
                    if let Some((carry, _, _, root)) = visible.next()
                        && visible.next().is_none()
                    {
                        lamp = Some(LampSample {
                            mount: root.affine().to_cols_array(),
                            hinge: carry
                                .hinge
                                .and_then(|id| globals.get(id).ok())
                                .map(|g| g.affine().to_cols_array()),
                            swing: carry.swing,
                        });
                    }
                    traveller = skin
                        .joints
                        .iter()
                        .map(|&id| globals.get(id).ok().map(|g| g.affine().to_cols_array()))
                        .collect();
                }
                if let Ok((name, Some(weights))) = names.get(child) {
                    vent.read(name.as_str(), weights);
                    match name.as_str() {
                        crate::actors::presence::HERO_BODY => {
                            face = crossing_face(weights.weights());
                            grip = weights.weights().get(10).copied();
                            fingers = weights.weights().get(11..).and_then(|w| w.try_into().ok());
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
            lamp,
            optics: Optics::record(&camera),
            traveller,
            face,
            lock_bend,
            vent,
            grip,
            fingers,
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
    // Write the original integer millimetres once. Rounding a render-space
    // f32 back to mm can invent a step even at the Guangzhou stop (4.6 km).
    x_m: f64,
    y_m: f64,
    z_m: f64,
    terrain_y_m: f64,
    foot_gap_m: f32,
    slope_deg: f32,
    speed_m_s: f32,
    facing_yaw_rad: f32,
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
    combat: Option<combat::CombatSample>,
    #[serde(skip_serializing_if = "Option::is_none")]
    shot_anchor: Option<&'static str>,
    /// Resolved material inputs for this take. Emitted once on frame zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pbr_inventory: Option<crate::textures::PbrStartupInventory>,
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
    #[serde(skip_serializing_if = "slice_empty")]
    squad: &'a [SquadMark],
    #[serde(skip_serializing_if = "Option::is_none")]
    road: Option<&'a RoadMark>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ride: Option<&'a ride::Ride>,
    #[serde(skip_serializing_if = "Option::is_none")]
    shop: Option<&'a shop::CounterFrame>,
    anomalies: Vec<String>,
}

fn slice_empty<T>(values: &[T]) -> bool {
    values.is_empty()
}

/// The walk controller may hand off to combat without losing terrain, VAT,
/// or event observations. Only measured poses carry skeletal fields.
#[derive(Serialize)]
struct LocoTelemetryFrameRecord {
    frame: u32,
    tick: u64,
    sample_source: &'static str,
    sample_tick: Option<u64>,
    time_s: f32,
    gait_phase: f32,
    gait_state: crate::loco_sota::LocoIntent,
    speed_mps: f32,
    real_slope_deg: f32,
    footstep_events_count: u64,
    vat_mv_bit31_pct: f32,
    #[serde(flatten)]
    skeleton: Option<MeasuredPose>,
}

#[derive(Serialize)]
struct MeasuredPose {
    gait_blend: f32,
    matched_clip: crate::loco_sota::MotionClipKind,
    stance_foot_slip_mm_per_frame: f32,
    stance_foot_slip_mm: f32,
    foot_ground_gap_mm: f32,
    foot_floor_sink_mm: f32,
    ankle_slope_err_deg: f32,
    // Height above the sampled support, independent of hills and bridges.
    pelvis_y_m: f32,
    pelvis_yaw_deg: f32,
    thorax_yaw_deg: f32,
    pelvis_thorax_corr: f32,
    l_knee_deg: f32,
    r_knee_deg: f32,
    knee_double_peak_deg: f32,
    head_world_roll_deg: f32,
    centripetal_lean_deg: f32,
    max_joint_pop_deg: f32,
    skirt_flare_front_deg: f32,
    stance_mid_knee_deg: f32,
    sprint_elbow_flex_deg: f32,
    palm_inward_dot: f32,
    turn_head_lead_deg: f32,
    ankle_pitch_deg: f32,
    rear_hip_ext_deg: f32,
    cadence_hz: f32,
    // Wave-24 (`M132`) Contract C full-body locomotion ROM fields
    shoulder_pitch_deg: f32,
    shoulder_abd_deg: f32,
    clavicle_elev_deg: f32,
    spine_pitch_deg: f32,
    spine_roll_deg: f32,
    pelvis_drop_m: f32,
    hip_flex_deg: f32,
    wrist_whip_deg: f32,
    l_elbow_flex_deg: f32,
    r_elbow_flex_deg: f32,
    offhand_counter_deg: f32,
}

#[inline]
fn sim_loco_intent_to_sota(
    state: jianghu_sim::LocomotionIntentState,
) -> crate::loco_sota::LocoIntent {
    use crate::loco_sota::LocoIntent;
    use jianghu_sim::LocomotionIntentState;
    match state {
        LocomotionIntentState::Idle => LocoIntent::Idle,
        LocomotionIntentState::TurnInPlaceLeft => LocoIntent::TurnInPlaceLeft,
        LocomotionIntentState::TurnInPlaceRight => LocoIntent::TurnInPlaceRight,
        LocomotionIntentState::Start => LocoIntent::Start,
        LocomotionIntentState::Walk => LocoIntent::Walk,
        LocomotionIntentState::Jog => LocoIntent::Jog,
        LocomotionIntentState::Sprint => LocoIntent::Sprint,
        LocomotionIntentState::PivotBrake => LocoIntent::Pivot180,
        LocomotionIntentState::StopSettle => LocoIntent::StopSettle,
        LocomotionIntentState::Strafe => LocoIntent::StrafeLeft,
        LocomotionIntentState::StairAscend => LocoIntent::StairAscend,
        LocomotionIntentState::StairDescend => LocoIntent::StairDescend,
    }
}

#[inline]
fn resolve_surface_height_at_mm(sim: &SimWorld, x_mm: i32, z_mm: i32) -> i32 {
    if sim.festivals.west_pier.walking() {
        jianghu_world::linan::passage_y(z_mm)
    } else {
        sim.scene
            .terrain_height_at(x_mm, z_mm, (sim.player.elevation_mm + 3_000).max(50_000))
            .0
    }
}

/// Samples the real geometric ground/bridge/ramp slope angle (`deg`) under the hero via
/// drop-off-guarded central finite differences (never hardcoding `0.0` on sloped bridges or hills).
pub fn sample_real_local_slope_deg(sim: &SimWorld) -> f32 {
    if crate::tomb_render::is_subterranean_active(sim) || sim.player.on_rooftop {
        return 0.0;
    }
    let px = sim.player.x_mm;
    let pz = sim.player.z_mm;
    let yc = resolve_surface_height_at_mm(sim, px, pz);
    const STEP_MM: i32 = 350;
    const MAX_DROP_MM: i32 = 600;

    let grad_axis = |y_neg: i32, y_pos: i32| -> f32 {
        let ok_neg = (y_neg - yc).abs() <= MAX_DROP_MM;
        let ok_pos = (y_pos - yc).abs() <= MAX_DROP_MM;
        match (ok_neg, ok_pos) {
            (true, true) => (y_pos - y_neg) as f32 / (2.0 * STEP_MM as f32),
            (false, true) => (y_pos - yc) as f32 / (STEP_MM as f32),
            (true, false) => (yc - y_neg) as f32 / (STEP_MM as f32),
            (false, false) => 0.0,
        }
    };

    let gx = grad_axis(
        resolve_surface_height_at_mm(sim, px - STEP_MM, pz),
        resolve_surface_height_at_mm(sim, px + STEP_MM, pz),
    );
    let gz = grad_axis(
        resolve_surface_height_at_mm(sim, px, pz - STEP_MM),
        resolve_surface_height_at_mm(sim, px, pz + STEP_MM),
    );

    let vx = sim.player.vel_x_mm as f32;
    let vz = sim.player.vel_z_mm as f32;
    let spd_mm_s = vx.hypot(vz);
    let tan_slope = if spd_mm_s >= 250.0 {
        ((gx * vx + gz * vz) / spd_mm_s).abs()
    } else {
        gx.hypot(gz)
    };
    let mut slope_deg = tan_slope.atan().to_degrees().clamp(0.0, 55.0);
    if slope_deg < 1.0 && sim.player.on_stairs {
        slope_deg = 30.0;
    }
    slope_deg
}

#[inline]
const fn sim_weapon_family_str(w: jianghu_sim::WeaponFamily) -> &'static str {
    match w {
        jianghu_sim::WeaponFamily::Jian => "jian",
        jianghu_sim::WeaponFamily::Dadao => "dadao",
        jianghu_sim::WeaponFamily::Qiang => "qiang",
        jianghu_sim::WeaponFamily::Tieshan => "tieshan",
        jianghu_sim::WeaponFamily::Tiegon => "tiegon",
        jianghu_sim::WeaponFamily::Shuangbi => "shuangbi",
        jianghu_sim::WeaponFamily::Unarmed => "unarmed",
    }
}

#[inline]
const fn sim_strike_phase_str(p: jianghu_sim::StrikePhase) -> &'static str {
    match p {
        jianghu_sim::StrikePhase::None => "none",
        jianghu_sim::StrikePhase::Anticipation => "anticipation",
        jianghu_sim::StrikePhase::ActiveStrike => "active_strike",
        jianghu_sim::StrikePhase::FollowThrough => "follow_through",
        jianghu_sim::StrikePhase::CancelRecovery => "cancel_recovery",
    }
}

#[inline]
const fn sim_evade_dir_str(d: jianghu_sim::EvadeDirection) -> &'static str {
    match d {
        jianghu_sim::EvadeDirection::Forward => "forward",
        jianghu_sim::EvadeDirection::Right => "right",
        jianghu_sim::EvadeDirection::Backward => "backward",
        jianghu_sim::EvadeDirection::Left => "left",
    }
}

#[inline]
const fn sim_evade_phase_str(p: jianghu_sim::EvadePhase) -> &'static str {
    match p {
        jianghu_sim::EvadePhase::None => "none",
        jianghu_sim::EvadePhase::Launch => "launch",
        jianghu_sim::EvadePhase::Glide => "glide",
        jianghu_sim::EvadePhase::BrakeSettle => "brake_settle",
    }
}

#[inline]
const fn sim_parry_phase_str(p: jianghu_sim::ParryPhase) -> &'static str {
    match p {
        jianghu_sim::ParryPhase::None => "none",
        jianghu_sim::ParryPhase::GuardRaise => "guard_raise",
        jianghu_sim::ParryPhase::ActiveDeflect => "active_deflect",
        jianghu_sim::ParryPhase::ParryRecoil => "parry_recoil",
        jianghu_sim::ParryPhase::RiposteWindow => "riposte_window",
    }
}

#[inline]
const fn sim_hit_react_kind_str(k: jianghu_sim::HitReactKind) -> &'static str {
    match k {
        jianghu_sim::HitReactKind::None => "none",
        jianghu_sim::HitReactKind::Flinch => "flinch",
        jianghu_sim::HitReactKind::Stagger => "stagger",
        jianghu_sim::HitReactKind::KnockbackArc => "knockback_arc",
        jianghu_sim::HitReactKind::CollapseFall => "collapse_fall",
    }
}

#[derive(Resource)]
pub struct LifetimeTrackRecorder {
    writer: Option<BufWriter<File>>,
    loco_writer: Option<BufWriter<File>>,
    battle_writer: Option<BufWriter<File>>,
    pub log_path: PathBuf,
    pub loco_path: PathBuf,
    pub battle_path: PathBuf,
    pub ecology_path: PathBuf,
    pub frames_logged: u32,
    pub frame_time_us: Option<u64>,
    pub hero_box: Option<[f32; 4]>,
    pub(crate) combat: Option<combat::CombatSample>,
    pub(crate) shot_anchor: Option<crate::showcase::shot::ShotAnchor>,
    pub(crate) pbr_inventory: Option<crate::textures::PbrStartupInventory>,
    loco_bus_latest: Option<HeroTelemetry>,
    loco_footstep_events_count: u64,
    loco_vat_mv_bit31_pct: f32,
    battle_bus_sample: Option<crate::vfx::BattleTelemetrySample>,
    battle_bus_populated: bool,
    battle_ribbon_subsamples: u32,
    battle_ribbon_emitters: u32,
    pub anomaly_frames: u32,
    pub teleport_jumps: u32,
    pub regions_visited: BTreeSet<&'static str>,
    pub biomes_visited: BTreeSet<&'static str>,
    pub min_elev_m: f32,
    pub max_elev_m: f32,
    prev_pos_mm: (i32, i32),
    prev_tick: u64,
    stuck_streak: u32,
    finalized: bool,
    animation_dt_s: Option<f32>,
    regional_animation: Vec<RegionalAnimation>,
    crowd: Option<CrowdSample>,
    art_style: Option<ArtSample>,
    lake: Option<LakeSample>,
    squad: Vec<SquadMark>,
    road: Option<RoadMark>,
    ride: Option<ride::Ride>,
    outfit: Option<road::Frozen>,
    shop: Option<shop::CounterFrame>,
}

/// Minimum Manhattan displacement (`mm`) expected per recorded frame when `move_requested` is
/// true before a frame counts toward `STUCK_MOTION`. Scales cleanly with the authoritative
/// fixed-step sim tick delta (`60 Hz`, `10 mm/tick = 0.60 m/s`), clamped to `[10, 45] mm`,
/// so genuine wall-blocked stalls (`< 0.60 m/s`) are caught identically at 60 fps (`1` tick/fr)
/// and 30 fps (`2` ticks/fr) without false-flagging smooth W15-1 `Stroll` (`1.45 m/s` = `24 mm/fr`
/// at 60 fps) or `Walk` (`2.25 m/s` = `37.5 mm/fr` at 60 fps).
#[inline]
pub const fn stuck_motion_threshold_mm(delta_ticks: u64) -> i32 {
    let scaled = delta_ticks.saturating_mul(10);
    if scaled < 10 {
        10
    } else if scaled > 45 {
        45
    } else {
        scaled as i32
    }
}

impl LifetimeTrackRecorder {
    pub fn open(log_path: PathBuf, metrics: &GeoEcologyMetrics) -> Result<Self, String> {
        if let Some(parent) = log_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let parent_dir = log_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."));
        let ecology_path = parent_dir.join("ecology_metrics.json");
        let loco_path = parent_dir.join("loco_telemetry.jsonl");
        let battle_path = parent_dir.join("battle_telemetry.jsonl");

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
        let loco_file =
            File::create(&loco_path).map_err(|e| format!("create {}: {e}", loco_path.display()))?;
        let battle_file = File::create(&battle_path)
            .map_err(|e| format!("create {}: {e}", battle_path.display()))?;
        Ok(Self {
            writer: Some(BufWriter::new(file)),
            loco_writer: Some(BufWriter::new(loco_file)),
            battle_writer: Some(BufWriter::new(battle_file)),
            log_path,
            loco_path,
            battle_path,
            ecology_path,
            frames_logged: 0,
            frame_time_us: None,
            hero_box: None,
            combat: None,
            shot_anchor: None,
            pbr_inventory: None,
            loco_bus_latest: None,
            loco_footstep_events_count: 0,
            loco_vat_mv_bit31_pct: 0.0,
            battle_bus_sample: None,
            battle_bus_populated: false,
            battle_ribbon_subsamples: 0,
            battle_ribbon_emitters: 0,
            anomaly_frames: 0,
            teleport_jumps: 0,
            regions_visited: BTreeSet::new(),
            biomes_visited: BTreeSet::new(),
            min_elev_m: f32::MAX,
            max_elev_m: f32::MIN,
            prev_pos_mm: (0, 0),
            prev_tick: 0,
            stuck_streak: 0,
            finalized: false,
            animation_dt_s: None,
            regional_animation: Vec::new(),
            crowd: None,
            art_style: None,
            lake: None,
            squad: Vec::new(),
            road: None,
            ride: None,
            outfit: None,
            shop: None,
        })
    }

    /// Captures the latest live skeletal locomotion telemetry & step-event totals from the
    /// shared Phase-2 buses (`LocoTelemetryBus`, `LocoStepEventBus`) before writing the frame.
    pub fn sync_loco_buses(
        &mut self,
        telemetry: Option<&crate::loco_sota::LocoTelemetryBus>,
        steps: Option<&crate::loco_sota::LocoStepEventBus>,
    ) {
        self.loco_bus_latest = telemetry.and_then(|bus| bus.latest_hero);
        self.loco_vat_mv_bit31_pct = telemetry.map_or(0.0, |bus| bus.vat_mv_bit31_pct);
        self.loco_footstep_events_count = steps.map_or(0, |s| s.total_emitted);
    }

    /// Captures the latest live Wave-16 (`M124`) battle motion, directional evade, parry/hitstop,
    /// Houdini VFX onset, and 4× Hermite blade ribbon telemetry from `BattleTelemetryBus` +
    /// `WeaponTrailTelemetry` before streaming the sibling `battle_telemetry.jsonl` frame row.
    pub fn sync_battle_buses(
        &mut self,
        battle_bus: Option<&crate::vfx::BattleTelemetryBus>,
        weapon_trails: Option<&crate::vfx::trail::WeaponTrailTelemetry>,
        frame: u32,
        tick: u64,
    ) {
        if let Some(bus) = battle_bus {
            self.battle_bus_populated = bus.last_updated_frame == frame
                || bus.vfx_events_emitted > 0
                || bus.hitstop_events > 0;
            self.battle_bus_sample = Some(bus.snapshot_for_frame(frame, tick));
        } else {
            self.battle_bus_populated = false;
            self.battle_bus_sample = None;
        }
        if let Some(trails) = weapon_trails {
            self.battle_ribbon_subsamples = trails.active_substeps_last_frame;
            self.battle_ribbon_emitters = trails.active_emitter_count;
        } else {
            self.battle_ribbon_subsamples = 0;
            self.battle_ribbon_emitters = 0;
        }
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
        let proxy_gap_m = py_m - terrain_y_m;
        // A delayed bus cannot supply a new frame with an earlier tick's bones.
        let reading = self.loco_bus_latest.filter(|r| r.tick() == sim.tick);
        let (source, sensed_slope, pose) = match reading {
            Some(HeroTelemetry::Pose(s)) => ("skeleton", Some(s.real_slope_deg), Some(s)),
            Some(HeroTelemetry::GroundOnly { slope_deg, .. }) => ("ground", Some(slope_deg), None),
            None => ("simulation", None, None),
        };
        let foot_gap_m = pose.map_or(proxy_gap_m, |s| s.foot_ground_gap_mm * 0.001);
        let (biome_code, biome_zh, eco_slope_deg) = if in_tomb {
            ("subterranean_tomb", "幽冥地宫", 0.0)
        } else {
            sim.scene
                .geo_field
                .sample_ecology(sim.player.x_mm, sim.player.z_mm)
                .map_or(("settlement", sim.player.room_name_zh, 0.0), |(s, b)| {
                    (b.code(), b.name_zh(), s)
                })
        };
        let slope_deg = if in_tomb {
            0.0
        } else if let Some(bus_slope) = sensed_slope {
            bus_slope
        } else {
            let local_slope = sample_real_local_slope_deg(sim);
            if local_slope > 0.05 {
                local_slope
            } else {
                eco_slope_deg
            }
        };
        let speed_m_s =
            (sim.player.vel_x_mm as f32 * 0.001).hypot(sim.player.vel_z_mm as f32 * 0.001);
        let facing_yaw_rad = f32::from(sim.player.yaw_u16) * std::f32::consts::TAU / 65_536.0;

        let cur_pos_mm = (sim.player.x_mm, sim.player.z_mm);
        if frame > 0 && !is_continuous_step_valid(self.prev_pos_mm, cur_pos_mm, 12_000) {
            self.teleport_jumps = self.teleport_jumps.saturating_add(1);
        }
        let delta_ticks = if frame > 0 {
            sim.tick.saturating_sub(self.prev_tick)
        } else {
            0
        };
        let moved_mm =
            (cur_pos_mm.0 - self.prev_pos_mm.0).abs() + (cur_pos_mm.1 - self.prev_pos_mm.1).abs();
        let stuck_min_mm = stuck_motion_threshold_mm(delta_ticks);
        if frame > 0 && delta_ticks > 0 && move_requested && moved_mm < stuck_min_mm {
            self.stuck_streak = self.stuck_streak.saturating_add(1);
        } else {
            self.stuck_streak = 0;
        }
        self.prev_pos_mm = cur_pos_mm;
        self.prev_tick = sim.tick;

        let mut anomalies = Vec::new();
        if let Some(crate::showcase::shot::ShotAnchor::Squad { partner, .. }) = self.shot_anchor {
            check_squad_framing(&self.squad, partner, &mut anomalies);
        }
        if self.shot_anchor.is_some_and(|anchor| anchor.tracks_hero()) {
            if self.hero_box.is_none() {
                anomalies.push("SHOT_HERO_NOT_FRAMED".to_owned());
            }
            let chest = crate::framing::HeroView::new(sim, Some(cam_pos)).chest();
            if let Some(blocker) =
                crate::camera_collision::bridge_blocker(&sim.scene, cam_pos, chest)
            {
                anomalies.push(format!("SHOT_HERO_BLOCKED({blocker})"));
            }
        }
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
            if proxy_gap_m > 0.55 {
                anomalies.push(format!("FLOATING_FEET({proxy_gap_m:+.2}m)"));
            } else if proxy_gap_m < -0.45 {
                anomalies.push(format!("TERRAIN_SINK({proxy_gap_m:+.2}m)"));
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
            x_m: f64::from(sim.player.x_mm) / 1000.,
            y_m: f64::from(sim.player.elevation_mm) / 1000.,
            z_m: f64::from(sim.player.z_mm) / 1000.,
            terrain_y_m: f64::from(terrain_mm) / 1000.,
            foot_gap_m: (foot_gap_m * 1000.0).round() * 0.001,
            slope_deg: (slope_deg * 10.0).round() * 0.1,
            speed_m_s: (speed_m_s * 100.0).round() * 0.01,
            facing_yaw_rad: (facing_yaw_rad * 10_000.0).round() * 0.0001,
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
            combat: self.combat.take(),
            pbr_inventory: self.pbr_inventory.take(),
            shot_anchor: self.shot_anchor.map(|anchor| {
                use crate::showcase::shot::ShotAnchor;
                match anchor {
                    ShotAnchor::World => "world",
                    ShotAnchor::Road { .. } => "road",
                    ShotAnchor::Hero { .. }
                    | ShotAnchor::Squad { .. }
                    | ShotAnchor::Portrait { .. } => "hero",
                }
            }),
            animation_dt_s: self.animation_dt_s,
            regional_animation: &self.regional_animation,
            crowd: self.crowd.as_ref(),
            art_style: self.art_style.as_ref(),
            hp: sim.player.hp,
            max_hp: sim.player.max_hp,
            lake: self.lake.as_ref(),
            squad: &self.squad,
            road: self.road.as_ref(),
            ride: self.ride.as_ref(),
            shop: self.shop.as_ref(),
            anomalies,
        };
        let line = serde_json::to_string(&rec).map_err(|e| e.to_string())?;
        writeln!(writer, "{line}").map_err(|e| format!("write track frame {frame}: {e}"))?;
        if let Some(loco_w) = self.loco_writer.as_mut() {
            let loco_rec = LocoTelemetryFrameRecord {
                frame,
                tick: sim.tick,
                sample_source: source,
                sample_tick: reading.map(HeroTelemetry::tick),
                time_s: pose.map_or(sim.tick as f32 / 60.0, |s| s.time_s),
                gait_phase: pose.map_or(f32::from(sim.player.anim_phase) / 65_536.0, |s| {
                    s.gait_phase
                }),
                gait_state: pose.map_or_else(
                    || sim_loco_intent_to_sota(sim.player.loco_intent),
                    |s| s.gait_state,
                ),
                speed_mps: pose.map_or(speed_m_s, |s| s.speed_mps),
                real_slope_deg: slope_deg,
                footstep_events_count: self.loco_footstep_events_count,
                vat_mv_bit31_pct: self.loco_vat_mv_bit31_pct,
                skeleton: pose.map(|s| MeasuredPose {
                    gait_blend: s.gait_blend,
                    matched_clip: s.matched_clip,
                    stance_foot_slip_mm_per_frame: s.stance_foot_slip_mm,
                    stance_foot_slip_mm: s.stance_foot_slip_mm,
                    foot_ground_gap_mm: s.foot_ground_gap_mm,
                    foot_floor_sink_mm: s.foot_floor_sink_mm,
                    ankle_slope_err_deg: s.ankle_slope_err_deg,
                    pelvis_y_m: s.pelvis_y_m,
                    pelvis_yaw_deg: s.pelvis_yaw_deg,
                    thorax_yaw_deg: s.thorax_yaw_deg,
                    pelvis_thorax_corr: s.pelvis_thorax_corr,
                    l_knee_deg: s.l_knee_deg,
                    r_knee_deg: s.r_knee_deg,
                    knee_double_peak_deg: s.knee_double_peak_deg,
                    head_world_roll_deg: s.head_world_roll_deg,
                    centripetal_lean_deg: s.centripetal_lean_deg,
                    max_joint_pop_deg: s.max_joint_pop_deg,
                    skirt_flare_front_deg: s.skirt_flare_front_deg,
                    stance_mid_knee_deg: s.stance_mid_knee_deg,
                    sprint_elbow_flex_deg: s.sprint_elbow_flex_deg,
                    palm_inward_dot: s.palm_inward_dot,
                    turn_head_lead_deg: s.turn_head_lead_deg,
                    ankle_pitch_deg: s.ankle_pitch_deg,
                    rear_hip_ext_deg: s.rear_hip_ext_deg,
                    cadence_hz: s.cadence_hz,
                    shoulder_pitch_deg: s.shoulder_pitch_deg,
                    shoulder_abd_deg: s.shoulder_abd_deg,
                    clavicle_elev_deg: s.clavicle_elev_deg,
                    spine_pitch_deg: s.spine_pitch_deg,
                    spine_roll_deg: s.spine_roll_deg,
                    pelvis_drop_m: s.pelvis_drop_m,
                    hip_flex_deg: s.hip_flex_deg,
                    wrist_whip_deg: s.wrist_whip_deg,
                    l_elbow_flex_deg: s.l_elbow_flex_deg,
                    r_elbow_flex_deg: s.r_elbow_flex_deg,
                    offhand_counter_deg: s.offhand_counter_deg,
                }),
            };
            let loco_line = serde_json::to_string(&loco_rec).map_err(|e| e.to_string())?;
            writeln!(loco_w, "{loco_line}")
                .map_err(|e| format!("write loco telemetry frame {frame}: {e}"))?;
        }
        if let Some(battle_w) = self.battle_writer.as_mut() {
            let mut battle_rec = self.battle_bus_sample.take().unwrap_or_default();
            battle_rec.frame = frame;
            battle_rec.tick = sim.tick;
            if !self.battle_bus_populated
                || battle_rec.weapon_family.is_empty()
                || battle_rec.weapon_family == "none"
            {
                battle_rec.weapon_family = sim_weapon_family_str(sim.player_weapon_family());
            }
            if battle_rec.strike_phase == "none" && sim.player.strike_phase.is_active() {
                battle_rec.strike_phase = sim_strike_phase_str(sim.player.strike_phase);
            }
            if battle_rec.evade_phase == "none" && sim.player.evade_phase.is_active() {
                battle_rec.evade_dir = sim_evade_dir_str(sim.player.evade_dir);
                battle_rec.evade_phase = sim_evade_phase_str(sim.player.evade_phase);
            }
            if battle_rec.parry_phase == "none"
                && sim.player.parry_phase != jianghu_sim::ParryPhase::None
            {
                battle_rec.parry_phase = sim_parry_phase_str(sim.player.parry_phase);
            }
            if battle_rec.hitstop_ticks == 0 && sim.player.hitstop_ticks > 0 {
                battle_rec.hitstop_ticks = u16::from(sim.player.hitstop_ticks);
                battle_rec.hitstop_ms = f32::from(sim.player.hitstop_ticks) * (1000.0 / 60.0);
                battle_rec.hitstop_active = true;
            }
            if battle_rec.target_hit_react == "none" {
                let mut best_kind = jianghu_sim::HitReactKind::None;
                let mut best_ticks = 0u32;
                for idx in 0..sim.agents.tier0_count {
                    let hr = sim.agent_hit_react(idx);
                    if hr.is_active() && u32::from(hr.total_ticks) > best_ticks {
                        best_kind = hr.kind;
                        best_ticks = u32::from(hr.total_ticks);
                    }
                }
                if best_kind != jianghu_sim::HitReactKind::None {
                    battle_rec.target_hit_react = sim_hit_react_kind_str(best_kind);
                    battle_rec.target_hit_react_frames = best_ticks;
                }
            }
            battle_rec.ribbon_subsamples_per_frame = battle_rec
                .ribbon_subsamples_per_frame
                .max(self.battle_ribbon_subsamples);
            battle_rec.active_ribbon_emitters = battle_rec
                .active_ribbon_emitters
                .max(self.battle_ribbon_emitters);
            if !self.battle_bus_populated && battle_rec.foot_ground_gap_mm == 0.0 {
                battle_rec.foot_ground_gap_mm = (foot_gap_m.abs() * 1000.0 * 100.0).round() * 0.01;
            }
            serde_json::to_writer(&mut *battle_w, &battle_rec)
                .map_err(|e| format!("serialize battle telemetry frame {frame}: {e}"))?;
            battle_w
                .write_all(b"\n")
                .map_err(|e| format!("write battle telemetry frame {frame}: {e}"))?;
        }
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
        if let Some(mut lw) = self.loco_writer.take() {
            lw.flush()
                .map_err(|e| format!("flush loco telemetry: {e}"))?;
        }
        if let Some(mut bw) = self.battle_writer.take() {
            bw.flush()
                .map_err(|e| format!("flush battle telemetry: {e}"))?;
        }
        if let Some(outfit) = self.outfit.take() {
            let path = self.log_path.with_file_name("road_outfit.json");
            fs::write(&path, outfit.bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        self.finalized = true;
        println!(
            "[jianghu_track_qa] logged {} frames -> {} (loco -> {}, battle -> {}, ecology -> {}) | regions={} | biomes={} | elev={:.1}..{:.1}m | teleports={} | anomaly_frames={}",
            self.frames_logged,
            self.log_path.display(),
            self.loco_path.display(),
            self.battle_path.display(),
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
    fn subject_camera_remains_queryable_when_bokeh_switches_off() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let cam = world.spawn((Camera3d::default(), IsDefaultUiCamera)).id();
        let read = |camera: ShotView| (camera.single().is_ok(), Optics::record(&camera).is_some());
        assert_eq!(world.run_system_once(read).unwrap(), (true, false));
        world.entity_mut(cam).insert(crate::default_cinema_dof());
        assert_eq!(world.run_system_once(read).unwrap(), (true, true));
        world.entity_mut(cam).remove::<crate::DepthOfField>();
        assert_eq!(world.run_system_once(read).unwrap(), (true, false));
    }

    #[test]
    fn squad_frame_checks_the_performer_and_hero_between_keyframes() {
        use jianghu_sim::CompanionId::{LinWan, SuShusheng};
        let actor = |slot| SquadMark {
            slot,
            combo_ticks: 0,
            visible_in_any_view: 1,
            root_m: [0.; 3],
            wrists: [None; 2],
            jian: None,
            jian_in_any_view: None,
            guqin: None,
            chain: None,
            root_ndc: Some([0.0, -0.70, 0.01]),
            head_ndc: Some([0.2, 0.7, 0.01]),
            scenery: None,
        };
        let bad = |marks: &[SquadMark], partner| {
            let mut issues = Vec::new();
            check_squad_framing(marks, partner, &mut issues);
            issues
        };
        let mut cast = [actor(None), actor(Some(0)), actor(Some(1)), actor(Some(2))];
        assert!(bad(&cast, None).is_empty());
        assert_eq!(bad(&cast[..3], None), ["SHOT_SQUAD_CLIPPED(展捕头)"]);
        cast[1].head_ndc = Some([0., 0.83, 0.1]);
        assert!(bad(&cast, Some(SuShusheng)).is_empty());
        assert_eq!(bad(&cast, Some(LinWan)), ["SHOT_SQUAD_CLIPPED(林晚)"]);
        for p in [
            None,
            Some([0., 0., -0.2]),
            Some([f32::NAN, 0., 0.1]),
            Some([-1.04, 0., 0.1]),
        ] {
            cast[0].root_ndc = p;
            assert_eq!(bad(&cast, Some(SuShusheng)), ["SHOT_SQUAD_CLIPPED(hero)"]);
        }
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
        rec.combat = Some(combat::CombatSample::default());
        rec.shot_anchor = Some(crate::showcase::shot::ShotAnchor::World);
        rec.pbr_inventory = Some(crate::textures::PbrStartupInventory {
            disk_files: 4,
            procedural_fallbacks: 218,
            ..Default::default()
        });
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
        rec.shot_anchor = Some(crate::showcase::shot::ShotAnchor::follow_hero(&sim));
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
        assert!(r0["combat"]["cloth"].is_null());
        assert!(r0["combat"]["garment_pose"].is_null());
        for key in ["face", "fingers", "trousers", "lock_bend"] {
            assert!(r0["combat"].get(key).is_none());
        }
        assert!(r1.get("combat").is_none());
        assert_eq!(r0["shot_anchor"], "world");
        assert_eq!(r0["pbr_inventory"]["procedural_fallbacks"], 218);
        assert_eq!(r0["pbr_inventory"]["disk_files"], 4);
        assert!(r1.get("pbr_inventory").is_none());
        assert_eq!(r1["shot_anchor"], "hero");
        assert_eq!(
            r1["hero_box"],
            serde_json::json!([912.5, 480.0, 1007.5, 598.5])
        );
        let _ = fs::remove_dir_all(&scratch);
    }

    #[test]
    fn w15_track_qa_reports_real_rainbow_bridge_slope_and_writes_loco_telemetry_jsonl() {
        let scratch = std::env::temp_dir().join(format!(
            "jianghu-w15-loco-telemetry-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).unwrap();
        let log_path = scratch.join("track_log.jsonl");
        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());

        // Frame 0: on Rainbow Bridge ascending north ramp (`z = 12_000 mm`, slope ~ 29°),
        // without LocoTelemetryBus populated yet -> fallback MUST report real geometric slope!
        sim.player.x_mm = -4_400;
        sim.player.z_mm = 12_000;
        sim.player.elevation_mm = sim.scene.ground_height_mm(-4_400, 12_000);
        sim.player.vel_x_mm = 0;
        sim.player.vel_z_mm = 2_250;
        let bridge_slope = sample_real_local_slope_deg(&sim);
        assert!(
            (22.0..=34.0).contains(&bridge_slope),
            "Rainbow Bridge ramp slope must read ~29°, got {bridge_slope:.2}°"
        );

        let mut rec = LifetimeTrackRecorder::open(log_path.clone(), &Default::default()).unwrap();
        rec.sync_loco_buses(None, None);
        rec.record_frame(
            0,
            &sim,
            0.22,
            Vec3::new(-1.2, 2.2, 11.2),
            1.0,
            0.0,
            60.0,
            true,
            false,
            Some("loco_12"),
        )
        .unwrap();

        // Frame 1 has a fresh observation from both animation buses.
        sim.tick = 1;
        let mut loco_bus = crate::loco_sota::LocoTelemetryBus {
            vat_mv_bit31_pct: 100.0,
            ..Default::default()
        };
        loco_bus.record_hero_sample(crate::loco_sota::LocomotionTelemetrySample {
            tick: 1,
            time_s: 1.0 / 60.0,
            gait_phase: 0.25,
            gait_blend: 1.0,
            gait_state: crate::loco_sota::LocoIntent::Walk,
            matched_clip: crate::loco_sota::MotionClipKind::WalkFwd,
            speed_mps: 2.25,
            stance_foot_slip_mm: 0.42,
            foot_ground_gap_mm: 1.35,
            foot_floor_sink_mm: 0.12,
            real_slope_deg: 28.9,
            ankle_slope_err_deg: 1.15,
            pelvis_y_m: 0.836,
            pelvis_yaw_deg: 4.2,
            thorax_yaw_deg: -5.6,
            pelvis_thorax_corr: -0.92,
            l_knee_deg: 18.4,
            r_knee_deg: 7.2,
            knee_double_peak_deg: 11.2,
            head_world_roll_deg: 0.45,
            centripetal_lean_deg: 2.1,
            max_joint_pop_deg: 14.3,
            skirt_flare_front_deg: 11.8,
            stance_mid_knee_deg: 7.4,
            sprint_elbow_flex_deg: 86.5,
            palm_inward_dot: 0.82,
            turn_head_lead_deg: 24.5,
            ankle_pitch_deg: 29.5,
            rear_hip_ext_deg: 23.8,
            cadence_hz: 1.78,
            ..Default::default()
        });
        let mut step_bus = crate::loco_sota::LocoStepEventBus::default();
        step_bus.push_step(crate::loco_sota::LocomotionStepEvent {
            tick: 1,
            kind: crate::loco_sota::StepEventKind::HeelStrike,
            foot: crate::loco_sota::FootSide::Left,
            world_pos: Vec3::new(-4.4, 0.62, 12.0),
            impact_speed_mps: 2.25,
            surface: crate::loco_sota::FootSurface::Timber,
            on_stairs: false,
        });
        rec.sync_loco_buses(Some(&loco_bus), Some(&step_bus));
        rec.record_frame(
            1,
            &sim,
            0.22,
            Vec3::new(-1.2, 2.3, 12.0),
            1.0,
            0.0,
            60.0,
            true,
            false,
            None,
        )
        .unwrap();
        // A dash releases the skeleton but still senses the current bridge slope.
        sim.tick += 1;
        loco_bus.record_ground_only(sim.tick, 17.25);
        rec.sync_loco_buses(Some(&loco_bus), Some(&step_bus));
        rec.record_frame(2, &sim, 0.22, Vec3::ZERO, 1., 0., 60., true, false, None)
            .unwrap();

        // Reconnecting an old observation must never relabel a previous pose.
        sim.tick += 1;
        loco_bus.record_hero_sample(crate::loco_sota::LocomotionTelemetrySample {
            tick: 1,
            real_slope_deg: 0.25,
            ..Default::default()
        });
        rec.sync_loco_buses(Some(&loco_bus), Some(&step_bus));
        rec.record_frame(3, &sim, 0.22, Vec3::ZERO, 1., 0., 60., true, false, None)
            .unwrap();
        rec.finish_capture(4).unwrap();

        let track_raw = fs::read_to_string(&log_path).unwrap();
        let track_rows: Vec<serde_json::Value> = track_raw
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(track_rows.len(), 4);
        assert!(track_rows[0]["slope_deg"].as_f64().unwrap() >= 22.0);
        assert!((track_rows[2]["slope_deg"].as_f64().unwrap() - 17.25).abs() <= 0.06);
        assert!(track_rows[3]["slope_deg"].as_f64().unwrap() >= 22.0);
        assert!((track_rows[1]["slope_deg"].as_f64().unwrap() - 28.9).abs() < 0.11);
        assert!((track_rows[1]["foot_gap_m"].as_f64().unwrap() - 0.001).abs() < 0.001);
        assert!(track_rows[0]["facing_yaw_rad"].is_number());

        let loco_raw = fs::read_to_string(&rec.loco_path).unwrap();
        let loco_rows: Vec<serde_json::Value> = loco_raw
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(loco_rows.len(), 4);
        let l1 = &loco_rows[1];
        assert_eq!(l1["sample_source"], "skeleton");
        assert_eq!(l1["sample_tick"], 1);
        assert_eq!(loco_rows[2]["sample_source"], "ground");
        assert_eq!(loco_rows[2]["sample_tick"], 2);
        assert_eq!(loco_rows[2]["real_slope_deg"], 17.25);
        assert_eq!(loco_rows[2]["footstep_events_count"], 1);
        assert_eq!(loco_rows[2]["vat_mv_bit31_pct"], 100.0);
        for index in [0, 3] {
            assert_eq!(loco_rows[index]["sample_source"], "simulation");
            assert!(loco_rows[index]["sample_tick"].is_null());
            assert!(loco_rows[index]["real_slope_deg"].as_f64().unwrap() >= 22.0);
        }
        for i in [0, 2, 3] {
            for key in [
                "foot_ground_gap_mm",
                "matched_clip",
                "gait_blend",
                "pelvis_y_m",
                "pelvis_yaw_deg",
                "stance_foot_slip_mm",
            ] {
                assert!(
                    loco_rows[i].get(key).is_none(),
                    "unmeasured {key} in row {i}"
                );
            }
        }
        for key in [
            "frame",
            "stance_foot_slip_mm_per_frame",
            "stance_foot_slip_mm",
            "foot_ground_gap_mm",
            "real_slope_deg",
            "ankle_slope_err_deg",
            "pelvis_thorax_corr",
            "knee_double_peak_deg",
            "max_joint_pop_deg",
            "stance_mid_knee_deg",
            "sprint_elbow_flex_deg",
            "palm_inward_dot",
            "turn_head_lead_deg",
            "ankle_pitch_deg",
            "rear_hip_ext_deg",
            "cadence_hz",
            "gait_state",
            "footstep_events_count",
            "vat_mv_bit31_pct",
        ] {
            assert!(
                l1.get(key).is_some(),
                "loco_telemetry.jsonl missing required audit key `{key}`"
            );
        }
        assert_eq!(l1["frame"], 1);
        assert_eq!(l1["gait_state"], "walk");
        assert!((l1["pelvis_y_m"].as_f64().unwrap() - 0.836).abs() < 1e-6);
        assert_eq!(l1["footstep_events_count"], 1);
        assert_eq!(l1["vat_mv_bit31_pct"], 100.0);
        assert!((l1["stance_foot_slip_mm_per_frame"].as_f64().unwrap() - 0.42).abs() < 1e-4);
        assert!((l1["real_slope_deg"].as_f64().unwrap() - 28.9).abs() < 1e-4);
        assert!((l1["stance_mid_knee_deg"].as_f64().unwrap() - 7.4).abs() < 1e-4);
        assert!((l1["sprint_elbow_flex_deg"].as_f64().unwrap() - 86.5).abs() < 1e-4);
        assert!((l1["palm_inward_dot"].as_f64().unwrap() - 0.82).abs() < 1e-4);
        assert!((l1["turn_head_lead_deg"].as_f64().unwrap() - 24.5).abs() < 1e-4);
        assert!((l1["ankle_pitch_deg"].as_f64().unwrap() - 29.5).abs() < 1e-4);
        assert!((l1["rear_hip_ext_deg"].as_f64().unwrap() - 23.8).abs() < 1e-4);
        assert!((l1["cadence_hz"].as_f64().unwrap() - 1.78).abs() < 1e-4);
        let _ = fs::remove_dir_all(&scratch);
    }

    #[test]
    fn w15_track_qa_stuck_motion_threshold_scales_with_sim_dt_at_30fps_and_60fps() {
        assert_eq!(stuck_motion_threshold_mm(0), 10);
        assert_eq!(stuck_motion_threshold_mm(1), 10);
        assert_eq!(stuck_motion_threshold_mm(2), 20);
        assert_eq!(stuck_motion_threshold_mm(3), 30);
        assert_eq!(stuck_motion_threshold_mm(4), 40);
        assert_eq!(stuck_motion_threshold_mm(5), 45);
        assert_eq!(stuck_motion_threshold_mm(12), 45);

        let content = jianghu_core::ContentRegistry::default();
        let scratch =
            std::env::temp_dir().join(format!("jianghu_w15_stuck_dt_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).unwrap();

        let run_case = |label: &str, ticks_per_frame: u64, step_mm_per_frame: i32| -> u32 {
            let mut sim = SimWorld::new(42, 256, 32, &content);
            sim.player.x_mm = -4_400;
            sim.player.z_mm = 7_400;
            sim.player.elevation_mm = 0;
            sim.player.vel_y_mm = 0;
            let log_path = scratch.join(label).join("track_log.jsonl");
            let mut rec = LifetimeTrackRecorder::open(log_path, &Default::default()).unwrap();
            for frame in 0..30u32 {
                if frame > 0 {
                    sim.tick = sim.tick.saturating_add(ticks_per_frame);
                    sim.player.x_mm += step_mm_per_frame;
                }
                let cam = Vec3::new(
                    sim.player.x_mm as f32 * 0.001 - 0.95,
                    2.02,
                    sim.player.z_mm as f32 * 0.001 + 2.22,
                );
                rec.record_frame(
                    frame,
                    &sim,
                    0.20,
                    cam,
                    1.0,
                    0.0,
                    60.0 / ticks_per_frame.max(1) as f32,
                    true,
                    false,
                    None,
                )
                .unwrap();
            }
            rec.finish_capture(30).unwrap();
            rec.anomaly_frames
        };

        // 1. 60 fps (`1` tick/fr): smooth W15-1 Stroll (`1.45 m/s` = `24 mm/fr`) and Walk
        //    (`2.25 m/s` = `37 mm/fr`) must emit ZERO `STUCK_MOTION` anomalies!
        assert_eq!(run_case("stroll_60fps", 1, 24), 0);
        assert_eq!(run_case("walk_60fps", 1, 37), 0);

        // 2. 30 fps (`2` ticks/fr): smooth Stroll (`48 mm/fr`) and Walk (`75 mm/fr`) emit ZERO!
        assert_eq!(run_case("stroll_30fps", 2, 48), 0);
        assert_eq!(run_case("walk_30fps", 2, 75), 0);

        // 3. Genuine wall-blocked stall (`< 0.60 m/s`: `3 mm/fr` @ 60fps, `6 mm/fr` @ 30fps)
        //    MUST trigger `STUCK_MOTION` cleanly starting at frame 24 (`24..=29` = 6 frames)!
        assert_eq!(run_case("wall_stuck_60fps", 1, 3), 6);
        assert_eq!(run_case("wall_stuck_30fps", 2, 6), 6);

        let _ = fs::remove_dir_all(&scratch);
    }

    #[test]
    fn w15_track_qa_logs_millimeter_coords_without_60fps_cm_heading_quantization() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 256, 32, &content);
        let scratch = std::env::temp_dir().join(format!(
            "jianghu_w15_mm_precision_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).unwrap();
        let log_path = scratch.join("track_log.jsonl");
        let mut rec = LifetimeTrackRecorder::open(log_path.clone(), &Default::default()).unwrap();

        // Simulate smooth 60fps 1.49 m/s diagonal walk (~15 mm X, ~20 mm Z per tick) that used
        // to trigger a fake 45.0001° atan2(dx, dz) jump when x_m/z_m were rounded to 1 cm.
        // Include consecutive far-field samples from the scale of the
        // squad tour. The old double conversion logged 4597.9463 for 4597.945.
        let pts_mm = [
            (-3_770, 588),
            (-3_744, 603),
            (-3_726, 619),
            (1_600_027, 4_597_945),
            (1_600_028, 4_597_944),
            (1_600_029, 4_597_943),
        ];
        for (i, &(x_mm, z_mm)) in pts_mm.iter().enumerate() {
            sim.tick = 1_473 + i as u64;
            sim.player.x_mm = x_mm;
            sim.player.z_mm = z_mm;
            sim.player.elevation_mm = 0;
            rec.record_frame(
                i as u32,
                &sim,
                0.22,
                Vec3::new(-1.2, 2.3, 3.0),
                1.0,
                0.0,
                60.0,
                true,
                false,
                None,
            )
            .unwrap();
        }
        rec.finish_capture(pts_mm.len() as u32).unwrap();

        let rows: Vec<_> = fs::read_to_string(&log_path)
            .unwrap()
            .lines()
            .map(|line| {
                let row: serde_json::Value = serde_json::from_str(line).unwrap();
                (row["x_m"].as_f64().unwrap(), row["z_m"].as_f64().unwrap())
            })
            .collect();
        assert_eq!(rows.len(), pts_mm.len());
        for (&(x, z), (x_mm, z_mm)) in rows.iter().zip(pts_mm) {
            assert!((x * 1000. - f64::from(x_mm)).abs() < 1e-6);
            assert!((z * 1000. - f64::from(z_mm)).abs() < 1e-6);
        }
        let heading = |i: usize| {
            let (x, z) = rows[i];
            let (u, v) = rows[i + 1];
            (u - x).atan2(v - z).to_degrees()
        };
        let diff = ((heading(1) - heading(0) + 180.0).rem_euclid(360.0) - 180.0).abs();
        assert!(
            diff < 20.0,
            "60fps diagonal walk heading diff must stay well below 45 deg, got {diff:.2} deg"
        );
        let _ = fs::remove_dir_all(&scratch);
    }

    #[test]
    fn w16_track_qa_writes_battle_telemetry_jsonl_matching_battle_vfx_audit_schema() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 128, 16, &content);
        let scratch = std::env::temp_dir().join(format!(
            "jianghu_w16_battle_telemetry_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).unwrap();
        let log_path = scratch.join("track_log.jsonl");
        let mut rec = LifetimeTrackRecorder::open(log_path, &Default::default()).unwrap();

        // Frame 0: Live populated `BattleTelemetryBus` + `WeaponTrailTelemetry`
        let mut bus = crate::vfx::BattleTelemetryBus::default();
        bus.begin_frame(0, sim.tick);
        bus.record_motion_sample(
            "dadao",
            "active_strike",
            "left",
            "glide",
            "active_deflect",
            false,
            512.5,
            3,
            "stagger",
            18,
            14.2,
            1.85,
        );
        bus.record_vfx_emission(1);
        let trails = crate::vfx::trail::WeaponTrailTelemetry {
            active_emitter_count: 2,
            active_substeps_last_frame: 6,
            peak_tip_speed_mps: 14.2,
            total_emitted_spans: 24,
        };
        rec.sync_battle_buses(Some(&bus), Some(&trails), 0, sim.tick);
        rec.record_frame(
            0,
            &sim,
            0.21,
            Vec3::new(-4.0, 2.2, 9.0),
            1.0,
            0.0,
            60.0,
            true,
            false,
            Some("battle_09"),
        )
        .unwrap();

        // Frame 1: Fallback from authoritative SimWorld W16-1 combat state when bus is absent
        sim.tick += 1;
        sim.player.strike_phase = jianghu_sim::StrikePhase::FollowThrough;
        sim.player.evade_dir = jianghu_sim::EvadeDirection::Right;
        sim.player.evade_phase = jianghu_sim::EvadePhase::BrakeSettle;
        sim.player.parry_phase = jianghu_sim::ParryPhase::RiposteWindow;
        sim.player.hitstop_ticks = 4;
        rec.sync_battle_buses(None, Some(&trails), 1, sim.tick);
        rec.record_frame(
            1,
            &sim,
            0.21,
            Vec3::new(-4.0, 2.2, 9.0),
            1.0,
            0.0,
            60.0,
            false,
            false,
            None,
        )
        .unwrap();
        rec.finish_capture(2).unwrap();

        let raw = fs::read_to_string(&rec.battle_path).unwrap();
        let rows: Vec<serde_json::Value> = raw
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(rows.len(), 2);

        let r0 = &rows[0];
        for key in [
            "frame",
            "tick",
            "weapon_family",
            "strike_phase",
            "evade_dir",
            "evade_phase",
            "parry_phase",
            "static_scissor_lock",
            "blade_tip_ang_vel_dps",
            "hitstop_ticks",
            "hitstop_ms",
            "hitstop_active",
            "target_hit_react",
            "target_hit_react_frames",
            "instant_corpse_teleports",
            "frozen_apose_boss_hits",
            "ribbon_subsamples_per_frame",
            "active_ribbon_emitters",
            "vfx_onset_latency_frames",
            "houdini_vfx_events_count",
            "max_joint_pop_deg",
            "foot_ground_gap_mm",
        ] {
            assert!(
                r0.get(key).is_some(),
                "battle_telemetry.jsonl missing required audit key `{key}`"
            );
        }
        assert_eq!(r0["frame"], 0);
        assert_eq!(r0["weapon_family"], "dadao");
        assert_eq!(r0["strike_phase"], "active_strike");
        assert_eq!(r0["evade_dir"], "left");
        assert_eq!(r0["evade_phase"], "glide");
        assert_eq!(r0["parry_phase"], "active_deflect");
        assert_eq!(r0["static_scissor_lock"], false);
        assert_eq!(r0["hitstop_ticks"], 3);
        assert_eq!(r0["hitstop_active"], true);
        assert_eq!(r0["target_hit_react"], "stagger");
        assert_eq!(r0["target_hit_react_frames"], 18);
        assert_eq!(r0["ribbon_subsamples_per_frame"], 6);
        assert_eq!(r0["active_ribbon_emitters"], 2);
        assert_eq!(r0["vfx_onset_latency_frames"], 1);
        assert_eq!(r0["houdini_vfx_events_count"], 1);

        let r1 = &rows[1];
        assert_eq!(r1["frame"], 1);
        assert_eq!(r1["strike_phase"], "follow_through");
        assert_eq!(r1["evade_dir"], "right");
        assert_eq!(r1["evade_phase"], "brake_settle");
        assert_eq!(r1["parry_phase"], "riposte_window");
        assert_eq!(r1["hitstop_ticks"], 4);
        assert_eq!(r1["ribbon_subsamples_per_frame"], 6);
        let _ = fs::remove_dir_all(&scratch);
    }
}
