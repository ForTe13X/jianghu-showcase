//! Compare the rider and mount on the same frame after transform propagation.
//! Reuse the original packed meshes for the offline fit. No vertices or
//! textures are copied per frame, and this system is absent from live play.
use super::{LifetimeTrackRecorder, world_palette};
use crate::{
    LaunchConfig, SimRes,
    actors::{HorseMountVisual, PlayerSkinnedRig},
    showcase::ShowcaseKind,
};
use bevy::{mesh::skinning::SkinnedMesh, prelude::*};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(super) struct Ride {
    index: u8,
    speed_mm_s: i32,
    phase: u16,
    contacts: [u16; 4],
    stance: [u16; 4],
    morphs: BTreeMap<String, Vec<f32>>,
    model_fnv64: [String; 2],
    ground: [f32; 12],
    horse: Option<Vec<[f32; 12]>>,
    rider: Option<Vec<[f32; 12]>>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sample_ride(
    cfg: Res<LaunchConfig>,
    sim: Res<SimRes>,
    time: Res<Time>,
    recorder: Option<ResMut<LifetimeTrackRecorder>>,
    mounts: Query<(Entity, &HorseMountVisual, &GlobalTransform)>,
    riders: Query<Entity, With<PlayerSkinnedRig>>,
    children: Query<&Children>,
    globals: Query<&GlobalTransform>,
    skins: Query<&SkinnedMesh>,
    shapes: Query<(&Name, &MorphWeights)>,
    mut sources: Local<Option<[String; 2]>>,
) {
    let Some(mut track) = recorder else { return };
    if !matches!(cfg.showcase, Some(ShowcaseKind::ContinentCharactersM38))
        || time.delta().is_zero()
        || track.finalized
    {
        return;
    }
    track.ride = None;
    let Some(index) = sim.0.player.mounted_horse_idx else {
        return;
    };
    let Some(h) = sim.0.horse_mounts.get(usize::from(index)) else {
        return;
    };
    let Some((horse, _, ground)) = mounts.iter().find(|(_, v, _)| v.idx == usize::from(index))
    else {
        return;
    };
    let palette = |root: Entity, n: usize| {
        let skin = children
            .iter_descendants(root)
            .filter_map(|id| skins.get(id).ok())
            .find(|s| s.joints.len() == n)?;
        world_palette(skin, &globals)
    };
    let models = sources.get_or_insert_with(|| {
        let base = cfg.repo_root.join("rust/assets/models");
        [
            "song_warhorse.glb",
            "m38_chars/song_hero_xingzhe_27j_fit.glb",
        ]
        .map(|path| {
            std::fs::read(base.join(path))
                .map(|bytes| format!("{:016x}", jianghu_world::spec_plane::fnv1a_64(&bytes)))
                .unwrap_or_default()
        })
    });
    let rider = riders.single().ok();
    // A face blink, bent topknot and split robe can all change
    // independently. Copy just the weights, in per-mesh target order.
    let morphs = rider
        .into_iter()
        .flat_map(|root| children.iter_descendants(root))
        .filter_map(|id| shapes.get(id).ok())
        .filter_map(|(name, w)| {
            let label = name.as_str().strip_prefix("song_hero_xingzhe_27j_")?;
            Some((label.to_owned(), w.weights().to_vec()))
        })
        .collect();
    track.ride = Some(Ride {
        morphs,
        index,
        speed_mm_s: h.speed_mm_s,
        phase: h.gallop_phase_u16,
        contacts: jianghu_sim::sim::SimHorseMount::HOOF_CONTACT,
        stance: jianghu_sim::sim::SimHorseMount::HOOF_STANCE,
        model_fnv64: models.clone(),
        ground: ground.affine().to_cols_array(),
        horse: palette(horse, 19),
        rider: rider.and_then(|id| palette(id, 27)),
    });
}
