//! Predict in the moving frame of each fighter. Positions stay in
//! world millimetres so the last published edges still begin the sweep.
use super::*;

impl CombatPhysicsV2State {
    pub(super) fn predict(
        &mut self,
        targets: &[DuelistTargetPose],
        motion: &[Motion],
        use_simd: bool,
    ) {
        let mut offsets = [0; MAX_LAYER_A_BODIES * 3];
        let mut velocities = [0; MAX_LAYER_A_BODIES * 3];
        let bodies = &mut self.bodies[..targets.len() * BODIES_PER_DUELIST];
        for (b, v) in bodies.iter().zip(velocities.chunks_exact_mut(3)) {
            v.copy_from_slice(&b.relative_mm_s);
        }
        integrate_bodies_48_q16(&mut offsets, &velocities, use_simd);

        for (d, rig) in bodies.chunks_exact_mut(BODIES_PER_DUELIST).enumerate() {
            if motion[d] == Motion::Enter {
                continue;
            }
            // A stair, a dash or a push can change the root position
            // independently of the character's commanded velocity.
            let shift = vec_sub(targets[d].root_pos_mm, self.snapshot.duelists[d].pos_mm);
            for (slot, body) in rig.iter_mut().enumerate() {
                let k = (d * BODIES_PER_DUELIST + slot) * 3;
                let delta = [offsets[k], offsets[k + 1], offsets[k + 2]];
                body.pos_mm = vec_add(vec_add(body.pos_mm, shift), delta);
                body.relative_mm_s = vec_scale_div(delta, 60, 1);
            }
        }
    }
}

impl RigidBody6D {
    pub(super) fn correct(&mut self, displacement_um: [i64; 3]) {
        // The implicit correction is the residual after prediction.
        // Reusing that residual as velocity makes the hand reverse
        // every other tick. Keep the net motion in the root frame.
        let step = displacement_um.map(|x| ((x + x.signum() * 500) / 1000) as i32);
        self.pos_mm = vec_add(self.pos_mm, step);
        self.relative_mm_s = vec_add(self.relative_mm_s, vec_scale_div(step, 60, 1))
            .map(|v| v.clamp(-55_000, 55_000));
    }
}
