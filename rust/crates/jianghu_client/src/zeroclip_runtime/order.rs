use super::*;

/// The order of an ECS query changes when a mesh or a material is attached.
/// The solver rotates a budget through positions in a slice. Keep each root
/// with its pose until that slice has a repeatable order.
#[derive(Debug)]
pub(super) struct PendingRoot {
    pub(super) target: ResolvedEntityTarget,
    pub(super) input: CrowdActorInput,
    pub(super) rig_seed: u32,
}

impl PendingRoot {
    fn key(&self) -> (u8, usize, u32) {
        let group = match self.target.kind {
            ResolvedEntityKind::RegionalCitizen => 0,
            ResolvedEntityKind::NpcRoot { .. } => 1,
            ResolvedEntityKind::StandaloneHm08 => 2,
        };
        (group, self.target.index, self.rig_seed)
    }

    // Streamed rigs may share usize::MAX and reuse a phase. Order equal
    // slots by the actual solver inputs, excluding transient entity IDs.
    fn pose_key(&self) -> ([u32; 13], u8, bool, bool) {
        let a = &self.input;
        let p = a.position;
        let q = a.prev_position;
        (
            [
                p.x,
                p.z,
                p.y,
                q.x,
                q.z,
                q.y,
                a.yaw_rad,
                a.rig_scale,
                a.ground_y_m,
                a.sole_clearance_hint_mm,
                a.speed_mps,
                a.gait_phase_rad,
                self.target.base_y,
            ]
            .map(f32::to_bits),
            a.posture as u8,
            a.has_wide_robe,
            a.carrying_tray,
        )
    }
}

impl ZeroClipSolverState {
    pub(super) fn prepare_roots(&mut self) {
        self.pending.sort_unstable_by(|a, b| {
            a.key()
                .cmp(&b.key())
                .then_with(|| a.pose_key().cmp(&b.pose_key()))
        });
        self.inputs_scratch.clear();
        self.targets_scratch.clear();
        for (slot, root) in self.pending.drain(..).enumerate() {
            // This is a frame-local solver slot. Persistent history is keyed by Entity.
            let actor_id = u32::try_from(slot + 1).expect("too many visible actors");
            self.inputs_scratch.push(CrowdActorInput {
                actor_id,
                ..root.input
            });
            self.targets_scratch.push(root.target);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn idle_window_and_contact_hash_follow_residents_across_archetype_changes() {
        #[derive(Component)]
        struct Decoration;
        let sample = |reverse: bool, decorate: bool| {
            let mut app = App::new();
            app.add_plugins(ZeroClipRuntimePlugin);
            let mut residents = vec![];
            for k in 0..32 {
                let idx = if reverse { 31 - k } else { k };
                let moving = idx < 16;
                let entity = app
                    .world_mut()
                    .spawn((
                        NpcRoot {
                            idx,
                            base_scale: 1.,
                            is_wildling: false,
                        },
                        Transform::from_xyz(idx as f32 * 2., 0., 0.),
                        ZeroClipCrowdActorHint {
                            posture: if moving {
                                CrowdActorPosture::Walking
                            } else {
                                CrowdActorPosture::IdleStanding
                            },
                            speed_mps: if moving { 1.2 } else { 0. },
                            ground_y_m: 0.,
                            has_wide_robe: false,
                            carrying_tray: false,
                        },
                    ))
                    .id();
                residents.push((idx, entity));
            }
            let mut visits = Vec::new();
            for frame in 0..4 {
                if decorate && frame == 1 {
                    // Installing visual components migrates rows between archetypes.
                    for &(idx, entity) in &residents {
                        if idx % 3 == 0 {
                            app.world_mut().entity_mut(entity).insert(Decoration);
                        }
                    }
                }
                app.update();
                let world = app.world();
                let s = world.resource::<ZeroClipSolverState>();
                let tele = world.resource::<ZeroClipRuntimeTelemetry>();
                assert_eq!(
                    (tele.total_crowd_actors, tele.high_priority_actors),
                    (32, 16)
                );
                let mut checked = Vec::new();
                for ((target, input), result) in s
                    .targets_scratch
                    .iter()
                    .zip(&s.inputs_scratch)
                    .zip(&s.resolutions_scratch)
                {
                    let idx = world.get::<NpcRoot>(target.entity).unwrap().idx;
                    assert_eq!(target.index, idx);
                    assert_eq!(input.position.x, idx as f32 * 2.);
                    assert_eq!(input.actor_id, result.actor_id);
                    if result.was_resolved_this_tick {
                        checked.push(idx);
                    }
                }
                checked.sort_unstable();
                assert!(checked.starts_with(&(0..16).collect::<Vec<_>>()));
                assert_eq!(checked.len(), tele.resolved_actors as usize);
                visits.push((checked, tele.vertices_tested, tele.last_state_hash));
            }
            visits
        };
        let reference = sample(false, false);
        assert_eq!(reference[0].0.len(), 16);
        assert_eq!(reference[1].0.len(), 32);
        for (reverse, decorate) in [(true, false), (false, true), (true, true)] {
            let actual = sample(reverse, decorate);
            for (frame, (left, right)) in reference.iter().zip(actual).enumerate() {
                assert_eq!(
                    left, &right,
                    "tick {frame}, reversed={reverse}, decorated={decorate}"
                );
            }
        }
    }

    #[test]
    fn unindexed_travelers_with_shared_seeds_have_repeatable_slots() {
        let sample = |reverse: bool| {
            let mut app = App::new();
            app.add_plugins(ZeroClipRuntimePlugin);
            for k in 0..24 {
                let i = if reverse { 23 - k } else { k };
                app.world_mut().spawn((
                    Hm08NpcRig {
                        sim_idx: usize::MAX,
                        archetype: 1,
                        mood: 0,
                        active_clip: 0,
                        clip_time: 0.,
                        seed_phase: (i % 3) as f32,
                    },
                    Transform::from_xyz(i as f32, 0., 0.),
                    ZeroClipCrowdActorHint {
                        posture: CrowdActorPosture::IdleStanding,
                        speed_mps: 0.,
                        ground_y_m: 0.,
                        has_wide_robe: true,
                        carrying_tray: false,
                    },
                ));
            }
            app.update();
            let state = app.world().resource::<ZeroClipSolverState>();
            assert_eq!(state.resolutions_scratch.len(), 24);
            let positions: Vec<_> = state
                .resolutions_scratch
                .iter()
                .filter(|r| r.was_resolved_this_tick)
                .map(|r| r.resolved_position.x)
                .collect();
            assert_eq!(positions.len(), 16);
            (
                positions,
                app.world()
                    .resource::<ZeroClipRuntimeTelemetry>()
                    .last_state_hash,
            )
        };
        assert_eq!(sample(false), sample(true));
    }
}
