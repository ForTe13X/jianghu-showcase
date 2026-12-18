//! Recheck the body at the propagated root. The solver may have pushed an
//! individual probe away from a table without ever moving the visible limb.
use super::{
    CrowdActorInput, CrowdZeroClipScene, ResolvedEntityKind, ResolvedEntityTarget,
    ZeroClipSolverState, to_zc_vec3,
};
use bevy::prelude::*;
use jianghu_world::SkinnedVertexKind;
use serde::Serialize;

#[derive(Default, Serialize)]
pub(crate) struct Presented {
    sampled: u32,
    missing: u32,
    // One deepest overlap per affected root, including actors beyond the
    // counter camera. Empty when the analytic probes are clear.
    hits: Vec<Hit>,
}

#[derive(Serialize)]
struct Hit {
    group: &'static str,
    index: usize,
    root_mm: [i32; 3],
    probe_mm: [i32; 3],
    part: &'static str,
    solid: &'static str,
    obstacle: u32,
    depth_mm: f32,
    // A missing or unprocessed result cannot establish a clear pose.
    solver_mm: Option<f32>,
}

impl Presented {
    pub(crate) fn observe(
        scene: &CrowdZeroClipScene,
        state: &ZeroClipSolverState,
        transforms: &Query<&GlobalTransform>,
    ) -> Self {
        let mut record = Self::default();
        for (i, target) in state.targets_scratch.iter().enumerate() {
            let Some(input) = state.inputs_scratch.get(i) else {
                record.missing += 1;
                continue;
            };
            let result = state
                .resolutions_scratch
                .get(i)
                .filter(|r| r.actor_id == input.actor_id && r.was_resolved_this_tick)
                .map(|r| r.residual_penetration_mm);
            record.inspect(
                scene,
                target,
                *input,
                transforms.get(target.entity).ok(),
                result,
            );
        }
        record
    }

    fn inspect(
        &mut self,
        scene: &CrowdZeroClipScene,
        target: &ResolvedEntityTarget,
        mut input: CrowdActorInput,
        global: Option<&GlobalTransform>,
        solver_mm: Option<f32>,
    ) {
        let Some(pose) = global.filter(|g| g.affine().is_finite()) else {
            self.missing += 1;
            return;
        };
        let forward = pose.affine().matrix3.z_axis;
        if forward.x.hypot(forward.z) <= 1e-6 {
            self.missing += 1;
            return;
        }
        // Keep the solver's rig scale, gait, tray and posture as supplied.
        // Replace the raw pose with the world-space root actually presented.
        input.position = to_zc_vec3(pose.translation());
        input.yaw_rad = forward.x.atan2(forward.z);
        self.sampled += 1;
        let Some(hit) = scene.deepest_overlap(&input) else {
            return;
        };
        let p = hit.centre;
        let mm = |v: Vec3| (1000. * v).round().as_ivec3().to_array();
        self.hits.push(Hit {
            group: match target.kind {
                ResolvedEntityKind::NpcRoot { .. } => "agent",
                ResolvedEntityKind::RegionalCitizen => "citizen",
                ResolvedEntityKind::StandaloneHm08 => "rig",
            },
            index: target.index,
            root_mm: mm(pose.translation()),
            probe_mm: mm(Vec3::new(p.x, p.y, p.z)),
            part: match hit.part {
                SkinnedVertexKind::Torso => "torso",
                SkinnedVertexKind::Knee => "knee",
                SkinnedVertexKind::HeelSole => "sole",
                SkinnedVertexKind::Elbow => "elbow",
                SkinnedVertexKind::RobeHem => "hem",
                SkinnedVertexKind::CarriedTrayBowl => "tray",
            },
            solid: hit.label,
            obstacle: hit.obstacle_id,
            depth_mm: hit.depth_mm,
            solver_mm,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_world::{CrowdActorPosture, ZeroClipVec3};

    #[test]
    fn qinghe_observes_the_actual_root_and_counts_an_unavailable_transform() {
        let mut builder = CrowdZeroClipScene::builder();
        builder.add_box_aabb(
            "table",
            ZeroClipVec3::new(3.4, 0.2, -0.5),
            ZeroClipVec3::new(4.6, 1.3, 0.5),
            false,
        );
        let scene = builder.build();
        let mut record = Presented::default();
        let input = CrowdActorInput {
            actor_id: 9,
            position: ZeroClipVec3::ZERO,
            prev_position: ZeroClipVec3::ZERO,
            yaw_rad: 0.,
            rig_scale: 1.,
            ground_y_m: 0.,
            sole_clearance_hint_mm: 0.55,
            speed_mps: 0.,
            gait_phase_rad: 0.,
            posture: CrowdActorPosture::IdleStanding,
            has_wide_robe: true,
            carrying_tray: false,
        };
        let target = ResolvedEntityTarget {
            entity: Entity::PLACEHOLDER,
            index: 61,
            base_y: 0.,
            kind: ResolvedEntityKind::NpcRoot { child_hm08: None },
        };
        let clear = GlobalTransform::IDENTITY;
        let inside = GlobalTransform::from_translation(Vec3::X * 4.);
        for pose in [None, Some(&clear), Some(&inside)] {
            record.inspect(&scene, &target, input, pose, Some(0.));
        }
        assert_eq!(
            (record.sampled, record.missing, record.hits.len()),
            (2, 1, 1)
        );
        let hit = &record.hits[0];
        assert_eq!((hit.group, hit.index), ("agent", 61));
        assert_eq!(hit.root_mm, [4000, 0, 0]);
        assert_eq!(hit.solid, "table");
        assert!(hit.depth_mm > 100.);
        assert_eq!(hit.solver_mm, Some(0.));
        assert_eq!(input.position.x, 0.);
    }
}
