//! Reconstruct a short costume study from an M38 recording. Skin matrices
//! and rigid placements use the same root-local frame before height and yaw.
//! Only the five rigid meshes are saved here, once per take. The skin and
//! its morph deltas already live in the citizen GLB.
use super::{LifetimeTrackRecorder, ShotView};
use crate::chargen_v2::{Live72JBoneRig, ResidentDnaComponent};
use crate::open_road_render::{RoadTravelerPropVis, RoadTravelerVis};
use bevy::{mesh::VertexAttributeValues, prelude::*};
use jianghu_world::spec_plane::fnv1a_64;
use serde::Serialize;

const PIECES: [&str; 5] = ["pole", "back", "front", "rattle", "hat"];

#[derive(Serialize)]
struct Rigid<'a> {
    name: &'static str,
    vertices: &'a [[f32; 3]],
    colours: Option<&'a [[f32; 4]]>,
    indices: Vec<usize>,
}

impl<'a> Rigid<'a> {
    fn read(name: &'static str, mesh: &'a Mesh) -> Option<Self> {
        use VertexAttributeValues::{Float32x3, Float32x4};
        let Float32x3(vertices) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)? else {
            return None;
        };
        if mesh.primitive_topology() != bevy::mesh::PrimitiveTopology::TriangleList {
            return None;
        }
        let colours = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(Float32x4(c)) => Some(c.as_slice()),
            _ => None,
        };
        let indices = mesh
            .indices()
            .map_or_else(|| (0..vertices.len()).collect(), |ix| ix.iter().collect());
        Some(Self {
            name,
            vertices,
            colours,
            indices,
        })
    }
}

#[derive(Serialize)]
struct Outfit<'a> {
    model_fnv64: String,
    pieces: Vec<Rigid<'a>>,
}

pub(super) struct Frozen {
    ids: [AssetId<Mesh>; 5],
    pub bytes: Vec<u8>,
    fingerprint: String,
}

impl Frozen {
    fn freeze(ids: [AssetId<Mesh>; 5], meshes: &Assets<Mesh>) -> Option<Self> {
        let pieces = PIECES
            .into_iter()
            .zip(ids)
            .map(|(name, id)| Rigid::read(name, meshes.get(id)?))
            .collect::<Option<_>>()?;
        let path = crate::chargen_v2::resolve_song_citizen_72j_rig_path()?;
        let model_fnv64 = format!("{:016x}", fnv1a_64(&std::fs::read(path).ok()?));
        let bytes = serde_json::to_vec(&Outfit {
            model_fnv64,
            pieces,
        })
        .ok()?;
        let fingerprint = format!("{:016x}", fnv1a_64(&bytes));
        Some(Self {
            ids,
            bytes,
            fingerprint,
        })
    }
}

#[derive(Serialize)]
struct Pose {
    outfit_fnv64: String,
    // Flattened Affine3A columns, in skin order then PIECES order.
    joints: Vec<[f32; 12]>,
    props: [[f32; 12]; 5],
}

fn placed<T>(parts: [Option<T>; 5]) -> Option<[T; 5]> {
    let [a, b, c, d, e] = parts;
    Some([a?, b?, c?, d?, e?])
}

/// Actual skinned carrier and prop anchors. Visibility here refers to
/// a Bevy view. The recorded image is needed to check occlusion in the shot.
#[derive(Serialize)]
pub(super) struct RoadMark {
    costume: Option<Pose>,
    id: u8,
    height_mm: u16,
    scale: [f32; 3],
    joints: usize,
    fingers: usize,
    visible_in_any_view: usize,
    weights: Option<[f32; 8]>,
    // Observe the current render data, independently of the DNA lookup.
    jaw_scale: Option<[f32; 3]>,
    skin_mips: Option<u32>,
    // Outer silk and collar, each in colour, normal, surface order.
    silk_mips: [[Option<u32>; 3]; 2],
    hair_rgb: Option<[f32; 3]>,
    root_m: [f32; 3],
    head_ndc: Option<[f32; 3]>,
    // Root-local coordinates before stature and yaw. Used to check the
    // loaded shoulder height and compare it with the pole as he walks.
    shoulder: Option<[f32; 3]>,
    hand: Option<[f32; 3]>,
    pole: Option<[f32; 3]>,
    baskets: [Option<[f32; 3]>; 2],
    // Gaps in world millimetres after propagation. Zero is a seated
    // grip or knot. Absent means a required socket was missing.
    grip_gap_mm: Option<f32>,
    knot_gaps_mm: [Option<f32>; 2],
    rattle_gap_mm: Option<f32>,
    drum_center: Option<[f32; 3]>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn sample_road(
    time: Res<Time>,
    director: Option<Res<crate::showcase::ShowcaseDirector>>,
    mut recorder: Option<ResMut<LifetimeTrackRecorder>>,
    camera: ShotView,
    travelers: Query<(
        Entity,
        &RoadTravelerVis,
        &ResidentDnaComponent,
        Option<&Live72JBoneRig>,
    )>,
    traveler_props: Query<&RoadTravelerPropVis>,
    children: Query<&Children>,
    globals: Query<&GlobalTransform>,
    drawings: Query<(&Mesh3d, &InheritedVisibility)>,
    meshes: Res<Assets<Mesh>>,
    skins: Query<(
        &bevy::mesh::skinning::SkinnedMesh,
        &ViewVisibility,
        Option<&MeshMaterial3d<StandardMaterial>>,
    )>,
    materials: Res<Assets<StandardMaterial>>,
    images: Res<Assets<Image>>,
    names: Query<(&Name, Option<&MorphWeights>)>,
) {
    let Some(track) = recorder.as_mut() else {
        return;
    };
    if time.delta().is_zero() || track.finalized {
        return;
    }
    let project = |point: Vec3| super::projection(&camera, point);
    track.road = None;
    if let Some(crate::showcase::shot::ShotAnchor::Road { id, .. }) =
        director.as_deref().map(|d| d.shot_anchor)
        && let Some((entity, _, dna, rig)) = travelers.iter().find(|(_, t, ..)| t.id == id)
        && let Ok(root) = globals.get(entity)
    {
        use crate::open_road_render::RoadTravelerPropKind as Prop;
        let inverse = root.affine().inverse();
        let local = |entity: Entity| {
            let point = inverse.transform_point3(globals.get(entity).ok()?.translation());
            point.is_finite().then(|| point.to_array())
        };
        let mut mark = RoadMark {
            id,
            costume: None,
            height_mm: dna.dna.height_mm,
            scale: root.to_scale_rotation_translation().0.to_array(),
            joints: 0,
            fingers: rig.map_or(0, |r| r.fingers.iter().flatten().count()),
            visible_in_any_view: 0,
            weights: None,
            jaw_scale: None,
            skin_mips: None,
            silk_mips: [[None; 3]; 2],
            hair_rgb: None,
            root_m: root.translation().to_array(),
            head_ndc: rig
                .and_then(|r| r.head)
                .and_then(|h| globals.get(h).ok())
                .and_then(|tf| project(tf.translation())),
            shoulder: rig.and_then(|r| r.arm_r).and_then(local),
            hand: rig.and_then(|r| r.hand_r).and_then(local),
            pole: None,
            baskets: [None; 2],
            grip_gap_mm: None,
            knot_gaps_mm: [None; 2],
            rattle_gap_mm: None,
            drum_center: None,
        };
        use crate::open_road_render::pannier;
        let mut pole = None;
        let mut ends = [None; 2];
        let mut pieces = [None, None, None, None, dna.headgear_entity];
        let mut joints = None;
        for child in children.iter_descendants(entity) {
            if let Ok((skin, visibility, handle, ..)) = skins.get(child) {
                if skin.joints.len() == 72 {
                    joints = Some(skin.joints.as_slice());
                }
                mark.joints = mark.joints.max(skin.joints.len());
                mark.visible_in_any_view += usize::from(visibility.get());
                if let Ok((label, _)) = names.get(child)
                    && let Some(mat) = handle.and_then(|h| materials.get(h.0.id()))
                {
                    let levels = |slot: &Option<Handle<Image>>| {
                        slot.as_ref()
                            .and_then(|t| images.get(t))
                            .map(|img| img.texture_descriptor.mip_level_count)
                    };
                    if label.as_str().ends_with(".SongSkinPBR") {
                        mark.skin_mips = levels(&mat.base_color_texture);
                    } else if let Some(i) = [".SongOuterSilkRobePBR", ".SongInnerCollarSashPBR"]
                        .iter()
                        .position(|&suffix| label.as_str().ends_with(suffix))
                    {
                        mark.silk_mips[i] = [
                            &mat.base_color_texture,
                            &mat.normal_map_texture,
                            &mat.metallic_roughness_texture,
                        ]
                        .map(levels);
                    } else if label.as_str().ends_with(".SongHairCoiffurePBR") {
                        let rgb = mat.base_color.to_linear();
                        mark.hair_rgb = Some([rgb.red, rgb.green, rgb.blue]);
                    }
                }
            }
            if names.get(child).is_ok_and(|(n, _)| n.as_str() == "Jaw")
                && let Some(head) = rig.and_then(|r| r.head)
                && let (Ok(parent), Ok(jaw)) = (globals.get(head), globals.get(child))
            {
                let relative = parent.affine().inverse() * jaw.affine();
                mark.jaw_scale = Some(relative.to_scale_rotation_translation().0.to_array());
            }
            if let Ok((_, Some(morph))) = names.get(child)
                && let Ok(weights) = morph.weights().try_into()
            {
                mark.weights = Some(weights);
            }
            if let Ok(prop) = traveler_props.get(child) {
                match prop.kind {
                    Prop::CarryingPole => {
                        pieces[0] = Some(child);
                        pole = globals.get(child).ok();
                        mark.pole = local(child);
                    }
                    Prop::PeddlerBasket { side_z } => {
                        let i = usize::from(side_z > 0);
                        pieces[1 + i] = Some(child);
                        ends[i] = globals.get(child).ok();
                        mark.baskets[i] = local(child);
                    }
                    Prop::RattleDrum => {
                        if let Some(hand) =
                            rig.and_then(|r| r.hand_l).and_then(|h| globals.get(h).ok())
                            && let Ok(drum) = globals.get(child)
                            && prop.socketed_to_bone
                        {
                            pieces[3] = Some(child);
                            mark.drum_center = Some(
                                inverse
                                    .transform_point3(drum.transform_point(pannier::DRUM_CENTER))
                                    .to_array(),
                            );
                            mark.rattle_gap_mm = Some(
                                1000.
                                    * hand
                                        .transform_point(pannier::LEFT_GRIP)
                                        .distance(drum.translation()),
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(bamboo) = pole {
            let gap_mm = |a: Vec3, b: Vec3| {
                let mm = 1000. * a.distance(b);
                mm.is_finite().then_some(mm)
            };
            if let Some(hand) = rig.and_then(|r| r.hand_r).and_then(|h| globals.get(h).ok()) {
                mark.grip_gap_mm = gap_mm(
                    hand.transform_point(pannier::PALM),
                    bamboo.transform_point(pannier::grip()),
                );
            }
            for (i, side) in [-1, 1].into_iter().enumerate() {
                if let Some(basket) = ends[i] {
                    mark.knot_gaps_mm[i] = gap_mm(
                        basket.transform_point(pannier::KNOT),
                        bamboo.transform_point(pannier::notch(side)),
                    );
                }
            }
        }
        // Every piece must be bound and visible in the hierarchy. Missing
        // data stays missing and cannot be filled with a previous pose.
        mark.costume = (|| {
            let joint_entities = joints?;
            let pieces = placed(pieces)?;
            let ids = placed(pieces.map(|child| {
                let (mesh, visibility) = drawings.get(child).ok()?;
                visibility.get().then_some(mesh.id())
            }))?;
            if track.outfit.is_none() {
                track.outfit = Frozen::freeze(ids, &meshes);
            }
            let outfit = track.outfit.as_ref().filter(|o| o.ids == ids)?;
            let frame = |e| {
                let a = inverse * globals.get(e).ok()?.affine();
                a.is_finite().then(|| a.to_cols_array())
            };
            Some(Pose {
                outfit_fnv64: outfit.fingerprint.clone(),
                joints: joint_entities
                    .iter()
                    .copied()
                    .map(frame)
                    .collect::<Option<_>>()?,
                props: placed(pieces.map(frame))?,
            })
        })();
        track.road = Some(mark);
    }
}
