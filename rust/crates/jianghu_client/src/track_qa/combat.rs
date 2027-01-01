//! Read after transform and visibility propagation. The coat matrices and
//! mantle come from the frame submitted to the renderer.
mod mantle;
mod weapon;
use crate::{
    actors::{
        DrawnBlade,
        sleeves::{flow, pleats},
        yoke::{FittedCoat, STITCHES},
    },
    song_cloth::{CharacterClothTelemetry, CharacterGarmentCloth},
    sota_vfx::dispatch::{DispatchSample, DispatchView},
    sota_vfx::fractures::{FractureSample, FractureView},
    sota_vfx::plumes::{PlumeSample, PlumeView},
    vfx::trail::HeroSwordTrailState,
};
use bevy::{
    camera::visibility::RenderLayers,
    ecs::system::SystemParam,
    mesh::{
        VertexAttributeValues,
        morph::{MeshMorphWeights, MorphWeights},
        skinning::SkinnedMesh,
    },
    prelude::*,
};
use serde::Serialize;

type Edge = [[f32; 3]; STITCHES];

/// One row per recruited slot, even while its GLB is loading. Visibility
/// here records scene inheritance, not camera occlusion or pixel coverage.
#[derive(Serialize)]
struct CompanionSample {
    slot: usize,
    visible: bool,
    face: Option<[f32; 10]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tips: Option<[f32; 2]>,
}

#[derive(Serialize, Default)]
pub(crate) struct CombatSample {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    companions: Vec<CompanionSample>,
    lens: Option<crate::lighting::rooms::CombatLens>,
    exposure_ev100: Option<f32>,
    room_ev100: Option<f32>,
    fractures: Option<FractureSample>,
    plumes: Option<PlumeSample>,
    dispatch: Option<DispatchSample>,
    cloth: Option<CharacterClothTelemetry>,
    /// Same column order as shop.garment_pose, in skinned joint order.
    garment_pose: Option<Vec<[f32; 12]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    face: Option<[f32; 11]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    trousers: Option<[f32; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lock_bend: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fingers: Option<[f32; 2]>,
    /// Outside followed by inside, in world metres.
    mantle_edges: Option<[Edge; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mantle_surface: Option<mantle::Surface>,
    world_lights: usize,
    blade_length_m: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    weapon: Option<weapon::Frame>,
    ribbon_visible: bool,
}

type CoatData<'a> = (&'a SkinnedMesh, Option<&'a MeshMorphWeights>);

type TravelLayer = Or<(With<pleats::Pleats>, With<flow::Ties>)>;

#[derive(SystemParam)]
pub(crate) struct CombatView<'w, 's> {
    rig: Option<Res<'w, crate::CameraRig>>,
    room: Option<Res<'w, crate::interior_gi_m87::AfterlightGiState>>,
    exposure: Query<'w, 's, &'static bevy::camera::Exposure, crate::PlayCamera>,
    fractures: FractureView<'w, 's>,
    plumes: PlumeView<'w, 's>,
    dispatch: DispatchView<'w, 's>,
    cloth: Option<Res<'w, CharacterClothTelemetry>>,
    coats: Query<'w, 's, CoatData<'static>, With<FittedCoat>>,
    morphs: Query<'w, 's, &'static MorphWeights>,
    companions: Query<
        'w,
        's,
        (
            &'static crate::companion_render::CompanionActorVis,
            &'static InheritedVisibility,
            Option<&'static crate::actors::presence::Presence>,
        ),
    >,
    expression: Query<
        'w,
        's,
        (Entity, &'static crate::actors::presence::Presence),
        With<crate::actors::PlayerSkinnedRig>,
    >,
    layers: Query<'w, 's, (Entity, &'static Name, &'static MorphWeights), TravelLayer>,
    parents: Query<'w, 's, &'static ChildOf>,
    globals: Query<'w, 's, &'static GlobalTransform>,
    mantles: Query<
        'w,
        's,
        (
            &'static CharacterGarmentCloth,
            &'static Mesh3d,
            &'static InheritedVisibility,
        ),
    >,
    lamps: Query<
        'w,
        's,
        (
            &'static PointLight,
            &'static InheritedVisibility,
            Option<&'static RenderLayers>,
        ),
    >,
    meshes: Option<Res<'w, Assets<Mesh>>>,
    blade: DrawnBlade<'w, 's>,
    ribbon: Query<'w, 's, &'static InheritedVisibility, With<HeroSwordTrailState>>,
}

impl CombatView<'_, '_> {
    // Tied hair and the two cloth layers are driven independently. Follow
    // the player root even if another resident uses the same fitted mesh.
    fn clothing(&self) -> (Option<[f32; 2]>, Option<[f32; 3]>) {
        let Ok((hero, _)) = self.expression.single() else {
            return (None, None);
        };
        let mut trousers = None;
        let mut lock_bend = None;
        for (id, name, weights) in &self.layers {
            if !self
                .parents
                .iter_ancestors(id)
                .any(|ancestor| ancestor == hero)
            {
                continue;
            }
            let name = name.as_str();
            if name == flow::NODE {
                lock_bend = weights.weights().try_into().ok();
            } else if pleats::travel_layer(name) == Some(1) {
                trousers = weights.weights().try_into().ok();
            }
        }
        (trousers, lock_bend)
    }

    pub(crate) fn sample(&mut self, sim: &jianghu_sim::SimWorld) -> CombatSample {
        let world = RenderLayers::layer(0);
        let world_lights = self
            .lamps
            .iter()
            .filter(|(lamp, vis, layers)| {
                lamp.intensity > 0. && vis.get() && layers.is_none_or(|l| l.intersects(&world))
            })
            .count();
        let coat = self.coats.single().ok();
        let (mantle_edges, mantle_surface) = self
            .mantle(coat.and_then(|(_, m)| m))
            .map(|(edges, surface)| (Some(edges), surface))
            .unwrap_or_default();
        let garment_pose = coat.and_then(|(skin, _)| {
            skin.joints
                .iter()
                .map(|&e| self.globals.get(e).ok().map(|g| g.affine().to_cols_array()))
                .collect()
        });
        let seen = self
            .meshes
            .as_deref()
            .and_then(|meshes| self.blade.observed(meshes));
        let blade_length_m = seen.as_ref().map(|d| d.grip.translation().distance(d.tip));
        let weapon = weapon::Frame::read(
            sim.combat_physics_snapshot(),
            sim.weapon_contacts(),
            seen,
            |agent| self.blade.opponent(self.meshes.as_deref()?, agent),
        );
        let (trousers, lock_bend) = self.clothing();
        let body = self
            .expression
            .single()
            .ok()
            .and_then(|(_, face)| face.displayed_body(&self.morphs));
        let companions = sim
            .companion_squad
            .members
            .iter()
            .enumerate()
            .filter(|(_, m)| m.recruited)
            .map(|(slot, _)| {
                let actor = self.companions.iter().find(|(a, _, _)| a.idx == slot);
                let visible = actor.is_some_and(|(_, visibility, _)| visibility.get());
                let body = actor.and_then(|(_, _, face)| face?.displayed_companion(&self.morphs));
                CompanionSample {
                    slot,
                    visible,
                    face: body.and_then(|w| w.get(..10)?.try_into().ok()),
                    tips: body
                        .filter(|w| w.len() == 20)
                        .and_then(|w| w.get(10..12)?.try_into().ok()),
                }
            })
            .collect();
        CombatSample {
            companions,
            lens: self.rig.as_ref().map(|rig| rig.combat_lens),
            exposure_ev100: self.exposure.single().ok().map(|ev| ev.ev100),
            room_ev100: self.room.as_ref().map(|room| room.calibrated_ev100),
            fractures: self.fractures.sample(self.meshes.as_deref()),
            plumes: self.plumes.sample(),
            dispatch: self.dispatch.sample(),
            cloth: self.cloth.as_deref().copied(),
            garment_pose,
            face: body.and_then(|w| w.get(..11)?.try_into().ok()),
            fingers: body.and_then(|w| w.get(11..)?.try_into().ok()),
            trousers,
            lock_bend,
            mantle_edges,
            mantle_surface,
            world_lights,
            blade_length_m,
            weapon,
            ribbon_visible: self.ribbon.single().is_ok_and(|v| v.get()),
        }
    }
}
