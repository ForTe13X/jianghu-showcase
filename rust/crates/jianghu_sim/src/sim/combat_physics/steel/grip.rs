//! Weapon coordinates use the guard as the origin and local +Y toward
//! the tip. The sign of a grip station matters for a two-handed saber.
use super::*;

/// Signed hand stations in millimetres along the weapon's long axis.
/// The Jian can support the pommel during a guard but needs only one hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GripStations {
    pub primary_mm: i32,
    pub support_mm: i32,
    pub two_handed: bool,
}

impl WeaponPhysicsProfile {
    pub const fn grip_stations(&self) -> GripStations {
        let (primary_mm, support_mm, two_handed) = match self.weapon {
            WeaponClass::Jian => (-90, -180, false),
            WeaponClass::Dadao => (-90, -250, true),
            WeaponClass::Qiang => (0, 580, true),
            WeaponClass::Tiegon => (0, 560, true),
            WeaponClass::Tieshan => (0, 0, false),
            WeaponClass::Shuangbi => (-75, 0, false),
        };
        GripStations {
            primary_mm,
            support_mm,
            two_handed,
        }
    }
}

// Turning the wrist around the blade changes the plane of the guard.
// A rotation around Z instead would drive the tip back through the ribs.
fn edge_rotation(yaw: i32, pitch: i32, twist: i32) -> [i32; 4] {
    let turn = quat_from_axis_angle_mrad([0, Q16_ONE, 0], yaw);
    let lift = quat_from_axis_angle_mrad([Q16_ONE, 0, 0], pitch);
    let twist = quat_from_axis_angle_mrad([0, Q16_ONE, 0], twist);
    quat_mul_q30(quat_mul_q30(turn, lift), twist)
}

pub(in super::super) struct Hold {
    pub(in super::super) hilt: [i32; 3],
    pub(in super::super) hand: [i32; 3],
    pub(in super::super) rotation: [i32; 4],
}

impl WeaponPhysicsProfile {
    pub(in super::super) fn cuts_from_palm(&self, guard: GuardStanceV2) -> bool {
        guard == GuardStanceV2::ZwerchhauCrossCut
            && matches!(self.weapon, WeaponClass::Tieshan | WeaponClass::Shuangbi)
    }

    pub(in super::super) fn hold(
        &self,
        guard: GuardStanceV2,
        facing: i32,
        [right, up, forward]: [i32; 3],
        [yaw, pitch, roll]: [i32; 3],
        place: impl Fn(i32, i32, i32) -> [i32; 3],
    ) -> Hold {
        let stations = self.grip_stations();
        let (hilt, rotation) = if stations.two_handed {
            // A long weapon turns between the palms. Aiming it from
            // the rear hand alone puts the forward hand out of reach.
            // The left hand is ahead on a pole, behind on the saber.
            let pole = stations.support_mm > 0;
            let (sweep, elevation, center) = if pole {
                (
                    (1120 + yaw * 3 / 8).clamp(795, 1420),
                    pitch.clamp(680, 2020),
                    place(
                        50 + right / 7,
                        1240 + (up - 1240) / 4,
                        324 + (forward - 320) / 12,
                    ),
                )
            } else {
                (
                    (-650 + yaw / 2).clamp(-1150, -260),
                    pitch.clamp(540, 2160),
                    place(right / 5, 1230 + (up - 1230) / 2, 404 + (forward - 365) / 6),
                )
            };
            let rotation = edge_rotation(facing + sweep, elevation, roll);
            let shift = (stations.primary_mm + stations.support_mm) / 2;
            let hilt = vec_sub(center, quat_rotate_vec(rotation, [0, shift, 0]));
            (hilt, rotation)
        } else {
            let rotation = if guard == GuardStanceV2::ZwerchhauCrossCut {
                edge_rotation(facing + yaw, pitch, roll)
            } else {
                quat_from_yxz_mrad(facing + yaw, pitch, roll)
            };
            let mut hilt = place(right, up, forward);
            if self.cuts_from_palm(guard) {
                // The authored point is the fist. Recover the guard from
                // the signed grip station, including the dagger's handle.
                hilt = vec_sub(hilt, quat_rotate_vec(rotation, [0, stations.primary_mm, 0]));
            }
            (hilt, rotation)
        };
        let hand = vec_add(hilt, quat_rotate_vec(rotation, [0, stations.primary_mm, 0]));
        Hold {
            hilt,
            hand,
            rotation,
        }
    }
}
