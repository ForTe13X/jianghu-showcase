//! Limit a change of guard in the fighter's moving frame. Start from
//! the published weapon so a reversal needs no separate animation clock.
use super::*;

fn passive(guard: GuardStanceV2) -> bool {
    matches!(
        guard,
        GuardStanceV2::CenterGuard
            | GuardStanceV2::VomTagHigh
            | GuardStanceV2::AlberLow
            | GuardStanceV2::SideLeft
            | GuardStanceV2::SideRight
    )
}

impl DuelistTargetPose {
    pub(super) fn finish(
        &mut self,
        prior: &SimCombatPhysicsSnapshot,
        swing: &stroke::Sweep,
        clock: Clock,
        cmd: ValidatedCombatCommand,
    ) {
        self.attack_phase_bps = swing.attack;
        // Losing a slot cancels authority immediately. An ordinary
        // fighter still has to move the blade through the space
        // between the two stances. Recoil can turn as quickly as
        // an attack while its attack phase drops to zero immediately.
        if self.agent_idx >= 0 {
            if self.guard != GuardStanceV2::ShoveImpulse
                && let Some(old) = prior.duelists[..prior.active_duelist_count as usize]
                    .iter()
                    .find(|d| self.motion(d) == Motion::Continue)
                && !old.in_ragdoll
            {
                let urgent = swing.travel != 0 || matches!(clock, Clock::Stop);
                self.change_guard(old, if urgent { 2 } else { 1 });
            }
            return;
        }
        if !matches!(clock, Clock::Free)
            || swing.travel != 0
            || swing.attack != 0
            || !passive(self.guard)
            || cmd.intent().commit_mask_u8 != 0
            || cmd.feint_cancelled()
        {
            return;
        }
        if let Some(old) = prior.duelists[..prior.active_duelist_count as usize]
            .iter()
            .find(|d| self.motion(d) == Motion::Continue)
            && passive(old.guard_stance)
            && !old.in_bind
            && !old.in_ragdoll
        {
            self.change_guard(old, 1);
        }
    }

    fn change_guard(&mut self, old: &DuelistCombatSnapshot, rate: i64) {
        let yaw =
            quat_from_axis_angle_mrad([0, Q16_ONE, 0], self.facing_yaw_mrad - old.facing_yaw_mrad);
        let initial = quat_mul_q30(yaw, old.blade_quat_q30);
        let grip = WeaponPhysicsProfile::for_weapon(self.weapon).grip_stations();
        let pivot = if grip.two_handed {
            (grip.primary_mm + grip.support_mm) / 2
        } else {
            0
        };
        let offset = |q| quat_rotate_vec(q, [0, pivot, 0]);
        let origin = vec_add(
            self.root_pos_mm,
            quat_rotate_vec(yaw, vec_sub(old.blade_hilt_mm, old.pos_mm)),
        );
        let from = vec_add(origin, offset(initial));
        let to = vec_add(self.weapon_pos_mm, offset(self.weapon_quat_q30));
        let reach = vec_sub(to, from);
        // A single fraction for translation, edge orientation and torso.
        // Aim for 72 mm or a quaternion chord of 0.075 (about 8.6
        // degrees) per 60 Hz guard step. A committed swing can cover
        // twice this distance. Choose the nearer of q and -q.
        let destination = self.weapon_quat_q30;
        let sign = |a: [i32; 4], b: [i32; 4]| {
            if a.into_iter()
                .zip(b)
                .map(|(x, y)| i64::from(x) * i64::from(y))
                .sum::<i64>()
                < 0
            {
                -1i64
            } else {
                1
            }
        };
        let side = sign(initial, destination);
        let chord = isqrt_u64(
            initial
                .into_iter()
                .zip(destination)
                .map(|(a, b)| (i64::from(a) - side * i64::from(b)).pow(2) as u64)
                .sum(),
        );
        let demand = (chord as i64 * 1000 / (i64::from(Q30_ONE) * 75 / 1000))
            .max(i64::from(vec_len_mm(reach)) * 1000 / 72)
            / rate;
        if demand <= 1000 {
            return;
        }
        let mix = |a: [i32; 4], b: [i32; 4]| {
            let side = sign(a, b);
            let [x, y, z, w] = std::array::from_fn(|i| {
                i128::from(i64::from(a[i]) * (demand - 1000) + side * i64::from(b[i]) * 1000)
            });
            quat_normalize_q30(x, y, z, w)
        };
        self.torso_quat_q30 = mix(quat_mul_q30(yaw, old.torso_quat_q30), self.torso_quat_q30);
        self.arm_quat_q30 = mix(
            quat_mul_q30(yaw, old.sword_hand_quat_q30),
            self.arm_quat_q30,
        );
        self.weapon_quat_q30 = mix(initial, destination);
        let at = vec_add(from, vec_scale_div(reach, 1000, demand));
        self.weapon_pos_mm = vec_sub(at, offset(self.weapon_quat_q30));
        self.arm_pos_mm = vec_add(
            self.weapon_pos_mm,
            quat_rotate_vec(self.weapon_quat_q30, [0, grip.primary_mm, 0]),
        );
    }
}
