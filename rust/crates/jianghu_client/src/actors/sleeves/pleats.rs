//! Fit each layer to the placed knee before transform propagation. The
//! merchant raises a working apron in either direction. The traveller's
//! divided coat and its lining lift only on the advancing side.
use bevy::{mesh::skinning::SkinnedMesh, prelude::*};

#[derive(Component)]
pub(crate) struct Pleats {
    joints: [Entity; 4],
    cut: Cut,
}

enum Cut {
    Apron,
    Divided,
}

const TRAVEL: [&str; 12] = [
    "song_hero_xingzhe_27j_OuterGarment",
    "song_hero_xingzhe_27j_Trousers",
    "song_boss_dugu_27j_OuterGarment",
    "song_boss_xiongba_27j_OuterGarment",
    "song_boss_crimson_lady_27j_OuterGarment",
    "song_boss_jiansheng_27j_OuterGarment",
    "song_boss_shaolin_abbot_27j_OuterGarment",
    "song_npc_bandit_raider_27j_OuterGarment",
    "song_scholar_su_27j_OuterGarment",
    "song_constable_zhan_27j_OuterGarment",
    "song_heroine_linwan_27j_OuterGarment",
    "song_warlord_hu_27j_OuterGarment",
];

pub(crate) fn travel_layer(name: &str) -> Option<usize> {
    TRAVEL.iter().position(|&n| n == name)
}

const PANELS: [&str; 3] = [
    "song_merchant_zhang_27j_OuterGarment",
    "song_merchant_zhang_27j_MerchantApron",
    "song_merchant_zhang_27j_MerchantCoinPouch",
];

pub(crate) fn panel(name: &str) -> Option<usize> {
    PANELS.iter().position(|&n| n == name)
}

impl Pleats {
    pub(super) fn bind(name: &str, skin: &SkinnedMesh, names: &Query<&Name>) -> Option<Self> {
        let cut = if panel(name).is_some() {
            Cut::Apron
        } else {
            travel_layer(name)?;
            Cut::Divided
        };
        if skin.joints.len() != 27 {
            return None;
        }
        let indices = [1, 2, 5, 6];
        let joints = indices.map(|i| skin.joints[i]);
        for (id, label) in joints
            .iter()
            .zip(["L_Thigh", "L_Shin", "R_Thigh", "R_Shin"])
        {
            if names.get(*id).ok()?.as_str() != label {
                return None;
            }
        }
        Some(Self { joints, cut })
    }

    fn weights([left, shin_l, right, shin_r]: [&Transform; 4]) -> [f32; 4] {
        // The bind pelvis is pitched down by 0.34706 radians. Both
        // knees rest 22.1 mm ahead of its origin. Subtract that bias,
        // so the unposed mesh remains exactly the fitted mesh.
        let along = Quat::from_rotation_x(-0.34706);
        let mut out = [0.; 4];
        for (i, (thigh, shin)) in [(left, shin_l), (right, shin_r)].into_iter().enumerate() {
            let knee = along * thigh.transform_point(shin.translation);
            let offset = knee.z - 0.0221;
            if offset.is_finite() {
                // The cut has room for a small step. A fully linear lift
                // pushed the front well past the knee at walking speed.
                let advance = 0.38 + 0.62 * super::smooth(0.072, 0.345, offset);
                let retreat = 0.61 + 0.39 * super::smooth(0.051, 0.155, -offset);
                out[2 * i] = advance * (offset / 0.36).clamp(0., 1.);
                out[2 * i + 1] = retreat * (-offset / 0.22).clamp(0., 1.);
            }
        }
        out
    }

    fn lift([left, shin_l, right, shin_r]: [&Transform; 4]) -> [f32; 2] {
        // Rotate the actual knee into the bind pelvis. In that space
        // the resting knee is 24.883 mm ahead of the hip. The last
        // fold is fitted to a further 395.6 mm of travel.
        let along = Quat::from_rotation_x(-0.345631);
        [(left, shin_l), (right, shin_r)].map(|(thigh, shin)| {
            let z = (along * thigh.transform_point(shin.translation)).z;
            if z.is_finite() {
                ((z - 0.024883) / 0.3956).clamp(0., 1.).powf(1.6)
            } else {
                0.
            }
        })
    }

    /// Wave-25 (`W25-3`): High-ROM divided-coat clearance extending [`Self::lift`] to deep
    /// rear-hip sprint extension (`> 0.24 m`), deep crouched evades (`knee.y > -0.34 m`),
    /// and lateral leg sweeps (`|knee.x| > 0.20 m`) while remaining bit-identical on ordinary
    /// forward/neutral strides!
    pub(crate) fn lift_high_rom([left, shin_l, right, shin_r]: [&Transform; 4]) -> [f32; 2] {
        let base = Self::lift([left, shin_l, right, shin_r]);
        let along = Quat::from_rotation_x(-0.345631);
        [(left, shin_l, base[0]), (right, shin_r, base[1])].map(|(thigh, shin, fwd)| {
            let knee = along * thigh.transform_point(shin.translation);
            if !knee.is_finite() {
                return 0.0;
            }
            // Extreme rear-hip sprint push-off (`21.8°+`) & martial kicks behind vertical
            let rear = ((-knee.z - 0.24) / 0.22).clamp(0.0, 1.0) * 0.72;
            // Deep crouch / low trailing-blade evade (`-0.30 m` pelvis drop lifts knee toward waist)
            let crouch = ((knee.y + 0.34) / 0.20).clamp(0.0, 1.0) * 0.68;
            // Wide lateral pivot / martial side-sweep clearing flared hem
            let lateral = ((knee.x.abs() - 0.20) / 0.22).clamp(0.0, 1.0) * 0.58;
            fwd.max(rear).max(crouch).max(lateral).clamp(0.0, 1.0)
        })
    }

    pub(super) fn fit(&self, dst: &mut MorphWeights, limbs: &Query<&mut Transform>) {
        fn assign<const N: usize>(dst: &mut MorphWeights, values: [f32; N]) {
            if dst.weights().len() == N && dst.weights() != values {
                dst.weights_mut().copy_from_slice(&values);
            }
        }
        let joints = limbs.get_many(self.joints);
        match self.cut {
            Cut::Apron => assign(dst, joints.map(Self::weights).unwrap_or_default()),
            Cut::Divided => assign(dst, joints.map(Self::lift_high_rom).unwrap_or_default()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::sleeves::{bind, fit};

    fn leg(z: f32) -> Transform {
        let pos = Quat::from_rotation_x(0.34706) * Vec3::new(0.12, -0.417, z + 0.0221);
        Transform::from_translation(pos)
    }

    #[test]
    fn linan_reverse_the_step_without_a_growing_fold() {
        let hip = Transform::IDENTITY;
        for (z, expected) in [
            (0., [0.; 4]),
            (0.18, [0.297161, 0., 0., 0.422069]),
            (0.42, [1., 0., 0., 1.]),
            (-0.63, [0., 1., 1., 0.]),
        ] {
            let w = Pleats::weights([&hip, &leg(z), &hip, &leg(-z * 0.22 / 0.36)]);
            for (v, target) in w.into_iter().zip(expected) {
                assert!((v - target).abs() < 1.0e-5);
            }
        }
    }

    #[test]
    fn linan_divided_coat_lifts_over_the_forward_knee_only() {
        let knee = |z| {
            Transform::from_translation(
                Quat::from_rotation_x(0.345631) * Vec3::new(0.158, -0.440, z + 0.024883),
            )
        };
        let hip = Transform::IDENTITY;
        for (z, expected) in [
            (0., 0.),
            (0.1978, 0.329877),
            (0.3956, 1.),
            (0.42, 1.),
            (f32::NAN, 0.),
        ] {
            let pose = [&hip, &knee(z), &hip, &knee(-z)];
            for (a, b) in Pleats::lift(pose).into_iter().zip([expected, 0.]) {
                assert!((a - b).abs() < 1.0e-5);
            }
            let [l, r, a, b] = pose;
            assert_eq!(Pleats::lift([a, b, l, r]), [0., Pleats::lift(pose)[0]]);
        }
    }

    #[test]
    fn qinghe_three_working_layers_follow_the_knees_without_moving_the_face() {
        let mut app = App::new();
        app.add_systems(Update, (bind, fit).chain());
        let world = app.world_mut();
        let joints: Vec<_> = (0..27)
            .map(|i| {
                let (name, t) = match i {
                    1 => ("L_Thigh", Transform::IDENTITY),
                    2 => ("L_Shin", leg(0.18)),
                    5 => ("R_Thigh", Transform::IDENTITY),
                    6 => ("R_Shin", leg(-0.11)),
                    _ => ("unused", Transform::IDENTITY),
                };
                world.spawn((Name::new(name), t)).id()
            })
            .collect();
        let mut surfaces = vec![];
        for name in PANELS
            .into_iter()
            .chain(["song_merchant_zhang_27j_BodyMesh"])
            .chain(TRAVEL)
        {
            let count = if travel_layer(name).is_some() { 2 } else { 4 };
            let dst = world
                .spawn((
                    Name::new(name),
                    MorphWeights::new(vec![0.; count], None).unwrap(),
                ))
                .id();
            world.spawn((
                ChildOf(dst),
                SkinnedMesh {
                    inverse_bindposes: default(),
                    joints: joints.clone(),
                },
            ));
            surfaces.push(dst);
        }
        app.update();
        for (i, e) in surfaces.iter().enumerate() {
            let v = app.world().get::<MorphWeights>(*e).unwrap().weights();
            if i < 3 {
                assert!((v[0] - 0.297161).abs() < 1.0e-5 && (v[3] - 0.422069).abs() < 1.0e-5);
                assert!(v[1] == 0. && v[2] == 0.);
            } else if i == 3 {
                assert_eq!(v, [0.; 4]);
            } else {
                assert!(v[0] > 0.25 && v[0] < 0.3 && v[1] == 0.);
                assert_eq!(
                    v,
                    app.world()
                        .get::<MorphWeights>(surfaces[4])
                        .unwrap()
                        .weights()
                );
            }
        }
        *app.world_mut().get_mut::<Transform>(joints[2]).unwrap() = leg(-0.22);
        app.update();
        for e in surfaces.iter().take(3) {
            let v = app.world().get::<MorphWeights>(*e).unwrap().weights();
            assert_eq!(v[0], 0.);
            assert!((v[1] - 1.).abs() < 1.0e-5);
        }
        for e in &surfaces[4..] {
            assert_eq!(
                app.world().get::<MorphWeights>(*e).unwrap().weights(),
                [0.; 2]
            );
        }
    }

    #[test]
    fn w25_pleats_travel_covers_all_12_models_and_high_rom_clears_deep_sprint_and_evade() {
        assert_eq!(
            TRAVEL.len(),
            12,
            "TRAVEL must cover all 12 cast & boss outer garments"
        );
        let hip = Transform::IDENTITY;
        let bind_knee = |x: f32, y: f32, z: f32| {
            Transform::from_translation(Quat::from_rotation_x(0.345631) * Vec3::new(x, y, z))
        };
        let idle = bind_knee(0.158, -0.440, 0.024883);
        // Idle bind knee stays exact (`[0.0, 0.0]`, zero spurious lift)
        assert_eq!(Pleats::lift_high_rom([&hip, &idle, &hip, &idle]), [0.; 2]);
        // Deep rear-hip sprint extension (`-knee.z > 0.24`) adds clearance
        let rear = bind_knee(0.158, -0.440, -0.34);
        let rear_lift = Pleats::lift_high_rom([&hip, &rear, &hip, &idle]);
        assert!(
            rear_lift[0] > 0.10,
            "deep rear-hip stride must clear outer robe hem: {rear_lift:?}"
        );
        // Deep crouched evade (`knee.y > -0.34`) adds clearance
        let crouch = bind_knee(0.158, -0.22, 0.024883);
        let crouch_lift = Pleats::lift_high_rom([&hip, &crouch, &hip, &idle]);
        assert!(
            crouch_lift[0] > 0.15,
            "deep crouch/evade knee raise must clear outer robe hem: {crouch_lift:?}"
        );
        // Wide lateral sweep (`|knee.x| > 0.20`) adds clearance
        let lateral = bind_knee(0.34, -0.440, 0.024883);
        let lat_lift = Pleats::lift_high_rom([&hip, &lateral, &hip, &idle]);
        assert!(
            lat_lift[0] > 0.15,
            "wide lateral martial sweep must clear outer robe hem: {lat_lift:?}"
        );
    }
}
